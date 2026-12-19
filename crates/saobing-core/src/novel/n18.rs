//! 旧版 llama-console.py 15174–16222 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

// ---------------------------------------------------------------- 本片常量（旧版 15169–15928 段）

/// 旧版 `NOVEL_CARD_KEEP`：整块换掉之后还要从旧块里补回来的行。
const NOVEL_CARD_KEEP: [&str; 3] = ["[不可逆]", "[已终结]", "[作者确认]"];

/// 旧版 `NOVEL_LEAD_MAX_CLOSE`：一章最多认它回收 2 条线索。
const NOVEL_LEAD_MAX_CLOSE: usize = 2;

/// 旧版 `NOVEL_FACT_SECTIONS`。
const NOVEL_FACT_SECTIONS: [&str; 2] = ["物品与资源", "时间线"];

/// 旧版 `NOVEL_HOOK_CHARS`。
const NOVEL_HOOK_CHARS: usize = 200;

/// 旧版 `NOVEL_CKPT`：记忆更新进度档。
const NOVEL_CKPT: &str = ".记忆进度.json";

/// 旧版 `_NO_CHANGE`。
const NO_CHANGE: [&str; 5] = ["（不变）", "(不变)", "不变", "无变化", "（无变化）"];

/// 旧版 `NOVEL_SNAP_DIR`。
const NOVEL_SNAP_DIR: &str = "保存点";

/// 旧版 `NOVEL_SNAP_CARDS`。
const NOVEL_SNAP_CARDS: [&str; 9] = [
    "设定卡.md",
    "人物状态.md",
    "大纲.md",
    "章节计划.md",
    "前情摘要.md",
    "故事线.md",
    "其他.md",
    "开书备注.md",
    "伏笔清单.md",
];

/// 旧版 `NOVEL_TRASH`。
const NOVEL_TRASH: &str = "回收站";

/// 旧版 `NOVEL_STORYBOARD_DIR`。
const NOVEL_STORYBOARD_DIR: &str = "分镜";

// ---------------------------------------------------------------- 文本小工具

fn strip_md(s: &str) -> String {
    let v: Vec<char> = s.chars().collect();
    if v.len() <= 3 {
        String::new()
    } else {
        v[..v.len() - 3].iter().collect()
    }
}

fn bak_path(p: &Path) -> PathBuf {
    PathBuf::from(format!("{}.bak", p.to_string_lossy()))
}

fn os_err(exc: &std::io::Error) -> String {
    let name = match exc.kind() {
        std::io::ErrorKind::PermissionDenied => "PermissionError",
        std::io::ErrorKind::NotFound => "FileNotFoundError",
        std::io::ErrorKind::AlreadyExists => "FileExistsError",
        _ => "OSError",
    };
    format!("{}: {}", name, exc)
}

/// 旧版 `glob.glob(os.path.join(dir, "*.md"))` 排序后的结果。
fn list_md(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || !name.ends_with(".md") {
            continue;
        }
        let p = e.path();
        if p.is_file() {
            out.push(p);
        }
    }
    out.sort_by(|a, b| basename(a).cmp(&basename(b)));
    out
}

/// 旧版 `glob.glob(os.path.join(dir, "*"))` 的直接子项。
fn list_entries(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        out.push(e.path());
    }
    out
}

fn dir_size_bytes(p: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(rd) = std::fs::read_dir(p) else {
        return 0;
    };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            total += dir_size_bytes(&e.path());
        } else if let Ok(m) = e.metadata() {
            total += m.len();
        }
    }
    total
}

fn entry_mtime(p: &Path) -> f64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn when_now() -> String {
    let out = std::process::Command::new("date")
        .arg("+%Y-%m-%d %H:%M:%S")
        .output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_default()
}

/// 旧版 `json.dumps(v, ensure_ascii=False, indent=1)`。
fn json_indent1(v: &Value) -> String {
    let s = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".to_string());
    s.lines()
        .map(|ln| {
            let n = ln.len() - ln.trim_start_matches(' ').len();
            if n >= 2 {
                format!("{}{}", " ".repeat(n / 2), &ln[n..])
            } else {
                ln.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 旧版 `hashlib.sha1(...).hexdigest()[:12]`（自带一份，别处的是私有的）。
fn sha1_hex12(data: &[u8]) -> String {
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
        .take(6)
        .map(|b| format!("{:02x}", b))
        .collect()
}

/// 旧版 `_chapter_no`：从文件名里 `re.search(r"第\s*(\d+)\s*章", …)` 取章号，取不到给 0。
fn _chapter_no(path: &Path) -> i64 {
    let base = basename(path);
    Regex::new(r"第\s*(\d+)\s*章")
        .unwrap()
        .captures(&base)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0)
}

fn lead_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\[(未回收|已回收)\]").unwrap())
}

/// 旧版 `_LEAD_TAG.match(it)`：交回标签名（未回收／已回收）。
fn lead_tag(s: &str) -> Option<String> {
    lead_tag_re()
        .captures(s)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// 旧版 `_LEAD_TAG.sub(repl, s)`（pattern 带 ^，只可能命中开头）。
fn lead_tag_sub(s: &str, repl: &str) -> String {
    lead_tag_re().replacen(s, 1, repl).into_owned()
}

fn lead_tag_remove(s: &str) -> String {
    lead_tag_sub(s, "")
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut v = vec![0usize];
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

fn skip_ws(text: &str, p: usize) -> usize {
    let mut q = p;
    for (off, ch) in text[p..].char_indices() {
        if ch.is_whitespace() {
            q = p + off + ch.len_utf8();
        } else {
            break;
        }
    }
    q
}

fn colon_len_at(text: &str, p: usize) -> Option<usize> {
    let rest = &text[p..];
    if rest.starts_with('：') {
        Some('：'.len_utf8())
    } else if rest.starts_with(':') {
        Some(1)
    } else {
        None
    }
}

/// 在行首 i 尝试匹配 `^\s*(names)\s*[:：]`（lead_ws/pre_colon_ws 各自控制），
/// 成功返回冒号后位置。
fn match_names_colon(
    text: &str,
    i: usize,
    names: &[&str],
    lead_ws: bool,
    pre_colon_ws: bool,
) -> Option<usize> {
    let mut p = if lead_ws { skip_ws(text, i) } else { i };
    let rest = &text[p..];
    let mut found: Option<&str> = None;
    for n in names {
        if rest.starts_with(n) {
            if found.map(|f| n.len() > f.len()).unwrap_or(true) {
                found = Some(n);
            }
        }
    }
    let name = found?;
    p += name.len();
    if pre_colon_ws {
        p = skip_ws(text, p);
    }
    let cl = colon_len_at(text, p)?;
    Some(p + cl)
}

fn find_section_end(
    text: &str,
    from: usize,
    stops: &[&str],
    lead_ws: bool,
    pre_colon_ws: bool,
    starts: &[usize],
) -> usize {
    for &p in starts {
        if p < from {
            continue;
        }
        if p >= text.len() {
            return text.len();
        }
        if match_names_colon(text, p, stops, lead_ws, pre_colon_ws).is_some() {
            return p;
        }
    }
    text.len()
}

mod cast_merge;
mod lead_items;
mod memory_ckpt;
mod plot_fact_merge;
mod snap_root;
pub use cast_merge::*;
pub use lead_items::*;
pub use memory_ckpt::*;
pub use plot_fact_merge::*;
pub use snap_root::*;
