//! 旧版 llama-console.py 15174–16222 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use regex::Regex;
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

fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn tail_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    let start = v.len().saturating_sub(n);
    v[start..].iter().collect()
}

fn strip_md(s: &str) -> String {
    let v: Vec<char> = s.chars().collect();
    if v.len() <= 3 {
        String::new()
    } else {
        v[..v.len() - 3].iter().collect()
    }
}

fn basename(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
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

fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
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

fn relpath(p: &Path, base: &Path) -> String {
    match p.strip_prefix(base) {
        Ok(r) => r.to_string_lossy().into_owned(),
        Err(_) => p.to_string_lossy().into_owned(),
    }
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
    sha1(data).iter().take(6).map(|b| format!("{:02x}", b)).collect()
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

// ---------------------------------------------------------------- 人物状态卡合并（旧版 15216–15294）

/// 旧版 `cast_merge`：人物状态按姓名合并：新卡里有这个人就整块换掉，没有的旧块原样保留。
pub fn cast_merge(old: &str, new: &str) -> (String, usize, usize, usize) {
    let ocb = cast_mod::card_blocks(old);
    let ncb = cast_mod::card_blocks(new);
    let oo = &ocb.order;
    let no = &ncb.order;
    let alias = _cast_title_alias(oo, no);
    let mut hit_of: HashMap<String, Option<String>> = HashMap::new();
    for name in oo {
        let hit = if ncb.get(name).is_some() {
            Some(name.clone())
        } else {
            no.iter()
                .find(|x| alias.get(*x).map(|v| v == name).unwrap_or(false))
                .cloned()
        };
        hit_of.insert(name.clone(), hit);
    }
    let mut out: Vec<String> = Vec::new();
    let mut changed = 0usize;
    let mut added = 0usize;
    for name in oo {
        let hit = hit_of.get(name).cloned().flatten();
        let Some(hit) = hit else {
            if let Some(b) = ocb.get(name) {
                out.push(b.to_string());
            }
            continue;
        };
        let mut nb = ncb.get(&hit).unwrap_or("").to_string();
        if hit != *name {
            // 认出来是同一个人：标题仍旧用旧卡那个写法，别让卡上的名字一章一个样
            let body = nb.split_once('\n').map(|(_, b)| b.to_string()).unwrap_or_default();
            nb = if body.is_empty() {
                format!("## {}", name)
            } else {
                format!("## {}\n{}", name, body)
            };
        }
        let old_body = ocb.get(name).unwrap_or("");
        let keep: Vec<String> = old_body
            .split('\n')
            .filter(|x| {
                NOVEL_CARD_KEEP.iter().any(|m| x.contains(*m))
                    && !nb.contains(x.trim())
            })
            .map(|x| x.trim().to_string())
            .collect();
        if !keep.is_empty() {
            nb = format!("{}\n{}", nb.trim_end(), keep.join("\n"));
        }
        if _style_norm(&nb) != _style_norm(old_body) {
            changed += 1;
        }
        out.push(nb);
    }
    for name in no {
        let hit_none = hit_of
            .get(name)
            .map(|h| h.is_none())
            .unwrap_or(true);
        let alias_in_o = alias
            .get(name)
            .map(|v| ocb.get(v).is_some())
            .unwrap_or(false);
        if hit_none && !alias_in_o {
            added += 1;
            if let Some(b) = ncb.get(name) {
                out.push(b.to_string());
            }
        }
    }
    let kept = oo
        .iter()
        .filter(|x| hit_of.get(*x).map(|h| h.is_none()).unwrap_or(false))
        .count();
    (out.join("\n\n"), changed, added, kept)
}

/// 旧版 `_cast_title_alias`：新卡里字面对不上旧卡的块标题，问模型是不是同一个人的另一种写法。
pub fn _cast_title_alias(old_names: &[String], new_names: &[String]) -> HashMap<String, String> {
    let fresh: Vec<&String> = new_names
        .iter()
        .filter(|x| !old_names.contains(*x))
        .collect();
    if cur_port() == 0 || old_names.is_empty() || fresh.is_empty() {
        return HashMap::new();
    }
    let prompt = format!(
        "下面是同一本小说《人物状态》卡里的两批块标题。\n\
旧的一批是上一版卡片里已经有的名字，新的一批是这一版新写的名字。\n\
任务：把**确定是同一个人**的旧名字和新名字配成一组。\n\
必须遵守：\n\
1. 只按名字判断。看不出来就别配，宁可不配也别配错——配错了会把两个人合成一个。\n\
2. 「妈妈」和「女儿」是两个人，别因为书里关系近就配成一组。\n\
3. 只输出 JSON 数组，形如 [[\"林雪\", [\"林雪（王姨之女）\", \"林雪儿\"]], …]；\n\
   一组里旧名字只能有一个。没有可配的就输出 []。\n\n\
【旧名字】\n{}\n\n【新名字】\n{}",
        old_names
            .iter()
            .map(|x| format!("- {}", x))
            .collect::<Vec<_>>()
            .join("\n"),
        fresh
            .iter()
            .map(|x| format!("- {}", x))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let r = match chat_auto(&prompt, SYS_PROMPT, 512, 0.1) {
        Ok(r) => r,
        Err(_) => return HashMap::new(),
    };
    let mut alias: HashMap<String, String> = HashMap::new();
    for g in _cast_groups(&r.text) {
        let Some(arr) = g.as_array() else { continue };
        if arr.len() < 2 {
            continue;
        }
        // 约定是 [[旧名字, [新名字…]], …]：旧名字得真在册，不然配的是两个都不存在的人
        let old = py_or_str(arr.get(0)).trim().to_string();
        if !old_names.contains(&old) {
            continue;
        }
        let items: Vec<Value> = if arr[1].is_array() {
            arr[1].as_array().unwrap().clone()
        } else {
            vec![arr[1].clone()]
        };
        for xv in items {
            let x = py_or_str(Some(&xv)).trim().to_string();
            if new_names.contains(&x) {
                alias.entry(x).or_insert_with(|| old.clone());
            }
        }
    }
    alias
}

fn py_or_str(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(x) => {
            if !py_truthy(x) {
                return String::new();
            }
            match x {
                Value::String(s) => s.clone(),
                Value::Bool(b) => {
                    if *b {
                        "True".to_string()
                    } else {
                        "False".to_string()
                    }
                }
                Value::Number(n) => n.to_string(),
                other => other.to_string(),
            }
        }
    }
}

// ---------------------------------------------------------------- 线索与故事线（旧版 15297–15586）

/// 旧版 `_lead_items`：把「在跑的线索」拆成一条条。
pub fn _lead_items(txt: &str) -> Vec<String> {
    let t = Regex::new(r"(?m)^在跑的线索[:：]\s*")
        .unwrap()
        .replace_all(txt.trim(), "")
        .into_owned();
    let mut out: Vec<String> = Vec::new();
    for it in Regex::new(r"[；;\n]").unwrap().split(&t) {
        let it = it.trim().trim_matches(|c| "；;。 ".contains(c));
        if !it.is_empty() && it.chars().count() > 3 {
            out.push(it.to_string());
        }
    }
    out
}

/// 旧版 `_lead_key`：线索的主键。
pub fn _lead_key(it: &str) -> String {
    let s = lead_tag_remove(it.trim());
    let s = Regex::new(r"[（(][^）)]*第\s*\d+\s*章[^）)]*[）)]")
        .unwrap()
        .replace_all(&s, "")
        .into_owned();
    let s = Regex::new(r"[（(]\s*第\s*\d+\s*章.*$")
        .unwrap()
        .replace_all(&s, "")
        .into_owned();
    take_chars(&_style_norm(&s), 60)
}

/// 旧版 `leads_merge`：线索按主键合并。
pub fn leads_merge(old: &str, new: &str) -> (Vec<String>, usize, usize, usize, usize) {
    let oi = _lead_items(old);
    let ni = _lead_items(new);
    let mut omap: HashMap<String, String> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for it in &oi {
        let k = _lead_key(it);
        if !omap.contains_key(&k) {
            order.push(k.clone());
        }
        omap.insert(k, it.clone());
    }
    let mut added = 0usize;
    let mut upd = 0usize;
    for it in &ni {
        let k = _lead_key(it);
        if let Some(prev) = omap.get(&k) {
            if _style_norm(prev) != _style_norm(it) {
                upd += 1;
            }
            omap.insert(k, it.clone());
        } else {
            order.push(k.clone());
            omap.insert(k, it.clone());
            added += 1;
        }
    }
    let mut merged: Vec<String> = order.iter().map(|k| omap[k].clone()).collect();
    // 这一章新标成[已回收]的超过上限，就把多出来的打回[未回收]（正文照用新的）
    let old_closed: HashSet<String> = oi
        .iter()
        .filter(|it| lead_tag(it).as_deref() == Some("已回收"))
        .map(|it| _lead_key(it))
        .collect();
    let newly: Vec<usize> = merged
        .iter()
        .enumerate()
        .filter(|(_, it)| {
            lead_tag(it).as_deref() == Some("已回收") && !old_closed.contains(&_lead_key(it))
        })
        .map(|(i, _)| i)
        .collect();
    let mut reverted = 0usize;
    if newly.len() > NOVEL_LEAD_MAX_CLOSE {
        for &i in &newly[NOVEL_LEAD_MAX_CLOSE..] {
            merged[i] = lead_tag_sub(&merged[i], "[未回收] ");
            reverted += 1;
        }
    }
    (
        merged,
        added,
        upd,
        oi.len() + ni.len() - order.len(),
        reverted,
    )
}

/// 旧版 `plot_section`：从故事线卡里取出某一节的内容（到下一个小标题为止）。
pub fn plot_section(txt: &str, key: &str) -> String {
    let starts = line_starts(txt);
    const STOPS: [&str; 7] = [
        "主线",
        "已发生",
        "在跑的线索",
        "下一章接点",
        "物品与资源",
        "时间线",
        "其他",
    ];
    for &i in &starts {
        if i >= txt.len() {
            break;
        }
        let rest = &txt[i..];
        if !rest.starts_with(key) {
            continue;
        }
        let after_key = i + key.len();
        let Some(cl) = colon_len_at(txt, after_key) else {
            continue;
        };
        let p0 = skip_ws(txt, after_key + cl);
        let end = find_section_end(txt, p0, &STOPS, true, false, &starts);
        if end < p0 {
            return String::new();
        }
        return txt[p0..end].trim().to_string();
    }
    String::new()
}

// ---------------------------------------------------------------- 物品/时间线与故事线清洗（旧版 15370–15586）

/// 旧版 `_plot_fact_merge`：物品/时间线按行合并。
pub fn _plot_fact_merge(old: &str, new: &str, limit: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for src in [old, new] {
        for ln in src.split('\n') {
            let ln = Regex::new(r"^\s*[-*·、]\s*")
                .unwrap()
                .replace(ln, "")
                .trim()
                .to_string();
            if ln.is_empty() || ln == "（没有）" || ln == "（空的）" || ln == "（暂无）" {
                continue;
            }
            let key = Regex::new(r"\s+").unwrap().replace_all(&ln, "").into_owned();
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key);
            out.push(ln);
        }
    }
    let start = out.len().saturating_sub(limit);
    let body: Vec<String> = out[start..].iter().map(|x| format!("- {}", x)).collect();
    if body.is_empty() {
        "（没有）".to_string()
    } else {
        body.join("\n")
    }
}

/// 旧版 `novel_other_facts_block`：写章提示词里的【物品与资源·时间线】。
pub fn novel_other_facts_block(name: &str, cap: usize) -> String {
    let txt = _read(&_novel_dir(name).join("其他.md"));
    let mut got: Vec<String> = Vec::new();
    for key in NOVEL_FACT_SECTIONS {
        let sec = plot_section(&txt, key);
        if !sec.is_empty() && sec != "（没有）" && sec != "（空的）" && sec != "（暂无）" {
            got.push(format!("【{}】\n{}", key, sec));
        }
    }
    if got.is_empty() {
        return String::new();
    }
    let _ = cap;
    let body = got.join("\n\n");
    format!(
        "{}\n\n（这两节是前面章节已经写定的事实，只许顺着用：物品不能凭空多出来、\
丢了/用掉/送人的不能又在原主手里；时间顺序不能倒退或重复。\
注意：这些是旧章记录，不是本章必须照写的场景，也不要求本章沿用旧章的时间地点；\
本章可以推进到新的时间、地点和场景，只要不倒退、不重复旧事、不与旧事实矛盾即可。）\n\n",
        body
    )
}

fn drop_plot_section(txt: &str, name: &str, stops: &[&str]) -> String {
    let starts = line_starts(txt);
    let mut out = String::new();
    let mut cursor = 0usize;
    let mut search_from = 0usize;
    loop {
        let mut found: Option<(usize, usize)> = None;
        for &i in &starts {
            if i < search_from {
                continue;
            }
            if i >= txt.len() {
                break;
            }
            if let Some(after_colon) = match_names_colon(txt, i, &[name], true, true) {
                let end = find_section_end(txt, after_colon, stops, true, true, &starts);
                found = Some((i, end));
                break;
            }
        }
        let Some((i, end)) = found else { break };
        out.push_str(&txt[cursor..i]);
        cursor = end;
        search_from = end.max(i + 1);
    }
    out.push_str(&txt[cursor..]);
    out.trim().to_string()
}

/// 旧版 `plot_no_other`：去掉「其他」杂项。
pub fn plot_no_other(txt: &str) -> String {
    drop_plot_section(
        txt,
        "其他",
        &["主线", "已发生", "在跑的线索", "下一章接点"],
    )
}

/// 旧版 `plot_no_leads`：去掉「在跑的线索」。
pub fn plot_no_leads(txt: &str) -> String {
    drop_plot_section(txt, "在跑的线索", &["主线", "已发生", "下一章接点"])
}

/// 旧版 `plot_no_hook`：去掉「下一章接点」。
pub fn plot_no_hook(txt: &str) -> String {
    drop_plot_section(txt, "下一章接点", &["主线", "已发生", "在跑的线索"])
}

/// 旧版 `plot_happened`：「已发生」直接从 大纲.md 的【已写章节】取。
pub fn plot_happened(name: &str, max_lines: usize) -> String {
    let plan = novel_plan(name);
    let plan_txt = plan.get("txt").and_then(Value::as_str).unwrap_or("");
    let txt = _outline_cut(plan_txt, "已写章节");
    let txt = Regex::new(r"(?m)^【已写章节】\s*")
        .unwrap()
        .replace_all(&txt, "")
        .into_owned();
    let mut rows = _chap_lines(&txt);
    rows.sort();
    if rows.len() > max_lines {
        let head_rows = &rows[..rows.len() - max_lines];
        let joined: Vec<String> = head_rows
            .iter()
            .map(|(_, ln)| ln.splitn(2, '：').last().unwrap_or(ln).to_string())
            .collect();
        let head = format!(
            "第{}～{}章：{}",
            rows[0].0,
            rows[rows.len() - max_lines - 1].0,
            joined.join("／")
        );
        let mut next: Vec<(i64, String)> = vec![(-1, head)];
        next.extend(rows[rows.len() - max_lines..].iter().cloned());
        rows = next;
    }
    rows.into_iter()
        .map(|(_, ln)| ln)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 旧版 `_happened_merge`：「已发生」以大纲【已写章节】为准，旧卡里有的章补回来。
pub fn _happened_merge(old_sec: &str, rebuilt: &str) -> String {
    let mut rows: BTreeMap<i64, String> = BTreeMap::new();
    let mut loose: Vec<String> = Vec::new();
    for ln in rebuilt.split('\n').map(|x| x.trim()).filter(|x| !x.is_empty()) {
        let re = Regex::new(r"^第\s*(\d+)").unwrap();
        if let Some(c) = re.captures(ln) {
            let no = c[1].parse::<i64>().unwrap_or(0);
            rows.insert(no, ln.to_string()); // 大纲优先
        }
    }
    for ln in old_sec.split('\n').map(|x| x.trim()).filter(|x| !x.is_empty()) {
        let re = Regex::new(r"第\s*(\d+)").unwrap();
        let ms: Vec<_> = re.captures_iter(ln).collect();
        if ms.is_empty() {
            if ln.chars().count() <= 150 && !loose.iter().any(|x| x == ln) {
                loose.push(ln.to_string());
            }
        } else if ms.len() == 1 {
            let no = ms[0][1].parse::<i64>().unwrap_or(0);
            rows.entry(no).or_insert_with(|| ln.to_string());
        } else {
            let mpos: Vec<(usize, i64)> = ms
                .iter()
                .map(|m| {
                    let no = m[1].parse::<i64>().unwrap_or(0);
                    (m.get(0).unwrap().start(), no)
                })
                .collect();
            for i in 0..mpos.len() {
                let (start, no) = mpos[i];
                let end = if i + 1 < mpos.len() {
                    mpos[i + 1].0
                } else {
                    ln.len()
                };
                let seg = ln[start..end].trim();
                if !seg.is_empty() {
                    rows.entry(no).or_insert_with(|| seg.to_string());
                }
            }
        }
    }
    let mut out: Vec<String> = loose;
    for (_, v) in rows {
        out.push(v);
    }
    out.join("\n")
}

/// 旧版 `plot_tail_hook`：模型没交「下一章接点」时的兜底，直接取这一章结尾原文。
pub fn plot_tail_hook(body: &str, limit: usize) -> String {
    let no_ws = Regex::new(r"\s+").unwrap().replace_all(body, "").into_owned();
    let mut t = tail_chars(&no_ws, limit);
    let len = t.chars().count();
    let mut found: Option<(usize, usize)> = None; // (end byte, end char idx)
    for (bidx, ch) in t.char_indices() {
        if ch == '。' || ch == '！' || ch == '？' {
            let end_bytes = bidx + ch.len_utf8();
            let cidx = t[..end_bytes].chars().count();
            found = Some((end_bytes, cidx));
            break;
        }
    }
    if let Some((end_bytes, cidx)) = found {
        if (cidx as i64) < (len as i64) - 40 {
            t = t[end_bytes..].to_string();
        }
    }
    t.trim().to_string()
}

/// 旧版 `plot_build`：拼一张新的故事线卡。
pub fn plot_build(
    name: &str,
    old: &str,
    new: &str,
    tail: Option<&str>,
) -> (String, String, usize, usize, usize, usize, String) {
    let tail_s = tail.unwrap_or("");
    let has_tail = tail.map(|t| !t.is_empty()).unwrap_or(false);
    let _old_lead_txt = plot_section(old, "在跑的线索");
    let _new_lead_txt = plot_section(new, "在跑的线索");
    let _oi = _lead_items(&_old_lead_txt);
    let _old_keys: HashSet<String> = _oi.iter().map(|x| _lead_key(x)).collect();
    let mut _kept: Vec<String> = Vec::new();
    let mut _rej = 0usize;
    for _it in _lead_items(&_new_lead_txt) {
        let _line = if lead_tag(&_it).is_some() {
            _it.clone()
        } else {
            format!("[未回收] {}", _it)
        };
        if _old_keys.contains(&_lead_key(&_line)) {
            // 旧线索的更新，不再核对
            _kept.push(_line);
            continue;
        }
        let mut _ok = true;
        if cur_port() != 0 && has_tail {
            // 新线索要有正文依据：语义判断交给模型，只答 是/否。
            let _q = format!(
                "只回答一个字：是 或 否。这条**新线索**在这一章正文里有没有明确写出/交代？\
正文里找不到依据、或者只是推测，答 否。\n\n\
【本章正文】\n{}\n\n【线索】\n{}\n",
                take_chars(tail_s, 8000),
                lead_tag_remove(&_line)
            );
            let _a = match chat_auto(&_q, SYS_PROMPT, 8, 0.1) {
                Ok(_r) => {
                    if !_r.think_only {
                        _r.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if _a.starts_with("否") {
                _ok = false;
            }
        }
        if _ok {
            _kept.push(_line);
        } else {
            _rej += 1;
        }
    }
    let (mut leads, added, upd, dedup, reverted) = leads_merge(&_old_lead_txt, &_kept.join("\n"));
    // 老的、没有标签的线索：逐条问模型“到本章结尾是否已解决”，是就标[已回收]；
    // 没解决的补上[未回收]，以后不再是无标签的活线索。
    let _untagged: Vec<String> = _oi
        .iter()
        .filter(|x| lead_tag(x).is_none())
        .take(6)
        .cloned()
        .collect();
    let mut _resolved: HashSet<String> = HashSet::new();
    if cur_port() != 0 && has_tail && !_untagged.is_empty() {
        for _it in &_untagged {
            let _q = format!(
                "只回答一个字：是 或 否。这条线索到本章结尾时是否已经明确解决/揭晓？\n\n\
【本章结尾】\n{}\n\n【线索】\n{}\n",
                tail_chars(tail_s, 1200),
                _it
            );
            let _a = match chat_auto(&_q, SYS_PROMPT, 8, 0.1) {
                Ok(_r) => {
                    if !_r.think_only {
                        _r.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if _a.starts_with("是") {
                _resolved.insert(_lead_key(_it));
            }
        }
    }
    let mut _tagged: Vec<String> = Vec::new();
    for _it in &leads {
        if _resolved.contains(&_lead_key(_it)) {
            _tagged.push(format!("[已回收] {}", lead_tag_remove(_it)));
        } else if lead_tag(_it).is_some() {
            _tagged.push(_it.clone());
        } else {
            _tagged.push(format!("[未回收] {}", _it));
        }
    }
    leads = _tagged;
    let mut main = plot_section(new, "主线");
    if main.is_empty() {
        main = plot_section(old, "主线");
    }
    let mut hook = plot_section(new, "下一章接点");
    let mut src = "模型".to_string();
    if !hook.is_empty() && has_tail {
        let _th = plot_tail_hook(tail_s, NOVEL_HOOK_CHARS);
        let mut _same = true;
        if cur_port() != 0 {
            // 语义判断交给本地模型：这条接点是不是本章结尾那一刻？只答 是/否。
            let qc = format!(
                "只回答一个字：是 或 否。\n\n【这一章的结尾】\n{}\n\n\
【模型写的下一章接点】\n{}\n\n\
问题：这条接点描述的是不是本章结尾那一刻（同一场景、同一动作或最后一句）？\
如果它写的是本章中间发生过的事、不是结尾，答 否。",
                tail_chars(tail_s, 800),
                hook
            );
            let ac = match chat_auto(&qc, SYS_PROMPT, 8, 0.1) {
                Ok(rc) => {
                    if !rc.think_only {
                        rc.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if ac.starts_with("否") {
                _same = false;
            }
        }
        if !_same && !_th.is_empty() {
            hook = _th;
            src = "章节结尾（接点对不上）".to_string();
        }
    }
    if hook.is_empty() {
        hook = plot_tail_hook(tail_s, NOVEL_HOOK_CHARS);
        src = if !hook.is_empty() {
            "章节结尾".to_string()
        } else {
            "旧卡沿用".to_string()
        };
    }
    if hook.is_empty() {
        hook = plot_section(old, "下一章接点");
    }
    if hook.chars().count() > NOVEL_HOOK_CHARS {
        hook = tail_chars(&hook, NOVEL_HOOK_CHARS);
        let re = Regex::new(r"^.*?[。！？]").unwrap();
        let stripped = re.replace(&hook, "").into_owned();
        if !stripped.is_empty() {
            hook = stripped;
        }
    }
    let happened = _happened_merge(
        &plot_section(old, "已发生"),
        &plot_happened(name, 40),
    );
    // 故事线只留主线和已发生；线索/接点/杂项放「其他.md」，卡结构不再被撑乱。
    let body = format!(
        "主线：{}\n已发生：\n{}",
        if main.is_empty() { "（还没定）" } else { &main },
        if happened.is_empty() { "（还没写）" } else { &happened }
    );
    let misc_src = format!(
        "{}\n{}",
        plot_section(old, "其他"),
        plot_section(new, "其他")
    );
    let mut misc: Vec<String> = Vec::new();
    for _ln in misc_src.split('\n') {
        let _ln = _ln
            .trim()
            .trim_start_matches(|c| "-*·、 ".contains(c));
        if !_ln.is_empty() && !misc.iter().any(|x| x == _ln) {
            misc.push(_ln.to_string());
        }
    }
    // 物品/资源、时间线：旧行保留，新行只添没见过的；模型这两节漏交也不会把旧事实洗掉。
    let items = _plot_fact_merge(
        &plot_section(old, "物品与资源"),
        &plot_section(new, "物品与资源"),
        40,
    );
    let timeline = _plot_fact_merge(
        &plot_section(old, "时间线"),
        &plot_section(new, "时间线"),
        60,
    );
    let leads_txt = if leads.is_empty() {
        "（还没有线索）".to_string()
    } else {
        leads.join("\n")
    };
    let misc_txt = if misc.is_empty() {
        "（没有）".to_string()
    } else {
        misc.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
    };
    let other_body = format!(
        "在跑的线索：\n{}\n下一章接点：{}\n物品与资源：\n{}\n时间线：\n{}\n其他：\n{}",
        leads_txt,
        if hook.is_empty() { "（还没写）" } else { &hook },
        items,
        timeline,
        misc_txt
    );
    (body, other_body, added, upd, dedup, reverted, src)
}

// ---------------------------------------------------------------- 记忆更新（旧版 15589–15917）

/// 旧版 `_memory_ckpt`：这一章的记忆更新进度。按正文指纹存。
pub fn _memory_ckpt(d: &Path, chapter_path: &Path, body: &str) -> (PathBuf, Value) {
    let p = d.join(NOVEL_CKPT);
    let fp = sha1_hex12(body.as_bytes());
    let raw = _read(&p);
    let mut old: Value = if raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    };
    if !old.is_object() {
        old = json!({});
    }
    let chap_s = chapter_path.to_string_lossy().to_string();
    let same_chapter = old.get("chapter").and_then(Value::as_str) == Some(chap_s.as_str());
    let same_fp = old.get("fp").and_then(Value::as_str) == Some(fp.as_str());
    if !same_chapter || !same_fp {
        old = json!({"chapter": chap_s, "fp": fp, "cards": {}});
    }
    (p, old)
}

/// 旧版 `NOVEL_TWIN_ASK`：双胞胎对账提示词。
macro_rules! NOVEL_TWIN_ASK {
    () => {
        "下面是一本连载小说的人物状态卡，和它{}。只核一件事：怀孕／生产那一胎跟卡对不对得上。看两处：\n\
① 多胞：材料里那一胎是不是被写成多胞（双胞胎、双胎、两胞胎、两个都要剖这类），\
而卡上写的是两个人及以上各自怀着一名（各怀一个、单胎、腹中一名、肚子里是一个这类写法都算）。\n\
② 挂在谁身上：卡上写谁怀，材料里就是谁的肚子隆起／蠕动／怀孕；写到别的任何人身上都算对不上\
——最典型是写到男人身上，男人不该有那一胎的肚子。材料是计划行时还要留神「自己」指谁：\
让某人把手放在自己下腹上，那个「自己」指的是被叫的那个，不是下命令的；正文写歪了算这一处对不上。\n\
任一处对不上：回一句话，点名是哪几个人、材料里哪一句跟卡对不上，再说这一章该按哪边的口径写\
（要改就顺带提一句：选中这一章点「让模型改…」并点名这一条）。\n\
只照这两份材料里的字面判，别自己补设定、别顺手改人物、别改写材料；拿不准就算「无」，别硬报。\n\
两处都对得上、材料压根没提怀孕／生产、材料跟怀孕无关，一律算「无」。\n\
\n\
回话格式（照做，别加别的前缀、别写分析过程）：**第一个字符就得是「有」或「无」**。\n\
  有 → 「有」字后面换行，写报给作者的那一句话：点名是哪几个人、材料里哪一句跟卡对不上，\
再说这一章该按哪边的口径写（要改就顺带提一句：选中这一章点「让模型改…」并点名这一条）。\n\
  无 → 就写一个「无」字，后面什么都不写。别在「无」后面补交代话——\
写给核的人看的话（核过了／对得上／材料没提这类）写出来就成了报给作者的假冲突。\n\n\
【人物状态卡】\n{}\n\n【材料】\n{}\n"
    };
}

fn twin_wrap_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[\s*#>_~`\-–—·•「」『』【】\[\]()（）:：、。，,]+").unwrap()
    })
}

/// 旧版 `novel_twin_clash`：材料跟人物状态卡对不上 → 回一句报给作者的话；对得上回空串。
pub fn novel_twin_clash(name: &str, body: &str, label: &str) -> String {
    if body.trim().is_empty() || cur_port() == 0 {
        return String::new();
    }
    let card = novel_state_fmt(&_read(&_novel_dir(name).join("人物状态.md")));
    let prompt = format!(NOVEL_TWIN_ASK!(), label, card, body);
    let r = match chat_auto(&prompt, SYS_PROMPT, 600, 0.2) {
        Ok(r) => r,
        Err(_) => return String::new(),
    };
    let raw = if !r.think_only {
        r.text.trim().to_string()
    } else {
        String::new()
    };
    let t = twin_wrap_re().replace(&raw, "").into_owned();
    let v = if t.starts_with("无") {
        "无"
    } else if t.starts_with("有") {
        "有"
    } else {
        "第三类"
    };
    let raw_desc = if raw.is_empty() {
        "回话被 think_only 吞成空串".to_string()
    } else {
        let first = raw.chars().next().map(|c| c.to_string()).unwrap_or_default();
        format!("首字符 '{}'", first)
    };
    let v_note = match v {
        "无" => "（不报）",
        "有" => "（报给作者）",
        _ => "（原样交回，不替它决定）",
    };
    act_log(
        "小说工坊",
        &format!(
            "‖ 双胞胎对账（{}，材料 {} 字）：模型{}，判「{}」{}",
            label,
            body.chars().count(),
            raw_desc,
            v,
            v_note
        ),
    );
    if t.starts_with("无") {
        return String::new();
    }
    if let Some(rest) = t.strip_prefix("有") {
        return twin_wrap_re().replace(rest, "").into_owned();
    }
    raw
}

/// 旧版 `novel_update_memory`：写章途中会重入进来（同一线程已持锁，直接放行）。
pub fn novel_update_memory(
    name: &str,
    chapter_path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(msg) => {
            act_log("小说工坊", &format!("✗ {}", msg));
            return (false, msg);
        }
    };
    let out = _novel_update_memory(name, chapter_path, progress);
    drop(guard);
    out
}

fn set_done(prog: &mut Value, key: &str, v: Value) {
    if !prog.get("cards").map(|x| x.is_object()).unwrap_or(false) {
        prog["cards"] = json!({});
    }
    if let Some(cards) = prog.get_mut("cards").and_then(Value::as_object_mut) {
        cards.insert(key.to_string(), v);
    }
}

/// 旧版 `_novel_update_memory`：写完一章就更新长期记忆。
pub fn _novel_update_memory(
    name: &str,
    chapter_path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let d = _novel_dir(name);
    let body = _read(chapter_path);
    if body.trim().is_empty() {
        return (false, "章节文件是空的，没什么可更新的".to_string());
    }
    // 上一次更新记忆依据的那一章现在已经不在了 → 作者删过章……要在覆盖进度档之前读。
    let prev_raw = _read(&d.join(NOVEL_CKPT));
    let prev: Value = if prev_raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&prev_raw).unwrap_or_else(|_| json!({}))
    };
    let gone = prev
        .get("chapter")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let chap_s = chapter_path.to_string_lossy().to_string();
    let mut stale = String::new();
    if !gone.is_empty() && gone != chap_s && !Path::new(&gone).exists() {
        let gone_base = Path::new(&gone)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let no = _chapter_no(Path::new(&gone));
        stale = format!(
            "\n⚠ 上一次的记忆是按《{}》算的，那个文件现在不在了（删过章？）。\
故事线的「已发生」和前情摘要里可能还记着第 {} 章的事，\
下一章会跟一个已经不存在的章节打架。要清掉就选中那两张卡点「让模型改…」，\
要求写「第 {} 章已经删了，把它从已发生和前情摘要里去掉，别的不要动」",
            gone_base, no, no
        );
    }
    let (ckpt, mut prog) = _memory_ckpt(&d, chapter_path, &body);
    if !prog.get("cards").map(|x| x.is_object()).unwrap_or(false) {
        prog["cards"] = json!({});
    }
    let mut notes: Vec<String> = Vec::new();
    let mut fails: Vec<String> = Vec::new();
    let mut secs = 0.0f64;
    let mut step = 0usize;

    fn card_run(
        key: &str,
        tip: &str,
        prompt: &str,
        max_tokens: u64,
        progress: &mut dyn FnMut(&str, f64),
        prog: &mut Value,
        notes: &mut Vec<String>,
        fails: &mut Vec<String>,
        secs: &mut f64,
        step: &mut usize,
        ckpt: &Path,
        apply_fn: &mut dyn FnMut(&str, &Chat) -> String,
    ) {
        *step += 1;
        let last_ok = prog
            .get("cards")
            .and_then(|c| c.get(key))
            .and_then(|d| d.get("ok"))
            .map(py_truthy)
            .unwrap_or(false);
        if last_ok {
            let note = prog
                .get("cards")
                .and_then(|c| c.get(key))
                .and_then(|d| d.get("note"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{}：上次已更新", key));
            notes.push(note);
            return;
        }
        progress(
            &format!("正在更新{}…", tip),
            0.15 + 0.2 * (*step as f64),
        );
        let r = match chat_semantic_auto(prompt, SYS_PROMPT, max_tokens, 0.4) {
            Ok(r) => r,
            Err(e) => Chat {
                finish: e,
                ..Default::default()
            },
        };
        *secs += r.secs;
        let txt = r.text.trim().to_string();
        if r.think_only || txt.is_empty() {
            fails.push(format!(
                "{}：模型没返回内容（finish={}），再点一次「只更新记忆」补上",
                key, r.finish
            ));
            set_done(prog, key, json!({"ok": false}));
            let _ = _write(ckpt, &json_indent1(prog));
            return;
        }
        let first_line = txt.split('\n').next().unwrap_or("");
        let h = first_line.trim().trim_matches(|c| "。！ ".contains(c));
        if NO_CHANGE.iter().any(|x| *x == h) {
            let note = format!("{}：这一章没动到，保持原样", key);
            set_done(prog, key, json!({"ok": true, "note": note}));
            notes.push(note);
            let _ = _write(ckpt, &json_indent1(prog));
            return;
        }
        let note = apply_fn(&txt, &r);
        set_done(prog, key, json!({"ok": true, "note": note}));
        notes.push(note);
        let _ = _write(ckpt, &json_indent1(prog));
    }

    let head = format!("《{}》刚写完新的一章。\n\n【新写的这一章全文】\n{}\n\n", name, body);
    let tail = "\n这一章没有让这张卡发生任何变化时，只输出「（不变）」，不要输出别的。\
不要重复卡里已有的内容，不要抄正文原文。";
    let mut n = _chapter_no(chapter_path);
    if n == 0 {
        n = novel_chapters(name).len() as i64;
    }

    // ① 先拿这一章的一句话：故事线的「已发生」要靠它重建
    let mut apply_oneline = |txt: &str, _r: &Chat| -> String {
        // 模型有时不听"只输出一行"，把四段全交回来；那就先按标题把这一段抠出来，
        // 免得挑到【前情摘要】里出现的"第N章"。
        let sec_map = sections(txt, &["本章一句话"]);
        let extracted = sec_map.get("本章一句话").cloned().unwrap_or_default();
        let txt_src = if !extracted.is_empty() {
            extracted
        } else {
            txt.to_string()
        };
        let lines: Vec<String> = txt_src
            .split('\n')
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| x.to_string())
            .collect();
        let mut one = String::new();
        let re_ch = Regex::new(r"第\s*\d+\s*章").unwrap();
        for x in &lines {
            // 模型常常还是把【本章一句话】这个标题带上
            if re_ch.is_match(x) {
                one = x.clone();
                break;
            }
        }
        let base = if !one.is_empty() {
            one
        } else if let Some(l) = lines.first() {
            l.clone()
        } else {
            String::new()
        };
        let re_pref = Regex::new(r"^【[^】]*】\s*").unwrap();
        let one = re_pref.replace(&base, "").trim().to_string();
        let re_line =
            Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.*?)[：:]\s*(.+)$").unwrap();
        if let Some(c) = re_line.captures(&one) {
            let no = c
                .get(1)
                .and_then(|m| m.as_str().parse::<i64>().ok())
                .unwrap_or(0);
            let title = c.get(2).map(|m| m.as_str().trim()).unwrap_or("");
            let oneline = c.get(3).map(|m| m.as_str()).unwrap_or("");
            novel_outline_mark_written(name, no, title, oneline);
        } else {
            novel_outline_mark_written(name, n, "", &one);
        }
        "本章一句话：已写进大纲【已写章节】".to_string()
    };
    let prompt1 = format!(
        "{}{}{}",
        head,
        format!(
            "请给这一章写一行内容摘要，格式「第{}章 章名：这一章发生了什么」，\
不超过 40 个字，章名照正文第一行抄。只输出这一行。",
            n
        ),
        tail
    );
    card_run(
        "本章一句话",
        "大纲【已写章节】",
        &prompt1,
        192,
        &mut *progress,
        &mut prog,
        &mut notes,
        &mut fails,
        &mut secs,
        &mut step,
        &ckpt,
        &mut apply_oneline,
    );

    // ② 人物状态：按姓名合并，这一章没出场的人原样保留
    let old_cast = novel_state_fmt(&_read(&d.join("人物状态.md")));
    let old_cast_show = if old_cast.is_empty() {
        "（空的）".to_string()
    } else {
        old_cast.clone()
    };
    let prompt2 = format!(
        "{}【旧的人物状态卡】\n{}\n\n只输出这一章里状态发生变化的人物，以及这一章新出场的人物。每人一块：\n\
旧卡里已经有的人，块标题照抄【旧的人物状态卡】里那个写法，一个字都别改\
（别加括号、别加身份、别换昵称）；只有旧卡里没有、这一章才新出场的才用新标题。\n\
## 姓名\n\
- 性别：…\n\
- 年龄：…（截至第N章，或出生年）\n\
- 身份：…\n\
- 位置：…\n\
- 状态：[进行中] 具体事实（第N章）\n\
- 状态：[未开始] 计划/约定（第N章）\n\
- 状态：[不可逆] 具体事实（第N章）\n\
- 目标：…\n\
- 关系：…\n\
状态事实只写已经写出来的章节里能核对的事，每条带章号；涉及人数/数量的要写明具体数量；\
按生命周期标[进行中]/[未开始]/[已终结]/[不可逆]：还没发生的计划只能标[未开始]，\
不许写成已经发生；旧卡里不可逆/已终结的事实必须原样保留；\
标着 [作者确认] 的那几条是作者写章前问答里当面答过的口径，也原样保留，标记别改。\n\
这一章没出场、状态没变的人不要写，程序会原样保留他们。{}",
        head, old_cast_show, tail
    );
    {
        let mut apply_cast = |txt: &str, _r: &Chat| -> String {
            let (merged, changed, added, kept) = cast_merge(&old_cast, txt);
            if merged.trim().is_empty() {
                return "人物状态：模型给的内容认不出人名，这张卡没动".to_string();
            }
            let p = d.join("人物状态.md");
            if !old_cast.is_empty() {
                let _ = _write(&bak_path(&p), &old_cast);
            }
            let _ = _write(&p, &format!("# 人物状态\n\n{}\n", merged));
            format!(
                "人物状态：改 {} 人 / 新增 {} 人 / {} 人原样保留",
                changed, added, kept
            )
        };
        card_run(
            "人物状态",
            "人物状态",
            &prompt2,
            1536,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_cast,
        );
    }

    // ③ 故事线：线索按主键合并，「已发生」照大纲重建，不让模型自己维护
    let old_story = _read(&d.join("故事线.md"));
    let old_other = _read(&d.join("其他.md"));
    let old_plot = if !old_other.trim().is_empty() {
        format!("{}\n\n{}", old_story, old_other)
    } else {
        old_story.clone()
    };
    let old_plot_show = if old_plot.is_empty() {
        "（空的）".to_string()
    } else {
        old_plot.clone()
    };
    let prompt3 = format!(
        "{}【旧的故事线卡】\n{}\n\n只输出下面五节，标题各占一行：\n\
在跑的线索：每条一行，格式「[未回收] 或 [已回收] 线索内容（第N章埋 / 第N章收）」。\
只写这一章新埋的、或者状态变了的线索；旧线索不要整份重抄，程序按线索内容合并。\
每条前面必须写[未回收]或[已回收]；没写的按[未回收]算。\
**新埋的线索必须在本章正文里有明确依据**（写出来的人/事/物），程序会问模型核对，\
正文里找不到的不收。\
只有这一章正文里**明确写出揭晓或解决**的线索才能标[已回收]，一章最多标 2 条；\
只是又提了一嘴、或者更扑朔迷离的，一律保持[未回收]。\n\
下一章接点：这一章**最后停在哪一刻**——什么场景、谁在场、最后一个动作或最后一句话，\
下一章顺着哪个动作往下写。不超过 120 个字，别写成小作文。\n\
这一节必须写，而且必须按上面这一章的**结尾**写：不许留空，也不许照抄旧卡里那条\
（旧卡那条指的是上一章之前那一刻，照抄就等于让下一章把已经写过的情节再演一遍）。\n\
物品与资源：只写这一章新出现或有变化的物品、钱款、证件、信物、武器、药物等，\
每条一行，格式「持有者｜物品｜状态（第N章）」；丢失、用掉、送人、转手、找回、\
消耗数量都要写清。旧卡里没变化的不要重抄，程序按内容合并。\n\
时间线：只写这一章能定住时间顺序的事，每条一行，格式「第N章｜时间/地点｜发生了什么」；\
旧的不重抄，程序按内容合并。\n\
其他：不属于其他记忆卡的杂项（模型自己觉得该记住的约定、称呼习惯、伏笔外的细节），\
每条一行，最多 10 条；没有就写「（没有）」。旧卡的「其他」不整份重抄，程序按内容合并。\n\
「主线」和「已发生」不用你写，程序自己维护。{}",
        head, old_plot_show, tail
    );
    {
        let mut apply_plot = |txt: &str, _r: &Chat| -> String {
            let (built, other_built, added, upd, dedup, reverted, src) =
                plot_build(name, &old_plot, txt, Some(&body));
            let p = d.join("故事线.md");
            let po = d.join("其他.md");
            if !old_story.is_empty() {
                let _ = _write(&bak_path(&p), &old_story);
            }
            if !old_other.is_empty() {
                let _ = _write(&bak_path(&po), &old_other);
            }
            let _ = _write(&p, &format!("# 故事线\n\n{}\n", built));
            let _ = _write(&po, &format!("# 其他\n\n{}\n", other_built));
            let rev_txt = if reverted > 0 {
                format!(
                    "；⚠ 模型一口气把 {} 条线索标成[已回收]，超过一章 {} 条的上限，\
多出来的已打回[未回收]",
                    reverted + NOVEL_LEAD_MAX_CLOSE,
                    NOVEL_LEAD_MAX_CLOSE
                )
            } else {
                String::new()
            };
            let src_txt = match src.as_str() {
                "模型" => String::new(),
                "章节结尾" => format!(
                    "；⚠ 模型这次没交「下一章接点」，程序拿第 {} 章的结尾原文\
兜了底。不兜的话卡里会留着上一章的接点，下一章照着写就会\
把已经写过的情节再演一遍",
                    n
                ),
                "章节结尾（接点对不上）" => format!(
                    "；⚠ 模型交的「下一章接点」和本章结尾对不上，\
已改用第 {} 章的结尾原文",
                    n
                ),
                "旧卡沿用" => format!(
                    "；⚠ 模型这次没交「下一章接点」，卡里还是旧的那一条\
（指的是第 {} 章之前那一刻），下一章可能重复剧情。\
再点一次「只更新记忆」试试",
                    n - 1
                ),
                _ => String::new(),
            };
            let count = _lead_items(&plot_section(&other_built, "在跑的线索")).len();
            format!(
                "故事线：线索新增 {} / 更新 {} / 合并掉重复 {}，现在共 {} 条{}{}",
                added, upd, dedup, count, rev_txt, src_txt
            )
        };
        card_run(
            "故事线",
            "故事线",
            &prompt3,
            1536,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_plot,
        );
    }

    // ④ 前情摘要：这张是滚动摘要，必须整份重写，但只重写它自己
    let old_sum = _read(&d.join("前情摘要.md"));
    let old_sum_show = if old_sum.is_empty() {
        "（空的）".to_string()
    } else {
        old_sum.clone()
    };
    let prompt4 = format!(
        "{}【旧的前情摘要】\n{}\n\n把旧摘要和这一章合并成一份完整摘要：按时间顺序讲清楚到目前为止发生过什么，\
人物尽量写姓名，不要只用「妻子/母亲/父亲」这类身份词指代，避免下一章把它们当成新人物；\
保留所有还没揭晓的伏笔、约定、悬念和人物动机；已经过时的细节可以压缩，\
但不要超过 1500 个汉字。只输出摘要正文，不要标题。{}",
        head, old_sum_show, tail
    );
    {
        let mut apply_sum = |txt: &str, r: &Chat| -> String {
            let p = d.join("前情摘要.md");
            // 提示词说了「不要标题」，它还是会把「# 前情摘要」带回来；再套一层就成了两个标题
            let _t = Regex::new(r"^\s*#*\s*前情摘要\s*\n?")
                .unwrap()
                .replace(txt.trim(), "")
                .trim()
                .to_string();
            if !old_sum.is_empty() {
                let _ = _write(&bak_path(&p), &old_sum);
            }
            let _ = _write(&p, &format!("# 前情摘要\n\n{}\n", _t));
            let cut_txt = if r.finish == "length" {
                format!(
                    "，⚠ 写到 {} token 被截断，可能不完整，再点一次「只更新记忆」补上",
                    r.tokens
                )
            } else {
                String::new()
            };
            format!(
                "前情摘要：{} 字{}",
                _style_norm(&_t).chars().count(),
                cut_txt
            )
        };
        card_run(
            "前情摘要",
            "前情摘要",
            &prompt4,
            2048,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_sum,
        );
    }

    // ⑤ 伏笔清单（12-05）：这一章回收了哪几条，核证据后改标记；手改版只改标记不加新伏笔
    notes.push(novel_foreshadow_update(
        name,
        n,
        &body,
        &mut *progress,
    ));
    // ⑥ 双胞胎对账（12-12）：正文跟人物状态卡对不上就报一句，不拦。
    let _tw = novel_twin_clash(name, &body, "这一章的正文");
    if !_tw.is_empty() {
        notes.push(_tw);
    }
    // ⑦ 性别错位对账（12-12）：正文那一道只在生成后跑……这里再扫一遍四张卡，扫到就改。
    let _sx = _novel_sex_of(name);
    for _cf in ["人物状态.md", "故事线.md", "其他.md", "前情摘要.md"] {
        let _cp = d.join(_cf);
        if !_cp.is_file() {
            continue;
        }
        let _ct = _read(&_cp);
        let (_new, _sm) = novel_fix_sex_slip(&_ct, Some(&_sx));
        if _sm.is_empty() {
            continue;
        }
        if _new != _ct {
            let _ = _write(&_cp, &_new);
        }
        notes.push(format!("{}{}", _cf.replace(".md", ""), _sm));
    }
    // 本章时间线节点：只替换本章的节点，旧章节点与作者锁定节点不动。
    let _tl_no = _chapter_no(chapter_path);
    if _tl_no > 0 {
        progress("时间线：正在提取本章重要节点…", 0.97);
        let (_tl_ok, _tl_msg) = timeline_apply_chapter(name, _tl_no, &body);
        if !_tl_msg.is_empty() {
            notes.push(_tl_msg);
        }
        let _ar_msg = novel_archive_maybe(name, _tl_no, progress);
        if !_ar_msg.is_empty() {
            notes.push(_ar_msg);
        }
    }
    if !fails.is_empty() && notes.is_empty() {
        return (false, format!("{}{}", fails.join("；"), stale));
    }
    let joined = notes
        .into_iter()
        .chain(fails.into_iter())
        .collect::<Vec<_>>()
        .join("；");
    (
        true,
        format!("{}；用时 {:.0} 秒{}", joined, secs, stale),
    )
}

// ---------------------------------------------------------------- 保存点（旧版 15931–16176）

/// 旧版 `_snap_root`：`<书>/保存点`。
pub fn _snap_root(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_SNAP_DIR)
}

/// 旧版 `novel_snap_save`：把当前这本书整套存进 `<书>/保存点/<时间戳>/`。
pub fn novel_snap_save(name: &str, label: &str, title: &str) -> (bool, String, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (
            false,
            format!("《{}》这本书不在了（作品目录里找不到）", name),
            String::new(),
        );
    }
    let root = _snap_root(name);
    let ts0 = stamp();
    let mut p = root.join(&ts0);
    let mut n = 2usize;
    while p.exists() {
        // 同一秒连存两次不能互相盖掉
        p = root.join(format!("{}.{}", ts0, n));
        n += 1;
    }
    let ts = basename(&p);
    let res: std::io::Result<(bool, String, String)> = (|| {
        std::fs::create_dir_all(p.join("记忆卡"))?;
        std::fs::create_dir_all(p.join("章节"))?;
        let mut cards: Vec<Value> = Vec::new();
        let mut miss: Vec<String> = Vec::new();
        for fn_ in NOVEL_SNAP_CARDS {
            let src = d.join(fn_);
            if !src.exists() {
                miss.push(strip_md(fn_));
                continue;
            }
            std::fs::copy(&src, p.join("记忆卡").join(fn_)).map(|_| ())?;
            cards.push(json!([
                strip_md(fn_),
                _style_norm(&_read(&src)).chars().count()
            ]));
        }
        let chs = novel_chapters(name);
        for c in &chs {
            std::fs::copy(c, p.join("章节").join(basename(c))).map(|_| ())?;
        }
        // 分镜/（他 12-04 批的："存档也要保存镜像"）：每章的关联文件原样拷进去。
        let mut n_sb = 0usize;
        let sb_src = d.join(NOVEL_STORYBOARD_DIR);
        if sb_src.is_dir() {
            for f in list_md(&sb_src) {
                std::fs::create_dir_all(p.join(NOVEL_STORYBOARD_DIR))?;
                std::fs::copy(&f, p.join(NOVEL_STORYBOARD_DIR).join(basename(&f)))
                    .map(|_| ())?;
                n_sb += 1;
            }
        }
        let nj = d.join("novel.json");
        if nj.exists() {
            std::fs::copy(&nj, p.join("novel.json")).map(|_| ())?;
        }
        let size = dir_size_bytes(&p);
        let ch_names: Vec<String> = chs.iter().map(|c| basename(c)).collect();
        let max_no = chs.iter().map(|c| _chapter_no(c)).max().unwrap_or(0);
        let msg = format!(
            "保存点 {}{}（{}）：{} 张卡{}＋{} 章正文{}，{:.1} KB",
            ts,
            if !title.is_empty() {
                format!("「{}」", title)
            } else {
                String::new()
            },
            label,
            cards.len(),
            if !miss.is_empty() {
                format!("（缺 {}）", miss.join("、"))
            } else {
                String::new()
            },
            chs.len(),
            if n_sb > 0 {
                format!("＋{} 份分镜", n_sb)
            } else {
                String::new()
            },
            size as f64 / 1024.0
        );
        let man = json!({
            "ts": ts,
            "label": label,
            "title": title,
            "cards": cards,
            "missing": miss,
            "chapters": ch_names,
            "storyboards": n_sb,
            "max_no": max_no,
            "bytes": size,
            "when": when_now()
        });
        _write(&p.join("manifest.json"), &json_indent1(&man))
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        Ok((true, msg, ts.clone()))
    })();
    match res {
        Ok(v) => v,
        Err(exc) => {
            let _ = std::fs::remove_dir_all(&p);
            (false, format!("存不下：{}", os_err(&exc)), String::new())
        }
    }
}

/// 旧版 `novel_snap_delete`：删掉一个保存点。
pub fn novel_snap_delete(name: &str, ts: &str, hard: bool) -> (bool, String) {
    let p = _snap_root(name).join(ts);
    if !p.is_dir() {
        return (
            false,
            format!("保存点 {} 已经不在了（可能刚删过）", ts),
        );
    }
    if hard {
        match std::fs::remove_dir_all(&p) {
            Ok(_) => {
                act_log(
                    "小说工坊",
                    &format!("《{}》彻底删除保存点 {}", name, ts),
                );
                return (true, format!("已彻底删掉保存点 {}（没进回收站）", ts));
            }
            Err(exc) => {
                return (
                    false,
                    format!("删不掉（{}）：{}", os_err(&exc), p.display()),
                );
            }
        }
    }
    let base = _novel_dir(name).join(NOVEL_TRASH).join("保存点");
    if let Err(exc) = std::fs::create_dir_all(&base) {
        return (
            false,
            format!("删不掉（{}）：{}", os_err(&exc), p.display()),
        );
    }
    let stamp_v = stamp();
    let mut dst = base.join(format!("{}.{}", ts, stamp_v));
    let mut n = 2usize;
    while dst.exists() {
        dst = base.join(format!("{}.{}-{}", ts, stamp_v, n));
        n += 1;
    }
    if let Err(exc) = move_path(&p, &dst) {
        return (
            false,
            format!("删不掉（{}）：{}", os_err(&exc), p.display()),
        );
    }
    let note = format!(
        "《{}》删掉的保存点挪在这里，一个目录一个点。\n\
要还原：把对应目录搬回 {}，并去掉名字里第二个日期后缀（\".{}\" 这一段），\
界面上就能重新看到它。\n",
        name,
        _snap_root(name).display(),
        stamp_v
    );
    let _ = _write(&base.join("_还原说明.txt"), &note);
    let bn = basename(&dst);
    act_log(
        "小说工坊",
        &format!(
            "《{}》删掉保存点 {}（挪进 回收站/保存点/{}）",
            name, ts, bn
        ),
    );
    (
        true,
        format!(
            "已删掉保存点 {}：整个目录挪进了 回收站/保存点/{}（要还原就搬回 保存点/ 并去掉第二个日期后缀）",
            ts, bn
        ),
    )
}

/// 旧版 `novel_snap_list`：保存点清单，新的在前。
pub fn novel_snap_list(name: &str) -> Vec<Value> {
    let mut entries = list_entries(&_snap_root(name));
    entries.sort_by(|a, b| {
        let ta = entry_mtime(a);
        let tb = entry_mtime(b);
        tb.partial_cmp(&ta)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| basename(b).cmp(&basename(a)))
    });
    let mut rows: Vec<Value> = Vec::new();
    for p in entries {
        if !p.is_dir() {
            continue;
        }
        let raw = _read(&p.join("manifest.json"));
        let mut man: Value = if raw.is_empty() {
            json!({})
        } else {
            match serde_json::from_str::<Value>(&raw) {
                Ok(v) => v,
                Err(_) => json!({}),
            }
        };
        if !man.is_object() {
            man = json!({});
        }
        if man.as_object().map(|o| o.is_empty()).unwrap_or(true) {
            let chs = list_md(&p.join("章节"));
            let cards: Vec<Value> = list_md(&p.join("记忆卡"))
                .iter()
                .map(|f| {
                    json!([
                        strip_md(&basename(f)),
                        _style_norm(&_read(f)).chars().count()
                    ])
                })
                .collect();
            let ch_names: Vec<String> = chs.iter().map(|c| basename(c)).collect();
            let max_no = chs.iter().map(|c| _chapter_no(c)).max().unwrap_or(0);
            let bytes = dir_size_bytes(&p);
            man = json!({
                "ts": basename(&p),
                "label": "手动",
                "title": "",
                "cards": cards,
                "chapters": ch_names,
                "max_no": max_no,
                "bytes": bytes
            });
        }
        if let Some(obj) = man.as_object_mut() {
            obj.insert(
                "dir".to_string(),
                json!(p.to_string_lossy().to_string()),
            );
        }
        rows.push(man);
    }
    rows
}

/// 旧版 `novel_snap_restore`：回到某个保存点：记忆卡＋正文＋账本一起换回去。
pub fn novel_snap_restore(name: &str, ts: &str, backup: bool) -> (bool, String) {
    let src = _snap_root(name).join(ts);
    if !src.is_dir() {
        return (
            false,
            format!("保存点 {} 已经不在了（被清掉过？重新存一个）", ts),
        );
    }
    let raw = _read(&src.join("manifest.json"));
    let _man: Value = if raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    };
    let mut want_cards: Vec<String> = list_md(&src.join("记忆卡"))
        .iter()
        .map(|f| basename(f))
        .collect();
    want_cards.sort();
    let mut want_ch: Vec<String> = list_md(&src.join("章节"))
        .iter()
        .map(|f| basename(f))
        .collect();
    want_ch.sort();
    if want_cards.is_empty() && want_ch.is_empty() {
        return (
            false,
            format!(
                "保存点 {} 里既没有记忆卡也没有正文，退不回去\
（这个点是在书还没内容时存的？）",
                ts
            ),
        );
    }
    let guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(_) => {
            return (
                false,
                "这本书正被另一路写着（写章／改章没结束），\
等它完了再回退，不然两路会互相盖掉"
                    .to_string(),
            );
        }
    };
    let d = _novel_dir(name);
    let trash = d.join(NOVEL_TRASH).join("回退剔除").join(ts);
    let mut rep: Vec<String> = Vec::new();
    let mut newts = String::new();
    if backup {
        let (ok, keep, newts2) = novel_snap_save(name, "回退前留底", "");
        if !ok {
            drop(guard);
            return (false, format!("回退前先保存现在这版就失败了：{}", keep));
        }
        newts = newts2;
        rep.push(format!("现在这版已存成保存点 {}", newts));
    }
    let run: std::io::Result<()> = (|| {
        let mut kept: Vec<String> = Vec::new();
        if !backup {
            // 不另存保存点（他嫌列表里越退越多），但把要盖掉的记忆卡挪进回收站留个底
            for fn_ in NOVEL_SNAP_CARDS {
                let p0 = d.join(fn_);
                if !p0.exists() {
                    continue;
                }
                std::fs::create_dir_all(trash.join("记忆卡"))?;
                std::fs::copy(&p0, trash.join("记忆卡").join(fn_)).map(|_| ())?;
                kept.push(strip_md(fn_));
            }
        }
        for fn_ in &want_cards {
            std::fs::copy(
                src.join("记忆卡").join(fn_.as_str()),
                d.join(fn_.as_str()),
            )
            .map(|_| ())?;
        }
        let back: Vec<String> = NOVEL_SNAP_CARDS
            .iter()
            .filter(|fn_| {
                !want_cards.iter().any(|x| x.as_str() == **fn_) && d.join(**fn_).exists()
            })
            .map(|fn_| strip_md(fn_))
            .collect();
        for cn in &back {
            // 那个点还没有的卡，退回成占位而不是留着旧内容
            _write(
                &d.join(format!("{}.md", cn)),
                &format!("# {}\n\n（保存点 {} 那时这张卡还不存在。）\n", cn, ts),
            )
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }
        std::fs::create_dir_all(src.join("章节"))?;
        let have: HashSet<String> = novel_chapters(name).iter().map(|p| basename(p)).collect();
        let mut moved: Vec<String> = Vec::new();
        let mut chs = novel_chapters(name);
        chs.sort();
        for p in &chs {
            let b = basename(p);
            if want_ch.iter().any(|x| x == &b) {
                continue;
            }
            std::fs::create_dir_all(&trash)?;
            let dst = trash.join(&b);
            std::fs::rename(p, &dst)?;
            moved.push(b);
        }
        let mut restored: Vec<String> = Vec::new();
        for b in &want_ch {
            if have.contains(b) {
                continue; // 那个点有、现在没有 → 从保存点补回来
            }
            std::fs::copy(src.join("章节").join(b), d.join("章节").join(b))
                .map(|_| ())?;
            restored.push(b.clone());
        }
        let snap_nj = src.join("novel.json");
        if snap_nj.exists() {
            std::fs::copy(&snap_nj, d.join("novel.json")).map(|_| ())?;
        }
        // 分镜/（他 12-04 批的："回档也要回去"）：回档必须回到快照当时的状。
        let cur_sb = d.join(NOVEL_STORYBOARD_DIR);
        let snap_sb = src.join(NOVEL_STORYBOARD_DIR);
        let sb_before = if cur_sb.is_dir() {
            list_md(&cur_sb).len()
        } else {
            0
        };
        let mut sb_set: Vec<String> = Vec::new();
        if sb_before > 0 {
            let tbase = d.join(NOVEL_TRASH).join(format!("分镜-回档前-{}", ts));
            let mut tdst = tbase.clone();
            let mut tn = 2usize;
            while tdst.exists() {
                tdst = PathBuf::from(format!("{}-{}", tbase.to_string_lossy(), tn));
                tn += 1;
            }
            move_path(&cur_sb, &tdst)?;
            sb_set.push(format!(
                "回档前的 {} 份挪进了 {}",
                sb_before,
                relpath(&tdst, &d)
            ));
        }
        let mut want_sb: Vec<String> = if snap_sb.is_dir() {
            list_md(&snap_sb).iter().map(|f| basename(f)).collect()
        } else {
            Vec::new()
        };
        want_sb.sort();
        std::fs::create_dir_all(&cur_sb)?;
        for f in &want_sb {
            std::fs::copy(snap_sb.join(f), cur_sb.join(f)).map(|_| ())?;
        }
        sb_set.insert(0, format!("分镜 {} 份 → {} 份", sb_before, want_sb.len()));
        rep.push(format!(
            "记忆卡换回 {} 张{}",
            want_cards.len(),
            if !back.is_empty() {
                format!("；那张点那时还没有，写成占位：{}", back.join("、"))
            } else {
                String::new()
            }
        ));
        rep.push(format!(
            "正文 {} 章 → {} 章",
            have.len(),
            want_ch.len()
        ));
        if !moved.is_empty() {
            let names: Vec<String> = moved.iter().take(6).map(|x| strip_md(x)).collect();
            rep.push(format!(
                "比这个点晚写的 {} 章已挪进 回收站/回退剔除/{}/：{}{}",
                moved.len(),
                ts,
                names.join("、"),
                if moved.len() > 6 { "…" } else { "" }
            ));
        }
        if !kept.is_empty() {
            rep.push(format!(
                "现在这版的记忆卡留在 回收站/回退剔除/{}/记忆卡/（不是保存点）",
                ts
            ));
        }
        if !restored.is_empty() {
            let names: Vec<String> = restored.iter().take(6).map(|x| strip_md(x)).collect();
            rep.push(format!(
                "从保存点补回 {} 章：{}",
                restored.len(),
                names.join("、")
            ));
        }
        rep.push(format!(
            "{}{}",
            sb_set.join("；"),
            if want_sb.is_empty() {
                "（老快照没有 分镜/，回档后就是没有）"
            } else {
                ""
            }
        ));
        Ok(())
    })();
    if let Err(exc) = run {
        let tail = if !newts.is_empty() {
            format!(
                "\n现在这版的留底在 保存点/{}，手工把里面的文件拷回去就能恢复",
                newts
            )
        } else {
            String::new()
        };
        drop(guard);
        return (
            false,
            format!(
                "回退中途出错（{}）：{}{}",
                os_err(&exc),
                rep.join("；"),
                tail
            ),
        );
    }
    act_log(
        "小说工坊",
        &format!("《{}》回到保存点 {}：{}", name, ts, rep.join("；")),
    );
    drop(guard);
    (
        true,
        format!("《{}》已回到 {}。{}", name, ts, rep.join("；")),
    )
}



