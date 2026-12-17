//! 旧版 llama-console.py 14192–15173 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use regex::Regex;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版 14185–14189、13463 段；底座没有的本地留一份）

/// 旧版 `NOVEL_STRIP_SYS`：移除非正文那一步只让模型点名、不动手。
const NOVEL_STRIP_SYS: &str =
    "你是一名中文网文编辑，只做一件事：在稿子里认出哪些是夹带的非正文内容。\
你不改正文、不润色、不补写、不翻译、不评价剧情，也不解释你做了什么。";

/// 旧版 `NOVEL_STRIP_MAX_LINES`：只报前 400 段：更长的章分段删，别把提示词撑爆。
const NOVEL_STRIP_MAX_LINES: usize = 400;

/// 旧版 `NOVEL_REQ_DONE`：实现度低于这个数就带着缺陷清单让它自己重写一遍。
const NOVEL_REQ_DONE: f64 = 0.95;

// ---------------------------------------------------------------- 小工具

fn tchars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn tail_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    v[v.len().saturating_sub(n)..].iter().collect()
}

/// 旧版 `nws = lambda s: len(re.sub(r"\s", "", s))`：去掉所有空白后的字数。
fn nws(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

fn ch_len(s: &str) -> usize {
    s.chars().count()
}

/// Python 真值判断（None／False／0／""／[]／{} 为假）。
fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Python 整数取值（数字／数字字符串）。
fn py_int(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        Value::Bool(b) => {
            if *b {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// 旧版 `int(x)`：失败给 None（`except (TypeError, ValueError)` 那条路）。
fn py_int_try(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x.trunc() as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// 旧版 `"%s" % v`：None 印成 "None"，字符串原样，其它按文本。
fn py_disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// 旧版 `str(v)`。
fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        other => other.to_string(),
    }
}

/// 旧版 `v or default` 的文本形式。
fn s_or(v: Option<&Value>, def: &str) -> String {
    match v {
        Some(x) if py_truthy(x) => py_disp(x),
        _ => def.to_string(),
    }
}

/// 旧版 `round(x, d)`。
fn round_n(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

/// 旧版 `"、".join("%s %d 处" % (k, v) for k, v in junk)`。
fn fmt_junk(junk: &[(String, usize)]) -> String {
    junk.iter()
        .map(|(k, v)| format!("{} {} 处", k, v))
        .collect::<Vec<_>>()
        .join("、")
}

/// 旧版 `_chapter_no`：从文件名里 `re.search(r"第\s*(\d+)\s*章", …)` 取章号，取不到给 0。
fn chapter_no_of(path: &Path) -> i64 {
    let base = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    re.captures(&base)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0)
}

/// 旧版 `NOVEL_LOCK_MSG % name`（旧版 11228 段；n12 里那份是私有的，这里照抄一份）。
fn lock_msg(name: &str) -> String {
    format!(
        "《{}》正在被另一路写着。同一本书不能同时写两章：\
两路都从同一份记忆卡出发，出来的两章会各说各话，\
后一次记忆更新还会把前一次覆盖掉。等那边写完再来。",
        name
    )
}

/// 旧版 `_FLAT_CH = re.compile(r"[0-9a-zA-Z\u4e00-\u9fff]")`。
fn is_flat_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(&c)
}

/// 旧版 `hashlib.sha1(...).hexdigest()[:8]`。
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
    let d = sha1(data);
    d.iter().take(4).map(|b| format!("{:02x}", b)).collect::<String>()
}

/// 旧版 `re.findall(r"【原】\s*(.*?)\s*【改】\s*(.*?)(?=\n\s*【原】|\Z)", text, re.S)`：
/// Rust regex 没有回溯/lookahead，手写等价的顺序扫描。
fn parse_rewrites(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut pos = 0usize;
    while pos <= text.len() {
        let Some(rel) = text[pos..].find("【原】") else {
            break;
        };
        let after_o = pos + rel + "【原】".len();
        let rest = &text[after_o..];
        let trimmed = rest.trim_start();
        let lead = rest.len() - trimmed.len();
        let Some(rel2) = trimmed.find("【改】") else {
            break;
        };
        let o_raw = &trimmed[..rel2];
        let o = o_raw.trim().to_string();
        let g_start = after_o + lead + rel2 + "【改】".len();
        let rest2 = &text[g_start..];
        // 找下一个 `\n\s*【原】`，找不到就到文末
        let mut end = text.len();
        for (i, ch) in rest2.char_indices() {
            if ch == '\n' {
                let after = &rest2[i + 1..];
                if after.trim_start().starts_with("【原】") {
                    end = g_start + i;
                    break;
                }
            }
        }
        let g = rest2[..end - g_start].trim().to_string();
        out.push((o, g));
        if end <= pos {
            break;
        }
        pos = end;
    }
    out
}

/// 旧版 `re.split(r"(?<=[。！？…”])", blk)`：Rust regex 不支持 lookbehind，手写切分。
fn split_after_stops(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        if matches!(ch, '。' | '！' | '？' | '…' | '”') {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

// ---------------------------------------------------------------- 14211 novel_clean_junk

/// 旧版 `novel_clean_junk`：让模型点名，程序动手删。返回 (有没有改动, 清理后的全文, 给人看的那段报告)。
/// 两道锁：① 它得抄出那段开头的原话（程序逐字对上才删，对不上就丢弃这条指认）；
/// ② 一次都不许多删——所以只删它明确指认的整段，绝不"顺手"扩删相邻段。
pub fn novel_clean_junk(
    name: &str,
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String, String) {
    let old = _read(path);
    let lines: Vec<String> = old.split('\n').map(|s| s.to_string()).collect();
    let mut shown: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter(|(_, ln)| !ln.trim().is_empty())
        .map(|(i, ln)| (i, ln.clone()))
        .collect();
    if shown.is_empty() {
        return (false, old, "这一章是空的，没什么可清理。".to_string());
    }
    if shown.len() > NOVEL_STRIP_MAX_LINES {
        shown.truncate(NOVEL_STRIP_MAX_LINES);
    }
    let listing = shown
        .iter()
        .map(|(i, ln)| format!("{}|{}", i + 1, ln))
        .collect::<Vec<_>>()
        .join("\n");
    progress(
        &format!(
            "第一步：让模型点名这一章里夹的非正文（共 {} 段）…",
            shown.len()
        ),
        0.15,
    );
    let prompt = format!(
        "下面是《{}》第 {} 章，每段前面标了「段号|」。这一章里可能夹着非正文内容：\
作者的话、求票求收藏、首发站点和网址、下一章预告、后续剧情安排、本章完、\
广告、译者注、成排的分隔线、跟这个故事无关的说明。\n\n\
你的任务只是指认，不是改写。程序会照你指认的段号去删，\
所以一个都不许多指——正文里被你点到的段会被真的删掉。\n\n\
两种指认写法：\n\
A 整段都是非正文：{{\"no\":段号,\"start\":\"这一段开头的 8～14 个字，照抄\"}}\n\
B 正文那段的尾巴上粘着一截非正文：{{\"no\":段号,\
\"cut\":\"从这一截开头的那几个字，照抄\"}}（程序把它和后面的都删掉）\n\n\
{}\n\n\
只输出一个 JSON 数组，元素按上面的写法，没有要删的就输出 []。\
不要输出正文，不要解释，不要用省略号，只用简体中文。",
        name,
        chapter_no_of(path),
        listing
    );
    let mt = budget(1600).min(MAX_OUT);
    let r = match chat_auto(&prompt, NOVEL_STRIP_SYS, mt, 0.2) {
        Ok(c) => c,
        Err(e) => {
            return (
                false,
                old,
                format!(
                    "点名这一步没跑成（RuntimeError: {}），这一章一个字没动。",
                    e
                ),
            )
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            old,
            format!(
                "模型在点名这一步没交出指认（finish={}，正文空），这一章一个字没动。",
                r.finish
            ),
        );
    }
    let items = cast_mod::json_objs(&r.text);
    if items.is_empty() {
        let junk = junk_hits(&old);
        let tail = if !junk.is_empty() {
            format!(
                "，但程序还是查到了残留：{}（它没点出来，程序不自动删）",
                fmt_junk(&junk)
            )
        } else {
            "，程序复核也干净".to_string()
        };
        return (false, old, format!("模型说这一章没夹非正文{}。", tail));
    }
    let mut kept_paras: HashMap<i64, String> = HashMap::new();
    for (i, _) in &shown {
        kept_paras.insert(*i as i64 + 1, lines[*i].clone());
    }
    let mut drop_set: HashSet<i64> = HashSet::new();
    let mut tails: HashMap<i64, i64> = HashMap::new();
    let mut wrong: usize = 0;
    let mut unconfirmed: usize = 0;
    for it in &items {
        let Some(no) = it.get("no").and_then(py_int_try) else {
            wrong += 1;
            continue;
        };
        let Some(line) = kept_paras.get(&no).cloned() else {
            wrong += 1;
            continue;
        };
        let cut_v = it.get("cut");
        if cut_v.map(py_truthy).unwrap_or(false) {
            let cut_s = py_str(cut_v.unwrap());
            let frag = _style_norm(&cut_s);
            if !frag.is_empty() && _style_norm(&line).contains(&frag) {
                let pos = _cut_pos(&line, &cut_s);
                // 第三道锁：模型点的这一截里得真有非正文特征（网址、求票、本章完…），
                // 否则不删。模型完全可能把正文那句当成"作者的话"点上来，
                // 只按它的指认删就是毁原稿——这一条是作者实测出来的要求。
                if pos == 0 {
                    // 实测（qwen3.8-9b）：模型把整段的非正文也用 cut 报上来，
                    // 那一截正好在段首。这时按整段删，别当成"对不上"丢掉。
                    if !junk_hits(&line).is_empty() {
                        drop_set.insert(no);
                    } else {
                        unconfirmed += 1;
                    }
                } else if pos > 0 {
                    let tail_s: String = line.chars().skip(pos as usize).collect();
                    if !junk_hits(&tail_s).is_empty() {
                        tails.insert(no, pos);
                    } else {
                        unconfirmed += 1;
                    }
                } else {
                    unconfirmed += 1;
                }
            } else {
                wrong += 1;
            }
            continue;
        }
        let start_s = match it.get("start") {
            Some(v) if py_truthy(v) => py_str(v),
            _ => String::new(),
        };
        let head = _style_norm(&start_s);
        if !head.is_empty() && _style_norm(&line).contains(&head) {
            if !junk_hits(&line).is_empty() {
                drop_set.insert(no);
            } else {
                unconfirmed += 1;
            }
        } else {
            wrong += 1;
        }
    }
    let mut targets: Vec<i64> = drop_set
        .iter()
        .copied()
        .chain(tails.keys().copied())
        .collect();
    targets.sort_unstable();
    targets.dedup();
    if targets.is_empty() {
        let parts: Vec<String> = [
            if wrong > 0 {
                format!("{} 处对不上原话或段号不存在", wrong)
            } else {
                String::new()
            },
            if unconfirmed > 0 {
                format!(
                    "{} 处指认的那一段里没有非正文特征（可能是正文），程序不敢删",
                    unconfirmed
                )
            } else {
                String::new()
            },
        ]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
        let joined = if parts.is_empty() {
            "没有有效指认".to_string()
        } else {
            parts.join("、")
        };
        return (
            false,
            old,
            format!(
                "模型点名 {} 处，程序一条都没删：{}。这一章一个字没动。",
                items.len(),
                joined
            ),
        );
    }
    let mut out: Vec<String> = Vec::new();
    let mut cut_chars: usize = 0;
    for (i, ln0) in lines.iter().enumerate() {
        let no = (i + 1) as i64;
        if drop_set.contains(&no) {
            cut_chars += nws(ln0);
            continue;
        }
        let mut ln = ln0.clone();
        if let Some(&pos) = tails.get(&no) {
            let pos = pos as usize;
            let tail_part: String = ln.chars().skip(pos).collect();
            cut_chars += nws(&tail_part);
            let head_part: String = ln.chars().take(pos).collect();
            ln = head_part.trim_end().to_string();
            if ln.trim().is_empty() {
                continue;
            }
        }
        out.push(ln);
    }
    let joined = out.join("\n");
    let cleaned = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&joined, "\n\n")
        .into_owned();
    let cleaned = cleaned.trim_matches('\n').to_string();
    let junk = junk_hits(&cleaned);
    let mut rep = format!(
        "删了 {} 段整段、{} 段只砍掉尾巴，共 {} 字（{} 字 → {} 字）",
        drop_set.len(),
        tails.len(),
        cut_chars,
        nws(&old),
        nws(&cleaned)
    );
    if wrong > 0 {
        rep += &format!(
            "；模型另外 {} 处指认对不上原话或段号不存在，程序没删",
            wrong
        );
    }
    if unconfirmed > 0 {
        rep += &format!(
            "；{} 处模型点名了但那段里没有非正文特征，程序判定是正文、没删（不放心就自己看一眼）",
            unconfirmed
        );
    }
    if !junk.is_empty() {
        rep += &format!("；⚠ 清完还残留：{}", fmt_junk(&junk));
    } else {
        rep += "；程序复核干净";
    }
    (true, cleaned, rep)
}

// ---------------------------------------------------------------- 14331 _cut_pos

/// 旧版 `_cut_pos`：把"照抄的那一截"定位回原行里的位置（标点空白差异不影响，只认字面顺序）。
/// 返回的是**字符下标**（与旧版 Python 字符串下标同口径），找不到给 -1。
pub fn _cut_pos(line: &str, frag: &str) -> i64 {
    if let Some(b) = line.find(frag) {
        return line[..b].chars().count() as i64;
    }
    let (nl, idx) = _style_norm_map(line);
    let (nf, _) = _style_norm_map(frag);
    if nf.is_empty() {
        return -1;
    }
    let Some(kb) = nl.find(nf.as_str()) else {
        return -1;
    };
    let k = nl[..kb].chars().count();
    if k < idx.len() {
        let byte_off = idx[k];
        line[..byte_off].chars().count() as i64
    } else {
        -1
    }
}

// ---------------------------------------------------------------- 14341 novel_dedupe_against

/// 旧版 `novel_dedupe_against`：模型续写时爱把前文最后那句再抄一遍。程序机械丢掉重复句，不动 base。
pub fn novel_dedupe_against(cont: &str, base: &str) -> (String, usize) {
    let nb = _style_norm(base);
    let mut keep: Vec<String> = Vec::new();
    let mut dropped: usize = 0;
    let sep = Regex::new(r"\n\s*\n").unwrap();
    for blk in sep.split(cont.trim()) {
        for sent in split_after_stops(blk) {
            if sent.trim().is_empty() {
                continue;
            }
            let ns = _style_norm(&sent);
            if ns.chars().count() >= 6 && nb.contains(&ns) {
                dropped += nws(&sent);
                continue;
            }
            keep.push(sent);
        }
    }
    (keep.join("").trim().to_string(), dropped)
}

// ---------------------------------------------------------------- 14358 novel_append_chapter

/// 旧版 `novel_append_chapter`：第二步：只让模型写新段落，接在 base 后面由程序拼。
/// 返回 (成功?, 新段落, 报告)。
#[allow(clippy::too_many_arguments)]
pub fn novel_append_chapter(
    name: &str,
    path: &Path,
    note: &str,
    words: u64,
    base: &str,
    progress: &mut dyn FnMut(&str, f64),
    hint: &str,
) -> (bool, String, String) {
    let tail_all = ch_len(base) <= 9000;
    let ctx_blk: String = if tail_all {
        base.to_string()
    } else {
        tail_chars(base, 3000)
    };
    let c = novel_context(name);
    let chap_no = chapter_no_of(path);
    // 这一章的计划也递给模型。以前只有验收环节读它，模型自己不知道要写什么，
    // 结果"照着要求写→被计划判没做到→重问一遍"，白跑一趟（2026-10-29 他发现的方向）。
    let phint = novel_plan_hint(name, chap_no, None);
    // 续写共用同一张分镜表（他 12-04 批的四处共用）。续写这条路本来就不注场景账，
    // 所以这里只在有表时加块——没有分镜时一个字都不多注，行为跟从前一样。
    let sb_no = chap_no;
    let sb = novel_storyboard(name, sb_no, words as i64, false, "");
    let sb_task = novel_plan_task_of(name, sb_no, None);
    let sb_events: Vec<String> = sb_task
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let sb_moods: Vec<String> = sb_task
        .as_ref()
        .and_then(|t| t.get("moods"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let sb_hook: String = sb_task
        .as_ref()
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (sb_blk, _sb_info) = novel_storyboard_block(&sb, &sb_events, &sb_moods, &sb_hook);
    // 前情时间线（他 12-04 批的）。续写这条路没有【上一章全文】块（它续的就是这一章自己），
    // 时间线放在【这一章已有的正文】前面——讲的是这一章之前的章时间怎么走的。
    let tl_blk = novel_timeline_block(name, sb_no, 10);
    let (skill_blk, _skill_info) = novel_skill_block(name, true);
    let mut prompt = String::new();
    prompt.push_str(&skill_blk);
    prompt.push_str(&format!(
        "下面是《{}》第 {} 章已有的正文。作者的要求写在后面，\
你要**只写新增的部分**：程序会把你交回来的这段接在原文后面，\
原文一个字都不经过你的手。\n\n",
        name, chap_no
    ));
    prompt.push_str(&format!("【作者的要求】\n{}\n\n", note.trim()));
    prompt.push_str(&phint);
    prompt.push_str(&sb_blk);
    prompt.push_str(&format!(
        "【人物当前状态】\n{}\n\n",
        c["人物状态"].as_str().unwrap_or("")
    ));
    let plot_clean = plot_no_hook(&plot_no_leads(&plot_no_other(
        c["故事线"].as_str().unwrap_or(""),
    )));
    prompt.push_str(&format!(
        "【故事线】\n{}\n\n",
        if plot_clean.is_empty() {
            "（没有）"
        } else {
            plot_clean.as_str()
        }
    ));
    prompt.push_str(&tl_blk);
    prompt.push_str(&format!(
        "【这一章已有的正文】{}\n{}\n\n",
        if tail_all {
            format!("（全文，{} 字）", nws(base))
        } else {
            "（末尾 3000 字）".to_string()
        },
        ctx_blk
    ));
    prompt.push_str("写作规则：\n");
    prompt.push_str(
        "1. 直接从新的一段落开始写：不要重复上面已经写过的句子，不要写「第N章」标题，\
不要写任何说明、字数统计或道歉。\n",
    );
    prompt.push_str(
        "2. 前文可能断在半句上或没收尾：第一句要接住它（那半句就顺着补完），\
时间、地点、人物动作全部连得上。\n",
    );
    prompt.push_str("3. 只准顺着已有情节往下写，不许改掉已经发生的事，不许另起新支线。\n");
    prompt.push_str(&format!(
        "4. 写 {} 个汉字左右，封顶 {} 字（含标点），到顶就收尾\
（这是硬指标，少于 {} 字算没完成）。\n",
        words,
        (words as f64 * WORDS_SLACK) as u64,
        (words as f64 * 0.7) as u64
    ));
    prompt.push_str("5. 结尾留一个钩子，最后一句要能接下一章。\n");
    prompt.push_str(
        "6. 人物姓名、称呼、性格跟【人物当前状态】一致；不要用「一个字一个省略号」那种写法。\n",
    );
    prompt.push_str("只用简体中文。");
    prompt.push_str(hint);
    let mut budget_tok = (budget(words) + 256)
        .min(MAX_OUT)
        .min(token_cap(words, false));
    let mut r = match chat_prose_auto(&prompt, SYS_PROMPT, budget_tok, 0.85, None) {
        Ok(c) => c,
        Err(e) => return (false, String::new(), e),
    };
    if r.finish == "length" && budget_tok + 1024 <= MAX_OUT {
        progress(
            &format!(
                "续写到 {} token 撞了上限，加大预算重试一次…",
                budget_tok
            ),
            0.55,
        );
        let b2 = (budget_tok + 1024).min(token_cap(words, false));
        let r2 = match chat_prose_auto(&prompt, SYS_PROMPT, b2, 0.85, None) {
            Ok(c) => c,
            Err(e) => return (false, String::new(), e),
        };
        if !r2.text.trim().is_empty() && !r2.think_only {
            let keep_secs = r.secs;
            r = r2;
            r.secs = keep_secs;
            budget_tok += 1024;
        }
    }
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            String::new(),
            format!(
                "模型在续写这一步没交出正文（finish={}，{}），原文一个字没动。",
                r.finish,
                if r.think_only {
                    "预算全花在思考上"
                } else {
                    "正文空"
                }
            ),
        );
    }
    let mut cont = fix_title(r.text.trim());
    let re_chap = Regex::new(r"^第\s*\d+\s*章[^\n]*\n+").unwrap();
    cont = re_chap.replacen(&cont, 1, "").trim().to_string();
    let trunc = r.finish == "length";
    if trunc {
        let re_end = Regex::new(r"[。！？\n]").unwrap();
        if let Some(m) = re_end.find_iter(&cont).last() {
            let end = m.end();
            cont = cont[..end].trim_end().to_string();
        } else {
            cont = String::new();
        }
    }
    let (cont2, cutn) = cut_loop(&cont, SELF_GRAM);
    cont = cont2;
    let (cont3, dropped) = novel_dedupe_against(&cont, base);
    cont = cont3;
    let got = nws(&cont) as u64;
    let rep = format!(
        "新写 {} 字{}{}{}，用时 {:.0} 秒",
        got,
        if trunc {
            "（补写那一轮撞了 token 上限，断句退到最近的句末）"
        } else {
            ""
        },
        if cutn > 0 {
            format!("，砍掉原地复读 {} 字", cutn)
        } else {
            String::new()
        },
        if dropped > 0 {
            format!("，丢掉 {} 字是抄前文的", dropped)
        } else {
            String::new()
        },
        r.secs
    );
    if got < (words as f64 * 0.5) as u64 {
        return (
            false,
            String::new(),
            format!(
                "模型只新写了 {} 字，离你要的 {} 字差太多（{}）。\
原文一个字没动，把要求里要补的场面点名写出来再试一次。",
                got, words, rep
            ),
        );
    }
    (true, cont, rep)
}

// ---------------------------------------------------------------- 14439 novel_clean_then_append

/// 旧版 `novel_clean_then_append`：勾了「移除非正文内容」走这条路：两步，中间不重抄原文，改完不动记忆卡。
/// 记忆卡只在真的续写出了新内容、且改的是最后一章时按新版重算——
/// 清理那一轮不算：删掉的是求票和广告，故事没变，重算四张卡纯属白烧一次模型。
#[allow(clippy::too_many_arguments)]
pub fn novel_clean_then_append(
    name: &str,
    path: &Path,
    note: &str,
    words: u64,
    progress: &mut dyn FnMut(&str, f64),
    strip: bool,
) -> (bool, String) {
    let _guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(msg) => {
            act_log("小说工坊", &format!("✗ {}", msg));
            return (false, msg);
        }
    };
    if !path.exists() {
        return (false, "没有这个章节文件".to_string());
    }
    let old = _read(path);
    let old_words = nws(&old);
    let n: i64 = {
        let x = chapter_no_of(path);
        if x != 0 {
            x
        } else {
            novel_context(name)["next_no"].as_i64().unwrap_or(1) - 1
        }
    };
    let mut note = note.trim().to_string();
    let mut srep = String::new();
    let mut base = old.clone();
    if strip {
        let (_changed, base_new, srep_new) = novel_clean_junk(name, path, &mut *progress);
        base = base_new;
        srep = srep_new;
        progress(&format!("第一步清理：{}", srep), 0.4);
    }
    let mut body = base.clone();
    let mut arep = String::new();
    let mut words = words;
    let appending = !note.is_empty() || words > 0;
    if appending {
        if words == 0 {
            words = MIN_WORDS;
        }
        progress(
            &format!("第二步：只写新段落，目标约 {} 字…", words),
            0.5,
        );
        let (ok, cont, arep_new) =
            novel_append_chapter(name, path, &note, words, &base, &mut *progress, "");
        arep = arep_new;
        if !ok {
            if strip && base != old {
                _novel_write_cleaned(
                    name,
                    path,
                    &old,
                    &base,
                    n,
                    &srep,
                    &mut *progress,
                );
                return (
                    false,
                    format!(
                        "{}\n第一步清理已经落了盘：{}\n\
上面那句「原文一个字没动」指的是正文没动、非正文删了；\
改之前的整章原版在 回收站/修改前/。",
                        arep, srep
                    ),
                );
            }
            return (false, arep);
        }
        body = format!("{}\n\n{}", base.trim_end(), cont);
        if !_style_norm(&body).contains(&_style_norm(&base)) {
            return (
                false,
                "内部检查没过：拼回来的正文里找不到原来的整段，这一章一个字没写。".to_string(),
            );
        }
    }
    let mut got_words = nws(&body);
    if body == old {
        return (
            false,
            format!(
                "清理和续写都没找到要动的地方，这一章一个字没动。（{}{}）",
                srep, arep
            ),
        );
    }
    let pl = novel_plan(name);
    let plan_plan = pl["plan"].as_str().unwrap_or("").to_string();
    let (items, cut, cut_why) = novel_req_set(name, &note, &plan_plan, n);
    let (mut audit, mut asecs): (Vec<Value>, f64) = if items.is_empty() {
        (Vec::new(), 0.0)
    } else {
        novel_req_audit(&items, &body)
    };
    let mut hard = novel_req_hard(&audit);
    let (mut score, mut ok_n, mut tot_n) = novel_req_score(&audit);
    let gaps = novel_req_gaps(&audit);
    let mut redo: i64 = 0;
    // 跟写下一章、改这一章走同一道闸：实现度没到 NOVEL_REQ_DONE 就带着缺陷清单
    // 让模型再写一遍新段落。这里不用递归整个函数——清理是程序干的，重跑一遍白烧一次。
    if !gaps.is_empty() && score < NOVEL_REQ_DONE {
        progress(
            &format!(
                "验收：{} 条里真写到的只有 {} 条（实现度 {:.0}%，要求 ≥95%），\
带着清单重写续写的那段…",
                tot_n,
                ok_n,
                score * 100.0
            ),
            0.65,
        );
        let (ok2, cont2, rep2) =
            novel_append_chapter(name, path, &note, words, &base, &mut *progress, &gaps);
        if ok2
            && _style_norm(&format!("{}\n\n{}", base.trim_end(), cont2))
                .contains(&_style_norm(&base))
        {
            redo = 1;
            body = format!("{}\n\n{}", base.trim_end(), cont2);
            arep = rep2;
            got_words = nws(&body);
            if !items.is_empty() {
                let (a2, s2) = novel_req_audit(&items, &body);
                audit = a2;
                asecs += s2;
            }
            hard = novel_req_hard(&audit);
            let (s3, o3, t3) = novel_req_score(&audit);
            score = s3;
            ok_n = o3;
            tot_n = t3;
        }
    }
    if !hard.is_empty() {
        let parts = hard
            .iter()
            .map(|d| {
                format!(
                    "{}（{}）",
                    tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                    tchars(d.get("why").and_then(|v| v.as_str()).unwrap_or(""), 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        return (
            false,
            format!(
                "验收：你点名的这几条，重写一遍之后新写的部分里根本没写：{}\n\
这一章没有改动（清理后的版本也没落盘，原文还是原样）。\n\
把这几条单独写清「要发生什么场面」再来一次。",
                parts
            ),
        );
    }
    let bak_dir = _novel_dir(name).join("回收站").join("修改前");
    let _ = std::fs::create_dir_all(&bak_dir);
    let base_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bak = _novel_ch_bak(&bak_dir, &base_name);
    let _ = _write(&bak, &format!("{}\n", old));
    let _ = _write(path, &format!("{}\n", body));
    let junk = junk_hits(&body);
    let mut meta = novel_meta(name);
    if !meta.is_object() {
        meta = json!({});
    }
    let act_txt = if strip && appending {
        "清理+续写"
    } else if appending {
        "续写"
    } else {
        "清理"
    };
    let req_plan_n = items
        .iter()
        .filter(|d| d.get("src").and_then(|v| v.as_str()) == Some("计划"))
        .count();
    let req_ok_n = audit
        .iter()
        .filter(|d| !d.get("bad").map(py_truthy).unwrap_or(false))
        .count();
    let entry = json!({
        "no": n,
        "file": base_name,
        "chars": got_words,
        "was": old_words,
        "target": words,
        "act": act_txt,
        "strip": tchars(&srep, 120),
        "append": tchars(&arep, 120),
        "note": tchars(&note, 120),
        "secs": asecs,
        "req": items.len(),
        "req_plan": req_plan_n,
        "req_cut": cut.len(),
        "req_ok": req_ok_n,
        "req_hard": hard.len(),
        "req_score": round_n(score, 3),
        "redo": redo,
        "junk": junk.len(),
        "ts": now_ts()
    });
    if let Some(obj) = meta.as_object_mut() {
        let e = obj
            .entry("revised".to_string())
            .or_insert_with(|| json!([]));
        if !e.is_array() {
            *e = json!([]);
        }
        e.as_array_mut().unwrap().push(entry);
    }
    let _ = _novel_save_meta(name, &meta);
    let chs = novel_chapters(name);
    let mut mem =
        "\n记忆卡没动：清理掉的只是求票、广告这类非正文，剧情没变，用不着重算。".to_string();
    if appending {
        if !chs.is_empty() && chs.last().map(|p| p.as_path()) == Some(path) {
            progress("正在按新版重算记忆卡…", 0.9);
            let (okm, mmsg) = novel_update_memory(name, path, &mut *progress);
            mem = if okm {
                format!("\n记忆卡已按新版重算：{}", mmsg)
            } else {
                format!(
                    "\n⚠ 章节写好了，但记忆卡没能重算（{}）。点一次「只更新记忆」补上。",
                    mmsg
                )
            };
        } else {
            mem = "\n改的是中间的章节：记忆卡还是按旧版记的，程序不能拿中间一章重算全书记忆。\
要让记忆对上就用「重压记忆」把这本书从头过一遍。"
                .to_string();
        }
    }
    let mut warn = String::new();
    if redo > 0 && score >= NOVEL_REQ_DONE {
        warn += &format!(
            "\n✓ 第一遍验收有没写够的，带着清单重写那一段之后全补上了（实现度 {:.0}%）。",
            score * 100.0
        );
    } else if tot_n > 0 && score < NOVEL_REQ_DONE {
        let parts = audit
            .iter()
            .filter(|d| d.get("bad").map(py_truthy).unwrap_or(false))
            .map(|d| {
                let why = {
                    let w = d.get("why");
                    if w.map(py_truthy).unwrap_or(false) {
                        py_str(w.unwrap())
                    } else {
                        match d.get("verdict") {
                            Some(v) if py_truthy(v) => py_str(v),
                            _ => String::new(),
                        }
                    }
                };
                format!(
                    "{}（{}）",
                    tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                    tchars(&why, 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        warn += &format!(
            "\n⚠ 实现度 {:.0}%（{}／{} 条），没到 95%，差在：{}\n\
已经带清单重写了一遍还差这些。这次照常保存（没有\
「影子都没有」的硬缺口，那种上面直接不落盘退回去了）；再点一次这一步，\
把这几条原样贴进要求框，比一次要它全补上管用。",
            score * 100.0,
            ok_n,
            tot_n,
            parts
        );
    }
    let softw = novel_req_soft(&audit);
    if !softw.is_empty() {
        warn += &format!(
            "\n△ 这几条验收模型判没做到／写得不够，可这条要求的字样还在稿子里\
（不是影子都没有），只提醒不拦：{}",
            novel_req_soft_txt(&softw)
        );
    }
    if !junk.is_empty() {
        warn += &format!(
            "\n⚠ 非正文还有残留：{}。程序不自动删——正文里真出现这些字样时\
自动删就是毁原文。再点一次这一步，或手动删掉那几行。",
            fmt_junk(&junk)
        );
    }
    warn += &novel_req_report(&audit, asecs);
    warn += &cut_why;
    let (b_jd, _jd, _ji) = jargon_strip(&body);
    body = b_jd;
    if _jd > 0 || _ji > 0 {
        if _jd > 0 {
            warn += &format!(
                "\n删了 {} 行漏进正文的分镜备注词（直接接／紧接着）",
                _jd
            );
        }
        if _ji > 0 {
            warn += &format!(
                "\n⚠ 正文里有 {} 处像分镜备注的字眼（依据：／转场：），没动请目检",
                _ji
            );
        }
    }
    let port_opt = {
        let p = cur_port();
        if p == 0 {
            None
        } else {
            Some(p)
        }
    };
    let (b_pf, _pf, _pb) = punct_fix(&body, port_opt);
    body = b_pf;
    if _pf > 0 {
        warn += &format!("\n补了 {} 段漏掉的标点（只加标点，字没动）", _pf);
    }
    if !_pb.is_empty() {
        warn += &format!(
            "\n⚠ 有 {} 段一个标点都没有、补标点那趟核不过，原样留着请目检：{}",
            _pb.len(),
            _pb.iter().take(2).cloned().collect::<Vec<_>>().join("、")
        );
    }
    warn += &novel_break_note(name, n, &body, None, None, None, None);
    (
        true,
        format!(
            "第 {} 章两步跑完：{} 字 → {} 字\n\
第一步（清理，程序删）：{}\n\
第二步（续写，程序拼接）：{}\n\
原文保证：清理后的 {} 字原样在里面，模型只交了新段落，没碰过原文。\n\
{}{}\n改之前的整章原版留在 {}",
            n,
            old_words,
            got_words,
            srep,
            arep,
            nws(&base),
            mem,
            warn,
            bak.display()
        ),
    )
}

// ---------------------------------------------------------------- 14592 _novel_ch_bak

/// 旧版 `_novel_ch_bak`：改前的整章原版存在哪儿。同一秒连着跑两次也不盖掉上一份——
/// 这份留底是他"改坏了能还原"唯一的底，丢了就真没了。
pub fn _novel_ch_bak(bak_dir: &Path, fn_: &str) -> PathBuf {
    let stem = if fn_.ends_with(".md") {
        &fn_[..fn_.len() - 3]
    } else {
        fn_
    };
    let ts = stamp_short();
    let mut bak = bak_dir.join(format!("{}.{}.md", stem, ts));
    let mut k = 2;
    while bak.exists() {
        bak = bak_dir.join(format!("{}.{}-{}.md", stem, ts, k));
        k += 1;
    }
    bak
}

// ---------------------------------------------------------------- 14604 _novel_write_cleaned

/// 旧版 `_novel_write_cleaned`：清理成功但续写失败时，至少把清理的结果落盘（旧版留回收站），别白烧一次模型。
pub fn _novel_write_cleaned(
    name: &str,
    path: &Path,
    old: &str,
    base: &str,
    n: i64,
    srep: &str,
    _progress: &mut dyn FnMut(&str, f64),
) -> bool {
    let bak_dir = _novel_dir(name).join("回收站").join("修改前");
    let _ = std::fs::create_dir_all(&bak_dir);
    let base_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bak = _novel_ch_bak(&bak_dir, &base_name);
    let _ = _write(&bak, &format!("{}\n", old));
    let _ = _write(path, &format!("{}\n", base));
    act_log(
        "小说工坊",
        &format!(
            "✔ 第 {} 章只落了清理结果（{}），续写没成功，原文一字未改；原版在 {}",
            n,
            srep,
            bak.display()
        ),
    );
    true
}

// ---------------------------------------------------------------- 14616 novel_supplement_trigger

/// 旧版 `novel_supplement_trigger`：（12-05 新口径）这一章该不该走「补写」？→ (该不该, 为什么)。
/// 他的原话："如果我是补写，那么必然是已有的章节，我要补写必然是章节描述修改了，
/// 场景什么的可能有增加……补写是必然要拆出来新增的场景和时间线，在原文后面用
/// 同样的文笔补写。" 所以只有两种扳机：
/// ① 他改了这一章的任务单——分镜文件里存的任务单指纹 ≠ 当前大纲里这一行的指纹；
/// ② 要求框里字面写了「补写／往下续／加场景」。
/// 纯粹"字数不够"不再是补写的理由（那是「写下一章」流程里整章润色的事）。
pub fn novel_supplement_trigger(name: &str, n: i64, note: &str) -> (bool, String) {
    let row = _novel_storyboard_row_text(name, n, None);
    let mut old_fp = String::new();
    let mut kind = String::new();
    if !row.is_empty() {
        let (_sec, fp, kd) = _novel_storyboard_load(name, n);
        old_fp = fp;
        kind = kd;
    }
    let fp_now = if !row.is_empty() {
        sha1_hex8(row.as_bytes())
    } else {
        String::new()
    };
    if !old_fp.is_empty() && kind == "task" && !fp_now.is_empty() && old_fp != fp_now {
        return (
            true,
            format!("任务单改了（分镜指纹 {} ≠ 现在 {}）", old_fp, fp_now),
        );
    }
    if Regex::new(r"补写|往下续|加场景").unwrap().is_match(note) {
        return (true, "要求里点名要补写".to_string());
    }
    (false, "任务单没变、要求里也没说要补写：没动".to_string())
}

// ---------------------------------------------------------------- 14636 _novel_storyboard_note_append

/// 旧版 `_novel_storyboard_note_append`：往这一章的分镜关联文件末尾追加一行标记（物表本身一个字不动）。
/// 文件不在（分镜没算出来过）就没什么可标，跳过。
pub fn _novel_storyboard_note_append(name: &str, no: i64, line_txt: &str) {
    let Some(p) = _novel_storyboard_find(name, no) else {
        return;
    };
    let txt = _read(&p).trim_end().to_string();
    if !txt.contains(line_txt.trim()) {
        let _ = _write(&p, &format!("{}\n{}\n", txt, line_txt.trim_end()));
    }
}

// ---------------------------------------------------------------- 14647 novel_revise_chapter

/// 旧版 `novel_revise_chapter`：让模型按一句话指令重写已经写好的某一章。旧版挪进 回收站/修改前/，改坏了能捞回来。
/// words 是界面上那个输入框给的目标字数，0＝没填，按"不许把这一章改短了"算。
/// user_note 只在带清单重写那一趟递归时传进来：那是作者自己写的话，用来判章界闸门该不该拦。
#[allow(clippy::too_many_arguments)]
pub fn novel_revise_chapter(
    name: &str,
    path: &Path,
    note: &str,
    progress: &mut dyn FnMut(&str, f64),
    words: u64,
    hint: &str,
    user_note: Option<&str>,
) -> (bool, String) {
    if !path.exists() {
        return (false, "没有这个章节文件".to_string());
    }
    let old = _read(path);
    let mut note = note.trim().to_string();
    let n: i64 = {
        let x = chapter_no_of(path);
        if x != 0 {
            x
        } else {
            novel_context(name)["next_no"].as_i64().unwrap_or(1) - 1
        }
    };
    let old_words: u64 = nws(&old) as u64;
    let filled = words > 0;
    let (mut words, mut wsrc) = revise_words(&words.to_string(), old_words);
    let chs = novel_chapters(name);
    // 上一章全文（12-04 换掉「上一章结尾」700 字）：改章开头一样要接得住上一章。
    let (prev, prev_note0) = novel_prev_chapter_block(name, n, 8000);
    let mut prev_note = prev_note0;
    if prev_note.is_empty() {
        prev_note = if n <= 1 {
            "上一章全文 0 字（第 1 章）".to_string()
        } else {
            "上一章全文 0 字（上一章的文件不在了）".to_string()
        };
    }
    let c = novel_context(name);
    let (mut act, mut act_block) = revise_act(old_words, words);
    // 只填字数、要求留空也是合法操作："把这一章扩到 4000 字"本身就是一句完整的要求。
    // 这时程序替作者把话说清楚，重点是"除了字数别的都别动"。
    let user_note: String = match user_note {
        None => note.clone(),
        Some(u) => u.trim().to_string(),
    };
    // 要求里写了"文字内容不变／只改点名的几处"：字数框里的数让位——按原字数改，不扩写不缩写。
    // 否则界面默认的 4000 字会压过作者的要求，模型对整章大扩写（12-05 第 18 章就是这样）。
    // 判"锁定档"只看作者自己写的话（user_note）；不带清单重写那一趟程序合成的
    // "只调整字数……保持原样不变"不算——否则只填字数的扩写会被误判成锁定档。
    let targeted = novel_revise_targeted(&user_note);
    if targeted && words != old_words {
        words = old_words;
        wsrc = "要求里说文字不变，按原字数".to_string();
        let (a2, b2) = revise_act(old_words, words);
        act = a2;
        act_block = b2;
    }
    if note.is_empty() {
        if !filled {
            return (false, "要求和目标字数都是空的，什么都没改".to_string());
        }
        if act == "字数基本不变" {
            return (
                false,
                format!(
                    "这一章现在是 {} 字，你填的 {} 字跟它只差 {} 字\
（差 2% 以内算字数不变），要求又是空的，没什么可改的。\
想改就在要求里写清楚改什么，或者把字数填成明显不同的数：\
要缩短填 {} 以下，要加长填 {} 以上",
                    old_words,
                    words,
                    (old_words as i64 - words as i64).abs(),
                    (old_words as f64 * 0.98) as u64,
                    (old_words as f64 * 1.02) as u64 + 1
                ),
            );
        }
        note = format!(
            "只调整字数，别的都不要动：把这一章{}到 {} 字左右\
（封顶 {} 字，含标点，到顶就收尾）。\
剧情、已经发生的事和它们的先后顺序、出场人物、结尾那个钩子，\
一律保持原样不变。",
            act,
            words,
            (words as f64 * WORDS_SLACK) as u64
        );
    }
    let m1 = (((words as f64 * TOKENS_PER_CHAR) / 67.0) / 60.0) as u64;
    let m1 = m1.max(1);
    let m2 = ((((words as f64 * TOKENS_PER_CHAR) / 45.0) / 60.0) as u64 + 1).max(2);
    progress(
        &format!(
            "正在{}第 {} 章（{} 字 → {} 字，约 {}～{} 分钟）…",
            act, n, old_words, words, m1, m2
        ),
        0.2,
    );
    let phint = novel_plan_hint(name, n, None);
    // 改章同样走新口径取素材：拆类目→首标签→随机抽；默认不按人物表筛。
    let genre0 = novel_meta(name)
        .get("genre")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let pick = style_pick_for_chapter(
        cur_port() != 0,
        &phint,
        &note,
        c["人物状态"].as_str().unwrap_or(""),
        30,
        200,
        None,
        None,
        None,
        Some(name),
        &genre0,
    );
    let ref_block = pick
        .get("block")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let refs: Vec<Value> = pick
        .get("picked")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    act_log(
        "小说工坊",
        &format!(
            "‖ 文笔参考（改第 {} 章）：{}",
            n,
            pick.get("report").and_then(|v| v.as_str()).unwrap_or("")
        ),
    );
    // 改章也要锁人物：按作者要求／这一章的计划／人物状态／上一章全文／这一章旧文认人，
    // 旧文权重最低——只在别的来源都没提到时才靠它认。
    let (cast_block, cast_info) = novel_cast_block(
        name,
        &note,
        &phint,
        c["人物状态"].as_str().unwrap_or(""),
        &prev,
        &old,
    );
    if !cast_block.is_empty() {
        let people_n = cast_info
            .get("people")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        act_log(
            "小说工坊",
            &format!(
                "‖ 人物关系表（改章）：注入 {} 人 / {} 条关系（{}）",
                people_n,
                py_disp(&cast_info["edges"]),
                cast_info.get("why").and_then(|v| v.as_str()).unwrap_or("")
            ),
        );
    } else {
        act_log(
            "小说工坊",
            &format!(
                "‖ 人物关系表（改章）：这次没注——{}",
                cast_info.get("why").and_then(|v| v.as_str()).unwrap_or("")
            ),
        );
    }
    let (skill_blk, skill_info) = novel_skill_block(name, true);
    let task_now = novel_plan_task_of(name, n, None);
    // 12-05 新口径「补写」的扳机——必须在 novel_storyboard 之前判：那一步发现指纹变了
    // 会按新任务单重算并把新指纹写回分镜文件，之后再读就永远是"没改过"了。
    let (mut bw, bw_why0) = novel_supplement_trigger(name, n, &note);
    let mut bw_why = bw_why0;
    if targeted && bw {
        // "只改点名的几处、文字不变"不是补写：任务单指纹变了也不往原文后面接新场景
        bw = false;
        bw_why = "要求里说文字不变，不算补写（那是一次定点修改）".to_string();
    }
    // 改章共用同一张分镜表：有表就替代场景账块（他 12-04 批的四处共用）
    let sb = novel_storyboard(name, n, words as i64, false, "");
    let task_events: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_moods: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("moods"))
        .and_then(|m| m.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_hook: String = task_now
        .as_ref()
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (sb_blk, sb_info) = novel_storyboard_block(&sb, &task_events, &task_moods, &task_hook);
    let tl_blk = novel_timeline_block(name, n, 10); // 前情时间线：挨着【上一章全文】注入
    let tl_n = Regex::new(r"(?m)^第\d+章｜")
        .unwrap()
        .find_iter(&tl_blk)
        .count();
    let (scene_blk0, scene_info0) = novel_scene_block(name, n, task_now.as_ref(), &c);
    let mut scene_info = scene_info0;
    let mut scene_blk = scene_blk0;
    if !sb_blk.is_empty() {
        if let Some(obj) = scene_info.as_object_mut() {
            obj.insert("scenes".to_string(), sb_info["scenes"].clone());
            obj.insert("sb".to_string(), sb.clone());
        }
        scene_blk = sb_blk.clone();
    }
    let hook_last = novel_hook_last_line(task_now.as_ref());
    let (ck_line, _ck_empty) = novel_ctx_checklist(
        &c,
        Some(&skill_info),
        task_now.as_ref(),
        refs.len() as i64,
        Some(&cast_info),
        &prev,
        &prev_note,
        Some(&sb),
        Some(tl_n as i64),
    );
    act_log(
        "小说工坊",
        &format!(
            "‖ 写前清单（改第 {} 章）：{}；场景账 {}场／位置 {}人／钩子「{}」",
            n,
            ck_line,
            py_disp(&scene_info["scenes"]),
            py_disp(&scene_info["people"]),
            {
                let h = scene_info.get("hook").and_then(|v| v.as_str()).unwrap_or("");
                if h.is_empty() {
                    "没排"
                } else {
                    h
                }
            }
        ),
    );
    let mut secs: f64 = 0.0;
    let mut cutn: usize = 0;
    let mut grew: u64 = 0;
    let mut endcut: usize = 0;
    let top_trunc: bool = false;
    let mut worst0: usize = 0;
    let mut new_rows: Vec<(usize, Value)> = Vec::new();
    // 只填字数时 note 是程序替他写的（里头就有"结尾"二字），拿它判会把最该拦的
    // 那一档放过去，所以章界闸认 user_note。
    let end_guard = novel_end_guarded(&user_note);
    let anchors = novel_end_anchor(&old, 3);
    let mut got: u64 = 0;
    let mut r_finish = String::new();
    let mut body: String = String::new();
    if bw {
        // ── 12-05 新口径「补写」（他的原话："补写是必然要拆出来新增的场景和时间线，
        // 在原文后面用同样的文笔补写"）：原文一个字不动照抄，把新增的场景和时间线
        // 拆出来（新分镜里事件词在原文里定位不到的场＝新增场），按同样的文笔接在
        // 原文后面。是他点名加的，结尾往后移是预期——章界闸对补写不拦。
        let rows_all: Vec<Value> = sb
            .get("rows")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let events_all: Vec<String> = rows_all
            .iter()
            .map(|r| r.get("event").and_then(|v| v.as_str()).unwrap_or("").to_string())
            .collect();
        let spans = if !rows_all.is_empty() {
            novel_scene_spans(&old, &events_all)
        } else {
            Vec::new()
        };
        new_rows = rows_all
            .iter()
            .zip(spans.iter())
            .enumerate()
            .filter_map(|(idx, (r, sp))| {
                let ev = r.get("event").and_then(|v| v.as_str()).unwrap_or("");
                if sp.is_none() && !ev.trim().is_empty() {
                    Some((idx + 1, r.clone()))
                } else {
                    None
                }
            })
            .collect();
        if new_rows.is_empty() {
            return (
                false,
                format!(
                    "第 {} 章没认出新增的场景（{}）：没动。真要加场景，\
把这一章的任务单改成带新事件的一行，或在要求里写明\
新场景发生什么，再点一次「让模型改…」。",
                    n,
                    if rows_all.is_empty() {
                        "分镜没算出来，拆不出新增场"
                    } else {
                        "任务单里的每一场在原文里都定位得到，没有新增场"
                    }
                ),
            );
        }
        let sum_w: i64 = new_rows
            .iter()
            .map(|(_i, r)| r.get("words").map(py_int).unwrap_or(0))
            .sum();
        let diff = words as i64 - old_words as i64;
        let bw_words: i64 = 300.max(if sum_w != 0 { sum_w } else { diff });
        progress(
            &format!(
                "第 {} 章补写（{}）：认出新增 {} 场，正在接在原文后面写…",
                n,
                bw_why,
                new_rows.len()
            ),
            0.45,
        );
        let nr = new_rows.len() as i64;
        let scene_lines = new_rows
            .iter()
            .map(|(i, r)| {
                let who_join = r
                    .get("who")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str())
                            .collect::<Vec<_>>()
                            .join("、")
                    })
                    .unwrap_or_default();
                let who_txt = if who_join.is_empty() {
                    "（没写）".to_string()
                } else {
                    who_join
                };
                let wv = r.get("words");
                let wnum = if wv.map(py_truthy).unwrap_or(false) {
                    py_int(wv.unwrap())
                } else {
                    200.max(bw_words / nr.max(1))
                };
                let emo = r
                    .get("emotions")
                    .and_then(|v| v.as_str())
                    .filter(|x| !x.trim().is_empty())
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| format!("{}→{}", s_or(r.get("mood_owner"), "看不出来"), s_or(r.get("mood_how"), "")));
                format!(
                    "第{}场｜时间：{}｜地点：{}｜在场：{}｜{}｜转场：{}｜约 {} 字",
                    i,
                    s_or(r.get("time"), "紧接着"),
                    s_or(r.get("place"), "（没定）"),
                    who_txt,
                    emo,
                    s_or(r.get("transition"), "直接接"),
                    wnum
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut prompt = String::new();
        prompt.push_str(&format!(
            "下面是《{}》第 {} 章已经写好的正文（{} 字），\
和这一章新加出来的分镜场次。\n\n",
            name, n, old_words
        ));
        prompt.push_str(&phint);
        prompt.push_str(&sb_blk);
        prompt.push_str(&format!("【这一章的原文——先一字不动照抄】\n{}\n\n", old));
        prompt.push_str(&format!(
            "【要新增的场景（只写这些，别的一个字都不加）】\n{}\n",
            scene_lines
        ));
        prompt.push_str(
            "（表里的「紧接着／直接接／看不出来」是备注字眼，一个都不许写进正文；\
转场写「直接接」＝不写过场话直接进事件。）\n\n",
        );
        prompt.push_str(&format!(
            "【文笔尺子——新增的部分照这个笔感写】\n{}\n\n",
            tail_chars(&old, 1500)
        ));
        prompt.push_str(&skill_blk);
        prompt.push_str(&format!(
            "任务：把上面【这一章的原文】从标题行开始**一个字不动**地照抄一遍，\
抄完紧接着原文的最后一句往下，只写【要新增的场景】里列的那几场。\
原文里已经写过的场景一个都不许重写、不许改动、不许换说法；\
新增场景跟原文的衔接、每场之间的转场按分镜里的时间和地点接，\
笔感照【文笔尺子】。最后一场收在句号上，留一个钩子。\
新增部分共写约 {} 字（含标点）。\
从「第{}章」标题行开始输出整章，不要输出任何解释，只用简体中文。",
            bw_words, n
        ));
        // 照抄原文很占额度：按（原文＋新增）算预算，撞上限加大 1024 重试一次。
        let ow_bw = (old_words as i64 + bw_words).max(0) as u64;
        let mut budget_tok = (budget(ow_bw) + 512)
            .min(MAX_OUT)
            .min(token_cap(ow_bw, false));
        let full_prompt = format!("{}{}{}", prompt, hint, hook_last);
        let mut r = match chat_prose_auto(&full_prompt, SYS_PROMPT, budget_tok, 0.85, None) {
            Ok(c) => c,
            Err(e) => return (false, e),
        };
        secs += r.secs;
        if r.finish == "length" && budget_tok + 1024 <= MAX_OUT {
            let b2 = (budget_tok + 1024).min(token_cap(ow_bw, false));
            let r2 = match chat_prose_auto(&full_prompt, SYS_PROMPT, b2, 0.85, None) {
                Ok(c) => c,
                Err(e) => return (false, e),
            };
            secs += r2.secs;
            if !r2.text.trim().is_empty() && !r2.think_only {
                let secs_now = secs;
                r = r2;
                r.secs = secs_now;
                budget_tok += 1024;
            }
        }
        if r.think_only || r.text.trim().is_empty() {
            return (
                false,
                format!(
                    "模型把预算全用在思考上了，这一章没有改动（finish={}）",
                    r.finish
                ),
            );
        }
        if r.finish == "length" {
            return (
                false,
                format!(
                    "补写撞上 token 上限（预算 {} token，已加大重试过一次）——\
照抄原文太占额度，一次交不完。这一章一个字没动；\
把新增的场景拆成两次改（一次点名一两个场景）再试。",
                    budget_tok
                ),
            );
        }
        r_finish = r.finish.clone();
        body = fix_title(r.text.trim());
        // 原文逐字核对：补写结果去掉尾部新增后必须跟原文一字不差（按去标点空白后的
        // 字面比），动了原文任何一个字都不采纳、不落盘。
        let (o_flat, _o_idx) = _novel_flat_map(&old);
        let (b_flat, b_idx) = _novel_flat_map(&body);
        if o_flat.is_empty() || !b_flat.starts_with(&o_flat) {
            return (
                false,
                "补写把原文改了：补写必须一字不动照抄、只把新增场景接在后面，\
交回来的版本开头跟原文对不上（动了原文的字）。\
这一章一个字没动。"
                    .to_string(),
            );
        }
        let o_chars = o_flat.chars().count();
        let mut cut = if o_chars > 0 && o_chars <= b_idx.len() {
            let b0 = b_idx[o_chars - 1];
            let clen = body[b0..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            b0 + clen
        } else {
            0
        };
        while cut < body.len() {
            let ch = body[cut..].chars().next().unwrap();
            if is_flat_char(ch) {
                break;
            }
            cut += ch.len_utf8(); // 原文句末的标点留在原文里（flat 不含标点，别把它切给新增段）
        }
        let mut tail = body[cut..].trim().to_string();
        if nws(&tail) < 50 {
            return (
                false,
                format!(
                    "补写没写出新增的场景（新增部分只有 {} 字）：没动。",
                    nws(&tail)
                ),
            );
        }
        let (rate, worst, _) = self_repeat(&tail, SELF_GRAM);
        worst0 = worst;
        if rate > SELF_RATE || worst >= SELF_HITS || tail_degenerate(&tail) {
            let (t2, cn2) = cut_loop(&tail, SELF_GRAM);
            tail = t2;
            cutn += cn2;
        }
        if nws(&tail) < 50 {
            return (false, "补写新增的部分复读退化被砍没了：没动。".to_string());
        }
        // 落盘稿由程序拼：原文部分逐字节等于原文，新增的接在后面。
        body = format!("{}\n\n{}", old.trim_end(), tail);
        got = nws(&body) as u64;
        grew = nws(&tail) as u64;
        act = "补写".to_string();
        // 新增场的分镜行（时间／地点／转场）追加进这一章的分镜文件，标"补写"。
        let scenes_head = new_rows
            .iter()
            .map(|(i, r)| {
                format!(
                    "第{}场：{}→{}",
                    i,
                    s_or(r.get("time"), "紧接着"),
                    s_or(r.get("place"), "（没定）")
                )
            })
            .collect::<Vec<_>>()
            .join("、");
        _novel_storyboard_note_append(
            name,
            n,
            &format!("- 补写新增：{}（12-05 补写）", scenes_head),
        );
    }
    if !bw {
        let mut prompt = String::new();
        prompt.push_str(&format!(
            "下面是《{}》第 {} 章已经写好的正文（{} 字），请按作者的要求改写它。\n\n",
            name, n, old_words
        ));
        prompt.push_str(&format!("【作者的要求】\n{}\n\n", note));
        prompt.push_str(&phint);
        prompt.push_str(&scene_blk);
        prompt.push_str(&format!(
            "【设定卡】\n{}\n\n【人物当前状态】\n{}\n\n{}",
            c["设定卡"].as_str().unwrap_or(""),
            c["人物状态"].as_str().unwrap_or(""),
            cast_block
        ));
        let plot_clean = plot_no_hook(&plot_no_leads(&plot_no_other(
            c["故事线"].as_str().unwrap_or(""),
        )));
        prompt.push_str(&format!(
            "【故事线】\n{}\n\n",
            if plot_clean.is_empty() {
                "（没有）"
            } else {
                plot_clean.as_str()
            }
        ));
        prompt.push_str(
            "下面是上一章的全文，接它的结尾往下写，文风、称呼、场景以此为准。\n",
        );
        prompt.push_str(&format!(
            "【上一章全文】\n{}\n\n",
            if prev.is_empty() {
                "（这是第一章，没有上文）"
            } else {
                prev.as_str()
            }
        ));
        prompt.push_str(&novel_style_std_line(&prev));
        prompt.push_str(&tl_blk);
        prompt.push_str(&format!(
            "【要改的这一章全文】\n{}\n\n{}",
            old, ref_block
        ));
        prompt.push_str(&act_block);
        prompt.push_str("\n");
        prompt.push_str(&skill_blk);
        prompt.push_str("改写规则：\n");
        prompt.push_str(&format!(
            "1. 第一行只写「第{}章 章名」，第二行开始就是正文，不要输出解释或大纲。\n",
            n
        ));
        prompt.push_str(
            "2. 保住原来的剧情骨架和已经发生的事，只按作者的要求改动；\
上面「大纲里这一章」那一条就是这一章该写的事，要加内容只准在它上面加，\
不许换成另一件事、不许新开支线。\n",
        );
        if targeted {
            prompt.push_str(&format!(
                "3. 【长度保持原样】这一章原作 {} 字，改完也保持在 {} 字左右（上下 10% 以内）：\
不许扩写、不许缩写、不许润色加厚；作者点名要改的那几处改完，其余正文逐字照抄，\
连标点都别动。\n",
                old_words, old_words
            ));
        } else {
            prompt.push_str(&format!(
                "3. 【字数是硬指标】正文写到 {} 字左右，\
封顶 {} 字（含标点），到顶就收尾；\
少于 {} 字就是没完成。以正文汉字数为准。\
作者的要求里如果也写了字数，一律以本条为准。\n",
                words,
                (words as f64 * WORDS_SLACK) as u64,
                words
            ));
        }
        prompt.push_str(
            "4. 交回来必须是**完整的一章**：开头接住【上一章全文】结尾处的时间、地点和正在做的那件事，\
中间把这一章该发生的事全部写完，结尾留一个钩子。\
不许只写一半就停笔，不许把情节挪到下一章。\n",
        );
        prompt.push_str("5. 人物姓名、称呼、性格、能力必须和【人物当前状态】完全一致。\n");
        prompt.push_str(
            "6. 一口气连续写完，不要中途停下征求意见，不要写「字数统计」这类说明，\
不要用「一个字一个省略号」那种写法。\n",
        );
        prompt.push_str(
            "※ 去掉文艺腔：抒情句、用比喻／意象装气氛的句子、堆四字成语的句子，改成直白的叙述或对话；\
别比上一章更文艺。\n",
        );
        if !refs.is_empty() {
            prompt.push_str(
                "7. 上面的【文笔参考】只学用词和句子长短，不学修辞花样：比喻、四字成语堆砌都不要，\
一句原话都不许搬过来。\n8. ",
            );
        } else {
            prompt.push_str("7. ");
        }
        prompt.push_str("只输出这一章的正文，只用简体中文。");
        // 整章重写的输出预算：目标字数和原文字数取大的那个，再多留 512 token。
        // 实测 4238 字的章按 novel_budget(4238) = 3010 token 改，模型正好在 3010 上
        // 撞 finish=length（就差一点写完了），整章作废。重写整章比写新章更容易超预算，
        // 因为没改动的段落它也得照抄一遍。撞了上限就再加 1024 重试一次，还不行才放弃。
        let mw = words.max(old_words);
        let mut budget_tok = (budget(mw) + 512)
            .min(MAX_OUT)
            .min(token_cap(words, false));
        let full_prompt = format!("{}{}{}", prompt, hint, hook_last);
        let mut r = match chat_prose_auto(&full_prompt, SYS_PROMPT, budget_tok, 0.85, None) {
            Ok(c) => c,
            Err(e) => return (false, e),
        };
        if r.finish == "length" && budget_tok + 1024 <= MAX_OUT {
            progress(
                &format!(
                    "第 {} 章改写到 {} token 撞了上限，加大预算重试一次…",
                    n, budget_tok
                ),
                0.5,
            );
            let b2 = (budget_tok + 1024).min(token_cap(words, false));
            let r2 = match chat_prose_auto(&full_prompt, SYS_PROMPT, b2, 0.85, None) {
                Ok(c) => c,
                Err(e) => return (false, e),
            };
            if !r2.text.trim().is_empty() && !r2.think_only {
                let sum_secs = r.secs + r2.secs;
                r = r2;
                r.secs = sum_secs;
                budget_tok += 1024;
            }
        }
        if r.think_only || r.text.trim().is_empty() {
            return (
                false,
                format!(
                    "模型把预算全用在思考上了，这一章没有改动（finish={}）",
                    r.finish
                ),
            );
        }
        r_finish = r.finish.clone();
        body = fix_title(r.text.trim());
        if r.finish == "length" {
            return (
                false,
                format!(
                    "改写到 {} token 被截断了（预算 {} token，已经加大重试过一次）。\
整章重写时连没改动的段落都要重抄一遍，这一章 {} 字一次交不完，\
所以这一章没有改动。要么手动编辑，要么先把这一章拆短一点再改",
                    r.tokens, budget_tok, mw
                ),
            );
        }
        if body.chars().count() < 200 {
            return (
                false,
                format!(
                    "模型只返回了 {} 字，这一章没有改动，重试一次",
                    body.chars().count()
                ),
            );
        }
        secs = r.secs;
        // 章内复读自愈，跟写新章同一套：整章重出的路径一样会滑进循环。
        let (rate, worst, _) = self_repeat(&body, SELF_GRAM);
        worst0 = worst; // 砍完再数就是 0 了，报告里要说砍之前的次数
        if rate > SELF_RATE || worst >= SELF_HITS || tail_degenerate(&body) {
            let (b2, cn) = cut_loop(&body, SELF_GRAM);
            body = b2;
            cutn = cn;
            // 砍复读是从循环起点一路砍到篇尾，结尾那一段常常跟着没。改章时原文还在手上，
            // 直接把原文的结尾接回去（同写下一章那一处）。
            if end_guard {
                let e0 = novel_end_lost(&body, &old, &anchors);
                if !e0.is_empty() {
                    body = format!("{}\n\n{}", body.trim_end(), e0);
                }
            }
            let (_r2, _w2, _) = self_repeat(&body, SELF_GRAM);
        }
        // 12-05 口径：旧版这里"字数不够就补写一轮（插在结尾之前）"的那一趟删掉了——
        // 补写只在他改了这一章任务单或要求里点名时才走（见上面 bw 分支）；
        // 纯粹字数不够不再自动补，改短了只在报告里提醒。
        got = nws(&body) as u64;
    }
    // 查重自检，跟写新章同一套规矩。改章要保住原来的剧情骨架，必然和自己的旧版雷同，
        // 所以比对时把本章旧版排除掉，只跟文笔参考和别的章节比。
        // 补写那趟不定点重写——替换是按子串来的，会动到必须逐字保护的原文部分。
        let chs_all = novel_chapters(name);
        let start = chs_all.len().saturating_sub(3);
        let others: Vec<PathBuf> = chs_all[start..]
            .iter()
            .filter(|p| p.as_path() != path)
            .cloned()
            .collect();
        let mut olds: Vec<String> = refs.iter().map(style_text).collect();
        for p in &others {
            olds.push(_read(p));
        }
        let (mut ov, mut frags) = style_overlap(&body, &olds);
        let mut rewrote: usize = 0;
        if ov > style_mod::MAX_OVERLAP && !frags.is_empty() && !bw {
            progress(
                &format!(
                    "查到 {} 处跟已有文字雷同（重复率 {:.1}%），正在定点重写…",
                    frags.len(),
                    ov * 100.0
                ),
                0.6,
            );
            let mut q = String::new();
            q.push_str(
                "下面这一章有几处跟别的文字雷同，需要改写。剧情、人物、时间线都不许变，\
只换说法：换比喻、换动作、换感官出现的顺序、换句子的长短节奏。\n\n\
【雷同的地方】\n",
            );
            q.push_str(
                &frags
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("（{}）{}", i + 1, f))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            q.push_str("\n\n【这一章全文】\n");
            q.push_str(&body);
            q.push_str(
                "\n\n对上面每一处，严格按这个格式输出，不要输出别的内容：\n\
【原】原来那段文字（照抄，一个字不改）\n\
【改】改写后的那段文字",
            );
            let mt = budget(1200).min(token_cap(1200, false));
            let rw = match chat_auto(&q, SYS_PROMPT, mt, 0.95) {
                Ok(c) => c,
                Err(e) => return (false, e),
            };
            secs += rw.secs;
            if !rw.text.is_empty() && !rw.think_only {
                for (o, g) in parse_rewrites(&rw.text) {
                    let o = o.trim().to_string();
                    let g = g.trim().to_string();
                    if !o.is_empty()
                        && !g.is_empty()
                        && body.contains(&o)
                        && _style_norm(&o) != _style_norm(&g)
                    {
                        body = body.replacen(&o, &g, 1);
                        rewrote += 1;
                    }
                }
                let (o2, f2) = style_overlap(&body, &olds);
                ov = o2;
                frags = f2;
            }
        }
        got = nws(&body) as u64;
        // 章界闸门（同 novel_expand_whole）：只调字数、没点名要动结尾时，结尾之后多写的砍掉，
        // 结尾整个被换掉的不落盘。作者写了要求且点到了结尾／续写的，这里不拦。
        // 补写那趟不拦——是他点名加的场景，结尾往后移是预期（12-05 口径）。
        if !anchors.is_empty() && end_guard && !bw && (act == "扩写" || act == "缩减") {
            let (b2, ec, hit) = novel_end_cut(&body, &anchors);
            body = b2;
            endcut = ec;
            if !hit && !novel_end_kept(&body, &anchors) {
                return (
                    false,
                    format!(
                        "改完这一章的结尾没了：原文最后那几句在新稿的篇尾找不着\
（{} 字 → {} 字）——它顺着往下写，写到下一章去了。\
这一章一个字没动。再改一次时在要求里点名\
「结尾就停在……这件事上」。",
                        old_words,
                        nws(&body)
                    ),
                );
            }
            got = nws(&body) as u64;
        }
        // 砍复读可能把一整章砍得只剩几十字（整章都在循环里的时候会这样）。这种结果不许落盘，
        // 否则好端端一章就被改没了——旧版虽然还在回收站，但用户看到的是"改成功了"。
        if got < 200 {
            return (
                false,
                format!(
                    "改写完只剩 {} 字（砍掉原地复读 {} 字之后），这一章没有改动。\
把要求拆小一点再改一次",
                    got, cutn
                ),
            );
        }
        // 要求扩写、交回来却比原文还短：这不是扩写，是把原文重写短了。2026-10-26 实测
        // （Noromaid 7B Q8_0，目标 4000 字）：3818 字被改成 1261 字，一句话原地重复 105 次，
        // 开头 40 字都被改写——旧版虽然进了回收站，可界面上报的是"已按要求扩写好"，
        // 用户得自己去备份里翻才知道少了三分之二。这种结果一律不落盘。
        if act == "扩写" && got < old_words {
            return (
                false,
                format!(
                    "你要求扩写到 {} 字，模型交回来 {} 字，比原来的 {} 字还短{}——\
这是把原文重写短了，不是扩写。这一章一个字没动。\
分两次填比一次要它翻上去管用：先填 {} 字改一次，再填 {} 字改一次；\
或者在要求里点名要补哪一场。这个模型扩不动的时候，换 Qwen3.8-9B 再试。",
                    words,
                    got,
                    old_words,
                    if cutn > 0 {
                        format!("（其中 {} 字是原地复读被砍掉的）", cutn)
                    } else {
                        String::new()
                    },
                    (old_words + words) / 2,
                    words
                ),
            );
        }
        // 「严格按我的要求来」两道闸：
        // ① 只填字数不填要求＝作者明说"别的都不要动"，可模型经常把整章重抄一遍。
        //    这种用原文句子保留率判，保留得太少就不是扩写，是重写。
        // ② 作者写了要求（＋大纲【章节计划】里对这一章那句概述），逐条交给验收模型判
        //    （判「做到了」必须抄稿子里的句子当证据），程序复核证据和字面线索。
        //    实现度（做到几条／该核几条）低于 NOVEL_REQ_DONE 就带着缺陷清单整章重写一遍；
        //    重写一遍还有「没写」的硬缺口就不落盘——改章改的是作者已有的文字，
        //    保存半听话的一章等于把原文挤掉，所以他宁可比照第 13 条那样知道"没改成"。
        let kept = novel_keep_ratio(&old, &body);
        // "只改点名的几处、文字不变"的硬闸：原文句子保留下来的不到六成＝它整章重写了，不许落盘。
        // 12-05 他报第 18 章：要求明明写了"文字内容不变"，模型还是对场景大量扩写。
        if targeted && kept < 0.6 {
            return (
                false,
                format!(
                    "这一章你要求「只改点名的那几处、文字内容不变」，交回来的稿子只留下 {:.0}% \
的原文句子（{} 字 → {} 字）——它把整章重写了一遍，不是只改那几处。\
这一章没有改动。\n\
再改一次时，把要改的那几句原文连着一块抄进要求里（让它只动这几句），\
或者一次只点名改一处。",
                    kept * 100.0,
                    old_words,
                    got
                ),
            );
        }
        if user_note.is_empty() && (act == "扩写" || act == "缩减") && kept < 0.25 {
            return (
                false,
                format!(
                    "这一章原来是 {} 字，交回来的版本里只有 {:.0}% 的原文句子还在\
（{} 字 → {} 字）——你说的只是调字数，它却把整章重写了一遍，\
剧情和用词都换掉了。这一章一个字没动，原来的文件还是改前那样。\n\
再改一次时在要求里补一句「原有的句子尽量照抄，只加新段落」，\
或者换 Qwen3.8-9B 再试。",
                    old_words,
                    kept * 100.0,
                    old_words,
                    got
                ),
            );
        }
        let pl = novel_plan(name);
        let plan_plan = pl["plan"].as_str().unwrap_or("").to_string();
        let (items, cut, cut_why) = novel_req_set(name, &user_note, &plan_plan, n);
        let (audit, asecs) = novel_req_audit(&items, &body);
        let hard = novel_req_hard(&audit);
        let (score, ok_n, tot_n) = novel_req_score(&audit);
        let gaps = novel_req_gaps(&audit);
        let redo: i64 = if !hint.is_empty() { 1 } else { 0 };
        secs += asecs;
        let mut redo_bad = String::new();
        if !gaps.is_empty() && score < NOVEL_REQ_DONE && hint.is_empty() && !bw {
            progress(
                &format!(
                    "验收：{} 条里真写到的只有 {} 条（实现度 {:.0}%，要求 ≥95%），\
带着清单重写第 {} 章…",
                    tot_n,
                    ok_n,
                    score * 100.0,
                    n
                ),
                0.55,
            );
            let (ok2, msg2) = novel_revise_chapter(
                name,
                path,
                &note,
                &mut *progress,
                words,
                &gaps,
                Some(&user_note),
            );
            if ok2 || !hard.is_empty() {
                return (ok2, msg2);
            }
            // 重写那一遍被闸门拦下了（多半是它把结尾写丢了），可第一遍这份已经过了章界、
            // 也没有"影子都没有"的硬缺口：不能因为重写失败就把已经改好的这一章整个丢掉
            // （2026-10-26 他定的"闸门只能打掉那一条，不许连带整批"）。
            redo_bad = msg2;
            progress("重写那一遍没通过检查，保留第一遍改好的这一版", 0.7);
        }
        if !hard.is_empty() {
            let parts = hard
                .iter()
                .map(|d| {
                    format!(
                        "{}（{}）",
                        tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                        tchars(d.get("why").and_then(|v| v.as_str()).unwrap_or(""), 40)
                    )
                })
                .collect::<Vec<_>>()
                .join("；");
            return (
                false,
                format!(
                    "验收：你点名的这几条，带清单重写一遍之后仍然没写进第 {} 章：{}\n\
这一章没有改动（原文 {} 字还在原来的文件里）。\n\
把这几条单独写清「要发生什么场面」再改一次，或者把它们拆成两次改。",
                    n, parts, old_words
                ),
            );
        }
        let junk = junk_hits(&body);
        let bak_dir = _novel_dir(name).join("回收站").join("修改前");
        let _ = std::fs::create_dir_all(&bak_dir);
        let base = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let bak = _novel_ch_bak(&bak_dir, &base);
        let _ = _write(&bak, &format!("{}\n", old));
        let _ = _write(path, &format!("{}\n", body));
        let bw_scenes: Vec<usize> = new_rows.iter().map(|(i, _r)| *i).collect();
        let note_val: String = if user_note.is_empty() {
            format!("（只填了字数：{}到 {} 字）", act, words)
        } else {
            user_note.clone()
        };
        let note_val = tchars(&note_val, 120);
        let req_plan_n = items
            .iter()
            .filter(|d| d.get("src").and_then(|v| v.as_str()) == Some("计划"))
            .count();
        let req_ok_n = audit
            .iter()
            .filter(|d| !d.get("bad").map(py_truthy).unwrap_or(false))
            .count();
        let entry = json!({
            "no": n,
            "file": base,
            "chars": body.chars().count(),
            "was": old.chars().count(),
            "target": words,
            "act": act,
            "cut": cutn,
            "junk": junk.len(),
            "topup": grew,
            "top_trunc": top_trunc,
            "endcut": endcut,
            "bw": bw,
            "bw_scenes": bw_scenes,
            "note": note_val,
            "secs": round_n(secs, 1),
            "finish": r_finish,
            "style": refs.len(),
            "overlap": round_n(ov, 4),
            "rewrote": rewrote,
            "kept": round_n(kept, 3),
            "req": items.len(),
            "req_plan": req_plan_n,
            "req_cut": cut.len(),
            "req_ok": req_ok_n,
            "req_score": round_n(score, 3),
            "req_hard": hard.len(),
            "redo": redo,
            "ts": now_ts()
        });
        let _ = _novel_meta_append(name, "revised", entry);
        let mut warn = String::new();
        if !redo_bad.is_empty() {
            let first_line = redo_bad.split('\n').next().unwrap_or("");
            warn += &format!(
                "\n⚠ 带清单重写那一遍没通过检查，这一章保存的是**第一遍改好的版本**：{}",
                tchars(first_line, 170)
            );
        }
        if redo > 0 && score >= NOVEL_REQ_DONE {
            warn += &format!(
                "\n✓ 第一遍验收有没写够的，带着清单重写这一遍全部写进去了（实现度 {:.0}%）。",
                score * 100.0
            );
        } else if tot_n > 0 && score < NOVEL_REQ_DONE {
            // 到这一步说明没有"影子都没有"的硬缺口（那种上面直接不落盘返回了），
            // 差的是"写了但不够"——这种只提醒不拦：验收员是本地 9B，它的"不够"是审美分歧，
            // 拿它把整章改动作废等于白跑两分钟，还不给还原路径。
            let parts = audit
                .iter()
                .filter(|d| d.get("bad").map(py_truthy).unwrap_or(false))
                .map(|d| {
                    let why = {
                        let w = d.get("why");
                        if w.map(py_truthy).unwrap_or(false) {
                            py_str(w.unwrap())
                        } else {
                            match d.get("verdict") {
                                Some(v) if py_truthy(v) => py_str(v),
                                _ => String::new(),
                            }
                        }
                    };
                    format!(
                        "{}（{}）",
                        tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                        tchars(&why, 40)
                    )
                })
                .collect::<Vec<_>>()
                .join("；");
            warn += &format!(
                "\n⚠ 实现度 {:.0}%（{}／{} 条），没到 95%，差在：{}\n{}\
这一章照常保存；再点一次「改这一章」、\
把这几条原样贴进要求框，比一次要它全补上管用。",
                score * 100.0,
                ok_n,
                tot_n,
                parts,
                if !redo_bad.is_empty() {
                    "带清单重写那一遍被闸门拦下了（原因见上面那条 ⚠）。\n"
                } else {
                    "已经带清单重写了一遍还差这些。\n"
                }
            );
        }
        if cutn > 0 {
            warn += &format!(
                "\n⚠ 模型在这一章里原地复读了 {} 字（一句话最多重复 {} 次），\
已从循环起点砍掉。这是模型自己退化，不是你的要求写错。",
                cutn, worst0
            );
        }
        if !bw && got < (words as f64 * 0.85) as u64 {
            warn += &format!(
                "\n⚠ 目标是 {} 字，改完还是只有 {} 字。按 12-05 的口径，改章这里不再\
自动补写（补写只在你改了这一章任务单、或要求里写「补写／往下续／加场景」\
时才走）；模型不肯写长时，分两次改比一次要它翻三倍管用：\
先把目标填成 {} 字改一次，再填 {} 字改一次。",
                words,
                got,
                (got + words) / 2,
                words
            );
        }
        if endcut > 0 {
            warn += &format!(
                "\n⚠ 它写到这一章的结尾之后去了，多出来的 {} 字已经删掉，\
这一章还停在原来的结尾上。真要往下写就点「写下一章」。",
                endcut
            );
        }
        if act == "扩写" && got < old_words {
            warn += &format!(
                "\n⚠ 你要求扩写，改完却只有 {} 字，比原来的 {} 字还短——模型把原文重写短了。\
旧版一字不差留在上面那个备份路径里，拷回来就能还原，\
或者把目标字数分两次填（先填 {}，改完再填 {}）。",
                got,
                old_words,
                (old_words + words) / 2,
                words
            );
        }
        if act == "缩减" && got > (words as f64 * 1.3) as u64 {
            warn += &format!(
                "\n⚠ 要求压到 {} 字，模型交了 {} 字，没压下去。\
它不敢删情节是好事（删了就成半章），要真压短就再改一次，\
并在要求里点名砍哪条支线。",
                words, got
            );
        }
        if !junk.is_empty() {
            warn += &format!(
                "\n⚠ 非正文内容没删干净，还剩：{}。程序不替你删——万一哪本书的正文里\
真的出现这些字样，自动删就是毁原文。你自己看一眼，\
或者再改一次、在要求里点名要删掉。",
                fmt_junk(&junk)
            );
        }
        warn += &novel_req_report(&audit, 0.0);
        warn += &cut_why;
        let (b_jd, _jd, _ji) = jargon_strip(&body);
        body = b_jd;
        if _jd > 0 || _ji > 0 {
            if _jd > 0 {
                warn += &format!(
                    "\n删了 {} 行漏进正文的分镜备注词（直接接／紧接着）",
                    _jd
                );
            }
            if _ji > 0 {
                warn += &format!(
                    "\n⚠ 正文里有 {} 处像分镜备注的字眼（依据：／转场：），没动请目检",
                    _ji
                );
            }
        }
        let port_opt = {
            let p = cur_port();
            if p == 0 {
                None
            } else {
                Some(p)
            }
        };
        let (b_pf, _pf, _pb) = punct_fix(&body, port_opt);
        body = b_pf;
        if _pf > 0 {
            warn += &format!("\n补了 {} 段漏掉的标点（只加标点，字没动）", _pf);
        }
        if !_pb.is_empty() {
            warn += &format!(
                "\n⚠ 有 {} 段一个标点都没有、补标点那趟核不过，原样留着请目检：{}",
                _pb.len(),
                _pb.iter().take(2).cloned().collect::<Vec<_>>().join("、")
            );
        }
        warn += &novel_break_note(
            name,
            n,
            &body,
            Some(&c),
            task_now.as_ref(),
            Some(&sb),
            None,
        );
        // 改的是最新一章：四张记忆卡全是按改前那一版算的，尤其故事线的「下一章接点」
        // 还停在旧版结尾，下一章照着写就跟这一章撞成平行时空（2026-10-26 实测：
        // 第 8 章 06:59 写完更新过记忆，07:00 又扩写了一遍，第 9 章把教室戏重写了一次）。
        // 所以改完立刻按新版重算，不等作者手点「只更新记忆」。断点是按正文指纹存的，
        // 正文变了四张卡都会重跑。
        let mut mem = String::new();
        if !chs.is_empty() && chs.last().map(|p| p.as_path()) == Some(path) {
            progress(
                &format!("第 {} 章改好了，正在按新版重算记忆卡…", n),
                0.85,
            );
            let (ok, mmsg) = novel_update_memory(name, path, &mut *progress);
            mem = if ok {
                format!("\n记忆卡已按改后的版本重算：{}", mmsg)
            } else {
                format!(
                    "\n⚠ 章节改好了，但记忆卡没能重算（{}）。点一次「只更新记忆」补上，\
否则下一章会接着改前那一版的结尾写。",
                    mmsg
                )
            };
        } else {
            mem = "\n改的是中间的章节：前情摘要和故事线还是按旧版记的。程序不能拿中间一章\
重算全书记忆（那会把后面几章当成还没发生），要让记忆对上就用「重压记忆」\
把这本书从头过一遍。"
                .to_string();
        }
        let head = if bw {
            let scenes_txt = new_rows
                .iter()
                .map(|(i, r)| {
                    format!(
                        "第{}场：{}→{}",
                        i,
                        s_or(r.get("time"), "紧接着"),
                        s_or(r.get("place"), "（没定）")
                    )
                })
                .collect::<Vec<_>>()
                .join("、");
            format!(
                "第 {} 章补写好（{}）：新增 {} 场（{}），接在原文后面，\
原文 {} 字一字未动（新增 {} 字，现在整章 {} 字），用时 {:.0} 秒\n",
                n,
                bw_why,
                new_rows.len(),
                scenes_txt,
                old_words,
                grew,
                got,
                secs
            )
        } else {
            format!(
                "第 {} 章已按要求{}好：{} 字 → {} 字（目标 {} 字，{}），用时 {:.0} 秒\n",
                n, act, old_words, got, words, wsrc, secs
            )
        };
        let style_rep = if !refs.is_empty() {
            format!(
                "参考了 {} 段文笔，重复率 {:.2}%{}{}",
                refs.len(),
                ov * 100.0,
                if rewrote > 0 {
                    format!("，定点重写 {} 处", rewrote)
                } else {
                    String::new()
                },
                style_mode_text()
            )
        } else {
            pick.get("report")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let tail = if warn.is_empty() {
            mem.clone()
        } else {
            format!("{}\n{}", warn, mem)
        };
        return (
            true,
            format!(
                "{}{}\n改之前的版本留在 {}\n{}",
                head,
                style_rep,
                bak.display(),
                tail
            ),
        );
}
