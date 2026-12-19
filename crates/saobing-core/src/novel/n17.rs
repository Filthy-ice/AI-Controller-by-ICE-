//! 旧版 llama-console.py 14192–15173 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版 14185–14189、13463 段；底座没有的本地留一份）

/// 旧版 `NOVEL_STRIP_SYS`：移除非正文那一步只让模型点名、不动手。
const NOVEL_STRIP_SYS: &str = "你是一名中文网文编辑，只做一件事：在稿子里认出哪些是夹带的非正文内容。\
你不改正文、不润色、不补写、不翻译、不评价剧情，也不解释你做了什么。";

/// 旧版 `NOVEL_STRIP_MAX_LINES`：只报前 400 段：更长的章分段删，别把提示词撑爆。
const NOVEL_STRIP_MAX_LINES: usize = 400;

/// 旧版 `NOVEL_REQ_DONE`：实现度低于这个数就带着缺陷清单让它自己重写一遍。
const NOVEL_REQ_DONE: f64 = 0.95;

// ---------------------------------------------------------------- 小工具

/// 旧版 `nws = lambda s: len(re.sub(r"\s", "", s))`：去掉所有空白后的字数。

/// Python 真值判断（None／False／0／""／[]／{} 为假）。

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
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|x| x.trunc() as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// 旧版 `"%s" % v`：None 印成 "None"，字符串原样，其它按文本。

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
    d.iter()
        .take(4)
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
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

mod cut_pos;
mod novel_append_chapter;
mod novel_ch_bak;
mod novel_clean_junk;
mod novel_clean_then_append;
mod novel_dedupe_against;
mod novel_revise_chapter;
mod novel_storyboard_note_append;
mod novel_supplement_trigger;
mod novel_write_cleaned;
pub use cut_pos::*;
pub use novel_append_chapter::*;
pub use novel_ch_bak::*;
pub use novel_clean_junk::*;
pub use novel_clean_then_append::*;
pub use novel_dedupe_against::*;
pub use novel_revise_chapter::*;
pub use novel_storyboard_note_append::*;
pub use novel_supplement_trigger::*;
pub use novel_write_cleaned::*;
