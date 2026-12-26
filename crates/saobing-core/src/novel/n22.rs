//! CHG-023 情感线：配对线×阶段的全书情感地图（单一来源 情感线.json，镜像 n21 时间线）。
//! 点亮＝纯派生（lit ⟺ anchor<=have），不存标志、不写迁移；提取＝语义交模型、代码只给机械规则。
use super::*;
use serde_json::{Value, json};

pub const EMOTION_FILE: &str = "情感线.json";

pub fn emotion_path(name: &str) -> std::path::PathBuf {
    _novel_dir(name).join(EMOTION_FILE)
}

pub fn emotion_empty() -> Value {
    json!({
        "version": 1,
        "lines": []
    })
}

fn v_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x as i64))
            .unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn v_txt(v: Option<&Value>) -> String {
    v.and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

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

fn clean_pair(v: Option<&Value>) -> Vec<String> {
    let raw: Vec<String> = match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => s
            .split(|c| c == '、' || c == ',' || c == '，' || c == '×')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    for p in raw {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// 整理成稳定结构：pair 去空去重后恰 2 人才保留（不足丢弃，不臆造人物）；
/// 每线 stages 按 anchor 升序（同 anchor 保原序）；全局 seq 跨线按 (anchor, 线序, 线内序) 稳定重编 1..N；
/// id 缺失补稳定 id；label 由 pair 派生「甲×乙」。lit 不在这里算（读取时派生，见 emotion_view）。
pub fn emotion_normalize(mut v: Value) -> Value {
    if !v.is_object() {
        return emotion_empty();
    }
    v["version"] = json!(1);
    let raw_lines = v
        .get("lines")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lines: Vec<Value> = Vec::new();
    let mut dropped: usize = 0;
    for (li, l) in raw_lines.iter().enumerate() {
        if !l.is_object() {
            dropped += 1;
            continue;
        }
        let pair = clean_pair(l.get("pair"));
        if pair.len() != 2 {
            dropped += 1;
            continue;
        }
        let raw_stages = l
            .get("stages")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut stages: Vec<Value> = Vec::new();
        for (si, s) in raw_stages.iter().enumerate() {
            if !s.is_object() {
                continue;
            }
            let id0 = v_txt(s.get("id"));
            let id = if id0.is_empty() {
                format!("L{}-S{}", li + 1, si + 1)
            } else {
                id0
            };
            stages.push(json!({
                "id": id,
                "seq": 0,
                "anchor": v_i64(s.get("anchor")).max(0),
                "title": v_txt(s.get("title")),
                "from": v_txt(s.get("from")),
                "to": v_txt(s.get("to")),
                "note": v_txt(s.get("note")),
            }));
        }
        if stages.is_empty() {
            dropped += 1;
            continue;
        }
        stages.sort_by_key(|s| v_i64(s.get("anchor"))); // 稳定排序：同 anchor 保原序
        let label = if v_txt(l.get("label")).is_empty() {
            format!("{}×{}", pair[0], pair[1])
        } else {
            v_txt(l.get("label"))
        };
        let id0 = v_txt(l.get("id"));
        let id = if id0.is_empty() {
            format!("L{}", li + 1)
        } else {
            id0
        };
        lines.push(json!({
            "id": id,
            "pair": pair,
            "label": label,
            "stages": stages,
        }));
    }
    // 全局 seq：跨线按 (anchor, 线序, 线内序) 稳定编号 1..N（图卡 #seq ↔ 表格「序号」列对得上）
    let mut flat: Vec<(i64, usize, usize)> = Vec::new();
    for (li, l) in lines.iter().enumerate() {
        let stages = l["stages"].as_array().cloned().unwrap_or_default();
        for (si, s) in stages.iter().enumerate() {
            flat.push((v_i64(s.get("anchor")), li, si));
        }
    }
    flat.sort_by_key(|(a, li, si)| (*a, *li, *si));
    for (seq, (_a, li, si)) in flat.iter().enumerate() {
        lines[*li]["stages"][*si]["seq"] = json!((seq + 1) as i64);
    }
    if dropped > 0 {
        act_log(
            "小说工坊",
            &format!(
                "情感线整理：丢弃 {} 条不合规配对线（pair 去空去重后须恰 2 人且有阶段）",
                dropped
            ),
        );
    }
    json!({"version": 1, "lines": lines})
}

pub fn emotion_load(name: &str) -> Value {
    emotion_load_at(&_novel_dir(name))
}

/// 从指定书目录读情感线（按根取派生时用）。
pub fn emotion_load_at(book_dir: &std::path::Path) -> Value {
    let raw = _read(&book_dir.join(EMOTION_FILE));
    let v = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| emotion_empty());
    emotion_normalize(v)
}

/// 已写前沿 have＝novel_chapters 各 novel_chapter_no 的 max（n05/plan_rows.rs 同法）。
pub fn emotion_have(name: &str) -> i64 {
    let mut have = 0i64;
    for p in novel_chapters(name) {
        if let Some(no) = novel_chapter_no(&p) {
            have = have.max(no);
        }
    }
    have
}

pub fn emotion_save(name: &str, v: &Value) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (false, format!("没有《{}》这本书", name));
    }
    let norm = emotion_normalize(v.clone());
    let old = _read(&emotion_path(name));
    if !old.trim().is_empty() {
        let bak_dir = d.join("回收站").join("修改前").join("情感线");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|x| x.as_secs())
            .unwrap_or(0);
        let _ = std::fs::write(bak_dir.join(format!("{}.json", ts)), &old);
    }
    let txt = serde_json::to_string_pretty(&norm).unwrap_or_else(|_| "{}".to_string());
    match _write(&emotion_path(name), &format!("{}\n", txt.trim_end())) {
        Ok(_) => {
            let lines = norm["lines"].as_array().map(|a| a.len()).unwrap_or(0);
            let stages = norm["lines"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|l| l["stages"].as_array().map(|s| s.len()))
                        .sum::<usize>()
                })
                .unwrap_or(0);
            // 单源指纹：恒等于 sha1_hex8(_read(文件))（镜像伏笔 foreshadow_sha 口径）
            let mut meta = novel_meta(name);
            meta["emotion_sha"] = json!(sha1_hex8(_read(&emotion_path(name)).as_bytes()));
            let _ = _novel_save_meta(name, &meta);
            act_log(
                "小说工坊",
                &format!(
                    "《{}》情感线已保存：{} 条配对线 / {} 个节点",
                    name, lines, stages
                ),
            );
            (
                true,
                format!("情感线已保存：{} 条配对线 / {} 个节点", lines, stages),
            )
        }
        Err(e) => (false, e),
    }
}

/// 派生视图（给前端/RPC）：lit ⟺ anchor<=have；locked ⟺ anchor>have；
/// current＝该线 anchor<=have 的最后一个阶段。不存标志，读时现算。
pub fn emotion_view(name: &str) -> Value {
    let tl = emotion_load(name);
    let have = emotion_have(name);
    let mut lines: Vec<Value> = Vec::new();
    for l in tl["lines"].as_array().cloned().unwrap_or_default() {
        let stages: Vec<Value> = l["stages"].as_array().cloned().unwrap_or_default();
        let last_lit = stages
            .iter()
            .rfind(|s| v_i64(s.get("anchor")) <= have)
            .cloned();
        let mut outs: Vec<Value> = Vec::new();
        for s in stages {
            let anchor = v_i64(s.get("anchor"));
            let lit = anchor <= have;
            let mut o = s.clone();
            o["lit"] = json!(lit);
            o["locked"] = json!(!lit);
            let current = match &last_lit {
                Some(c) => lit && v_txt(c.get("id")) == v_txt(s.get("id")),
                None => false,
            };
            o["current"] = json!(current);
            outs.push(o);
        }
        lines.push(json!({
            "id": l.get("id").cloned().unwrap_or(Value::Null),
            "pair": l.get("pair").cloned().unwrap_or_else(|| json!([])),
            "label": l.get("label").cloned().unwrap_or_else(|| json!("")),
            "stages": outs,
        }));
    }
    json!({"version": 1, "have": have, "frontier": have, "lines": lines})
}

/// 单源文件指纹（镜像 foreshadow_sha n08 口径）。
pub fn emotion_meta_sha(name: &str) -> String {
    sha1_hex8(_read(&emotion_path(name)).as_bytes())
}

/// 计划指纹：只取机械字段（no/title/events/mood/moods/hook），不含 written——
/// 写到哪都不漂移，计划改了才漂移（幂等门用；见 spec REQ-002）。
pub fn emotion_plan_fingerprint(rows: &[Value]) -> String {
    let mut s = String::new();
    for r in rows {
        let events: Vec<String> = r["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        let moods: Vec<String> = r["moods"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        s.push_str(&format!(
            "{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\n",
            v_i64(r.get("no")),
            v_txt(r.get("title")),
            events.join("\u{2}"),
            v_txt(r.get("mood")),
            moods.join("\u{2}"),
            v_txt(r.get("hook")),
        ));
    }
    sha1_hex8(s.as_bytes())
}

/// 把计划行组装成喂给提取模型的材料（机械拼接，语义交给模型）。
pub fn emotion_plan_material(rows: &[Value]) -> String {
    let mut s = String::new();
    for r in rows {
        s.push_str(&format!(
            "【第{}章 {}】\n",
            v_i64(r.get("no")),
            v_txt(r.get("title"))
        ));
        let events: Vec<String> = r["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        if !events.is_empty() {
            s.push_str(&format!("事件：{}\n", events.join("；")));
        }
        let moods: Vec<String> = r["moods"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        if !moods.is_empty() {
            s.push_str(&format!("情绪（逐场原话）：{}\n", moods.join(" ")));
        }
        let mood = v_txt(r.get("mood"));
        if !mood.is_empty() {
            s.push_str(&format!("情绪（整章弧线原话）：{}\n", mood));
        }
        let hook = v_txt(r.get("hook"));
        if !hook.is_empty() {
            s.push_str(&format!("钩子（原话）：{}\n", hook));
        }
        s.push('\n');
    }
    s
}

/// 从模型输出里抠出顶层 JSON 对象（先例同 n04 parse_json_array 的贪婪口径）。
fn emotion_extract_json(txt: &str) -> Option<Value> {
    let start = txt.find('{')?;
    let end = txt.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<Value>(&txt[start..=end]).ok()
}

/// 模型 JSON → normalize → save → 写计划指纹（不碰模型，供提取作业与测试复用）。
pub fn emotion_apply_model_json(name: &str, txt: &str) -> (bool, String) {
    let parsed = match emotion_extract_json(txt) {
        Some(v) => v,
        None => {
            return (
                false,
                "情感线提取失败：模型输出里没有可用的 JSON 对象（finish=格式）".to_string(),
            );
        }
    };
    let norm = emotion_normalize(parsed);
    let lines = norm["lines"].as_array().map(|a| a.len()).unwrap_or(0);
    if lines == 0 {
        return (
            false,
            "情感线提取失败：模型没给出有效配对线（pair 去空去重后恰 2 人才算）".to_string(),
        );
    }
    let (ok, msg) = emotion_save(name, &norm);
    if !ok {
        return (false, msg);
    }
    let rows = novel_plan_rows(name);
    let mut meta = novel_meta(name);
    meta["emotion_plan_sha"] = json!(emotion_plan_fingerprint(&rows));
    let _ = _novel_save_meta(name, &meta);
    (true, msg)
}

/// 提取作业（镜像 novel_timeline_rebuild 签名，另带 force 区分手动重建）：
/// 幂等门——非强制且 情感线.json 存在且 meta emotion_plan_sha==当前计划指纹→跳过，
/// 写作过程只靠派生点亮，绝不静默全书重提。
pub fn emotion_extract(
    name: &str,
    force: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let rows = novel_plan_rows(name);
    if rows.is_empty() {
        return (false, format!("《{}》还没有章节计划，没法提取情感线", name));
    }
    let fp = emotion_plan_fingerprint(&rows);
    let raw = _read(&emotion_path(name));
    if !force {
        let known = novel_meta(name)
            .get("emotion_plan_sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !raw.trim().is_empty() && known == fp {
            return (
                true,
                "情感线与当前章节计划一致，跳过提取（手动重建才重跑）".to_string(),
            );
        }
    }
    if stop() {
        return (false, "已取消：情感线还没开始提取".to_string());
    }
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    progress("情感线：正在按章节计划提取配对线地图…", 0.15);
    let prompt = crate::prompts::render(
        &novel_root(),
        "emotion_extract",
        &[
            ("name", name.to_string()),
            ("material", emotion_plan_material(&rows)),
        ],
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("情感线没生成（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "情感线没生成（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let (ok, msg) = emotion_apply_model_json(name, &r.text);
    if !ok {
        return (false, msg);
    }
    progress("情感线：已保存", 1.0);
    act_log(
        "小说工坊",
        &format!(
            "《{}》情感线提取完成：{}（{}）",
            name,
            msg,
            if force {
                "手动重建"
            } else {
                "首次/计划变更"
            }
        ),
    );
    (true, format!("情感线已提取：{}", msg))
}

/// 写章注入取块（n14 调用，与 fores_blk 同层）：每配对线取 anchor<=n 的最后一个阶段（当前）
/// 与其后第一个 anchor>n 的阶段（锁定方向）；无相关线→空串。
pub fn emotion_arc_block(name: &str, n: i64) -> String {
    let tl = emotion_load(name);
    let mut rows: Vec<String> = Vec::new();
    for l in tl["lines"].as_array().cloned().unwrap_or_default() {
        let stages: Vec<Value> = l["stages"].as_array().cloned().unwrap_or_default();
        let cur = stages
            .iter()
            .rev()
            .find(|s| v_i64(s.get("anchor")) <= n)
            .cloned();
        let Some(c) = cur else { continue };
        let nxt = stages.iter().find(|s| v_i64(s.get("anchor")) > n).cloned();
        let mut row = format!(
            "{}：当前阶段 {}（{}→{}，第{}章）",
            v_txt(l.get("label")),
            v_txt(c.get("title")),
            v_txt(c.get("from")),
            v_txt(c.get("to")),
            v_i64(c.get("anchor"))
        );
        if let Some(x) = nxt {
            row.push_str(&format!(
                "；下一阶段方向 {}（第{}章，锁定）",
                v_txt(x.get("title")),
                v_i64(x.get("anchor"))
            ));
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "【本章情感线·按锚定章推进，不许提前写后面章】\n{}\n",
        rows.join("\n")
    )
}

#[cfg(test)]
mod emotion_tests {
    use super::*;

    fn test_env() -> std::path::PathBuf {
        let root = std::env::temp_dir()
            .join(format!("sb-n22-emotion-{}", std::process::id()))
            .join(uuid_simple().to_string());
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        crate::novel::set_env(crate::novel::Env {
            novel_root: root.clone(),
            port: 0,
            ..crate::novel::env()
        });
        root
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
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn map_json() -> Value {
        json!({"lines": [
            {"id": "L1", "pair": ["人物甲", "人物乙"], "stages": [
                {"id": "S2", "anchor": 5, "title": "生隙", "from": "信任", "to": "怀疑", "note": ""},
                {"id": "S1", "anchor": 1, "title": "初遇试探", "from": "陌生", "to": "试探", "note": "测试备注"},
                {"id": "S3", "anchor": 9, "title": "和解", "from": "怀疑", "to": "笃定", "note": ""}
            ]},
            {"pair": ["人物乙", "人物丙"], "stages": [
                {"anchor": 3, "title": "结盟", "from": "戒备", "to": "倚重"}
            ]},
            {"pair": ["人物甲"], "stages": [
                {"anchor": 2, "title": "独角戏", "from": "", "to": ""}
            ]}
        ]})
    }

    #[test]
    fn 情感线normaliz清洗与全局序号() {
        let n = emotion_normalize(map_json());
        assert_eq!(n["version"], 1);
        // 恰 2 人才保留：单人行丢弃
        assert_eq!(n["lines"].as_array().unwrap().len(), 2);
        let l0 = &n["lines"][0];
        assert_eq!(l0["label"], "人物甲×人物乙");
        // stages 按 anchor 升序
        let st = l0["stages"].as_array().unwrap();
        assert_eq!(st[0]["anchor"], 1);
        assert_eq!(st[1]["anchor"], 5);
        assert_eq!(st[2]["anchor"], 9);
        // 全局 seq：跨线按 (anchor, 线序) 稳定编号 1..N
        assert_eq!(st[0]["seq"], 1);
        assert_eq!(n["lines"][1]["stages"][0]["seq"], 2); // 第3章 < 第5章
        assert_eq!(st[1]["seq"], 3);
        assert_eq!(st[2]["seq"], 4);
        // id 缺失补稳定 id；旧 id 保留
        assert_eq!(st[0]["id"], "S1");
        assert!(
            n["lines"][1]["stages"][0]["id"]
                .as_str()
                .unwrap()
                .starts_with("L2-S")
        );
        // 非对象→empty；坏 pair 全丢→空线
        assert_eq!(emotion_normalize(json!([])), emotion_empty());
        assert_eq!(emotion_normalize(json!("坏")), emotion_empty());
        assert_eq!(
            emotion_normalize(json!({"lines": [{"pair": ["", "人物甲"]}]}))["lines"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        // 重复人名去重后不足 2 人→丢弃
        assert_eq!(
            emotion_normalize(json!({"lines": [{"pair": ["人物甲", "人物甲"]}]}))["lines"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[test]
    fn 派生点亮have为0全锁定导入前段天然点亮() {
        test_env();
        let d = book("测试书甲");
        // have=0：全 locked
        std::fs::write(
            emotion_path("测试书甲").as_path(),
            serde_json::to_string_pretty(&map_json()).unwrap(),
        )
        .unwrap();
        let v = emotion_view("测试书甲");
        assert_eq!(v["have"], 0);
        for l in v["lines"].as_array().unwrap() {
            for s in l["stages"].as_array().unwrap() {
                assert_eq!(s["lit"], false);
                assert_eq!(s["locked"], true);
                assert_eq!(s["current"], false);
            }
        }
        // 导入书 have=5（夹具造已写章到第 5 章）：anchor<=5 lit，每线 current＝最后 lit
        let ch = d.join("章节");
        std::fs::create_dir_all(&ch).unwrap();
        for i in [1i64, 3, 5] {
            std::fs::write(ch.join(format!("第{:03}章·测试.md", i)), "正文").unwrap();
        }
        let v = emotion_view("测试书甲");
        assert_eq!(v["have"], 5);
        assert_eq!(v["frontier"], 5);
        let l0 = &v["lines"][0];
        assert_eq!(l0["stages"][0]["lit"], true);
        assert_eq!(l0["stages"][1]["lit"], true);
        assert_eq!(l0["stages"][1]["current"], true); // anchor=5 是线 1 最后 lit
        assert_eq!(l0["stages"][2]["locked"], true);
        assert_eq!(l0["stages"][2]["current"], false);
        let l1 = &v["lines"][1];
        assert_eq!(l1["stages"][0]["current"], true); // 线 2 唯一 lit（anchor=3）
        // lit 不落盘：文件里没 lit 字段
        let raw = std::fs::read_to_string(emotion_path("测试书甲")).unwrap();
        assert!(!raw.contains("\"lit\""));
    }

    #[test]
    fn 情感线保存备份与meta指纹() {
        test_env();
        book("测试书乙");
        // 首存：无旧文件→不建备份
        let (ok, msg) = emotion_save("测试书乙", &map_json());
        assert!(ok, "首存失败：{msg}");
        let bak = _novel_dir("测试书乙")
            .join("回收站")
            .join("修改前")
            .join("情感线");
        assert!(!bak.exists(), "首次保存不该有备份");
        let meta = novel_meta("测试书乙");
        assert_eq!(meta["emotion_sha"].as_str().unwrap().len(), 8);
        assert_eq!(meta["emotion_sha"], json!(emotion_meta_sha("测试书乙")));
        // 再存：旧文件挪进 回收站/修改前/情感线/<ts>.json（move-to-bin 语义，原文件被覆盖但旧内容进回收站）
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let (ok2, _) = emotion_save("测试书乙", &emotion_empty());
        assert!(ok2);
        let entries: Vec<_> = std::fs::read_dir(&bak)
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1);
        let bak_txt = std::fs::read_to_string(entries[0].path()).unwrap();
        assert!(bak_txt.contains("人物甲×人物乙") || bak_txt.contains("初遇试探"));
        // 书目录不存在→失败
        let (ok3, msg3) = emotion_save("不存在的书庚", &map_json());
        assert!(!ok3);
        assert!(msg3.contains("没有《不存在的书庚》这本书"));
    }

    #[test]
    fn 提取幂等门与模型JSON落地不碰网络() {
        test_env();
        let d = book("测试书丙");
        // 计划材料（走 大纲.md 的【章节计划】段，复用既有解析）
        std::fs::write(
            d.join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 初遇：人物甲与人物乙试探（情绪：甲：陌生→好奇）\n- 第2章 结盟：人物乙与人物丙联手（钩子：身份疑云）\n",
        )
        .unwrap();
        let rows = novel_plan_rows("测试书丙");
        assert_eq!(rows.len(), 2, "夹具计划行没解析出来：{rows:?}");
        let fp = emotion_plan_fingerprint(&rows);
        // 无文件：非强制也不跳（直接到模型门前，port=0 报没服务——证明没静默成功）
        let (ok, msg) = emotion_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok);
        assert!(msg.contains("没有可用的文本模型服务"));
        // 模型 JSON 桩 → normalize → save → 写 emotion_plan_sha
        let stub = "这是模型输出：```json\n{\"lines\":[{\"pair\":[\"人物甲\",\"人物乙\"],\"stages\":[{\"anchor\":1,\"title\":\"初遇\",\"from\":\"陌生\",\"to\":\"好奇\"},{\"anchor\":5,\"title\":\"生隙\",\"from\":\"好奇\",\"to\":\"防备\"}]}]}\n``` 完毕";
        let (ok2, msg2) = emotion_apply_model_json("测试书丙", stub);
        assert!(ok2, "落地失败：{msg2}");
        let mut meta = novel_meta("测试书丙");
        meta["emotion_plan_sha"] = json!(fp);
        _novel_save_meta("测试书丙", &meta).unwrap();
        // 幂等门：非强制且指纹一致→跳过（port=0 也不会走到模型）
        let (ok3, msg3) = emotion_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(ok3, "门没跳：{msg3}");
        assert!(msg3.contains("跳过提取"));
        // 计划指纹漂移（written 不参与；加一行计划才漂移）：迁移后计划行落 章节计划.md，重写计划份才等于改计划
        std::fs::write(
            d.join("章节计划.md"),
            "# 章节计划\n\n【章节计划】\n- 第1章 初遇：甲乙试探\n- 第2章 结盟：乙丙联手\n- 第3章 转折：甲丙对峙\n",
        )
        .unwrap();
        let (ok4, msg4) = emotion_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(
            !ok4,
            "ok4={ok4} msg4={msg4} port={} curport={}",
            crate::novel::env().port,
            cur_port()
        );
        assert!(
            msg4.contains("没有可用的文本模型服务"),
            "指纹漂移后应重走提取：{msg4}"
        );
        // 无计划的书：直接报错
        book("测试书丁");
        let (ok5, msg5) = emotion_extract("测试书丁", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok5);
        assert!(msg5.contains("还没有章节计划"));
    }

    #[test]
    fn 情感线注入块条件() {
        test_env();
        book("测试书戊");
        // 无情感线→空串
        assert_eq!(emotion_arc_block("测试书戊", 3), "");
        assert!(emotion_save("测试书戊", &map_json()).0);
        // n=4：线1 当前=初遇试探(第1章)+方向 生隙(第5章锁定)；线2 当前=结盟(第3章)无下一段? 线2 只有一阶段→无方向
        let blk = emotion_arc_block("测试书戊", 4);
        assert!(blk.contains("人物甲×人物乙：当前阶段 初遇试探（陌生→试探，第1章）；下一阶段方向 生隙（第5章，锁定）"), "{blk}");
        assert!(
            blk.contains("人物乙×人物丙：当前阶段 结盟（戒备→倚重，第3章）"),
            "{blk}"
        );
        assert!(
            !blk.contains("人物乙×人物丙：当前阶段 结盟（戒备→倚重，第3章）；"),
            "线2 不该有下一方向"
        );
        // 全书未开（n 之前无任何阶段）→ 空串
        std::fs::write(
            emotion_path("测试书戊"),
            serde_json::to_string(&json!({"lines":[{"pair":["人物甲","人物乙"],"stages":[{"anchor":7,"title":"决裂"}]}]})).unwrap(),
        )
        .unwrap();
        assert_eq!(emotion_arc_block("测试书戊", 3), "");
        // n 越过最后阶段：只有当前没有方向
        let blk2 = emotion_arc_block("测试书戊", 9);
        assert!(blk2.contains("决裂"));
        assert!(!blk2.contains("锁定）"), "越过后不该有方向段：{blk2}");
    }

    #[test]
    fn 提取材料与指纹不含written漂移() {
        test_env();
        let d = book("测试书己");
        std::fs::write(
            d.join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 初遇：甲乙试探\n- 第2章 结盟：乙丙联手\n",
        )
        .unwrap();
        let rows = novel_plan_rows("测试书己");
        let fp0 = emotion_plan_fingerprint(&rows);
        // 写到第 1 章（written 变化）：指纹不漂移
        let ch = d.join("章节");
        std::fs::create_dir_all(&ch).unwrap();
        std::fs::write(ch.join("第001章·测试.md"), "正文").unwrap();
        let rows1 = novel_plan_rows("测试书己");
        assert!(rows1[0]["written"].as_bool().unwrap());
        assert_eq!(
            emotion_plan_fingerprint(&rows1),
            fp0,
            "写到哪让计划指纹漂移了"
        );
        let mat = emotion_plan_material(&rows1);
        assert!(mat.contains("【第1章"));
        assert!(mat.contains("【第2章"));
    }

    // ---- CHG-023 黄金逐字节回归：emotion_extract 外置文件 == default_text ----
    #[test]
    fn 情感线提取模板逐字节同源() {
        let sp = crate::prompts::spec("emotion_extract").expect("emotion_extract 未注册");
        let file = include_str!("../prompt_defaults/emotion_extract.md");
        assert_eq!(
            sp.default_text, file,
            "emotion_extract 外置文件与 default_text 不等"
        );
        assert_eq!(sp.category, "情感");
        assert_eq!(sp.role, "user");
        assert_eq!(sp.placeholders, &["name", "material"]);
        assert!(sp.optional_placeholders.is_empty());
        assert_eq!(sp.file, "emotion_extract.md");
        // 夹具脱敏：不得出现真实书名/人名口径——只允许 人物甲/乙/丙/测试书甲/庚 类夹具词
        for bad in ["林", "沈", "王", "李"] {
            // 提示词里的夹具一律 甲乙丙；单字姓氏出现在脱敏夹具之外不该存在
            assert!(
                !file.contains(&format!("「{bad}")) && !file.contains(&format!("（{bad}")),
                "情感线模板疑似真实人名：{bad}"
            );
        }
    }

    #[test]
    fn 写章模板加情感线占位后其余字节不动() {
        // oracle＝基线 write_chapter.md 全文 + 仅在 {{foreshadow}} 行后插入 emotion/power 两行（CHG-024 power_arc 接续插入）
        let cur = crate::prompts::spec("write_chapter").unwrap().default_text;
        let base = include_str!("../prompt_defaults/write_chapter.baseline.txt");
        let mut want = String::new();
        for ln in base.lines() {
            want.push_str(ln);
            want.push('\n');
            if ln.trim_end() == "{{foreshadow}}" {
                want.push_str("{{emotion_arc}}\n{{power_arc}}\n");
            }
        }
        assert_eq!(
            cur, want,
            "write_chapter 模板改动越界（除插入占位行外动了别的字节）"
        );
        let sp = crate::prompts::spec("write_chapter").unwrap();
        assert_eq!(sp.optional_placeholders, &["emotion_arc", "power_arc"]);
        // 渲染空值→与原基线渲染逐字节等价（未传 emotion_arc 的旧路径零变化）
        let root = std::env::temp_dir().join(format!("sb-n22-golden-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        crate::prompts::ensure_defaults(&root).unwrap();
        let vars: Vec<(&str, String)> = sp
            .placeholders
            .iter()
            .map(|p| (*p, format!("〈{p}〉")))
            .collect();
        let got = crate::prompts::render(&root, "write_chapter", &vars);
        let mut want_render = String::new();
        for ln in base.lines() {
            want_render.push_str(ln);
            want_render.push('\n');
        }
        for p in sp.placeholders {
            want_render = want_render.replace(&format!("{{{{{p}}}}}"), &format!("〈{p}〉"));
        }
        // 空 optional 块留下的那两行换行＝本模板对空条件块的既有行为（伏笔同款；CHG-024 起 emotion/power 两行），除此之外零差异
        want_render = want_render.replace("〈foreshadow〉\n", "〈foreshadow〉\n\n\n");
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(got, want_render);
    }

    #[test]
    fn 情感线提示词守卫注册预览与回退() {
        let sp = crate::prompts::spec("emotion_extract").expect("emotion_extract 未注册");
        // preview 脱敏：示例标记注入、无真实内容、占位全替换
        let root = std::env::temp_dir().join(format!("sb-n22-prev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        crate::prompts::ensure_defaults(&root).unwrap();
        let pv = crate::prompts::preview(&root, "emotion_extract").unwrap();
        let text = pv["text"].as_str().unwrap();
        assert!(text.contains("【示例数据·"), "预览缺示例标记");
        assert!(!text.contains("{{"), "预览仍有未替换占位符");
        // reset 回退
        let path = root.join("提示词").join("emotion_extract.md");
        std::fs::write(&path, "改坏了{{name}}{{material}}").unwrap();
        let m = crate::prompts::reset_file(&root, &path.display().to_string()).unwrap();
        assert!(m.contains("已恢复默认"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), sp.default_text);
        // 可选占位规则：write_chapter 可选 emotion_arc 缺席合法、出现合法、未定义仍拒
        let wc = crate::prompts::spec("write_chapter").unwrap();
        assert!(crate::prompts::validate_template(wc, "{{name}}{{emotion_arc}}").is_err()); // 缺必需太多，只测 optional：
        let mut t = wc.default_text.replace("{{emotion_arc}}", "");
        crate::prompts::validate_template(wc, &t).unwrap(); // 可选缺席通过
        t = t.replacen("{{foreshadow}}", "{{foreshadow}}{{emotion_arc}}", 1);
        crate::prompts::validate_template(wc, &t).unwrap(); // 可选出现合法
        assert_eq!(
            crate::prompts::placeholder_desc("emotion_arc"),
            "本章情感线：各配对线当前阶段与下一锁定方向（无情感线时为空）"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
