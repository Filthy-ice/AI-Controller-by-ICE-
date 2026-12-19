//! 旧版 llama-console.py 9410–10761 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版 9603–10082 段）

/// 旧版 `NOVEL_SCENE_HOOK_TAIL`：章末钩子只在篇尾这么多字里找。
pub const NOVEL_SCENE_HOOK_TAIL: usize = 220;

const NOVEL_TRASH: &str = "回收站";
const NOVEL_STORYBOARD_DIR: &str = "分镜";
const NOVEL_STORYBOARD_FILE: &str = "分镜.md";
const NOVEL_STORYBOARD_HEADER: &str =
    "场次 | 时间 | 地点 | 在场 | 人物情绪变化（谁：起→终） | 怎么从上一场过来 | 字数预算";
const NOVEL_STORYBOARD_TAG: &str = "【动笔前的分镜表】";
const NOVEL_STORYBOARD_TEXT_TAG: &str = "【拆已有章节的场景表】";

// ---------------------------------------------------------------- 小工具

fn partition<'a>(s: &'a str, sep: &'a str) -> (&'a str, &'a str, &'a str) {
    match s.find(sep) {
        Some(i) => (&s[..i], sep, &s[i + sep.len()..]),
        None => (s, "", ""),
    }
}

/// 场景情绪：统一成「人物：起始→结束；人物：起始→结束」；兼容模型写 -> / =>。
fn storyboard_emotions_norm(raw: &str) -> String {
    let mut s = raw
        .trim()
        .replace("->", "→")
        .replace("=>", "→")
        .replace("——>", "→")
        .replace("—>", "→");
    s = s.trim().to_string();
    if s.chars().count() > 200 {
        s = s.chars().take(200).collect();
    }
    s
}

fn storyboard_emotions_from_row(row: &Value) -> String {
    for key in ["emotions", "情绪变化", "emotion_flow", "mood_changes"] {
        let Some(v) = row.get(key) else { continue };
        let raw = match v {
            Value::String(s) => s.clone(),
            Value::Array(a) => a
                .iter()
                .map(|x| match x {
                    Value::String(s) => s.clone(),
                    Value::Object(o) => {
                        let who = o
                            .get("who")
                            .or_else(|| o.get("人物"))
                            .and_then(|z| z.as_str())
                            .unwrap_or("");
                        let from = o
                            .get("from")
                            .or_else(|| o.get("起"))
                            .and_then(|z| z.as_str())
                            .unwrap_or("");
                        let to = o
                            .get("to")
                            .or_else(|| o.get("终"))
                            .and_then(|z| z.as_str())
                            .unwrap_or("");
                        if who.is_empty() {
                            String::new()
                        } else if to.is_empty() {
                            format!("{}：{}", who, from)
                        } else {
                            format!("{}：{}→{}", who, from, to)
                        }
                    }
                    _ => String::new(),
                })
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join("；"),
            _ => String::new(),
        };
        let s = storyboard_emotions_norm(&raw);
        if !s.is_empty() {
            return s;
        }
    }
    String::new()
}

/// 从情绪串里取第一个「人物：起→终」的人物和变化，用于保留旧字段/校验人物。
fn storyboard_first_emotion(emotions: &str) -> (String, String) {
    let first = emotions.split(['；', ';']).next().unwrap_or("").trim();
    if first.is_empty() {
        return (String::new(), String::new());
    }
    if let Some(i) = first.find('：').or_else(|| first.find(':')) {
        let who = first[..i].trim().to_string();
        let how = first[i + first[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1)..]
            .trim()
            .to_string();
        return (who, how);
    }
    if let Some(i) = first.find('→') {
        let who = first[..i].trim().to_string();
        let how = first[i + '→'.len_utf8()..].trim().to_string();
        return (who, how);
    }
    (String::new(), first.to_string())
}

fn py_round(x: f64) -> i64 {
    let f = x.floor();
    let diff = x - f;
    if diff > 0.5 {
        f as i64 + 1
    } else if diff < 0.5 {
        f as i64
    } else {
        let fi = f as i64;
        if fi % 2 == 0 { fi } else { fi + 1 }
    }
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

fn py_truthy_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(x) => x.to_string(),
    }
}

mod novel_hook_words;
mod novel_scene_ledger;
mod novel_storyboard_dir;
pub use novel_hook_words::*;
pub use novel_scene_ledger::*;
pub use novel_storyboard_dir::*;
