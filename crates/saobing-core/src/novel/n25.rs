//! CHG-026 已写章任务单反推：导入/续写的已写章只有【已写章节】一句话台账、没有任务单计划行，
//! 致已写章节表事件/钩子全空、情感线材料源缺已写章行（同根 H1）。本模块镜像 n22 emotion_extract 范式：
//! 机械拼接已写章分镜/摘要材料 → 模型反推标准「｜」任务单行（本地模型 JSON 不可靠，不用 JSON）→
//! novel_task_parse 机械校验 → 受控补丁写进大纲【已写计划】段。语义判断交模型，代码只做机械拼接/解析/校验/落盘。
use super::*;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// 单章分镜场景材料上限（字）：单章块内再多不喂（有界纪律，镜像 n04/n06 不整本灌）。
pub const WRITTEN_PLAN_CHAP_MAX: usize = 600;
/// 单批材料总量上限（字）：每批拼好喂模型的有界材料 ≤ 此值（QCK-238 已写计划 ≤1500 同口径）。
/// CHG-026 修复派：本值是**每批**上限而非全书截断——全体已写章按批覆盖（镜像 n06 自动分批续排），
/// 不再「保最近章」截断（那与 REQ-001/002 全覆盖意图冲突，致 covered 永假、幂等门永不跳）。
pub const WRITTEN_PLAN_TOTAL_MAX: usize = 1500;

/// 旧版 `hashlib.sha1(...).hexdigest()[:8]`（n07/n08/n11 各自私有，这里按先例自带一份）。
fn sha1_hex8(data: &[u8]) -> String {
    fn sha1(data: &[u8]) -> [u8; 20] {
        let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
        let mut msg = data.to_vec();
        let bit_len = (data.len() as u64).wrapping_mul(8);
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 80];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            for i in 16..80 {
                w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
            }
            let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
            for i in 0..80 {
                let (f, k) = match i {
                    0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                    20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                    40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                    _ => (b ^ c ^ d, 0xCA62C1D6u32),
                };
                let temp = a
                    .rotate_left(5)
                    .wrapping_add(f)
                    .wrapping_add(e)
                    .wrapping_add(k)
                    .wrapping_add(w[i]);
                e = d;
                d = c;
                c = b.rotate_left(30);
                b = a;
                a = temp;
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
        }
        let mut out = [0u8; 20];
        for (i, v) in h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
    sha1(data)
        .iter()
        .take(4)
        .map(|b| format!("{:02x}", b))
        .collect()
}
fn wtxt(v: Option<&Value>) -> String {
    v.and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// 已写章章号集合（有正文文件的章，升序）。have 口径＝emotion_have（正文文件最大章号）。
pub fn written_chapter_nos(name: &str) -> Vec<i64> {
    let mut nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .collect();
    nos.sort_unstable();
    nos.dedup();
    nos
}

/// 【已写章节】段里第 no 章的摘要行原文（没有给 None）。
fn written_summary_line(sec_body: &str, no: i64) -> Option<String> {
    let re = Regex::new(&format!(r"(?m)^\s*[-*·、]?\s*第\s*{}\s*章.*$", no)).unwrap();
    re.find(sec_body).map(|m| m.as_str().trim().to_string())
}

/// 计划材料里的任务单格式说明：既有常量 NOVEL_PLAN_FMT 的【章节计划】段原文机械切片
/// （任务单行「第N章 章名｜事件：…｜情绪：…｜钩子：…」的格式口径就活在这段里，不另立口径）。
pub fn written_plan_fmt() -> String {
    match NOVEL_PLAN_FMT.find("【章节计划】") {
        Some(i) => NOVEL_PLAN_FMT[i..].to_string(),
        None => NOVEL_PLAN_FMT.to_string(),
    }
}

/// 逐已写章机械拼反推材料块（升序，每章一块）：章名＋该章分镜场景表（读分镜文件机械搬运，
/// 代码不解读正文）；无分镜（或分镜里没有场景行）退【已写章节】摘要行。单章场景有界
/// （WRITTEN_PLAN_CHAP_MAX，超出取更后面的场景=最近场景）；整块若仍超批上限（超长摘要兜底），
/// 块内截断：保章名＋最近内容。返回 (章号, 块)，块保证 ≤ WRITTEN_PLAN_TOTAL_MAX。
fn written_plan_chapter_blocks(name: &str) -> Vec<(i64, String)> {
    let nos = written_chapter_nos(name);
    let txt = novel_outline_read(name);
    let sum = _sec_body(&txt, "已写章节");
    let mut blocks: Vec<(i64, String)> = Vec::new();
    for no in nos {
        let title = _novel_storyboard_title(name, no);
        let header = format!("【第{}章 {}】", no, title);
        let budget = WRITTEN_PLAN_TOTAL_MAX.saturating_sub(header.chars().count() + 1);
        let mut body: Vec<String> = Vec::new();
        let mut chars = 0usize;
        if let Some(p) = _novel_storyboard_find(name, no) {
            for ln in _read(&p).lines() {
                let t = ln.trim();
                if t.is_empty() || !(t.starts_with('|') || t.starts_with("- ")) {
                    continue;
                }
                let c = t.chars().count() + 1;
                if chars + c > WRITTEN_PLAN_CHAP_MAX.min(budget) {
                    break;
                }
                chars += c;
                body.push(t.to_string());
            }
        }
        if body.is_empty() {
            match written_summary_line(&sum, no) {
                Some(s) => {
                    let full = format!("摘要：{}", s);
                    let mut cs: Vec<char> = full.chars().collect();
                    if cs.len() > budget {
                        cs.truncate(budget);
                    }
                    body.push(cs.into_iter().collect());
                }
                None => body.push("（无分镜与摘要）".to_string()),
            }
        }
        // 块内截断口径：保章名＋最近场景（场景按时间序，取尾部），摘要超长取头部有界即可
        let mut kept: Vec<String> = Vec::new();
        let mut used = 0usize;
        for b in body.iter().rev() {
            let c = b.chars().count() + 1;
            if used + c > budget && !kept.is_empty() {
                break;
            }
            used += c;
            kept.push(b.clone());
        }
        kept.reverse();
        blocks.push((no, format!("{}\n{}", header, kept.join("\n"))));
    }
    blocks
}

/// 已写章反推材料按批切分：全体已写章升序切批，每批拼好的材料 ≤ WRITTEN_PLAN_TOTAL_MAX
/// （贪心装箱，批数机械派生不写死）；单章块超限已在上游块内截断、单独成批。
/// 镜像项目既有「章节计划自动分批续排」（n06）范式。
pub fn written_plan_material_batches(name: &str) -> Vec<String> {
    let blocks = written_plan_chapter_blocks(name);
    let mut batches: Vec<String> = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    let mut cur_len = 0usize;
    for (_no, b) in blocks {
        let add = b.chars().count() + if cur.is_empty() { 0 } else { 2 };
        if !cur.is_empty() && cur_len + add > WRITTEN_PLAN_TOTAL_MAX {
            batches.push(cur.join("\n\n"));
            cur.clear();
            cur_len = 0;
        }
        let add = b.chars().count() + if cur.is_empty() { 0 } else { 2 };
        cur_len += add;
        cur.push(b);
    }
    if !cur.is_empty() {
        batches.push(cur.join("\n\n"));
    }
    batches
}

/// 全体已写章材料拼接（展示/调试用；提取作业走 written_plan_material_batches 逐批喂模型）。
pub fn written_plan_material(name: &str) -> String {
    written_plan_material_batches(name).join("\n\n")
}

/// 反推材料指纹：sha1_hex8（have＋逐已写章「分镜文件内容 sha｜已写章节摘要行」）。
/// 只取机械字段——不含计划行、不含 written_plan_sha 本身：分镜/摘要变了才漂移。
pub fn written_plan_fingerprint(name: &str) -> String {
    let have = emotion_have(name);
    let nos = written_chapter_nos(name);
    let txt = novel_outline_read(name);
    let sum = _sec_body(&txt, "已写章节");
    let mut s = format!("have={}\u{1}", have);
    for no in nos {
        let sb = _novel_storyboard_find(name, no)
            .map(|p| _read(&p))
            .unwrap_or_default();
        let sm = written_summary_line(&sum, no).unwrap_or_default();
        s.push_str(&format!(
            "{}\u{2}{}\u{2}{}\u{1}",
            no,
            sha1_hex8(sb.as_bytes()),
            sm
        ));
    }
    sha1_hex8(s.as_bytes())
}

/// 【已写计划】是否已覆盖全部已写章（每章有行且 events 非空）。
fn written_plan_covered(name: &str) -> bool {
    let nos = written_chapter_nos(name);
    if nos.is_empty() {
        return false;
    }
    let rows = novel_plan_rows(name);
    nos.iter().all(|no| {
        rows.iter().any(|r| {
            r.get("no").and_then(Value::as_i64) == Some(*no)
                && r["events"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter(|x| !wtxt(Some(*x)).trim().is_empty())
                            .count()
                            > 0
                    })
                    .unwrap_or(false)
        })
    })
}

/// 受控补丁落盘：模型行→【已写计划】。**只补/改已写章对应行**——同章旧行在【已写计划】就地替换；
/// 旧行还留在【章节计划】（老书未迁移）则整行搬进【已写计划】再替换（镜像 QCK-238 段序语义）；
/// 没排过该行才新增。**不动【章节计划】未写章行、不整表重写**。写前备份大纲/计划份到
/// 回收站/修改前/记忆卡（_novel_bak 口径，不 rm）。→ (ok, "补 N 章／替换 M 章／丢弃 K 行")。
pub fn written_plan_apply(name: &str, lines: &[String]) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (false, format!("没有《{}》这本书", name));
    }
    let have = emotion_have(name);
    if have <= 0 {
        return (
            false,
            format!("《{}》还没有已写章节，反推的任务单没处落", name),
        );
    }
    let txt = novel_outline_read(name);
    if txt.trim().is_empty() {
        return (false, format!("《{}》还没有大纲，反推的任务单没处落", name));
    }
    let ws_re = Regex::new(r"\s+").unwrap();
    let mut acc: BTreeMap<i64, String> = BTreeMap::new();
    let mut dropped = 0usize;
    for raw in lines {
        let ln = ws_re.replace_all(raw.trim(), " ").trim().to_string();
        if ln.is_empty() {
            continue;
        }
        let t = match novel_task_parse(&ln) {
            Some(t) => t,
            None => {
                dropped += 1;
                continue;
            }
        };
        let no = t.get("no").and_then(Value::as_i64).unwrap_or(0);
        let has_events = t["events"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|x| !wtxt(Some(*x)).trim().is_empty())
                    .count()
                    > 0
            })
            .unwrap_or(false);
        if no <= 0 || no > have || !has_events {
            dropped += 1;
            continue;
        }
        let mut one = ln;
        // 模型爱给行加 markdown 列表符；先机械剥掉再核「第N章」开头（与计划行口径一致）
        one = Regex::new(r"^[\s\-*·、]+")
            .unwrap()
            .replace(&one, "")
            .into_owned();
        if !Regex::new(r"^第\s*\d+\s*章").unwrap().is_match(&one) {
            one = format!("第{}章 {}", no, one);
        }
        acc.insert(no, one);
    }
    if acc.is_empty() {
        return (
            false,
            format!(
                "已写章任务单反推失败：模型没给出可用的任务单行（丢弃 {} 行）",
                dropped
            ),
        );
    }
    let line_re = |no: i64| Regex::new(&format!(r"^\s*[-*·、]?\s*第\s*{}\s*章", no)).unwrap();
    let mut wp: Vec<String> = _sec_body(&txt, "已写计划")
        .lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.trim().is_empty())
        .collect();
    let mut ch: Vec<String> = _sec_body(&txt, "章节计划")
        .lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.trim().is_empty())
        .collect();
    let mut added = 0usize;
    let mut replaced = 0usize;
    for (no, line) in acc {
        let re = line_re(no);
        let had_wp = wp.iter().any(|l| re.is_match(l));
        let had_ch = ch.iter().any(|l| re.is_match(l));
        wp.retain(|l| !re.is_match(l));
        ch.retain(|l| !re.is_match(l));
        wp.push(line);
        if had_wp || had_ch {
            replaced += 1;
        } else {
            added += 1;
        }
    }
    let rest = strip_sections(&txt, &["章节计划", "已写计划"]);
    let mut parts: Vec<String> = Vec::new();
    let r = rest.trim_matches('\n');
    if !r.is_empty() {
        parts.push(r.to_string());
    }
    if !ch.is_empty() {
        parts.push(format!("【章节计划】\n{}", ch.join("\n")));
    }
    parts.push(format!("【已写计划】\n{}", wp.join("\n")));
    let new_txt = format!("# 大纲\n\n{}\n", _outline_reorder(&parts.join("\n\n")));
    let ts = stamp_short();
    _novel_bak(&d, "大纲.md", &ts);
    _novel_bak(&d, "章节计划.md", &ts);
    if let Err(e) = novel_outline_write(name, &new_txt) {
        return (false, e);
    }
    novel_refresh_prewrite(name, &["大纲.md", "章节计划.md"], false);
    (
        true,
        format!(
            "已写章任务单已写入【已写计划】：补 {} 章／替换 {} 章／丢弃 {} 行",
            added, replaced, dropped
        ),
    )
}

/// 批内模型输出 → 合格任务单行累积（镜像 written_plan_apply 的机械校验口径，提前到逐批判）：
/// novel_task_parse 可解析、no 在 (0, have]、events 非空才算合格。→ (合格行原文, 丢弃数)。
/// 某批合格行为零即判批失败（extract 据此不落盘），下次 force=false 重跑按覆盖门天然续跑。
fn written_plan_valid_rows(name: &str, lines: &[String]) -> (Vec<String>, usize) {
    let have = emotion_have(name);
    let mut rows: Vec<String> = Vec::new();
    let mut dropped = 0usize;
    for raw in lines {
        let ln = raw.trim();
        let t = match novel_task_parse(ln) {
            Some(t) => t,
            None => {
                dropped += 1;
                continue;
            }
        };
        let no = t.get("no").and_then(Value::as_i64).unwrap_or(0);
        let has_events = t["events"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|x| !wtxt(Some(*x)).trim().is_empty())
                    .count()
                    > 0
            })
            .unwrap_or(false);
        if no <= 0 || no > have || !has_events {
            dropped += 1;
            continue;
        }
        rows.push(ln.to_string());
    }
    (rows, dropped)
}

/// 提取作业（镜像 emotion_extract＋n06 自动分批续排范式）：幂等门——非强制且【已写计划】已覆盖
/// **全体**已写章且 meta written_plan_sha==当前指纹→跳过；force=true 重建。全体已写章按批切材料
/// 逐批喂模型（stop 逐批查、进度带 批 i/N、落库前 pct<1.0），逐批 novel_task_parse 校验累积合格行；
/// 某批模型失败/零合格行→已累积批**不落盘**、不写 meta sha（下次重跑天然续跑）。
/// 全部批完成→一次备份（written_plan_apply 内）＋一次受控落盘＋写 meta written_plan_sha。
pub fn written_plan_extract(
    name: &str,
    force: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let nos = written_chapter_nos(name);
    if nos.is_empty() {
        return (false, format!("《{}》还没有已写章节，不用反推任务单", name));
    }
    let fp = written_plan_fingerprint(name);
    if !force {
        let known = novel_meta(name)
            .get("written_plan_sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if written_plan_covered(name) && known == fp {
            return (
                true,
                "已写章任务单与分镜一致，跳过提取（手动重建才重跑）".to_string(),
            );
        }
    }
    if stop() {
        return (false, "已取消：已写章任务单还没开始提取".to_string());
    }
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    let batches = written_plan_material_batches(name);
    let nbatch = batches.len();
    let mut acc: Vec<String> = Vec::new();
    for (bi, batch) in batches.iter().enumerate() {
        if stop() {
            return (
                false,
                format!(
                    "已取消：已写章任务单第 {}/{} 批前停止，已完成 {} 批，已累积行未落盘",
                    bi + 1,
                    nbatch,
                    bi
                ),
            );
        }
        progress(
            &format!(
                "已写章任务单：批 {}/{}，正在按分镜/摘要反推已写章的事件、情绪与钩子…",
                bi + 1,
                nbatch
            ),
            0.08 + 0.72 * (bi as f64 / nbatch as f64),
        );
        let prompt = crate::prompts::render(
            &novel_root(),
            "written_plan_extract",
            &[
                ("name", name.to_string()),
                ("material", batch.clone()),
                ("plan_fmt", written_plan_fmt()),
            ],
        );
        let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                return (
                    false,
                    format!(
                        "已写章任务单第 {}/{} 批没反推出来（模型调用失败，finish=出错：{}），已累积行未落盘",
                        bi + 1,
                        nbatch,
                        e
                    ),
                );
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            return (
                false,
                format!(
                    "已写章任务单第 {}/{} 批没反推出来（{}，finish={}），已累积行未落盘",
                    bi + 1,
                    nbatch,
                    novel_blank_reason(&r),
                    r.finish
                ),
            );
        }
        let lines: Vec<String> = r
            .text
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        let (rows, _dropped) = written_plan_valid_rows(name, &lines);
        if rows.is_empty() {
            return (
                false,
                format!(
                    "已写章任务单第 {}/{} 批失败：模型输出没有可用的任务单行（已累积 {} 行未落盘）",
                    bi + 1,
                    nbatch,
                    acc.len()
                ),
            );
        }
        acc.extend(rows);
    }
    progress(
        "已写章任务单：正在校验并受控写入【已写计划】…",
        0.85 + 0.10 / nbatch.max(1) as f64,
    );
    let (ok, msg) = written_plan_apply(name, &acc);
    if !ok {
        return (false, msg);
    }
    let mut meta = novel_meta(name);
    meta["written_plan_sha"] = json!(fp);
    let _ = _novel_save_meta(name, &meta);
    progress("已写章任务单：已保存", 1.0);
    act_log(
        "小说工坊",
        &format!(
            "《{}》{}（共 {} 批，{}）",
            name,
            msg,
            nbatch,
            if force {
                "手动重建"
            } else {
                "导入收口/分镜变更"
            }
        ),
    );
    (true, format!("{}（共 {} 批）", msg, nbatch))
}

#[cfg(test)]
mod written_plan_tests {
    use super::*;

    fn test_env() {
        let root = std::env::temp_dir()
            .join(format!("sb-n25-written-{}", std::process::id()))
            .join(uuid_simple().to_string());
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        crate::novel::set_env(crate::novel::Env {
            novel_root: root.clone(),
            port: 0,
            ..crate::novel::env()
        });
    }

    fn uuid_simple() -> u128 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }

    fn book(name: &str) -> std::path::PathBuf {
        let d = _novel_dir(name);
        std::fs::create_dir_all(d.join("章节")).unwrap();
        std::fs::create_dir_all(d.join("分镜")).unwrap();
        d
    }

    fn task_line(no: i64, title: &str) -> String {
        format!(
            "第{}章 {}｜事件：1.人物甲做甲事 2.人物乙做乙事｜情绪：1.人物甲：平→喜 人物乙：惊→安 2.人物甲：喜→悬｜钩子：门外脚步声",
            no, title
        )
    }

    fn sb_body(no: i64) -> String {
        format!(
            "# 第 {} 章｜任务单指纹 aaaaaaaaaa\n\n| {} | 紧接着 | 庚城 | 人物甲、人物乙 | 人物甲：平→喜；人物乙：惊→安 | 人物甲 | 由惊到安 | 900 |\n- 事件（原话）：1.人物甲赴庚城 2.二人客栈对账\n- 钩子（原话）：账本少了一页\n",
            no, no
        )
    }

    fn outline_fixture(plan1_written: bool) -> String {
        // 章节计划 1-5；1、2 已写（有正文文件与分镜），3 已写但无分镜（退摘要行），4、5 未写
        let _ = plan1_written;
        "# 大纲\n\n【全书计划】\n总章数：8\n结局：收束\n\n【章节计划】\n第3章 丙事｜事件：1.查账｜情绪：1.甲：疑→怒｜钩子：当票\n第4章 丁事｜事件：1.追赃｜情绪：1.甲：怒→冷｜钩子：旧识\n第5章 戊事\n\n【已写章节】\n第1章 甲事：人物甲与人物乙在庚城相识。\n第2章 乙事：二人客栈对账起疑。\n第3章 丙事：甲查账发现亏空。\n"
            .to_string()
    }

    fn fixture_book(tag: &str, name: &str) -> std::path::PathBuf {
        let d = book(name);
        std::fs::write(d.join("大纲.md"), outline_fixture(true)).unwrap();
        std::fs::write(d.join("章节计划.md"), format!("# 章节计划\n\n{}\n", "")).unwrap();
        let _ = tag;
        d
    }

    fn add_written(d: &std::path::Path, nos: &[i64], with_sb: &[i64]) {
        for no in nos {
            std::fs::write(
                d.join("章节").join(format!("第{:03}章·测试.md", no)),
                format!("正文{}", no),
            )
            .unwrap();
            if with_sb.contains(no) {
                std::fs::write(
                    d.join("分镜").join(format!("第{:03}章·测试.md", no)),
                    sb_body(*no),
                )
                .unwrap();
            }
        }
    }

    #[test]
    fn 材料只含已写章有界且无分镜退摘要() {
        test_env();
        let d = fixture_book("m", "测试书甲");
        add_written(&d, &[1, 2, 3], &[1, 2]);
        let m = written_plan_material("测试书甲");
        assert!(m.contains("【第1章 "), "material: {m}");
        assert!(m.contains("【第3章 "), "material: {m}");
        assert!(m.contains("庚城"), "分镜场景行没搬进材料：{m}");
        assert!(m.contains("账本少了一页"), "分镜原话行没搬进材料：{m}");
        assert!(m.contains("摘要：第3章 丙事"), "无分镜章没退摘要行：{m}");
        assert!(
            !m.contains("【第4章") && !m.contains("【第5章"),
            "材料混进未写章：{m}"
        );
        // 正文不进材料（代码不解读正文）
        assert!(!m.contains("正文1"));
        // 有界＋分批（CHG-026 修复派口径）：大量长章 → 每批材料有界，全体章按批覆盖不截丢
        let d2 = book("测试书乙");
        std::fs::write(d2.join("大纲.md"), "# 大纲\n\n【已写章节】\n").unwrap();
        let mut nos: Vec<i64> = Vec::new();
        for i in 1..=40i64 {
            nos.push(i);
            std::fs::write(d2.join("章节").join(format!("第{:03}章·长.md", i)), "正文").unwrap();
            std::fs::write(
                d2.join("分镜").join(format!("第{:03}章·长.md", i)),
                format!(
                    "| 1 | 紧接着 | {} | 人物甲 | {} | 人物甲 | 变化 | 900 |\n",
                    "庚".repeat(80),
                    "怒→喜".repeat(40)
                ),
            )
            .unwrap();
        }
        let batches = written_plan_material_batches("测试书乙");
        assert!(
            batches.len() > 1,
            "大量长章材料应切成多批：{}",
            batches.len()
        );
        for (i, b) in batches.iter().enumerate() {
            assert!(
                b.chars().count() <= WRITTEN_PLAN_TOTAL_MAX + 4,
                "第 {} 批材料超单批上限：{}",
                i + 1,
                b.chars().count()
            );
        }
        let all = batches.join("\n\n");
        for no in 1..=40i64 {
            assert!(
                all.contains(&format!("【第{}章 ", no)),
                "第 {} 章没进任何一批",
                no
            );
        }
        assert_eq!(all.matches("【第").count(), 40, "有章跨批重复出现");
        let b40 = batches
            .iter()
            .rposition(|b| b.contains("【第40章 "))
            .unwrap();
        let b1 = batches.iter().position(|b| b.contains("【第1章 ")).unwrap();
        assert!(
            b1 < b40 && b40 == batches.len() - 1,
            "批内章号不升序：首批 {} 末批 {}",
            b1,
            b40
        );
        let _ = nos;
    }

    #[test]
    fn 指纹随分镜摘要漂移不随计划行漂移() {
        test_env();
        let d = fixture_book("f", "测试书丙");
        add_written(&d, &[1, 2, 3], &[1, 2]);
        let fp0 = written_plan_fingerprint("测试书丙");
        assert_eq!(fp0.len(), 8);
        // 计划行写入（apply）不动分镜/摘要 → 指纹不漂移
        let (ok, _) = written_plan_apply("测试书丙", &[task_line(1, "甲事"), task_line(2, "乙事")]);
        assert!(ok);
        assert_eq!(written_plan_fingerprint("测试书丙"), fp0);
        // 分镜文件变了 → 漂移
        std::fs::write(
            d.join("分镜").join("第001章·测试.md"),
            format!(
                "{}\n| 2 | 次晨 | 庚城 | 人物丙 | 丙：疑→明 | 人物丙 | 揭底 | 500 |\n",
                sb_body(1)
            ),
        )
        .unwrap();
        assert_ne!(written_plan_fingerprint("测试书丙"), fp0);
        // 已写章集合变了（新增正文）→ 漂移
        std::fs::write(d.join("章节").join("第004章·测试.md"), "正文4").unwrap();
        let fp1 = written_plan_fingerprint("测试书丙");
        assert_ne!(fp1, fp0);
    }

    #[test]
    fn 受控补丁只动已写章行且备份不整表重写() {
        test_env();
        let d = fixture_book("a", "测试书丁");
        add_written(&d, &[1, 2, 3], &[1, 2]);
        let before = novel_outline_read("测试书丁");
        let lines = vec![
            task_line(1, "甲事"),
            "- 第2章 乙事｜事件：1.客栈对账发现亏空 2.乙遮掩｜情绪：1.甲：疑→怒 2.甲：怒→冷；乙：安→慌｜钩子：柜下藏着的旧印".to_string(),
            format!("第7章 越界｜事件：1.不存在的事｜情绪：1.甲：平→喜｜钩子：无"), // no>have → 丢弃
            "这一行根本没有竖线也没有章号".to_string(), // 非任务单 → 丢弃
        ];
        let (ok, msg) = written_plan_apply("测试书丁", &lines);
        assert!(ok, "apply 失败：{msg}");
        assert!(msg.contains("丢弃 2 行"), "{msg}");
        let after = novel_outline_read("测试书丁");
        let wp = _sec_body(&after, "已写计划");
        assert!(wp.contains("第1章 甲事｜事件：1.人物甲做甲事"), "wp: {wp}");
        assert!(
            wp.contains("第2章 乙事｜事件：1.客栈对账发现亏空"),
            "wp: {wp}"
        );
        assert!(!wp.contains("- 第2章"), "markdown 列表符没剥掉：{wp}");
        assert!(!wp.contains("第7章"));
        // 【章节计划】未写章行逐字不动
        let ch_before = _sec_body(&before, "章节计划");
        let ch_after = _sec_body(&after, "章节计划");
        for frag in [
            "第4章 丁事｜事件：1.追赃｜情绪：1.甲：怒→冷｜钩子：旧识",
            "第5章 戊事",
        ] {
            assert!(
                ch_before.contains(frag) && ch_after.contains(frag),
                "未写章行被动了：{frag}"
            );
        }
        // 已写章 3 未被补丁给新行：旧行原文保留（要么留在【章节计划】，要么被 QCK-238
        // 读取迁移整行搬进【已写计划】——两种都是既有机制，行内容必须逐字不变）
        let row3 = "第3章 丙事｜事件：1.查账｜情绪：1.甲：疑→怒｜钩子：当票";
        assert!(
            ch_after.contains(row3) || wp.contains(row3),
            "未补丁章的旧行丢了或改字了：ch={ch_after}\nwp={wp}"
        );
        // 备份生成（不 rm 原文件：原文件还在且可读）
        let baks = std::fs::read_dir(d.join("回收站").join("修改前").join("记忆卡")).unwrap();
        let names: Vec<String> = baks
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            names.iter().any(|n| n.starts_with("大纲.")),
            "没备份大纲：{names:?}"
        );
        assert!(
            names.iter().any(|n| n.starts_with("章节计划.")),
            "没备份计划份：{names:?}"
        );
        // 幂等重放：同补丁再跑一次＝替换不翻倍
        let (ok2, msg2) = written_plan_apply("测试书丁", &lines);
        assert!(ok2, "重放失败：{msg2}");
        assert!(msg2.contains("替换 2 章"), "{msg2}");
        let wp2 = _sec_body(&novel_outline_read("测试书丁"), "已写计划");
        assert_eq!(wp2.matches("第1章").count(), 1, "重放后行翻倍：{wp2}");
    }

    #[test]
    fn 幂等门三态覆盖齐全跳过缺行与强制放行() {
        test_env();
        let d = fixture_book("g", "测试书戊");
        add_written(&d, &[1, 2, 3], &[1, 2]);
        let (ok, _) = written_plan_apply(
            "测试书戊",
            &[
                task_line(1, "甲事"),
                task_line(2, "乙事"),
                task_line(3, "丙事"),
            ],
        );
        assert!(ok);
        let fp = written_plan_fingerprint("测试书戊");
        let mut meta = novel_meta("测试书戊");
        meta["written_plan_sha"] = json!(fp);
        _novel_save_meta("测试书戊", &meta).unwrap();
        // 覆盖全＋指纹一致＋非强制→跳过（port=0 也到不了模型，证明门在模型调用之前）
        let (ok1, m1) = written_plan_extract("测试书戊", false, &mut |_t, _p| {}, &|| false);
        assert!(ok1, "跳过应返回真：{m1}");
        assert!(m1.contains("跳过"), "{m1}");
        // 缺行（第3章行换成无事件的概述行）→ 门放行去调模型（port=0 报无模型）
        let mut meta2 = novel_meta("测试书戊");
        meta2["written_plan_sha"] = json!("staleee1");
        _novel_save_meta("测试书戊", &meta2).unwrap();
        let (ok2, m2) = written_plan_extract("测试书戊", false, &mut |_t, _p| {}, &|| false);
        assert!(!ok2);
        assert!(m2.contains("没有可用的文本模型服务"), "{m2}");
        // force=true → 无条件重建（同样止于无模型）
        let (ok3, m3) = written_plan_extract("测试书戊", true, &mut |_t, _p| {}, &|| false);
        assert!(!ok3);
        assert!(m3.contains("没有可用的文本模型服务"), "{m3}");
    }

    #[test]
    fn 解析复用任务单竖线口径黄金() {
        test_env();
        let d = fixture_book("p", "测试书己");
        add_written(&d, &[1], &[1]);
        let ln = "第1章 初遇｜事件：1.人物甲与人物乙在庚城公差中相识 2.二人约定客栈再会｜情绪：1.人物甲：陌生→好奇；人物乙：戒备→松动 2.人物甲：好奇→期待｜钩子：乙留下的名帖印痕是旧的";
        let t = novel_task_parse(ln).expect("黄金行解析失败");
        assert_eq!(t["no"], 1);
        assert_eq!(t["events"].as_array().unwrap().len(), 2);
        assert_eq!(t["moods"].as_array().unwrap().len(), 2);
        assert!(t["hook"].as_str().unwrap().contains("名帖"));
        // 无事件段的行不算任务单
        assert!(novel_task_parse("第9章 戊事").is_none());
        // apply 的丢弃计数含「events 为空」行
        let (ok, msg) = written_plan_apply(
            "测试书己",
            &[
                ln.to_string(),
                "第1章 空事｜情绪：1.甲：平→喜｜钩子：无".to_string(),
            ],
        );
        assert!(ok, "apply 失败：{msg}");
        assert!(msg.contains("丢弃 1 行"), "{msg}");
    }

    #[test]
    fn 导入收口尾巴挂钩恰一处且guarded不阻断() {
        let src = include_str!("n08/with_cast_in_import.rs");
        let fn_i = src
            .find("fn finish_segmented_import")
            .expect("收口函数不在");
        let tail = src.rfind("(true, out)").unwrap();
        let body = &src[fn_i..tail];
        assert_eq!(
            body.matches("written_plan_extract(").count(),
            1,
            "挂钩调用必须恰 1 处"
        );
        let a = body.find("novel_storyboard_decompose_book(").unwrap();
        let b = body.find("written_plan_extract(").unwrap();
        let c = body.find("_timeline_import_tail(").unwrap();
        assert!(a < b && b < c, "挂钩必须夹在分镜补漏与时间线尾巴之间");
        assert!(
            body.contains("guarded_cast_step(\"已写章任务单反推\""),
            "挂钩必须包在 guarded_cast_step 里（失败不阻断收口，断点照删）"
        );
        assert!(
            body.contains("written_plan_extract(name, false"),
            "挂钩必须 force=false"
        );
    }

    #[test]
    fn 手动作业分支存在且force透传() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../saobing-app/src/novel_ui.rs");
        let src = std::fs::read_to_string(path).unwrap();
        let i = src
            .find("\"written_plan_extract\" => novel::written_plan_extract(")
            .expect("novel_job 缺 written_plan_extract 分支");
        let win = &src[i..i + 220];
        assert!(
            win.contains("a[\"force\"].as_bool().unwrap_or(false)"),
            "force 没透传：{win}"
        );
        assert!(win.contains("&mut prog") && win.contains("&stop"));
    }

    #[test]
    fn 提示词登记与默认模板逐字节脱敏() {
        let sp = crate::prompts::spec("written_plan_extract").expect("未登记 written_plan_extract");
        assert_eq!(sp.name, "已写章任务单反推");
        assert_eq!(sp.file, "written_plan_extract.md");
        assert_eq!(sp.category, "规划");
        assert_eq!(sp.role, "user");
        assert_eq!(sp.placeholders, ["name", "material", "plan_fmt"]);
        assert!(sp.optional_placeholders.is_empty());
        crate::prompts::validate_template(sp, sp.default_text).expect("默认模板过不了占位校验");
        let t = sp.default_text;
        for need in [
            "{{name}}",
            "{{material}}",
            "{{plan_fmt}}",
            "人物甲",
            "庚城",
            "脱敏示例",
            "只输出任务单行",
        ] {
            assert!(t.contains(need), "默认模板缺：{need}");
        }
        // 脱敏夹具纪律：真实书史出现过的书名/人名不许进默认模板
        for banned in ["深夜面馆", "小满", "孟茹", "周伯"] {
            assert!(!t.contains(banned), "默认模板混入真实专名：{banned}");
        }
        // plan_fmt 取既有常量原文切片（不另立口径）
        let fmt = written_plan_fmt();
        assert!(fmt.starts_with("【章节计划】") && NOVEL_PLAN_FMT.contains(&fmt));
        assert!(fmt.contains("第N章 章名｜事件"));
    }

    #[test]
    fn 单章超批上限单独成批且块内截断() {
        test_env();
        let d = book("测试书庚一");
        let mut out = String::from("# 大纲\n\n【已写章节】\n");
        // 第1章无分镜且摘要远超批上限 → 块内截断后单独成批；第2章正常
        out.push_str(&format!(
            "第1章 甲事：{}\n",
            "庚".repeat(WRITTEN_PLAN_TOTAL_MAX + 300)
        ));
        out.push_str("第2章 乙事：短摘要。\n");
        std::fs::write(d.join("大纲.md"), out).unwrap();
        for no in [1i64, 2] {
            std::fs::write(
                d.join("章节").join(format!("第{:03}章·测.md", no)),
                format!("正文{}", no),
            )
            .unwrap();
        }
        let batches = written_plan_material_batches("测试书庚一");
        assert!(!batches.is_empty());
        for (i, b) in batches.iter().enumerate() {
            assert!(
                b.chars().count() <= WRITTEN_PLAN_TOTAL_MAX + 4,
                "第 {} 批超单批上限：{}",
                i + 1,
                b.chars().count()
            );
        }
        assert!(
            batches.iter().any(|b| b.contains("【第1章 "))
                && batches.iter().any(|b| b.contains("【第2章 ")),
            "两章没进材料：批数 {}",
            batches.len()
        );
        // 截断只保章名＋有界内容，整块仍受批上限约束（上面逐批断言已核）
    }

    #[test]
    fn 批内合格行判定零合格即批失败() {
        test_env();
        let d = fixture_book("v", "测试书壬");
        add_written(&d, &[1, 2, 3], &[1, 2]);
        let (rows, dropped) = written_plan_valid_rows(
            "测试书壬",
            &[
                task_line(1, "甲事"),
                task_line(9, "越界"),       // no>have → 丢
                "这不是任务单".to_string(), // 解析不出 → 丢
                "第2章 空事｜情绪：1.甲：平→喜｜钩子：无".to_string(), // events 空 → 丢
                "第2章 乙事｜事件：1.对账｜情绪：1.甲：疑→怒｜钩子：旧印".to_string(),
            ],
        );
        assert_eq!(rows.len(), 2, "合格行判定不符：{rows:?}");
        assert_eq!(dropped, 3);
        assert!(rows.iter().all(|r| r.starts_with("第")));
        // 零合格＝该批不可用（extract 据此不落盘、消息带批号）
        let (rows2, d2) = written_plan_valid_rows(
            "测试书壬",
            &[
                "乱七八糟".to_string(),
                "第9章 越界｜事件：1.不存在｜情绪：1.甲：平→喜｜钩子：无".to_string(),
            ],
        );
        assert!(rows2.is_empty(), "不该有合格行：{rows2:?}");
        assert_eq!(d2, 2);
    }

    #[test]
    fn 六章多批全覆盖跳过部分覆盖续跑与强制重建() {
        test_env();
        // V-004 缺陷直证：6 已写章（材料必然多批）全部补齐后 force=false 应跳过节，
        // 部分覆盖应放行走提取（天然续跑），force=true 无视门。
        let d = book("测试书癸");
        let mut out = String::from("# 大纲\n\n【已写章节】\n");
        for no in 1..=6i64 {
            out.push_str(&format!(
                "第{}章 {}：人物甲在庚城办事{}。\n",
                no,
                no,
                "事".repeat(30)
            ));
        }
        std::fs::write(d.join("大纲.md"), out).unwrap();
        for no in 1..=6i64 {
            std::fs::write(
                d.join("章节").join(format!("第{:03}章·测.md", no)),
                format!("正文{}", no),
            )
            .unwrap();
            std::fs::write(
                d.join("分镜").join(format!("第{:03}章·测.md", no)),
                format!(
                    "{}\n{}\n| 3 | 当夜 | {} | 人物甲、人物乙 | {} | 人物甲 | 转折 | 1200 |\n",
                    sb_body(no),
                    sb_body(no),
                    "庚城".repeat(60),
                    "甲：疑→怒；乙：安→慌".repeat(12)
                ),
            )
            .unwrap();
        }
        let batches = written_plan_material_batches("测试书癸");
        assert!(
            batches.len() >= 2,
            "六章长材料应切成多批：{}",
            batches.len()
        );
        let fp = written_plan_fingerprint("测试书癸");
        // 全批累积行一次 apply（模拟分批提取完成后的落盘），备份恰一次
        let all: Vec<String> = (1..=6i64).map(|no| task_line(no, "事")).collect();
        let (ok, _) = written_plan_apply("测试书癸", &all);
        assert!(ok);
        let bak_names: Vec<String> =
            std::fs::read_dir(d.join("回收站").join("修改前").join("记忆卡"))
                .unwrap()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
        // 「大纲.拆分前.*」是旧格式读入一次性迁移留底（n05 既有机制），不计入 apply 备份
        let baks = bak_names
            .iter()
            .filter(|n| n.starts_with("大纲.") && !n.starts_with("大纲.拆分前."))
            .count();
        assert_eq!(baks, 1, "一次落盘应恰好一份大纲备份：{bak_names:?}");
        let wp = _sec_body(&novel_outline_read("测试书癸"), "已写计划");
        for no in 1..=6i64 {
            assert!(wp.contains(&format!("第{}章 ", no)), "第{}章行没落盘", no);
        }
        let mut meta = novel_meta("测试书癸");
        meta["written_plan_sha"] = json!(fp);
        _novel_save_meta("测试书癸", &meta).unwrap();
        // 全覆盖＋指纹一致＋force=false → 跳过（修复直证）
        let (ok1, m1) = written_plan_extract("测试书癸", false, &mut |_t, _p| {}, &|| false);
        assert!(ok1, "全覆盖应跳过且返回真：{m1}");
        assert!(m1.contains("跳过"), "{m1}");
        // force=true → 无视门重建（port=0 止于无模型；重放同批行替换不重复）
        let (ok2, m2) = written_plan_extract("测试书癸", true, &mut |_t, _p| {}, &|| false);
        assert!(!ok2);
        assert!(m2.contains("没有可用的文本模型服务"), "{m2}");
        let (ok3, m3) = written_plan_apply("测试书癸", &all);
        assert!(ok3, "重放失败：{m3}");
        assert!(m3.contains("替换 6 章"), "{m3}");
        let wp2 = _sec_body(&novel_outline_read("测试书癸"), "已写计划");
        assert_eq!(wp2.matches("第1章 ").count(), 1, "重建后行翻倍：{wp2}");
        // 部分覆盖（第2章行事件清空）＋force=false → 门放行续跑（止于无模型）
        let txt = novel_outline_read("测试书癸");
        let fixed = txt.replace(
            "第2章 事｜事件：1.人物甲做甲事 2.人物乙做乙事",
            "第2章 事｜事件：",
        );
        assert_ne!(fixed, txt, "夹具行没构造出来");
        novel_outline_write("测试书癸", &fixed).unwrap();
        let (ok4, m4) = written_plan_extract("测试书癸", false, &mut |_t, _p| {}, &|| false);
        assert!(!ok4);
        assert!(m4.contains("没有可用的文本模型服务"), "{m4}");
    }

    #[test]
    fn 分批提取源码守卫一次落盘批进度与取消不落盘() {
        let src = include_str!("n25.rs");
        let i = src
            .find("pub fn written_plan_extract(")
            .expect("提取函数不在");
        let j = src.find("#[cfg(test)]").unwrap();
        let body = &src[i..j];
        assert!(
            body.contains("written_plan_material_batches("),
            "提取必须走分批材料"
        );
        assert_eq!(
            body.matches("written_plan_apply(").count(),
            1,
            "全程必须只落盘一次（不逐批写）"
        );
        assert_eq!(
            body.matches("meta[\"written_plan_sha\"] = json!").count(),
            1
        );
        assert!(
            body.find("written_plan_apply(").unwrap()
                < body.find("meta[\"written_plan_sha\"] = json!").unwrap(),
            "meta sha 必须写在本段落盘成功之后（批失败不写 sha）"
        );
        assert!(
            body.find("progress(\"已写章任务单：已保存\", 1.0)")
                .expect("保存后 1.0 进度不在")
                > body.find("written_plan_apply(").unwrap(),
            "落库前 pct 不许到 1.0"
        );
        assert!(
            body.matches("{}/{}").count() >= 3 && body.contains("批 "),
            "进度/取消/失败消息必须带 批 i/N"
        );
        assert!(body.matches("if stop()").count() >= 2, "stop 必须逐批查");
        assert!(body.contains("未落盘"), "取消/批失败消息必须声明未落盘");
        // 备份口径在 apply 内一次（_novel_bak 各 1 处调用）
        let a = src.find("pub fn written_plan_apply(").expect("apply 不在");
        let a_end = src[a..]
            .find("\npub fn ")
            .map(|k| a + k)
            .unwrap_or(src.len());
        let abody = &src[a..a_end];
        assert_eq!(
            abody.matches("_novel_bak(").count(),
            2,
            "大纲＋计划份各备份一次"
        );
        // 幂等门按全体已写章：covered 用 written_chapter_nos 全量 all 判定
        let c = src.find("fn written_plan_covered").unwrap();
        let c_end = src[c..].find("\n///").map(|k| c + k).unwrap_or(src.len());
        let cbody = &src[c..c_end];
        assert!(
            cbody.contains("written_chapter_nos") && cbody.contains(".all("),
            "覆盖门必须按全体已写章"
        );
    }
}
