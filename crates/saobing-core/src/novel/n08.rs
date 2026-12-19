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

mod novel_bak;
mod novel_export;
mod novel_extract_material;
mod novel_extract_prompt;
mod novel_group_line;
mod novel_groups;
mod novel_import_cache;
mod novel_ledger_cards;
mod novel_ledger_rows;
mod novel_material_text;
mod novel_model_reread;
mod novel_model_reread_2;
mod novel_parse_toc;
mod novel_rebuild_memory;
mod novel_set_genre;
mod strip_outline_section;
mod with_cast_in_import;
pub use novel_bak::*;
pub use novel_export::*;
pub use novel_extract_material::*;
pub use novel_extract_prompt::*;
pub use novel_group_line::*;
pub use novel_groups::*;
pub use novel_import_cache::*;
pub use novel_ledger_cards::*;
pub use novel_ledger_rows::*;
pub use novel_material_text::*;
pub use novel_model_reread::*;
pub use novel_model_reread_2::*;
pub use novel_parse_toc::*;
pub use novel_rebuild_memory::*;
pub use novel_set_genre::*;
pub use strip_outline_section::*;
pub use with_cast_in_import::*;
