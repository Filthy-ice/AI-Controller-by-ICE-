//! 小说模块共用的小工具（纯函数；避免各 nXX 模块重复定义）。
#![allow(dead_code)]
use super::*;

pub fn ch_len(s: &str) -> usize {
    s.chars().count()
}

pub fn first_n(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn last_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let start = c.len().saturating_sub(n);
    c[start..].iter().collect()
}

pub fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tchars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tail_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    let start = v.len().saturating_sub(n);
    v[start..].iter().collect()
}

pub fn vstr(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

pub fn nws(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

pub fn no_ws_len(s: &str) -> usize {
    nws(s)
}

pub fn squash_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn file_name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn basename(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn relpath(p: &Path, base: &Path) -> String {
    match p.strip_prefix(base) {
        Ok(r) => r.to_string_lossy().into_owned(),
        Err(_) => p.to_string_lossy().into_owned(),
    }
}

pub fn jstr(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(false)) => String::new(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

pub fn to_i64_val(v: &Value) -> i64 {
    if let Some(x) = v.as_i64() {
        x
    } else if let Some(x) = v.as_u64() {
        x as i64
    } else if let Some(x) = v.as_f64() {
        x as i64
    } else if let Some(s) = v.as_str() {
        s.trim().parse::<f64>().map(|f| f as i64).unwrap_or(0)
    } else {
        0
    }
}

pub fn ch_pos(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

pub fn py_disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn round_n(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub fn ws_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s").unwrap())
}

pub fn vi(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_u64().map(|x| x as i64))
        .or_else(|| v.as_f64().map(|x| x as i64))
        .unwrap_or(0)
}

pub fn vstrs(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn tail_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let start = c.len().saturating_sub(n);
    c[start..].iter().collect()
}

pub fn split_after_chars(s: &str, delims: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        if delims.contains(ch) && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    let target = if dst.is_dir() {
        dst.join(src.file_name().unwrap_or_default())
    } else {
        dst.to_path_buf()
    };
    match std::fs::rename(src, &target) {
        Ok(_) => Ok(()),
        Err(_) => {
            copy_tree(src, &target)?;
            if src.is_dir() {
                std::fs::remove_dir_all(src)
            } else {
                std::fs::remove_file(src)
            }
        }
    }
}

pub fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copy_tree(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(src, dst).map(|_| ())
    }
}

/// QCK-239 统一连续性口径：4 处校验提示词共用的通用规则（只写通用表述，不举具体例子）。
/// 语义判断交给模型，代码只负责把同一段规则注入到草稿校验／事实复核／验收硬约束／写前核对里。
pub const CONTINUITY_RULES: &str = "连续性统一口径：\n\
· 带「（第N章）」标注的条目按截至该章理解；\n\
· 持续/恒定状态（长期身份关系、不可逆事实、一直佩戴/持有且无改变交代的物件等）默认延续到本章：\
过去章节或时间线没有明确写过改变（取下/丢失/换上/损坏等）就按原状态理解，本章按原状态写不算矛盾；\n\
· 可变属性（如穿着、携带/持有物、位置、情绪、身体状况等）跨章/跨天自然变化不算矛盾，\
但已有明确改变记录时以最新明确状态为准，本章与之冲突才报；\n\
· 仍然要报：同一章同一时间点自相矛盾、违反[不可逆]/[作者确认]口径、\
变化在本章时间跨度内不可能、数量/件数写错。\n";

/// QCK-239 同一口径的短版：验收约束条目按 NOVEL_REQ_ITEM_CHARS 截断，只留一句通用表述。
pub const CONTINUITY_RULES_SHORT: &str =
    "持续/恒定状态无改变交代默认延续；可变属性按最新明确记录理解，跨章/跨天自然变化不算矛盾";

/// QCK-239 旧章历史条目的可变属性豁免句：写前/验收提示里凡是带旧章记录的地方都用这一句。
pub const CONTINUITY_OLD_HISTORY_EXEMPT: &str = "人物可变属性（如穿着、携带/持有物、位置、情绪、身体状况等）跨章/跨天自然变化，以及持续状态没有改变交代时按原状态延续，都不算违反；只有本章与最新明确记录冲突、或这种变化在本章时间跨度内不可能，才判违反";

pub fn fs_move(src: &Path, dst: &Path) -> std::io::Result<()> {
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
        if src.is_dir() {
            std::fs::create_dir_all(dst)?;
            for e in std::fs::read_dir(src)? {
                let e = e?;
                copy_tree(&e.path(), &dst.join(e.file_name()))?;
            }
            Ok(())
        } else {
            if let Some(p) = dst.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(src, dst).map(|_| ())
        }
    }
    copy_tree(src, dst)?;
    if src.is_dir() {
        std::fs::remove_dir_all(src)
    } else {
        std::fs::remove_file(src)
    }
}
