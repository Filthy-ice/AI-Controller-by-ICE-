//! 旧版 llama-console.py 8035–9410 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
#![allow(unused_variables)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

// ---------------------------------------------------------------- 本片常量（旧版 7955–8034 段）

/// 旧版 `NOVEL_EXTRACT_PATHS`：提料线程数（这一版串行，只用于提示文案）。
pub const NOVEL_EXTRACT_PATHS: usize = 2;

/// 旧版 `NOVEL_EXTRACT_CHAP_CHARS`：每章喂这么多字。
pub const NOVEL_EXTRACT_CHAP_CHARS: usize = 12000;

/// 旧版 `NOVEL_MATERIAL_FILE`：逐章素材落盘文件名。
pub const NOVEL_MATERIAL_FILE: &str = "_逐章素材.md";

/// 旧版 `NOVEL_LEDGER_CARDS`：整坨素材落盘时切的那一段（出场表已删）。
pub const NOVEL_LEDGER_CARDS: [&str; 1] = ["伏笔清单"];

/// 旧版 `NOVEL_LEDGER_CHUNK`：账本一次最多排这么多章。
pub const NOVEL_LEDGER_CHUNK: usize = 40;

/// 旧版 `NOVEL_EXTRACT_MAX_CHAPS`：提料一批只问一章。
pub const NOVEL_EXTRACT_MAX_CHAPS: usize = 1;

/// 旧版 `NOVEL_EXTRACT_REPAIR_MAX`：逐章补问最多补这么多章。
pub const NOVEL_EXTRACT_REPAIR_MAX: usize = 120;

/// 旧版 `NOVEL_REREAD_MAX_MISS`：重读全书最多容忍这么多章没素材。
pub const NOVEL_REREAD_MAX_MISS: f64 = 0.05;

/// 旧版 `NOVEL_LEDGER_NAME_CHARS`：账本章名上限。
pub const NOVEL_LEDGER_NAME_CHARS: usize = 28;

// ---------------------------------------------------------------- 文本小工具（按 chars 语义）

fn file_stem_of(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 旧版 `os.path.abspath(p)`（相对路径拼上当前目录）。
fn abspath(p: &str) -> String {
    let raw = Path::new(p);
    if raw.is_absolute() {
        p.to_string()
    } else {
        std::env::current_dir()
            .map(|c| c.join(raw).to_string_lossy().into_owned())
            .unwrap_or_else(|_| p.to_string())
    }
}

/// 旧版 `os.path.expanduser(p)`（只处理 `~` 和 `~/…`）。
fn expanduser(p: &str) -> String {
    if p == "~" {
        home().to_string_lossy().into_owned()
    } else if let Some(rest) = p.strip_prefix("~/") {
        home().join(rest).to_string_lossy().into_owned()
    } else {
        p.to_string()
    }
}

/// 目录搬移：先试 rename，跨设备就递归拷贝再删源（旧版 `shutil.move`）。

/// 旧版 `hashlib.sha1(...).hexdigest()[:8]`（n07 那份是私有的，这里自带一份）。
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

/// 旧版 `novel_genre_line(name=name)`：从盘上的 novel.json 取 genre 再出类型行
/// （本工程已把纯公式版放在 `novel.rs::genre_line`，这里只补「按书名读盘」那半边）。
fn genre_line_for(name: &str) -> String {
    let meta = novel_meta(name);
    let g = meta
        .get("genre")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    genre_line(&g)
}

/// 旧版 `json_val_str` 用到的 `str(x or "")`：None/空 → 空串。
fn py_str_or_empty(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => (if *b { "True" } else { "False" }).to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------- 8035

/// 旧版 `_novel_bak`：覆盖前把旧卡挪进 回收站/修改前/记忆卡/；同一秒跑两次也不互相盖掉。
pub fn _novel_bak(d: &Path, fn_: &str, ts: &str) {
    let old = d.join(fn_);
    if !old.exists() || _read(&old).trim().is_empty() {
        return;
    }
    let stem = match fn_.strip_suffix(".md") {
        Some(s) => s.to_string(),
        None => fn_.to_string(),
    };
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let mut bak = bak_dir.join(format!("{}.{}.md", stem, ts));
    let mut k = 2;
    while bak.exists() {
        bak = bak_dir.join(format!("{}.{}-{}.md", stem, ts, k));
        k += 1;
    }
    let _ = _write(&bak, &_read(&old));
}

// ---------------------------------------------------------------- 8050

/// 旧版 `_novel_extract_prompt`：一批章的提料提示词。不要求它抄章号：
/// 让它抄账本就是重演 2026-10-26 那次"连着三次丢段"。章号由程序按批次边界对回去。
pub fn _novel_extract_prompt(name: &str, items: &[(usize, String, String)]) -> String {
    let body = items
        .iter()
        .map(|(no, ti, bx)| {
            let t = ti.trim();
            let title = if t.is_empty() {
                "（原来没标题）"
            } else {
                t
            };
            format!("【第{}章 {}】\n{}", no, title, bx)
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let first_no = items.first().map(|x| x.0).unwrap_or(0);
    let last_no = items.last().map(|x| x.0).unwrap_or(0);
    format!(
        "{}下面是《{}》第 {}～{} 章的原文，每章前面用【第N章 原标题】标好了。\n\
给每一章记一份素材，四行一组，一章一组，组与组之间空一行；\
不要写章号、不要写解释、不要把两章并成一组、不要照抄原文句子：\n\
章名：按这一章的内容自己起一个，不超过 16 个字。下面标的原标题很多是被发布网站\
砍断的半截话（读到一半就没了），那种必须重起，不许照抄半截；\
原标题已经完整达意，就沿用它的关键字。\n\
内容：一句话讲清这一章主线（谁对谁做了什么、结果怎样），不超过 80 个字；必须用人物标准姓名，禁止用「他/她/对方/那人/这人」指代；多人时写清谁做了什么，不准换人。\n\
人物线：本章每个重要人物单独一行，只写这个人在本章做了什么、遭遇什么、发生什么变化，不超过 60 字；行首写标准姓名，后接冒号；不要把别人的事写进这一行；没有重要变化的人物可以省略。\n\
（人物线按这个形状写，每人一行：）\n- 姓名：这个人本章自己的事\n- 姓名：这个人本章自己的事\n\
人物：本章出场的人，顿号分隔，每个写成 姓名（身份），身份不超过 8 个字。\
路人也要有名有姓；原文没给名字的写「无名（干什么的）」。\n\
伏笔：本章埋下的悬念、约定、信物、身份秘密、仇恨，前面写「埋=」；\
本章揭开的旧伏笔，前面写「收=」；两头都没有就整行写「伏笔：无」。\n\n\
只照这个形状输出，内容别抄示例：\n\
章名：…\n内容：…\n人物线：\n- 姓名：…\n- 姓名：…\n人物：…\n伏笔：埋=…；收=…\n\n{}",
        genre_line_for(name),
        name,
        first_no,
        last_no,
        body
    )
}

// ---------------------------------------------------------------- 8073

/// 旧版 `_novel_groups`：把一批模型原话按「章名：」切回组，用批次边界对章号。
pub fn _novel_groups(raw: &str, items: &[(usize, String, String)]) -> Option<Vec<String>> {
    if raw.trim().is_empty() {
        return None;
    }
    let split_re = Regex::new(r"(?m)^\s*章名[:：]").unwrap();
    let parts: Vec<&str> = split_re.split(raw).collect();
    let gs: Vec<String> = parts
        .iter()
        .skip(1)
        .map(|c| format!("章名：{}", c.trim()))
        .collect();
    if items.len() == 1 {
        if gs.len() > 1 {
            return Some(vec![gs.join("\n\n")]);
        }
        if gs.is_empty()
            && Regex::new(r"(?m)^\s*(内容|人物|伏笔)[:：]")
                .unwrap()
                .is_match(raw)
        {
            return Some(vec![format!(
                "章名：（这一组模型没交章名，按内容自己起一个）\n{}",
                raw.trim()
            )]);
        }
    }
    if gs.len() == items.len() {
        Some(gs)
    } else {
        None
    }
}

// ---------------------------------------------------------------- 8095

/// 旧版 `_novel_group_line`：从一组素材里机械摘一行（章名/内容）：只做定位，一个字不改。
pub fn _novel_group_line(raw: &str, key: &str) -> String {
    let re = Regex::new(&format!(r"(?m)^\s*{}[:：]\s*(.+)$", regex::escape(key))).unwrap();
    re.captures(raw)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- 8101

/// 旧版 `novel_extract_material`：多线程逐章提料
/// → (batches, raws, short, secs, groups)。groups 是 章号 → 那一章自己那组素材原话。
/// 旧版线程只负责问模型；这一版按同一顺序串行问（结果按批号归位，语义等价）。
pub fn novel_extract_material(
    name: &str,
    parts: &[(String, String)],
    titles: &[String],
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    paths: usize,
) -> (
    Vec<(usize, Vec<(usize, String, String)>)>,
    Vec<String>,
    Vec<String>,
    f64,
    HashMap<usize, String>,
) {
    let batches = novel_sum_batches(
        parts,
        titles,
        NOVEL_SUM_BATCH_CHARS,
        NOVEL_EXTRACT_CHAP_CHARS,
        0,
        Some(NOVEL_EXTRACT_MAX_CHAPS),
    );
    if batches.is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["一章都没喂进去（书是空的？）".to_string()],
            0.0,
            HashMap::new(),
        );
    }
    struct AskRes {
        text: String,
        finish: String,
        tokens: u64,
    }
    // 每章四行≈150 字，按 200 字留：novel_budget 底下有 1024 token 的地板，
    // 直接传 60 字/章会让一批 20 章只拿到地板额度，砍在半句话上。
    let ask = |items: &[(usize, String, String)]| -> AskRes {
        let prompt = _novel_extract_prompt(name, items);
        let max_tokens = MAX_OUT.min(budget(200 * items.len() as u64));
        match chat_semantic_auto(&prompt, SYS_PROMPT, max_tokens, 0.3) {
            Ok(r) => AskRes {
                text: r.text,
                finish: r.finish,
                tokens: r.tokens,
            },
            Err(e) => AskRes {
                text: String::new(),
                finish: format!("出错：{}", e),
                tokens: 0,
            },
        }
    };

    let t0 = Instant::now();
    let mut slot: Vec<Option<AskRes>> = (0..batches.len()).map(|_| None).collect();
    let npath = paths.max(1).min(batches.len().max(1));
    for k in 0..batches.len() {
        if stop() {
            break;
        }
        let r = ask(&batches[k].1);
        slot[k] = Some(r);
        let dn = slot.iter().filter(|x| x.is_some()).count();
        progress(
            &format!(
                "逐章提料：{} / {} 批…（{} 路一起问）",
                dn,
                slot.len(),
                npath
            ),
            0.01 + 0.06 * dn as f64 / slot.len().max(1) as f64,
        );
    }
    let mut groups: HashMap<usize, String> = HashMap::new();
    let mut redo: Vec<(usize, String, String)> = Vec::new();
    let mut short: Vec<String> = Vec::new();
    for (k, (_first, items)) in batches.iter().enumerate() {
        let r = slot[k].as_ref();
        let raw = r.map(|x| x.text.trim().to_string()).unwrap_or_default();
        let finish = r
            .map(|x| x.finish.clone())
            .unwrap_or_else(|| "被中断".to_string());
        let tokens = r.map(|x| x.tokens).unwrap_or(0);
        match _novel_groups(&raw, items) {
            None => {
                redo.extend(items.iter().cloned());
                let rng = format!(
                    "第 {}～{} 章",
                    items.first().map(|x| x.0).unwrap_or(0),
                    items.last().map(|x| x.0).unwrap_or(0)
                );
                if raw.is_empty() {
                    short.push(format!("{}那批没问回来（finish={}）", rng, finish));
                } else {
                    let n_toc = Regex::new(r"(?m)^章名[:：]")
                        .unwrap()
                        .find_iter(&raw)
                        .count();
                    short.push(format!(
                        "{}那批交回 {} 组，该有 {} 章 → 拆成一章一问",
                        rng,
                        n_toc,
                        items.len()
                    ));
                    if finish == "length" {
                        short.push(format!("{}那批写到 {} token 被截断", rng, tokens));
                    }
                }
            }
            Some(gs) => {
                for (it, g) in items.iter().zip(gs.into_iter()) {
                    groups.insert(it.0, g);
                }
            }
        }
    }
    let mut tries = 0;
    while !redo.is_empty() && !stop() && tries < 2 {
        // 偶发空回/500 再试一轮就够
        tries += 1;
        if redo.len() > NOVEL_EXTRACT_REPAIR_MAX {
            short.push(format!(
                "缺素材的章有 {} 章，太多不硬追，只补前面 {} 章",
                redo.len(),
                NOVEL_EXTRACT_REPAIR_MAX
            ));
            redo.truncate(NOVEL_EXTRACT_REPAIR_MAX);
        }
        progress(
            &format!(
                "补问漏掉的 {} 章（一章一次问，第 {} 轮）…",
                redo.len(),
                tries
            ),
            0.06,
        );
        let mut left: Vec<(usize, String, String)> = Vec::new();
        for it in redo.iter() {
            if stop() {
                left.push(it.clone());
                continue;
            }
            let one = std::slice::from_ref(it);
            let r = ask(one);
            let raw = r.text.trim().to_string();
            match _novel_groups(&raw, one) {
                Some(gs) if !gs.is_empty() => {
                    groups.insert(it.0, gs[0].clone());
                }
                _ => left.push(it.clone()),
            }
        }
        redo = left;
    }
    let miss: Vec<usize> = (1..=parts.len())
        .filter(|no| !groups.contains_key(no))
        .collect();
    if !miss.is_empty() {
        let head: Vec<String> = miss.iter().take(20).map(|x| x.to_string()).collect();
        short.push(format!(
            "第 {} 章始终没问到素材：这几章不进目录、不改章名（沿用原标题）{}",
            head.join("、"),
            if miss.len() > 20 { "…" } else { "" }
        ));
    }
    // batches/raws 重建成"每章都有据"的样子：素材文件里的批次标题从此跟内容对齐
    let by_no: HashMap<usize, (usize, String, String)> = batches
        .iter()
        .flat_map(|(_, items)| items.iter().map(|it| (it.0, it.clone())))
        .collect();
    let mut sorted_nos: Vec<usize> = groups.keys().copied().collect();
    sorted_nos.sort();
    let mut runs: Vec<Vec<(usize, String, String)>> = Vec::new();
    let mut cur: Vec<(usize, String, String)> = Vec::new();
    for no in sorted_nos {
        let last_no = cur.last().map(|x| x.0).unwrap_or(0);
        if !cur.is_empty() && (no != last_no + 1 || cur.len() >= NOVEL_EXTRACT_MAX_CHAPS) {
            runs.push(std::mem::take(&mut cur));
        }
        if let Some(it) = by_no.get(&no) {
            cur.push(it.clone());
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    let batches2: Vec<(usize, Vec<(usize, String, String)>)> = runs
        .iter()
        .map(|items| (items[0].0, items.clone()))
        .collect();
    let raws: Vec<String> = runs
        .iter()
        .map(|items| {
            items
                .iter()
                .map(|it| groups.get(&it.0).cloned().unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .collect();
    (batches2, raws, short, t0.elapsed().as_secs_f64(), groups)
}

// ---------------------------------------------------------------- 8216

/// 旧版 `novel_material_text`：按章序把各批原话拼成一坨。
pub fn novel_material_text(
    name: &str,
    batches: &[(usize, Vec<(usize, String, String)>)],
    raws: &[String],
) -> String {
    let blocks: Vec<String> = batches
        .iter()
        .zip(raws.iter())
        .map(|((_first, items), raw)| {
            format!(
                "【第{}～{}章】\n{}",
                items.first().map(|x| x.0).unwrap_or(0),
                items.last().map(|x| x.0).unwrap_or(0),
                if raw.is_empty() {
                    "（这一批没问回来）".to_string()
                } else {
                    raw.clone()
                }
            )
        })
        .collect();
    format!(
        "# 《{}》逐章素材\n\n\
这是多线程逐章问回来的原始料，程序没整理过：重复、漏项、前后矛盾\
都留给模型在下一步自己拆分。\n\n{}\n",
        name,
        blocks.join("\n\n")
    )
}

fn big_book_windows(groups: &HashMap<usize, String>) -> Vec<Vec<(usize, String)>> {
    let mut items: Vec<(usize, String)> =
        groups.iter().map(|(no, raw)| (*no, raw.clone())).collect();
    items.sort_by_key(|(no, _)| *no);
    let mut out: Vec<Vec<(usize, String)>> = Vec::new();
    let mut cur: Vec<(usize, String)> = Vec::new();
    let mut cur_chars = 0usize;
    for it in items {
        let l = ch_len(&it.1);
        if !cur.is_empty()
            && (cur.len() >= NOVEL_BIG_WINDOW_CHAPS || cur_chars + l > NOVEL_BIG_WINDOW_CHARS)
        {
            out.push(std::mem::take(&mut cur));
            cur_chars = 0;
        }
        cur_chars += l;
        cur.push(it);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 大书导入的分段滚动汇总：按章节窗口把逐章素材压缩成滚动长期记忆底稿，逐段落 checkpoint，可中断续跑。
pub fn novel_big_rolling_digest(
    name: &str,
    total_chaps: usize,
    groups: &HashMap<usize, String>,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> Result<(String, usize), String> {
    let windows = big_book_windows(groups);
    if windows.is_empty() {
        return Err("没有逐章素材，没法分段汇总".to_string());
    }
    let d = _novel_dir(name);
    let ck_path = d.join("_分段汇总进度.json");
    let mut start_idx = 0usize;
    let mut rolling = String::new();
    if let Ok(raw) = std::fs::read_to_string(&ck_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            let same = v["total"].as_u64() == Some(total_chaps as u64);
            let nx = v["next"].as_u64().unwrap_or(0) as usize;
            if same && nx <= windows.len() {
                start_idx = nx;
                rolling = v["rolling"].as_str().unwrap_or("").to_string();
            }
        }
    }
    let total_windows = windows.len();
    for (idx, win) in windows.iter().enumerate().skip(start_idx) {
        if stop() {
            return Err(format!(
                "已取消：大书分段汇总停在第 {}/{} 段，进度已保存，可再次重读接着跑",
                idx, total_windows
            ));
        }
        let first = win.first().map(|(n, _)| *n).unwrap_or(0);
        let last = win.last().map(|(n, _)| *n).unwrap_or(0);
        progress(
            &format!(
                "大书分段汇总 {}/{}（第{}～{}章）…",
                idx + 1,
                total_windows,
                first,
                last
            ),
            (idx + 1) as f64 / total_windows.max(1) as f64,
        );
        let body = win
            .iter()
            .map(|(no, raw)| format!("【第{}章】\n{}", no, raw.trim()))
            .collect::<Vec<_>>()
            .join("\n\n");
        let prev = if rolling.trim().is_empty() {
            "（这是第一段，还没有已有汇总）".to_string()
        } else {
            rolling.trim().to_string()
        };
        let base_q = format!(
            "下面是《{}》大书导入的分段滚动汇总。请把【已有滚动汇总】和【本段素材（第{}～{}章）】合并成新的长期记忆底稿，供续写和后面排大纲使用。\n\
要求：\n\
1. 只输出下面五个标题，标题各占一行、不要解释、不要写正文、不要其他标题：\n\
【全书总览】\n（目前全书主线、关键阶段、重要人物关系、仍在推进的核心矛盾；压缩但不要漏主线）\n\
【当前人物状态】\n（保留已有汇总里仍然有效的旧状态，只补充/更新本段发生变化的：身份、年龄、位置、关系、进行中的状态；不要无依据删除或覆盖旧事实）\n\
【故事线】\n（目前故事推进到哪、已发生的重要节点、当前目标）\n\
【未回收伏笔】\n（保留旧汇总里还没回收的伏笔并标出；本段明确回收的删掉或写已回收；本段新埋的写新增）\n\
【下一章接点】\n（只写本段结尾那一刻：时间、地点、在场人物、刚发生什么、下一步要接什么）\n\
2. 不能丢掉旧汇总里仍有效的主线、人物状态和未回收伏笔；本段原文与旧汇总冲突时以本段原文为准并更新。\n\
3. 宁可压缩早期细节，也不能漏掉主线、关键关系/身份/年龄变化、未回收伏笔。\n\
4. 总内容尽量控制在 2500 字以内。\n\n【已有滚动汇总】\n{}\n\n【本段素材（第{}～{}章）】\n{}",
            name, first, last, prev, first, last, body
        );
        let mut got = String::new();
        let mut last_err = String::new();
        for attempt in 0..2 {
            let q = if attempt == 0 {
                base_q.clone()
            } else {
                format!(
                    "{}\n\n【上一次输出不合格：{}】请重新输出完整的五个标题（全书总览/当前人物状态/故事线/未回收伏笔/下一章接点），写到收尾，不能截断。",
                    base_q, last_err
                )
            };
            let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.3) {
                Ok(r) => r,
                Err(e) => {
                    last_err = format!("模型调用失败：{}", e);
                    continue;
                }
            };
            if r.think_only || r.text.trim().is_empty() {
                last_err = format!("模型没吐出内容（finish={}）", r.finish);
                continue;
            }
            if r.finish == "length" {
                last_err = "分段汇总输出到上限被截断（finish=length）".to_string();
                continue;
            }
            let text = r.text.trim().to_string();
            let sec = sections(
                &text,
                &[
                    "全书总览",
                    "当前人物状态",
                    "故事线",
                    "未回收伏笔",
                    "下一章接点",
                ],
            );
            let ok_all = sec
                .get("全书总览")
                .map(|x| !x.trim().is_empty())
                .unwrap_or(false)
                && sec
                    .get("故事线")
                    .map(|x| !x.trim().is_empty())
                    .unwrap_or(false);
            if !ok_all {
                last_err = "缺少【全书总览】或【故事线】".to_string();
                continue;
            }
            got = text;
            break;
        }
        if got.is_empty() {
            return Err(format!(
                "第{}～{}章分段汇总失败：{}（进度已保存，可再次重读接着跑）",
                first,
                last,
                if last_err.is_empty() {
                    "模型没有返回完整汇总".to_string()
                } else {
                    last_err
                }
            ));
        }
        rolling = got;
        let ck = json!({
            "total": total_chaps,
            "next": idx + 1,
            "rolling": rolling,
            "windows": total_windows
        });
        let _ = _write(
            &ck_path,
            &serde_json::to_string_pretty(&ck).unwrap_or_default(),
        );
    }
    let _ = _write(
        &d.join("_分段总览.md"),
        &format!("# 《{}》分段滚动汇总\n\n{}\n", name, rolling),
    );
    let _ = std::fs::remove_file(&ck_path);
    Ok((rolling, total_windows))
}

// ---------------------------------------------------------------- 8228

/// 旧版 `novel_ledger_cards`：伏笔清单：整坨素材交给模型，它自己判哪条收回了。
pub fn novel_ledger_cards(name: &str, material: &str) -> (bool, String) {
    let prompt = format!(
        "{}下面有《{}》全书的逐章素材（多线程一本一本问回来的，没整理过，\
重复、漏项、前后矛盾都在里面）。\n\
请整理成一块，严格按这个标题分段，标题占一行：\n\
【伏笔清单】\n每条一行，两种写法二选一：\n\
「[未回收] 线索内容（第X章埋）」——还没揭开的就在后面写「未收」，\
别把素材里最后的章号当成收章的章号；\n\
「[已回收] 线索内容（第X章埋 / 第Y章收）」——只有素材里真写了「收=」的才这么标。\n\
同一条反复提到的合并成一行；悬念、约定、信物、身份秘密、仇恨都算线索，\
收回的也留着别删。\n\
只输出这一段，不要解释、不要正文、不要别的段落标题。\n\n{}",
        genre_line_for(name),
        name,
        _novel_feed_material(material)
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("伏笔清单没生成（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "伏笔清单没生成（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let sec = sections(&r.text, &NOVEL_LEDGER_CARDS);
    let d = _novel_dir(name);
    let ts = stamp_short();
    let mut got: Vec<String> = Vec::new();
    for key in NOVEL_LEDGER_CARDS {
        let val = sec.get(key).cloned().unwrap_or_default();
        if val.trim().is_empty() {
            continue;
        }
        let key_md = format!("{}.md", key);
        _novel_bak(&d, &key_md, &ts);
        let _ = _write(&d.join(&key_md), &format!("# {}\n\n{}\n", key, val.trim()));
        if key == "伏笔清单" {
            // 程序写的清单记下 sha：没记过的新书会被当成"手改版"（只许改回收标记）。
            let mut meta = novel_meta(name);
            meta["foreshadow_sha"] = json!(sha1_hex8(_read(&d.join(&key_md)).as_bytes()));
            let nos: Vec<i64> = novel_chapters(name)
                .iter()
                .filter_map(|p| novel_chapter_no(p))
                .filter(|x| *x != 0)
                .collect();
            meta["foreshadow_done"] = json!(nos.iter().copied().max().unwrap_or(0));
            let _ = _novel_save_meta(name, &meta);
        }
        got.push(format!("{} {} 字", key, ch_len(&val)));
    }
    if got.is_empty() {
        return (
            false,
            format!(
                "模型没按【伏笔清单】这个标题分段，清单没解析出来（finish={}）",
                r.finish
            ),
        );
    }
    (true, got.join("；"))
}

// ---------------------------------------------------------------- 8275

/// 旧版 `_novel_parse_toc`：把模型交的「第N章：章名」行按章号归位。
pub fn _novel_parse_toc(txt: &str, nos: &HashSet<usize>) -> BTreeMap<usize, String> {
    let re = Regex::new(r"^\s*[\-*·、]?\s*第\s*(\d+)\s*章[\s:：]+(.+)$").unwrap();
    let mut out: BTreeMap<usize, String> = BTreeMap::new();
    for ln in txt.split('\n') {
        if let Some(c) = re.captures(ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                out.insert(
                    no,
                    c.get(2)
                        .map(|m| m.as_str().trim().to_string())
                        .unwrap_or_default(),
                );
            }
        }
    }
    out
}

// ---------------------------------------------------------------- 8285

/// 旧版 `novel_ledger_rows`：那两段"账本"也交给模型写：【原书目录】＋【已写章节】。
/// groups 传进来就是"有据模式"（2026-10-28 加的闸门）：只问有素材的章。
pub fn novel_ledger_rows(
    name: &str,
    titles: &[String],
    batches: &[(usize, Vec<(usize, String, String)>)],
    raws: &[String],
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    groups: Option<&HashMap<usize, String>>,
) -> (BTreeMap<usize, (String, String)>, Vec<String>) {
    let mut n = batches
        .iter()
        .filter_map(|(_, items)| items.last().map(|x| x.0))
        .max()
        .unwrap_or(0);
    if let Some(g) = groups {
        n = n.max(g.keys().copied().max().unwrap_or(0));
    }
    let mut rows: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut short: Vec<String> = Vec::new();
    let (mut lo, mut bogus, mut off) = (1usize, 0usize, 0usize);
    let strip_re = Regex::new(r"^第\s*\d+\s*章\s*[·:：]?\s*").unwrap();
    let head_re = Regex::new(r"(?m)^【已写章节】\s*$").unwrap();
    let ch_re = Regex::new(r"^\s*[\-*·、]?\s*第\s*\d+\s*章").unwrap();
    let num_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    while lo <= n {
        let hi = n.min(lo + NOVEL_LEDGER_CHUNK - 1);
        if stop() {
            let mut s = short.clone();
            s.push(format!("第 {} 章往后被中断了", lo));
            return (rows, s);
        }
        let mut nos: HashSet<usize> = (lo..=hi).collect();
        if let Some(g) = groups {
            nos.retain(|k| g.contains_key(k));
            if nos.is_empty() {
                lo = hi + 1;
                continue;
            }
        }
        let mut nos_sorted: Vec<usize> = nos.iter().copied().collect();
        nos_sorted.sort();
        let lst = nos_sorted
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、");
        let chunk = batches
            .iter()
            .zip(raws.iter())
            .filter(|((_f, items), _)| {
                let last = items.last().map(|x| x.0).unwrap_or(0);
                let first = items.first().map(|x| x.0).unwrap_or(0);
                last >= lo && first <= hi
            })
            .map(|((_f, items), raw)| {
                format!(
                    "【第{}～{}章】\n{}",
                    items.first().map(|x| x.0).unwrap_or(0),
                    items.last().map(|x| x.0).unwrap_or(0),
                    raw
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let upper = hi.min(titles.len());
        let toc = if lo <= upper {
            (lo..=upper)
                .map(|i| format!("第{}章：{}", i, titles[i - 1]))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            String::new()
        };
        let prompt = format!(
            "{}下面有《{}》的逐章素材。请只给下面这些章号各写一行目录、一行内容，\
严格按这两个标题分段，标题各占一行：\n\
【原书目录】\n每章一行：第N章：章名。章名照素材里那一组的「章名」写，\
章号只准用这些：{}；上面没列出的章号，一行都不许出现。\n\
【已写章节】\n每章一行：第N章 章名：一句话内容（不超过 40 字），\
内容照素材里那一组的「内容」写。\n\
不要输出解释、不要输出正文、不要输出这两段以外的标题。\n\n\
【这几章原来的标题（很多是被网站砍断的半截，只对着认，别照抄）】\n{}\n\n\
【这几章的素材】\n{}",
            genre_line_for(name),
            name,
            lst,
            toc,
            chunk
        );
        match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.2) {
            Err(e) => {
                short.push(format!(
                    "第 {}～{} 章没问回来（模型调用失败，finish=出错：{}）",
                    lo, hi, e
                ));
            }
            Ok(r) => {
                if r.think_only || r.text.trim().is_empty() {
                    short.push(format!(
                        "第 {}～{} 章没问回来（{}）",
                        lo,
                        hi,
                        novel_blank_reason(&r)
                    ));
                } else {
                    let head: Vec<&str> = head_re.split(&r.text).collect();
                    let t_map = _novel_parse_toc(head[0], &nos);
                    let w_src = if head.len() > 1 {
                        head[1]
                    } else {
                        r.text.as_str()
                    };
                    let w_map = novel_sum_parse(w_src, &nos);
                    for ln in head[0].split('\n') {
                        if ch_re.is_match(ln) {
                            let k: Option<usize> = num_re
                                .captures(ln)
                                .and_then(|c| c.get(1))
                                .and_then(|m| m.as_str().parse().ok());
                            if let Some(k) = k {
                                if !nos.contains(&k) {
                                    bogus += 1;
                                }
                            }
                        }
                    }
                    for k in nos_sorted.iter().copied() {
                        let (wa, wb) = w_map
                            .get(&k)
                            .cloned()
                            .unwrap_or((String::new(), String::new()));
                        let mut nm = if !wa.is_empty() {
                            wa
                        } else {
                            t_map.get(&k).cloned().unwrap_or_default()
                        };
                        let mut sm = if !wb.is_empty() {
                            wb
                        } else {
                            t_map.get(&k).cloned().unwrap_or_default()
                        };
                        if let Some(g) = groups {
                            let gtxt = g.get(&k).cloned().unwrap_or_default();
                            let src = _novel_group_line(&gtxt, "章名").trim().to_string();
                            if !src.is_empty() {
                                // 目录名只认这一章自己素材里的那一行；模型另写的、
                                // 在这组素材里找不到的，一律当编的丢掉（同时记一笔）。
                                if !nm.is_empty() && !_style_norm(&nm).contains(&_style_norm(&src))
                                {
                                    off += 1;
                                }
                                nm = src;
                                let gsm = _novel_group_line(&gtxt, "内容").trim().to_string();
                                if !gsm.is_empty() && (sm.is_empty() || ch_len(&sm) < ch_len(&gsm))
                                {
                                    sm = gsm;
                                }
                            }
                        }
                        if !nm.is_empty() || !sm.is_empty() {
                            rows.insert(k, (novel_sum_name(&nm, NOVEL_LEDGER_NAME_CHARS), sm));
                        }
                    }
                    let miss: Vec<usize> = nos_sorted
                        .iter()
                        .copied()
                        .filter(|k| !rows.contains_key(k))
                        .collect();
                    if !miss.is_empty() {
                        short.push(format!(
                            "第 {}～{} 章缺了第 {} 章",
                            lo,
                            hi,
                            miss.iter()
                                .map(|x| x.to_string())
                                .collect::<Vec<_>>()
                                .join("、")
                        ));
                    }
                    if r.finish == "length" {
                        short.push(format!(
                            "第 {}～{} 章写到 {} token 被截断",
                            lo, hi, r.tokens
                        ));
                    }
                }
            }
        }
        if let Some(g) = groups {
            // 没素材的章：目录照旧列出来，名字沿用原标题，内容留空让人自己去翻原文。
            for k in lo..=hi {
                if !g.contains_key(&k) && !rows.contains_key(&k) {
                    let tt = titles.get(k - 1).cloned().unwrap_or_default();
                    let name_only =
                        novel_sum_name(&strip_re.replace(&tt, ""), NOVEL_LEDGER_NAME_CHARS);
                    rows.insert(k, (name_only, String::new()));
                }
            }
        }
        progress(
            &format!("账本（目录＋每章一行）排到第 {} 章…", hi),
            0.378 + 0.04 * hi as f64 / n.max(1) as f64,
        );
        lo = hi + 1;
    }
    if bogus > 0 {
        short.push(format!(
            "模型多写了 {} 行没给过素材的章号，程序直接丢了",
            bogus
        ));
    }
    if off > 0 {
        short.push(format!(
            "有 {} 章目录名在这章素材里找不到出处，改用素材里那一行",
            off
        ));
    }
    (rows, short)
}

// ---------------------------------------------------------------- 8374

/// 旧版 `re.sub(r"^【key】.*?(?=^【|\Z)", "", txt, flags=re.S|re.M)` 的手写版：
/// 从行首 `【key】` 那行删到下一处行首 `【`（不含）或结尾。
fn strip_outline_section(txt: &str, key: &str) -> String {
    let pat = format!("【{}】", key);
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for line in txt.split('\n') {
        if !skipping && line.starts_with(&pat) {
            skipping = true;
            continue;
        }
        if skipping {
            if line.starts_with('【') {
                skipping = false;
            } else {
                continue;
            }
        }
        kept.push(line);
    }
    kept.join("\n")
}

/// 旧版 `_novel_write_ledger`：模型写好的两段账本整段替换进 大纲.md。
pub fn _novel_write_ledger(name: &str, rows: &BTreeMap<usize, (String, String)>) -> usize {
    let toc = rows
        .iter()
        .filter(|(_k, v)| !v.0.is_empty())
        .map(|(k, v)| format!("第{}章：{}", k, v.0))
        .collect::<Vec<_>>()
        .join("\n");
    let wr = rows
        .iter()
        .filter(|(_k, v)| !v.1.is_empty())
        .map(|(k, v)| format!("第{}章 {}：{}", k, v.0, v.1))
        .collect::<Vec<_>>()
        .join("\n");
    let d = _novel_dir(name);
    let p = d.join("大纲.md");
    let mut txt = novel_outline_read(name);
    for (key, body) in [("原书目录", &toc), ("已写章节", &wr)] {
        if body.is_empty() {
            continue;
        }
        txt = strip_outline_section(&txt, key)
            .trim_end_matches('\n')
            .to_string();
        txt.push_str(&format!("\n\n【{}】\n{}\n", key, body));
    }
    _novel_bak(&d, "大纲.md", &stamp_short());
    _novel_bak(&d, "章节计划.md", &stamp_short());
    let stripped = Regex::new(r"(?m)^# 大纲\s*")
        .unwrap()
        .replace_all(&txt, "")
        .into_owned();
    let body = _outline_reorder(&stripped)
        .trim_end_matches('\n')
        .to_string();
    let _ = novel_outline_write(name, &format!("# 大纲\n\n{}\n", body));
    wr.split('\n').filter(|x| !x.trim().is_empty()).count()
}

// ---------------------------------------------------------------- 8392

/// 旧版 `novel_model_reread`：让模型把能做的都做了：逐章提料 → 混总落盘 → 拆成最终记忆卡。
pub fn novel_model_reread(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    parts: Option<&[(String, String)]>,
    titles: Option<&[String]>,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let _lock = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(_) => return (false, novel_lock_msg(name)),
    };
    _novel_model_reread(
        name,
        progress,
        stop,
        parts,
        titles,
        author_idea,
        blueprint_cb,
    )
}

// ---------------------------------------------------------------- 8402

/// 旧版 `_novel_model_reread`：novel_model_reread 持锁之后的正体。
pub fn _novel_model_reread(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    parts: Option<&[(String, String)]>,
    titles: Option<&[String]>,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let d = _novel_dir(name);
    let busy = novel_inflight();
    if busy != 0 {
        return (
            false,
            format!(
                "模型里还挂着上一趟任务的 {} 个请求没跑完（多半是刚被中断的那本）。\
这时候开这一本，几路挤同一块卡，提料就会少交、后面容易被逼着编——\
等那几个跑完，或者把这个模型服务停止再运行一次，然后重来。",
                busy
            ),
        );
    }
    let (parts_vec, titles_vec): (Vec<(String, String)>, Vec<String>) = if let Some(p) = parts {
        (p.to_vec(), titles.map(|t| t.to_vec()).unwrap_or_default())
    } else {
        let chs = novel_chapters(name);
        if chs.is_empty() {
            return (false, format!("《{}》还没有章节，没什么可重读的", name));
        }
        let mut ps: Vec<(String, String)> = Vec::new();
        let mut ts: Vec<String> = Vec::new();
        for p in &chs {
            let stem = file_stem_of(p);
            ts.push(
                stem.split_once('·')
                    .map(|(_, b)| b.to_string())
                    .unwrap_or_default(),
            );
            ps.push((stem, _read(p)));
        }
        (ps, ts)
    };
    if parts_vec.is_empty() {
        return (false, format!("《{}》一章都没有", name));
    }
    let parts = &parts_vec[..];
    let titles = &titles_vec[..];
    let ts = stamp_short();
    for fn_ in [
        "设定卡.md",
        "人物状态.md",
        "前情摘要.md",
        "故事线.md",
        "大纲.md",
        "章节计划.md",
    ] {
        _novel_bak(&d, fn_, &ts);
    }
    let (batches, raws, short, secs, groups) =
        novel_extract_material(name, parts, titles, progress, stop, NOVEL_EXTRACT_PATHS);
    if stop() {
        return (
            false,
            "已取消：素材还没混总落盘，重来一遍要重问".to_string(),
        );
    }
    let material = novel_material_text(name, &batches, &raws);
    let _ = _write(&d.join(NOVEL_MATERIAL_FILE), &material);
    let big_book =
        parts.len() > NOVEL_BIG_BOOK_CHAPS || ch_len(&material) > NOVEL_MATERIAL_FEED_MAX;
    let mut big_note = String::new();
    let memory_material = if big_book {
        progress("检测到大书：改为逐段滚动汇总（不截掉前文）…", 0.065);
        let mut pwrap = |st: &str, pc: f64| progress(st, 0.065 + 0.010 * pc.clamp(0.0, 1.0));
        match novel_big_rolling_digest(name, parts.len(), &groups, &mut pwrap, stop) {
            Ok((digest, nwin)) => {
                big_note = format!("\n大书分段滚动汇总：{} 段（前文未截断；进度可续跑）", nwin);
                digest
            }
            Err(e) => {
                return (
                    false,
                    format!(
                        "《{}》分段汇总没完成：{}（逐章素材在 {}，分段进度已保存）",
                        name, e, NOVEL_MATERIAL_FILE
                    ),
                );
            }
        }
    } else {
        material.clone()
    };
    let miss: Vec<usize> = (1..=parts.len())
        .filter(|no| !groups.contains_key(no))
        .collect();
    let thresh = 2usize.max(((parts.len() as f64) * NOVEL_REREAD_MAX_MISS) as usize);
    if !miss.is_empty() && miss.len() > thresh {
        let why = short
            .iter()
            .take(5)
            .map(|s| format!("· {}", s))
            .collect::<Vec<_>>()
            .join("\n");
        return (
            false,
            format!(
                "《{}》有 {}／{} 章始终没问到素材（多半是服务被停了或中断在半路），\
这一遍就到此为止：卡、大纲、章名都没动，免得拿半本的料去编全书。\n\
具体是这几条：\n{}\n\
素材留在 {} 里可以自己翻。把服务起好，再点一次「让模型重读全书」",
                name,
                miss.len(),
                parts.len(),
                why,
                NOVEL_MATERIAL_FILE
            ),
        );
    }
    progress(
        &format!(
            "素材混总好了（{} 字），正在让模型拆成设定卡 / 人物状态 / 前情摘要 / 故事线…",
            ch_len(&material)
        ),
        0.08,
    );
    let (ok1, msg1) = _novel_import_memory(
        name,
        parts,
        progress,
        &memory_material,
        true,
        author_idea,
        blueprint_cb,
    );
    if !ok1 && msg1.contains("已取消") {
        return (false, msg1);
    }
    progress(
        "设定卡/人物状态/前情摘要/故事线好了，正在整理伏笔清单和账本…",
        0.375,
    );
    let (ok2, msg2) = novel_ledger_cards(name, &memory_material);
    let (rows, short2) =
        novel_ledger_rows(name, titles, &batches, &raws, progress, stop, Some(&groups));
    let mut bad: Vec<String> = short.clone();
    bad.extend(short2);
    let mut n_written = 0usize;
    let mut named: Vec<(usize, String)> = Vec::new();
    if !rows.is_empty() {
        n_written = _novel_write_ledger(name, &rows);
        let only: HashSet<usize> = groups.keys().copied().collect();
        named = novel_give_real_names(name, &rows, true, Some(&only));
    } else {
        bad.push("账本一段都没写出来，大纲保持原样".to_string());
    }
    // 拆已有章节的场景表：拆不成不算重读失败——正文和记忆卡都已经落盘了。
    let mut sb_msg = String::new();
    if cur_port() != 0 && !stop() {
        let mut adapt =
            |t: &str, f: f64| progress(&format!("拆解场景：{}", t), 0.54f64.min(0.42 + 0.12 * f));
        let (_sb_ok, m) = novel_storyboard_decompose_book(name, &mut adapt, stop, true, None);
        sb_msg = m;
    }
    progress("场景表好了，接下来建人物关系表…", 0.54);
    let n_miss_named = parts.len().saturating_sub(groups.len());
    let mut msg = format!(
        "重读《{}》：{} 章 / {} 批 / 提料 {:.0} 秒，素材 {} 字存在 {}{}\n\
记忆卡：{}\n{}\n账本：{} 章写进 大纲.md（目录和每章一行都由模型重写过）\n\
章名：{} 章换成模型起的真名（文件名一起改）{}",
        name,
        parts.len(),
        batches.len(),
        secs,
        ch_len(&material),
        NOVEL_MATERIAL_FILE,
        big_note,
        if ok1 {
            msg1.clone()
        } else {
            format!("⚠ {}", msg1)
        },
        if ok2 {
            msg2.clone()
        } else {
            format!("⚠ {}", msg2)
        },
        n_written,
        named.len(),
        if named.len() == parts.len() {
            String::new()
        } else {
            format!("（没提到素材的 {} 章沿用原名，没让它们编）", n_miss_named)
        }
    );
    if !bad.is_empty() {
        msg.push_str(&format!("\n⚠ {}", bad.join("；")));
    }
    if !sb_msg.is_empty() {
        msg.push_str(&format!("\n场景表：{}", sb_msg));
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》重读全书：{} 章 / {} 批 / 素材 {} 字 / 账本 {} 行 / 改名 {} 章 / {} 章没提到素材没改名",
            name,
            parts.len(),
            batches.len(),
            ch_len(&material),
            n_written,
            named.len(),
            n_miss_named
        ),
    );
    (ok1 && ok2 && !rows.is_empty(), msg)
}

// ---------------------------------------------------------------- 8497

/// 旧版 `novel_set_genre`：已导入的书补填／改类型（读改写整个 meta）。
pub fn novel_set_genre(name: &str, genre: &str) -> (bool, String) {
    let g = genre.trim();
    let mut meta = novel_meta(name);
    meta["genre"] = json!(g);
    let _ = _novel_save_meta(name, &meta);
    act_log(
        "小说工坊",
        &format!(
            "《{}》类型改为「{}」",
            name,
            if g.is_empty() { "（清空）" } else { g }
        ),
    );
    if g.is_empty() {
        (
            true,
            format!("《{}》的类型已清空，之后提示词不再带类型行", name),
        )
    } else {
        (
            true,
            format!(
                "《{}》类型已改为「{}」（之后反推、建人物表、写章的提示词都会带上）；\
留空的那本不受影响",
                name, g
            ),
        )
    }
}

// ---------------------------------------------------------------- 8510

/// 旧版 `novel_import` 里的嵌套 `_with_cast`：导入完顺手把人物表接上。
fn _with_cast_in_import(
    name: &str,
    path: &str,
    msg: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    genre: &str,
) -> String {
    if cur_port() == 0 {
        return msg;
    }
    let (a0, have) = novel_cast_load(name);
    if let Some(a0p) = a0.as_ref() {
        // 导入之前那张表留一份（没有表就留个空档）。
        let empty = json!({});
        let h = have.as_ref().unwrap_or(&empty);
        let _ = cast_hist_save(a0p, h, "import");
    }
    let people_n = have
        .as_ref()
        .and_then(|h| h.get("people"))
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    if people_n > 0 {
        let edges_n = have
            .as_ref()
            .and_then(|h| h.get("edges"))
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        let mut say = format!(
            "沿用已有（{} 人 / {} 条关系），没再整本扫，继续补档案和多轮完善",
            people_n, edges_n
        );
        let mut notes: Vec<String> = Vec::new();
        let card_txt =
            crate::novel::read(&crate::novel::book_dir(&novel_root(), name).join("人物状态.md"));
        if let (Some(a0p), Some(cur0)) = (a0.as_ref(), have.as_ref()) {
            let mut c = cur0.clone();
            c = crate::cast::fill_sex_from_card(&c, &card_txt);
            let (pm, c2) = crate::cast::fill_profile_from_card(&c, &card_txt);
            c = c2;
            if !pm.is_empty() {
                notes.extend(pm);
            }
            let _ = crate::cast::save(&style_root(), a0p, &c);
        }
        let pt = cur_port();
        if pt != 0 {
            progress("人物关系表：正在用人物状态卡对账关系和档案…", 0.80);
            let (_, rmsg) = crate::cast::novel_cast_reconcile_card(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !rmsg.is_empty() {
                notes.push(rmsg);
            }
            progress("人物关系表：正在按原文补缺失关系…", 0.83);
            let (_, fmsg) = crate::cast::novel_cast_fill_relations(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !fmsg.is_empty() {
                notes.push(fmsg);
            }
            progress("人物关系表：正在按状态卡/蓝图补全年龄性别…", 0.845);
            let mut pprog = |st: &str, pc: f64| progress(st, 0.845 + 0.01 * pc.clamp(0.0, 1.0));
            let (_, pfmsg) = crate::cast::novel_cast_fill_profiles(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                &mut pprog,
            );
            if !pfmsg.is_empty() {
                notes.push(pfmsg);
            }
            progress("人物关系表：正在多轮完善关系和称呼（2 轮）…", 0.86);
            let mut rprog = |st: &str, pc: f64| progress(st, 0.86 + 0.09 * pc.clamp(0.0, 1.0));
            let (_, rnmsg) = crate::cast::novel_cast_refine_p(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                2,
                &mut rprog,
            );
            if !rnmsg.is_empty() {
                notes.push(rnmsg);
            }
            progress("人物关系表：正在核对关系里的称呼…", 0.96);
            let (_, amsg) = crate::cast::novel_cast_fill_calls(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !amsg.is_empty() {
                notes.push(amsg);
            }
            progress("人物关系表：正在自动补全空称呼…", 0.97);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.97 + 0.025 * pc.clamp(0.0, 1.0));
            let (_, imsg) = crate::cast::novel_cast_infer_calls(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                &mut iprog,
            );
            if !imsg.is_empty() {
                notes.push(imsg);
            }
        }
        if !notes.is_empty() {
            say += &format!("；{}", notes.join("；"));
        }
        act_log(
            "小说工坊",
            &format!("《{}》导入：人物表已有，{}", name, say),
        );
        return _timeline_import_tail(
            name,
            format!("{}\n人物关系表：{}", msg, say),
            progress,
            stop,
        );
    }
    progress(
        "正在建人物关系表（写作时按表锁人名和辈分；整本书再过一遍）…",
        0.54,
    );
    let mut adapt = |s2: &str, f: f64| {
        progress(
            &format!("建人物关系表：{}", s2),
            0.54 + 0.085 * 1.0f64.min(f),
        )
    };
    let (cok, mut cmsg, _c) = style_cast_scan(
        Path::new(&abspath(path)),
        &mut adapt,
        stop,
        true,
        true,
        None,
        genre.trim(),
    );
    if cok {
        // 把人物状态卡里的性别补进人物表并落盘（novel_cast_load 只在内存补）
        if let (Some(a_opt), Some(c_opt)) =
            crate::cast::novel_cast_load(&novel_root(), &style_root(), name)
        {
            if c_opt.is_object() {
                let _ = crate::cast::save(&style_root(), &a_opt, &c_opt);
            }
        }
        // 导入建表后用人物状态卡对账补关系（与写章后对账同一套）
        let pt = cur_port();
        if pt != 0 {
            progress("人物关系表：正在用人物状态卡对账关系…", 0.63);
            let (_, rmsg) = crate::cast::novel_cast_reconcile_card(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !rmsg.is_empty() {
                cmsg = format!("{}；卡对账：{}", cmsg, rmsg);
            }
            progress("人物关系表：正在按原文补缺失关系…", 0.67);
            let (_, fmsg) = crate::cast::novel_cast_fill_relations(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !fmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, fmsg);
            }
            progress("人物关系表：正在按状态卡/蓝图补全年龄性别…", 0.685);
            let mut pprog = |st: &str, pc: f64| progress(st, 0.685 + 0.02 * pc.clamp(0.0, 1.0));
            let (_, pfmsg) = crate::cast::novel_cast_fill_profiles(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                &mut pprog,
            );
            if !pfmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, pfmsg);
            }
            progress("人物关系表：正在多轮完善关系和称呼（2 轮）…", 0.71);
            let mut rprog = |st: &str, pc: f64| progress(st, 0.71 + 0.22 * pc.clamp(0.0, 1.0));
            let (_, rnmsg) = crate::cast::novel_cast_refine_p(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                2,
                &mut rprog,
            );
            if !rnmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, rnmsg);
            }
            progress("人物关系表：正在核对关系里的称呼…", 0.94);
            let (_, amsg) = crate::cast::novel_cast_fill_calls(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
            );
            if !amsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, amsg);
            }
            progress("人物关系表：正在自动补全空称呼…", 0.945);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.945 + 0.035 * pc.clamp(0.0, 1.0));
            let (_, imsg) = crate::cast::novel_cast_infer_calls(
                &novel_root(),
                &style_root(),
                name,
                pt,
                &cur_model(),
                &mut iprog,
            );
            if !imsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, imsg);
            }
            progress("人物关系表：正在入库…", 0.985);
        }
        act_log(
            "小说工坊",
            &format!("《{}》导入后建人物关系表：{}", name, cmsg),
        );
        return _timeline_import_tail(
            name,
            format!("{}\n人物关系表：{}", msg, cmsg),
            progress,
            stop,
        );
    }
    act_log(
        "小说工坊",
        &format!("《{}》导入后建人物关系表失败：{}", name, cmsg),
    );
    _timeline_import_tail(
        name,
        format!(
            "{}\n⚠ 人物关系表没建成（{}）；文笔库 → 人物表 可以单独补建",
            msg, cmsg
        ),
        progress,
        stop,
    )
}

fn _timeline_import_tail(
    name: &str,
    msg: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> String {
    if cur_port() == 0 || stop() {
        return msg;
    }
    let mut p2 = |st: &str, pc: f64| {
        progress(
            &format!("时间线：{}", st),
            0.985 + 0.01 * pc.clamp(0.0, 1.0),
        );
    };
    let (ok, m) = novel_timeline_rebuild(name, &mut p2, stop);
    if ok {
        format!("{}\n时间线：{}", msg, m)
    } else {
        format!("{}\n⚠ 时间线没建成：{}", msg, m)
    }
}

/// 旧版 `novel_import`：把一本现成的小说导入工坊当自己的书：切章落盘 ＋ 反推长期记忆。
#[allow(clippy::too_many_arguments)]
pub fn novel_import(
    path: &str,
    name: Option<&str>,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    memory: bool,
    reread: bool,
    genre: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    styleprofile: bool,
    style_cb: Option<StyleCb>,
    requirements: &str,
) -> (bool, String) {
    if !Path::new(path).is_file() {
        return (false, format!("没有 {} 这个文件", path));
    }
    let given = name.map(|s| s.trim().to_string()).unwrap_or_default();
    let raw_name = if given.is_empty() {
        Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        given
    };
    let clean_re = Regex::new(r#"[/\\:*?"<>|]"#).unwrap();
    let name: String = clean_re
        .replace_all(&raw_name, "")
        .chars()
        .take(40)
        .collect();
    if name.is_empty() {
        return (false, "书名取不出来，自己填一个".to_string());
    }
    let d = _novel_dir(&name);
    let exist_chs = novel_chapters(&name);
    if !exist_chs.is_empty() {
        return (
            false,
            format!(
                "《{}》已经有 {} 章了。换个书名，或先把那本移到回收站",
                name,
                exist_chs.len()
            ),
        );
    }
    let made_dir = !d.exists();
    let base_name = file_name_of(Path::new(path));
    progress(&format!("正在读《{}》…", base_name), 0.002);
    let (text, enc, truncated) = match read_text_file(Path::new(path), 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, e),
    };
    if ch_len(&text) < 200 {
        return (
            false,
            format!(
                "只读出 {} 字（识别为 {} 编码），不像一本小说",
                ch_len(&text),
                enc
            ),
        );
    }
    let (parts, style_opt) = novel_split_chapters(&text, 4000);
    if parts.is_empty() {
        return (false, format!("切不出章节：全文才 {} 字", ch_len(&text)));
    }
    let style = style_opt.unwrap_or_default();
    let style_or = if style.is_empty() {
        "段落边界"
    } else {
        style.as_str()
    };
    let titles: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, (t, _b))| {
            let h = novel_head_title(t);
            if h.is_empty() {
                format!("第{}章", i + 1)
            } else {
                h
            }
        })
        .collect();
    let _ = std::fs::create_dir_all(d.join("章节"));
    if !requirements.trim().is_empty() {
        let _ = novel_requirements_save(&name, requirements);
    }
    if made_dir {
        let _ = _write(&d.join(".导入中"), &format!("{}\n", now_ts()));
    }

    // 本次新建的书没做完：整本移进 作品目录/回收站/未完成/，不留半本书当作品
    let drop_half = || -> String {
        if !made_dir {
            return String::new();
        }
        let trash = novel_root().join("回收站").join("未完成");
        let _ = std::fs::create_dir_all(&trash);
        let dst = trash.join(format!("{}.{}", name, stamp_short()));
        match fs_move(&d, &dst) {
            Ok(()) => "；没做完的部分已移到 回收站/未完成/".to_string(),
            Err(_) => String::new(),
        }
    };

    let safe_re = Regex::new(r#"[/\\:*?"<>|\s]"#).unwrap();
    for (i, ((_title, body), short)) in parts.iter().zip(titles.iter()).enumerate() {
        let n = i + 1;
        if stop() {
            return (false, format!("已取消：切到第 {} 章{}", i, drop_half()));
        }
        let safe: String = safe_re.replace_all(short, "").chars().take(40).collect();
        let safe = if safe.is_empty() {
            "正文".to_string()
        } else {
            safe
        };
        if let Err(e) = _write(
            &d.join("章节").join(format!("第{:03}章·{}.md", n, safe)),
            &format!("{}\n", body),
        ) {
            return (false, format!("写第 {} 章失败：{}{}", n, e, drop_half()));
        }
        if n % 10 == 0 || n == parts.len() {
            progress(
                &format!("切章中：{} / {}…", n, parts.len()),
                0.002 + 0.008 * n as f64 / parts.len() as f64,
            );
        }
    }
    let toc_init = titles
        .iter()
        .enumerate()
        .map(|(i, t)| format!("第{}章：{}", i + 1, t))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = novel_outline_write(
        &name,
        &format!(
            "# 大纲\n\n这本是从《{}》导入的：原书 {} 章（按{}切的），续写从第 {} 章开始。\n\n\
【原书目录】\n{}\n",
            base_name,
            parts.len(),
            style_or,
            parts.len() + 1,
            toc_init
        ),
    );
    let meta = json!({
        "name": name,
        "genre": genre.trim(),
        "imported": true,
        "src": abspath(path),
        "idea": format!("导入自 {}（{} 编码，{} 字，{} 章，按{}切）", base_name, enc, ch_len(&text), parts.len(), style_or),
        "created": now_ts(),
        "history": []
    });
    let _ = _novel_save_meta(&name, &meta);
    let g = genre.trim();
    act_log(
        "小说工坊",
        &format!(
            "导入《{}》：{} 字 → {} 章（来源 {}，编码 {}，按{}切{}）{}",
            name,
            ch_len(&text),
            parts.len(),
            path,
            enc,
            style_or,
            if g.is_empty() {
                String::new()
            } else {
                format!("，类型「{}」", g)
            },
            if truncated {
                "；截断了，只导入前面部分"
            } else {
                ""
            }
        ),
    );
    let ph = "导入的书还没生成长期记忆。选中这本，点「让模型重读全书」让模型逐章读一遍补上\
（设定卡、人物状态、伏笔清单、每章一行摘要和章名一次做完）；\
或者直接点「写下一章」，它至少能靠结尾几章接着写。";
    for fn_ in ["设定卡.md", "人物状态.md", "前情摘要.md", "故事线.md"] {
        let p = d.join(fn_);
        if !p.exists() {
            let key = fn_.trim_end_matches(".md");
            let _ = _write(&p, &format!("# {}\n\n{}\n", key, ph));
        }
    }
    let srv_on = cur_port() != 0;
    let mut style_msg = String::new();
    if styleprofile && srv_on {
        let (sok, smsg) = {
            let mut sprite = |st: &str, pc: f64| progress(st, 0.011 + 0.035 * pc.clamp(0.0, 1.0));
            novel_style_profile_confirm(&name, &mut sprite, style_cb)
        };
        if !sok && smsg.contains("已取消") {
            return (false, format!("{}{}", smsg, drop_half()));
        }
        style_msg = if sok {
            format!("\n{}", smsg)
        } else {
            format!("\n⚠ 文笔和文风：{}", smsg)
        };
    }
    if !(memory && srv_on) {
        let msg = format!(
            "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n{}{}",
            name,
            ch_len(&text),
            parts.len(),
            style_or,
            d.display(),
            if !srv_on {
                ph
            } else {
                "没让模型生成记忆（没指定服务）"
            },
            style_msg
        );
        let _ = std::fs::remove_file(d.join(".导入中"));
        return (
            true,
            _with_cast_in_import(&name, path, msg, progress, stop, genre),
        );
    }
    if !reread {
        // 老路子留着：只反推四张卡 + 逐章补摘要，不动章名、不出场表和伏笔清单。
        progress(
            &format!(
                "切好了 {} 章，正在让模型读原文生成设定卡 / 人物状态 / 故事线…",
                parts.len()
            ),
            0.05,
        );
        let (ok, msg) =
            _novel_import_memory(&name, &parts, progress, "", cont, author_idea, blueprint_cb);
        if !ok && msg.contains("已取消") {
            return (false, format!("{}{}", msg, drop_half()));
        }
        act_log(
            "小说工坊",
            &format!(
                "《{}》导入后的长期记忆：{}（{}）",
                name,
                msg,
                if ok { "成功" } else { "失败" }
            ),
        );
        progress("长期记忆好了，正在给每一章补一行摘要…", 0.38);
        let mut adapt = |s2: &str, f: f64| progress(s2, 0.38 + 0.10 * f);
        let (_sok, smsg) =
            novel_import_summaries(&name, &parts, &titles, &mut adapt, stop, NOVEL_SUM_PATHS);
        // 拆已有章节的场景表：老路子导入的末尾也拆。拆不成不算导入失败。
        let mut sb_msg = String::new();
        if !stop() {
            let mut adapt3 =
                |t: &str, f: f64| progress(&format!("拆解场景：{}", t), 0.48 + 0.06 * f);
            let (_sb_ok, m) = novel_storyboard_decompose_book(&name, &mut adapt3, stop, true, None);
            sb_msg = m;
        }
        let mut msg0 = format!(
            "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n长期记忆：{}{}\n{}{}",
            name,
            ch_len(&text),
            parts.len(),
            style_or,
            d.display(),
            msg,
            if ok {
                String::new()
            } else {
                "\n卡里先放着占位说明，可以点「重压记忆」再来一次".to_string()
            },
            smsg,
            style_msg
        );
        if !sb_msg.is_empty() {
            msg0.push_str(&format!("\n场景表：{}", sb_msg));
        }
        let _ = std::fs::remove_file(d.join(".导入中"));
        return (
            true,
            _with_cast_in_import(&name, path, msg0, progress, stop, genre),
        );
    }
    progress(
        &format!(
            "切好了 {} 章，正在让模型逐章读一遍（多线程提料 → 混总 → 拆成记忆卡）…",
            parts.len()
        ),
        0.01,
    );
    let (ok, msg) = novel_model_reread(
        &name,
        progress,
        stop,
        Some(&parts),
        Some(&titles),
        author_idea,
        blueprint_cb,
    );
    if !ok && msg.contains("已取消") {
        return (false, format!("{}{}", msg, drop_half()));
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》导入后交给模型重读：{}",
            name,
            if ok { "成功" } else { "有缺" }
        ),
    );
    let msg0 = format!(
        "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n{}{}",
        name,
        ch_len(&text),
        parts.len(),
        style_or,
        d.display(),
        msg,
        style_msg
    );
    let _ = std::fs::remove_file(d.join(".导入中"));
    (
        true,
        _with_cast_in_import(&name, path, msg0, progress, stop, genre),
    )
}

// ---------------------------------------------------------------- 8681

/// 旧版 `novel_rebuild_memory`：从头重压长期记忆：把每一章重新喂一遍。
pub fn novel_rebuild_memory(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节", name));
    }
    let d = _novel_dir(name);
    let ts = stamp_short();
    let bak_dir = d
        .join("回收站")
        .join("修改前")
        .join(format!("重压记忆.{}", ts));
    let _ = std::fs::create_dir_all(&bak_dir);
    for fn_ in ["前情摘要.md", "人物状态.md", "故事线.md", "其他.md"] {
        let p = d.join(fn_);
        if p.is_file() {
            let _ = std::fs::copy(&p, bak_dir.join(fn_));
        }
    }
    for (fn_, key) in [
        ("前情摘要.md", "前情摘要"),
        ("人物状态.md", "人物状态"),
        ("故事线.md", "故事线"),
    ] {
        let _ = _write(&d.join(fn_), &format!("# {}\n\n（正在从头重压）\n", key));
    }
    let tl_old = d.join(TIMELINE_FILE);
    if tl_old.is_file() {
        let _ = std::fs::copy(&tl_old, bak_dir.join(TIMELINE_FILE));
    }
    let _ = timeline_clear(name);
    for (i, p) in chs.iter().enumerate() {
        let i = i + 1;
        if stop() {
            return (
                false,
                format!("已在第 {} 章取消：记忆只覆盖到第 {} 章", i, i - 1),
            );
        }
        progress(
            &format!("重压记忆：{} / {} 章《{}》…", i, chs.len(), file_name_of(p)),
            0.05 + 0.9 * (i as f64 - 1.0) / chs.len() as f64,
        );
        let (ok, msg) = novel_update_memory(name, p, progress);
        if !ok {
            return (false, format!("压到第 {} 章时出错：{}", i, msg));
        }
    }
    let (plan_ok, plan_msg) = novel_timeline_plan_sync(name);
    act_log(
        "小说工坊",
        &format!("《{}》重压记忆完成：{} 章全部重放", name, chs.len()),
    );
    (
        true,
        format!(
            "《{}》的长期记忆已从头重压：{} 章全部重放过{}{}",
            name,
            chs.len(),
            if plan_ok && !plan_msg.is_empty() {
                format!("；{}", plan_msg)
            } else {
                String::new()
            },
            if !plan_ok && !plan_msg.is_empty() {
                format!("；⚠ 计划时间线：{}", plan_msg)
            } else {
                String::new()
            }
        ),
    )
}

// ---------------------------------------------------------------- 8705

/// 旧版 `novel_export`：把一本书的全部章节合成一个 txt，方便发到网盘／手机上读。
pub fn novel_export(name: &str, out_path: &str) -> (bool, String) {
    novel_export_as(name, out_path, "txt", false)
}

/// 收集导出章节：(章标题, 去掉标题行的正文)。
fn _export_chapters(name: &str) -> Vec<(String, String)> {
    let head_re = Regex::new(r"^第\s*(\d+)\s*章[·、:：\s]*(.*)$").unwrap();
    let hash_re = Regex::new(r"^\s*#+\s*").unwrap();
    let ch_head_re = Regex::new(NOVEL_CH_HEAD).unwrap();
    let mut out = Vec::new();
    for p in &novel_chapters(name) {
        let base = file_stem_of(p);
        let head = match head_re.captures(&base) {
            Some(c) => {
                let no: i64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
                format!(
                    "第{}章 {}",
                    no,
                    c.get(2).map(|m| m.as_str().trim()).unwrap_or("")
                )
            }
            None => base.clone(),
        };
        let body = hash_re.replace(&_read(p), "").into_owned();
        let mut title = head.clone();
        let mut rest: Vec<&str> = Vec::new();
        let mut taken = false;
        for l in body.lines() {
            if !taken && l.trim().is_empty() {
                continue;
            }
            if !taken && ch_head_re.is_match(l.trim()) {
                title = l.trim().to_string();
                taken = true;
                continue;
            }
            taken = true;
            rest.push(l);
        }
        let content = rest.join("\n").trim_matches('\n').to_string();
        out.push((title, content));
    }
    out
}

fn _export_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn _export_paragraphs(content: &str) -> String {
    content
        .split('\n')
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| format!("<p>{}</p>", _export_esc(l)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn _export_txt(name: &str, chs: &[(String, String)]) -> String {
    let blocks: Vec<String> = chs
        .iter()
        .map(|(t, c)| {
            if c.is_empty() {
                t.clone()
            } else {
                format!("{}\n\n{}", t, c)
            }
        })
        .collect();
    format!("《{}》\n\n{}\n", name, blocks.join("\n\n"))
}

fn _export_md(name: &str, chs: &[(String, String)]) -> String {
    let mut s = format!("# 《{}》\n", name);
    for (t, c) in chs {
        s.push_str(&format!("\n## {}\n\n{}\n", t, c.trim_matches('\n')));
    }
    s
}

fn _export_html(name: &str, chs: &[(String, String)]) -> String {
    let mut toc = String::new();
    let mut body = String::new();
    for (i, (t, c)) in chs.iter().enumerate() {
        toc.push_str(&format!(
            "<li><a href=\"#ch{}\">{}</a></li>\n",
            i + 1,
            _export_esc(t)
        ));
        body.push_str(&format!(
            "<section id=\"ch{}\"><h2>{}</h2>\n{}\n</section>\n",
            i + 1,
            _export_esc(t),
            _export_paragraphs(c)
        ));
    }
    format!(
        "<!doctype html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<style>body{{max-width:44rem;margin:2rem auto;padding:0 1rem;line-height:1.8;font-family:serif}}nav ol{{padding-left:1.2rem}}section{{margin-top:2.5rem}}section p{{text-indent:2em;margin:.4em 0}}@media(prefers-color-scheme:dark){{body{{background:#111;color:#ddd}}a{{color:#8ab4f8}}}}</style>\n</head>\n<body>\n<h1>{title}</h1>\n<nav><h2>目录</h2><ol>\n{toc}</ol></nav>\n{body}</body>\n</html>\n",
        title = _export_esc(name),
        toc = toc,
        body = body
    )
}

fn _export_chapter_html(title: &str, content: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>{t}</title>\n<style>body{{max-width:44rem;margin:2rem auto;padding:0 1rem;line-height:1.8;font-family:serif}}p{{text-indent:2em;margin:.4em 0}}</style>\n</head>\n<body>\n<h1>{t}</h1>\n{body}\n</body>\n</html>\n",
        t = _export_esc(title),
        body = _export_paragraphs(content)
    )
}

fn _export_xhtml_doc(title: &str, inner: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"zh-CN\" xml:lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\" />\n<title>{t}</title>\n</head>\n<body>\n{inner}\n</body>\n</html>\n",
        t = _export_esc(title),
        inner = inner
    )
}

fn _crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB88320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        table[i as usize] = c;
    }
    let mut crc = 0xFFFFFFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

/// 最小 ZIP 打包（store 不压缩）：给 EPUB 用。
fn _zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let dos_time: u16 = 0;
    let dos_date: u16 = ((2020 - 1980) << 9) | (1 << 5) | 1;
    for (name, data) in files {
        let off = out.len() as u32;
        let crc = _crc32(data);
        let n = name.as_bytes();
        let len = data.len() as u32;
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&dos_time.to_le_bytes());
        out.extend_from_slice(&dos_date.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(n);
        out.extend_from_slice(data);
        central.extend_from_slice(&0x02014b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&dos_time.to_le_bytes());
        central.extend_from_slice(&dos_date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&(n.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(n);
    }
    let c_off = out.len() as u32;
    let c_len = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&c_len.to_le_bytes());
    out.extend_from_slice(&c_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn _export_epub(name: &str, chs: &[(String, String)]) -> Vec<u8> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files.push(("mimetype".to_string(), b"application/epub+zip".to_vec()));
    files.push((
        "META-INF/container.xml".to_string(),
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n  <rootfiles>\n    <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n  </rootfiles>\n</container>\n".to_vec(),
    ));
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut nav_items = String::new();
    for (i, (t, c)) in chs.iter().enumerate() {
        let id = format!("ch{}", i + 1);
        let inner = format!("<h2>{}</h2>\n{}", _export_esc(t), _export_paragraphs(c));
        files.push((
            format!("OEBPS/{}.xhtml", id),
            _export_xhtml_doc(t, &inner).into_bytes(),
        ));
        manifest.push_str(&format!(
            "    <item id=\"{id}\" href=\"{id}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("    <itemref idref=\"{id}\"/>\n"));
        nav_items.push_str(&format!(
            "      <li><a href=\"{id}.xhtml\">{}</a></li>\n",
            _export_esc(t)
        ));
    }
    manifest.push_str("    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n");
    let nav_inner = format!(
        "<nav epub:type=\"toc\" id=\"toc\">\n  <h1>目录</h1>\n  <ol>\n{}  </ol>\n</nav>",
        nav_items
    );
    let nav = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"zh-CN\" xml:lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\" />\n<title>目录</title>\n</head>\n<body>\n{}\n</body>\n</html>\n",
        nav_inner
    );
    files.push(("OEBPS/nav.xhtml".to_string(), nav.into_bytes()));
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"bookid\" xml:lang=\"zh-CN\">\n  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n    <dc:identifier id=\"bookid\">urn:uuid:saobing-{id}</dc:identifier>\n    <dc:title>{title}</dc:title>\n    <dc:language>zh-CN</dc:language>\n  </metadata>\n  <manifest>\n{manifest}  </manifest>\n  <spine>\n{spine}  </spine>\n</package>\n",
        id = _crc32(name.as_bytes()),
        title = _export_esc(name),
        manifest = manifest,
        spine = spine
    );
    files.push(("OEBPS/content.opf".to_string(), opf.into_bytes()));
    _zip_store(&files)
}

/// 带格式的导出：fmt = txt | md | html | epub；split = 按章拆分（txt/md/html）。
pub fn novel_export_as(name: &str, out_path: &str, format: &str, split: bool) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节，没什么可导出的", name));
    }
    let mut fmt = format.trim().to_lowercase();
    if fmt == "markdown" {
        fmt = "md".to_string();
    }
    if !matches!(fmt.as_str(), "txt" | "md" | "html" | "epub") {
        fmt = "txt".to_string();
    }
    let ext = fmt.clone();
    let mut out_path = expanduser(out_path);
    if out_path.is_empty() {
        return (false, "没给导出路径".to_string());
    }
    let items = _export_chapters(name);
    let chars: usize = items.iter().map(|(t, c)| ch_len(t) + ch_len(c)).sum();
    if split && fmt != "epub" {
        let dir_s = if Path::new(&out_path).is_file()
            || matches!(
                Path::new(&out_path).extension().and_then(|x| x.to_str()),
                Some("txt") | Some("md") | Some("html")
            ) {
            Path::new(&out_path)
                .with_extension("")
                .to_string_lossy()
                .into_owned()
        } else {
            out_path.clone()
        };
        let dir = Path::new(&dir_s);
        if let Err(e) = std::fs::create_dir_all(dir) {
            return (false, format!("建目录失败 {}：{}", dir.display(), e));
        }
        let bad = Regex::new(r#"[\\/:*?"<>|]"#).unwrap();
        let mut n = 0usize;
        for (i, (t, c)) in items.iter().enumerate() {
            let safe: String = bad.replace_all(t, "").chars().take(60).collect();
            let fp = dir.join(format!("{:03}-{}.{}", i + 1, safe.trim(), ext));
            let content = match fmt.as_str() {
                "md" => format!("# {}\n\n{}\n", t, c),
                "html" => _export_chapter_html(t, c),
                _ => format!("{}\n\n{}\n", t, c),
            };
            if let Err(e) = _write(&fp, &content) {
                return (false, format!("写不到 {}：{}", fp.display(), e));
            }
            n += 1;
        }
        act_log(
            "小说工坊",
            &format!(
                "导出《{}》：{} 章 {} 字 → {}（按章拆分 {} 个 .{} 文件）",
                name,
                items.len(),
                chars,
                dir.display(),
                n,
                ext
            ),
        );
        return (
            true,
            format!(
                "《{}》{} 章、正文约 {} 字已按章拆分导出 {} 个 .{} 文件到\n{}",
                name,
                items.len(),
                chars,
                n,
                ext,
                dir.display()
            ),
        );
    }
    if Path::new(&out_path).is_dir() {
        out_path = Path::new(&out_path)
            .join(format!("{}.{}", name, ext))
            .to_string_lossy()
            .into_owned();
    } else if Path::new(&out_path).extension().and_then(|x| x.to_str()) != Some(ext.as_str()) {
        out_path = Path::new(&out_path)
            .with_extension(&ext)
            .to_string_lossy()
            .into_owned();
    }
    if fmt == "epub" {
        let bytes = _export_epub(name, &items);
        if let Err(e) = std::fs::write(&out_path, &bytes) {
            return (false, format!("写不到 {}：{}", out_path, e));
        }
        act_log(
            "小说工坊",
            &format!(
                "导出《{}》：{} 章 {} 字 → {}（EPUB）",
                name,
                items.len(),
                chars,
                out_path
            ),
        );
        return (
            true,
            format!(
                "《{}》{} 章、正文约 {} 字（EPUB）已导出到\n{}",
                name,
                items.len(),
                chars,
                out_path
            ),
        );
    }
    let text = match fmt.as_str() {
        "md" => _export_md(name, &items),
        "html" => _export_html(name, &items),
        _ => _export_txt(name, &items),
    };
    if let Err(e) = _write(Path::new(&out_path), &text) {
        return (false, format!("写不到 {}：{}", out_path, e));
    }
    act_log(
        "小说工坊",
        &format!(
            "导出《{}》：{} 章 {} 字 → {}（{}）",
            name,
            items.len(),
            chars,
            out_path,
            fmt
        ),
    );
    (
        true,
        format!(
            "《{}》{} 章、正文约 {} 字（{}，连书名行合计 {} 字）已导出到\n{}",
            name,
            items.len(),
            chars,
            fmt,
            ch_len(&text),
            out_path
        ),
    )
}
