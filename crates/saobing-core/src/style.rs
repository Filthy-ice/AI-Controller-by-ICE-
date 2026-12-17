//! 文笔库：把用户认可的原文段落＋标签存下来，写作时按标签检索出来当技法参考，并做重复率自检。
//! 口径照旧版 `llama-console.py:6890-` 的文笔库段与 `style-cli.py` 的子命令。
//!
//! 已搬：索引、条目 md、编号占用、队列、查重、按标签检索、参考块拼接、向量检索（8089 编码器）、
//! 让模型自动打标签（praise）、分块提取（harvest，含逐字闸门与断点续读）。
//! 还没搬：人物表（按身份／关系筛）、场景筛选、ST 世界书导出——调用方必须把这些说出来。

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use regex::Regex;
use serde_json::{json, Map, Value};

use crate::novel;
use crate::paths::Paths;
use crate::srv;

// ---------------------------------------------------------------- 常量（逐条照旧版）
/// `llama-console.py:6898`
pub const DIRNAME: &str = "文笔库";
pub const SUB_ENTRIES: &str = "条目";
pub const SUB_QUEUE: &str = ".队列.json";
pub const SUB_CKPT: &str = ".进度";
pub const SUB_BUSY: &str = ".编号占用.json";
pub const SUB_VEC: &str = "向量";
pub const SUB_CAST: &str = ".人物";
pub const SUB_TRASH: &str = "回收站";
pub const LOCK_FILE: &str = ".编号.lock";
/// `llama-console.py:6902`：连着 12 个汉字一样才算"像抄的"
pub const GRAM: usize = 12;
/// `llama-console.py:6906`：实测正常写作 0～0.163%，阈值取三倍多
pub const MAX_OVERLAP: f64 = 0.005;
/// `llama-console.py:6907`
pub const MAX_CHARS: usize = 1200;
/// `llama-console.py:6914`
pub const EMBED_URL: &str = "http://127.0.0.1:8089/v1/embeddings";
pub const EMBED_TIMEOUT_SECS: u64 = 10;
/// `llama-console.py:6920`
pub const COS_MIN: f64 = 0.55;
/// `llama-console.py:6921`
pub const RRF_K: u32 = 60;
/// `llama-console.py:7026`
pub const QUEUE_MAX_ENTRIES: u64 = 60;

pub fn default_root(p: &Paths) -> PathBuf {
    p.home.join(DIRNAME)
}

pub fn entries_dir(root: &Path) -> PathBuf {
    root.join(SUB_ENTRIES)
}

pub fn index_path(root: &Path) -> PathBuf {
    root.join("index.json")
}

pub fn queue_path(root: &Path) -> PathBuf {
    root.join(SUB_QUEUE)
}

pub fn busy_path(root: &Path) -> PathBuf {
    root.join(SUB_BUSY)
}

pub fn vec_dir(root: &Path) -> PathBuf {
    root.join(SUB_VEC)
}

// ---------------------------------------------------------------- 归一化与重复率

fn is_punct(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '，' | '。'
                | '、'
                | '；'
                | '：'
                | '？'
                | '！'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '（'
                | '）'
                | '《'
                | '》'
                | '〈'
                | '〉'
                | '【'
                | '】'
                | '…'
                | '—'
                | '～'
                | '·'
                | ','
                | '.'
                | '!'
                | '?'
                | ';'
                | ':'
                | '"'
                | '\''
                | '('
                | ')'
                | '['
                | ']'
                | '<'
                | '>'
                | '~'
                | '-'
        )
}

/// 旧版 `_style_norm`：去标点与空白，字序不动。
pub fn norm(text: &str) -> String {
    text.chars().filter(|c| !is_punct(*c)).collect()
}

/// 旧版 `_style_norm_map`：去标点的同时记下每个字在原文里的下标。
pub fn norm_map(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut chars = Vec::new();
    let mut idx = Vec::new();
    for (i, ch) in text.char_indices() {
        if !is_punct(ch) {
            chars.push(ch);
            idx.push(i);
        }
    }
    (chars, idx)
}

/// 旧版 `style_grams`：去标点后按步长取 n 字窗口。步长 4 是入库去重用，1 是查重扫描用。
pub fn grams(text: &str, n: usize, step: usize) -> HashSet<String> {
    let s: Vec<char> = norm(text).chars().collect();
    if s.len() < n || step == 0 {
        return HashSet::new();
    }
    let mut out = HashSet::new();
    let mut i = 0;
    while i + n <= s.len() {
        out.insert(s[i..i + n].iter().collect());
        i += step;
    }
    out
}

/// 旧版 `_bigrams`：相邻两字，做字面重合打分用。
pub fn bigrams(text: &str) -> HashSet<String> {
    let s: Vec<char> = norm(text).chars().collect();
    let mut out = HashSet::new();
    for w in s.windows(2) {
        out.insert(w.iter().collect());
    }
    out
}

/// 旧版 `_jac`
pub fn jac(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    inter / union
}

/// 新写的文字跟一堆旧文字的重复程度：返回（命中率, [像抄的片段…]）。
/// 命中率＝新文里落在旧文 12 字窗口上的位置占比（旧版 `style_overlap`）。
pub fn overlap(new: &str, olds: &[String]) -> (f64, Vec<String>) {
    let mut pool: HashSet<String> = HashSet::new();
    let mine = norm(new);
    for o in olds {
        if norm(o) == mine {
            // 拿一章去跟"包含它自己"的书比必然 100%，跳过
            continue;
        }
        pool.extend(grams(o, GRAM, 1));
    }
    let (chars, idx) = norm_map(new);
    let n = GRAM;
    if pool.is_empty() || chars.len() < n {
        return (0.0, Vec::new());
    }
    let total = chars.len() - n + 1;
    let mut frags: Vec<(usize, usize)> = Vec::new();
    let mut hits = 0usize;
    for i in 0..total {
        let w: String = chars[i..i + n].iter().collect();
        if !pool.contains(&w) {
            continue;
        }
        hits += 1;
        // 旧版：i <= 上一段的结尾 - n + 2 就算同一段（窗口有重叠）
        let merge = frags
            .last()
            .map(|l| i as i64 <= l.1 as i64 - n as i64 + 2)
            .unwrap_or(false);
        if merge {
            frags.last_mut().unwrap().1 = i + n - 1;
        } else {
            frags.push((i, i + n - 1));
        }
    }
    frags.sort_by_key(|f| f.0 as i64 - f.1 as i64);
    let mut out = Vec::new();
    for (a, b) in frags.into_iter().take(5) {
        let start = idx[a];
        let last_byte = idx[b.min(idx.len() - 1)];
        let end = last_byte
            + new[last_byte..].chars().next().map(|c| c.len_utf8()).unwrap_or(0);
        let cut = &new[start..end];
        if norm(cut).chars().count() >= n {
            out.push(cut.to_string());
        }
    }
    (hits as f64 / total as f64, out)
}

// ---------------------------------------------------------------- 索引与条目

/// 索引里的一行。未知键原样保留（`rest`），别人（旧版）写进去的字段我们写回时不许丢。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Row {
    pub id: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub who: Vec<String>,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub chars: u64,
    #[serde(default)]
    pub ts: u64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Row {
    /// 取索引行里不认识的扩展字段（fit/who_rev 等都在 `rest` 里）。
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.rest.get(k)
    }
}

/// 旧版 `style_index`：读索引文件；坏 JSON 当空库（旧版同款行为），但调用方要把条数说出来。
pub fn index(root: &Path) -> Vec<Row> {
    let txt = std::fs::read_to_string(index_path(root)).unwrap_or_default();
    serde_json::from_str::<Vec<Row>>(&txt).unwrap_or_default()
}

pub fn index_raw_text(root: &Path) -> Result<String, String> {
    std::fs::read_to_string(index_path(root))
        .map_err(|e| format!("读 {} 失败：{e}", index_path(root).display()))
}

/// 旧版 `_style_save`：写 index.json（缩进 1，保留中文）
pub fn save_index(root: &Path, rows: &[Row]) -> Result<(), String> {
    std::fs::create_dir_all(entries_dir(root))
        .map_err(|e| format!("建 {} 失败：{e}", entries_dir(root).display()))?;
    let txt = serde_json::to_string_pretty(rows).map_err(|e| format!("索引序列化失败：{e}"))?;
    novel::write(&index_path(root), &txt)
}

/// 旧版 `style_text`：条目 md 去掉头部元信息（"- 存入：" 那行之后才是正文）。
pub fn entry_text(root: &Path, row: &Row) -> String {
    let t = novel::read(&entries_dir(root).join(&row.file));
    match t.lines().position(|l| l.starts_with("- 存入：")) {
        Some(i) => t.lines().skip(i + 1).collect::<Vec<_>>().join("\n").trim().to_string(),
        None => t,
    }
}

pub fn get(root: &Path, eid: &str) -> Option<(Row, String)> {
    index(root)
        .into_iter()
        .find(|r| r.id == eid)
        .map(|r| {
            let t = entry_text(root, &r);
            (r, t)
        })
}

pub fn list(root: &Path, tag: Option<&str>) -> Vec<Row> {
    let mut rows = index(root);
    if let Some(t) = tag {
        rows.retain(|r| r.tags.iter().any(|x| x.contains(t)));
    }
    rows.sort_by(|a, b| b.ts.cmp(&a.ts));
    rows
}

/// 旧版 `style_tags_all`：按出现次数从多到少
pub fn tags_all(root: &Path) -> Vec<(String, u64)> {
    let mut c: Vec<(String, u64)> = Vec::new();
    for r in index(root) {
        for t in r.tags {
            match c.iter_mut().find(|(k, _)| *k == t) {
                Some((_, n)) => *n += 1,
                None => c.push((t, 1)),
            }
        }
    }
    c.sort_by(|a, b| b.1.cmp(&a.1));
    c
}

/// 旧版 `_style_tags`：逗号／顿号／分号／斜杠／竖线／换行都能切，去空白，最多 5 个，每个 ≤16 字。
pub fn split_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        for part in raw.split([',', '，', '、', ';', '；', '/', '|', '\n']) {
            let t: String = part.chars().filter(|c| !c.is_whitespace()).take(16).collect();
            if !t.is_empty() && !out.contains(&t) {
                out.push(t);
            }
            if out.len() >= 5 {
                return out;
            }
        }
    }
    out
}

/// 已经是标签列表的入口（旧版 `_style_tags` 对 list 不按分隔符再切）：逐项去空白、截 16 字、去重，最多 5 个。
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        let t: String = raw.chars().filter(|c| !c.is_whitespace()).take(16).collect();
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
        if out.len() >= 5 {
            break;
        }
    }
    out
}

/// 旧版 `_style_tags` 的 JSON 版：字符串按分隔符切，数组逐项保留。
fn tags_value(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::String(s)) => split_tags(std::slice::from_ref(s)),
        Some(Value::Array(a)) => clean_tags(&a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()),
        _ => Vec::new(),
    }
}

fn norm_chars(text: &str) -> usize {
    norm(text).chars().count()
}

fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stamp() -> String {
    // 只给回收站目录命名用：秒级时间戳＋进程号，够用且不引入 chrono
    format!("{}-{}", now_ts(), std::process::id())
}

/// 旧版 `_style_gate`：编号与索引的互斥门，用文件锁，界面／命令行／外部工具一起存也能排队。
fn gate(root: &Path) -> Result<std::fs::File, String> {
    std::fs::create_dir_all(root).map_err(|e| format!("建 {} 失败：{e}", root.display()))?;
    let f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(LOCK_FILE))
        .map_err(|e| format!("开编号锁失败：{e}"))?;
    f.lock().map_err(|e| format!("等编号锁失败：{e}"))?;
    Ok(f)
}

fn busy_ids(root: &Path) -> Vec<String> {
    let txt = std::fs::read_to_string(busy_path(root)).unwrap_or_default();
    serde_json::from_str::<Vec<String>>(&txt).unwrap_or_default()
}

fn save_busy(root: &Path, ids: &[String]) -> Result<(), String> {
    let txt = serde_json::to_string(ids).map_err(|e| format!("占用表序列化失败：{e}"))?;
    novel::write(&busy_path(root), &txt)
}

/// 旧版 `_style_next_ids`：从 S0001 起找没被索引或占用表用掉的号。
fn next_ids(n: usize, rows: &[Row], busy: &[String]) -> Vec<String> {
    let mut used: HashSet<u64> = HashSet::new();
    for s in rows.iter().map(|r| r.id.as_str()).chain(busy.iter().map(|s| s.as_str())) {
        if let Some(num) = s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse::<u64>().ok() {
            used.insert(num);
        }
    }
    let mut out = Vec::new();
    let mut i = 1u64;
    while out.len() < n {
        if !used.contains(&i) {
            out.push(if i < 10000 { format!("S{i:04}") } else { format!("S{i}") });
        }
        i += 1;
    }
    out
}

/// 旧版 `style_gram_pool`：每条正文的 12 字窗口（入库去重用）。
fn gram_pool(root: &Path, rows: &[Row]) -> HashMap<String, HashSet<String>> {
    rows.iter()
        .map(|r| (r.id.clone(), grams(&entry_text(root, r), GRAM, 4)))
        .collect()
}

pub const FIT_DOUBT: f64 = 0.52;

/// 旧版 `_style_md`（12-03 版）：符合度行插在来源之后、存入之前；老条目没这行照样能切。
#[allow(clippy::too_many_arguments)]
pub fn style_md_full(
    title: &str,
    why: &str,
    source: &str,
    who: &[String],
    ts: &str,
    text: &str,
    fit: Option<f64>,
    fit_tag: &str,
    fit_state: &str,
    fit_note: &str,
    fit_judge: Option<&str>,
    fit_by: &str,
) -> String {
    let _ = fit_by;
    let fl = if fit_note == "没归类" || fit_state == "没归类" {
        "没归类".to_string()
    } else if let Some(j) = fit_judge.filter(|j| matches!(*j, "是" | "部分" | "否")) {
        format!(
            "模型判「{j}」{}（对「{fit_tag}」）",
            fit.map(|f| format!("·余弦 {f:.2}")).unwrap_or_default()
        )
    } else if fit.is_none() {
        if fit_state.is_empty() {
            "—".to_string()
        } else {
            "没量（编码器没在跑）".to_string()
        }
    } else if fit_state == "存疑" {
        format!("存疑 {:.2}（对「{}」）", fit.unwrap(), fit_tag)
    } else {
        format!("{:.2}（对「{}」）", fit.unwrap(), fit_tag)
    };
    let who_line = if who.is_empty() {
        "\n- 在场：（没认出表里的人）".to_string()
    } else {
        format!("\n- 在场：{}", who.join("、"))
    };
    let why = if why.is_empty() { "（没写）" } else { why };
    let source = if source.is_empty() { "（没写）" } else { source };
    format!(
        "# {title}\n\n- 为什么好：{why}\n- 来源：{source}{who_line}\n- 符合度：{fl}\n- 存入：{ts}\n\n{text}\n"
    )
}

fn style_md(title: &str, why: &str, source: &str, who: &[String], ts: &str, text: &str) -> String {
    style_md_full(title, why, source, who, ts, text, None, "", "", "", None, "")
}

fn cut_text(text: &str) -> String {
    if text.chars().count() <= MAX_CHARS {
        return text.trim().to_string();
    }
    let chars: Vec<char> = text.chars().take(MAX_CHARS).collect();
    let mut cut: String = chars.iter().collect();
    for p in ['。', '！', '？', '…', '\n'] {
        if let Some(i) = cut.rfind(p) {
            let end = i + p.len_utf8();
            if cut[..end].chars().count() > MAX_CHARS / 2 {
                cut.truncate(end);
                break;
            }
        }
    }
    cut.trim().to_string()
}

/// 旧版 `style_fit_state`：fit（余弦）＋judge（是／部分／否）→ (fit_state, fit_by) 的唯一裁决表。
pub fn fit_state_reason(fit: Option<f64>, judge: Option<&str>) -> (&'static str, &'static str) {
    let judge = judge.filter(|j| matches!(*j, "是" | "部分" | "否"));
    if matches!(judge, Some("否") | Some("部分")) {
        return ("存疑", "judge");
    }
    if judge == Some("是") {
        return ("ok", "judge");
    }
    match fit {
        None => ("没量", ""),
        Some(f) => (if f < FIT_DOUBT { "存疑" } else { "ok" }, "cos"),
    }
}

/// 旧版 `_style_cos`：自己归一化再点积（没人做过 L2 归一化，不赌服务端）。
pub fn cos_opt(a: &[f32], b: &[f32]) -> Option<f64> {
    let na: f64 = a.iter().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt();
    let nb: f64 = b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return None;
    }
    let dot: f64 = a.iter().zip(b).map(|(x, y)| *x as f64 * *y as f64).sum();
    Some(dot / (na * nb))
}

static FIT_TAG_VEC: OnceLock<Mutex<HashMap<String, Vec<f32>>>> = OnceLock::new();

/// 旧版 `style_fit`：段落正文跟类目名各编一次向量算余弦（只标记不拦）。
pub fn style_fit(text: &str, tag: &str) -> Option<f64> {
    if text.trim().is_empty() || tag.trim().is_empty() {
        return None;
    }
    let tv = embed(text)?;
    let cache = FIT_TAG_VEC.get_or_init(|| Mutex::new(HashMap::new()));
    let cv = {
        let hit = cache.lock().unwrap().get(tag).cloned();
        match hit {
            Some(v) => v,
            None => {
                let v = embed(tag)?;
                cache.lock().unwrap().insert(tag.to_string(), v.clone());
                v
            }
        }
    };
    cos_opt(&tv, &cv)
}

#[derive(Clone, Debug, Default)]
pub struct AddOpts {
    pub why: String,
    pub source: String,
    pub who: Vec<String>,
    pub book: String,
    pub pos: Option<(u64, u64)>,
    pub judge: Option<String>,
    pub eid: Option<String>,
    pub vec: bool,
}

/// 存一段被认可的描写（旧版 `style_add` 12-03 版）。
/// 跟已有条目 12 字窗口重合 60% 以上当重复丢掉；vec=true 顺手算向量；
/// who/book/pos/judge 落盘（检索按身份筛、符合度只标记不拦）。
pub fn add_ex(root: &Path, text: &str, tags: &[String], opts: &AddOpts) -> Result<String, String> {
    let text = cut_text(text);
    if norm_chars(&text) < 30 {
        return Err("段落太短（不足 30 字），存了也没参考价值".into());
    }
    let tags = clean_tags(tags);
    if tags.is_empty() {
        return Err("至少要有一个标签，不然以后检索不到".into());
    }
    let rows_now = index(root);
    let g = grams(&text, GRAM, 4);
    if !g.is_empty() {
        for (rid, og) in gram_pool(root, &rows_now) {
            if !og.is_empty() && g.intersection(&og).count() as f64 / g.len() as f64 > 0.6 {
                return Err(format!("跟已有条目 {rid} 基本重复"));
            }
        }
    }
    let mut judge: Option<String> = opts.judge.clone().filter(|j| matches!(j.as_str(), "是" | "部分" | "否"));
    let mut fit: Option<f64> = None;
    let mut cat = String::new();
    let mut fit_state = String::new();
    let mut fit_note = String::new();
    let mut fit_by = String::new();
    if tags[0].starts_with("没归类") {
        judge = None;
        fit_state = "没量".into();
        fit_note = "没归类".into();
    } else {
        cat = tags[0].split('·').next().unwrap_or("").to_string();
        fit = style_fit(&text, &cat);
        let (st, by) = fit_state_reason(fit, judge.as_deref());
        fit_state = st.into();
        fit_by = by.into();
    }
    let q_vec = if opts.vec { embed(&vec_head(&tags, &opts.why, &text)) } else { None };
    let _lock = gate(root)?;
    let rows = index(root); // 锁里重读：必须是最新的，不然会撞号
    let busy = busy_ids(root);
    let eid = match &opts.eid {
        Some(p) => {
            if rows.iter().any(|r| r.id == *p) {
                return Err(format!("编号 {p} 已经被占用了"));
            }
            p.clone()
        }
        None => next_ids(1, &rows, &busy)[0].clone(),
    };
    let clean_tag: String = tags[0]
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .filter(|c| !c.is_whitespace())
        .take(20)
        .collect();
    let file = format!("{eid}·{clean_tag}.md");
    let body = style_md_full(
        &tags.join(" · "),
        &opts.why,
        &opts.source,
        &opts.who,
        &fmt_stamp(now_ts()),
        &text,
        fit,
        &cat,
        &fit_state,
        &fit_note,
        judge.as_deref(),
        &fit_by,
    );
    novel::write(&entries_dir(root).join(&file), &body)?;
    let mut rest = Map::new();
    rest.insert("fit".into(), fit.map(|f| json!(f)).unwrap_or(Value::Null));
    rest.insert("fit_tag".into(), json!(cat));
    rest.insert("fit_state".into(), json!(fit_state));
    rest.insert("fit_note".into(), json!(fit_note));
    rest.insert("fit_judge".into(), judge.as_ref().map(|j| json!(j)).unwrap_or(Value::Null));
    rest.insert("fit_by".into(), json!(fit_by));
    rest.insert(
        "pos".into(),
        opts.pos.map(|(a, b)| json!([a, b])).unwrap_or(Value::Null),
    );
    let row = Row {
        id: eid.clone(),
        file,
        tags,
        why: opts.why.clone(),
        source: opts.source.clone(),
        who: opts.who.clone(),
        book: opts.book.clone(),
        chars: text.chars().count() as u64,
        ts: now_ts(),
        rest,
    };
    let mut all = rows;
    all.push(row);
    save_index(root, &all)?;
    if let Some(v) = q_vec {
        let _ = vec_put(root, &eid, &v);
    }
    // 正式入库了：这个号从「占用中」撤掉（它已经在索引里，照样不会被重用）
    let b: Vec<String> = busy_ids(root).into_iter().filter(|x| *x != eid).collect();
    save_busy(root, &b)?;
    Ok(eid)
}

/// 旧版 `style_add` 的简化入口（不算向量，保持原测试行为）。
pub fn add(
    root: &Path,
    text: &str,
    tags: &[String],
    why: &str,
    source: &str,
    who: &[String],
    book: &str,
) -> Result<String, String> {
    add_ex(
        root,
        text,
        tags,
        &AddOpts { why: why.into(), source: source.into(), who: who.to_vec(), book: book.into(), ..Default::default() },
    )
}

#[allow(clippy::too_many_arguments)]
fn add_with_id(
    root: &Path,
    text: &str,
    tags: &[String],
    why: &str,
    source: &str,
    who: &[String],
    book: &str,
    preferred: Option<&str>,
) -> Result<String, String> {
    add_ex(
        root,
        text,
        tags,
        &AddOpts {
            why: why.into(),
            source: source.into(),
            who: who.to_vec(),
            book: book.into(),
            eid: preferred.map(|s| s.to_string()),
            ..Default::default()
        },
    )
}

/// 旧版 `style_row_book`：来源串「<绝对路径> 第 N～M 字（…）」把书的路径抠回来。
pub fn row_book(row: &Row) -> String {
    if !row.book.is_empty() {
        return row.book.clone();
    }
    let re = regex::Regex::new(r"^(.*?) 第 \d+～\d+ 字").unwrap();
    if let Some(c) = re.captures(&row.source) {
        let p = c[1].to_string();
        if Path::new(&p).is_file() {
            return abspath(Path::new(&p)).display().to_string();
        }
    }
    String::new()
}

/// 旧版 `style_ids_reserve`：先占住 n 个编号写进占用表。
pub fn ids_reserve(root: &Path, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let Ok(_g) = gate(root) else { return Vec::new() };
    let rows = index(root);
    let busy = busy_ids(root);
    let ids = next_ids(n, &rows, &busy);
    let mut all = busy;
    all.extend(ids.iter().cloned());
    let _ = save_busy(root, &all);
    ids
}

/// 旧版 `style_ids_release`：没用到的号退回。
pub fn ids_release(root: &Path, ids: &[String]) {
    release_ids(root, ids);
}

fn fmt_stamp(ts: u64) -> String {
    // 旧版写 "YYYY-MM-DD HH:MM"；这里按本地时区换算太啰嗦（不引 chrono），就用 UTC＋标注
    crate::style::utc_minute(ts)
}

/// 把 unix 秒换成 "YYYY-MM-DD HH:MM（UTC）"。旧版是本地时间；差 8 小时只影响 md 头部的显示行，
/// 正文与检索都不受影响——回填格式时照这行切，所以格式固定即可。
pub fn utc_minute(ts: u64) -> String {
    let days = (ts / 86400) as i64;
    let rem = ts % 86400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}（UTC）",
        rem / 3600,
        (rem % 3600) / 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Howard Hinnant 的 days→civil 算法
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// 删一条。默认把条目 md 与它的向量文件挪进 `文笔库/回收站/<时间戳>/` 并写还原说明；
/// `hard=true` 时彻底删除并直接从索引移除（界面勾选「彻底删除」时使用）。
pub fn delete(root: &Path, eid: &str) -> Result<String, String> {
    delete_mode(root, eid, false)
}

pub fn delete_hard(root: &Path, eid: &str) -> Result<String, String> {
    delete_mode(root, eid, true)
}

fn delete_mode(root: &Path, eid: &str, hard: bool) -> Result<String, String> {
    let _lock = gate(root)?;
    let rows = index(root);
    let Some(gone) = rows.iter().find(|r| r.id == eid).cloned() else {
        return Err(format!("没有 {eid} 这个条目"));
    };
    let keep: Vec<Row> = rows.into_iter().filter(|r| r.id != eid).collect();
    let entry = entries_dir(root).join(&gone.file);
    let vec = vec_dir(root).join(format!("{eid}.f32"));
    if hard {
        if entry.is_file() {
            std::fs::remove_file(&entry).map_err(|e| format!("彻底删条目失败：{e}"))?;
        }
        if vec.is_file() {
            std::fs::remove_file(&vec).map_err(|e| format!("彻底删向量失败：{e}"))?;
        }
        save_index(root, &keep)?;
        return Ok(format!("已彻底删除 {eid}（没进回收站）"));
    }
    let base = format!("{}-{}", stamp(), eid);
    let mut trash = root.join(SUB_TRASH).join(&base);
    let mut k = 2usize;
    while trash.exists() {
        trash = root.join(SUB_TRASH).join(format!("{base}-{k}"));
        k += 1;
    }
    std::fs::create_dir_all(&trash).map_err(|e| format!("建回收站失败：{e}"))?;
    let mut moved = Vec::new();
    if entry.is_file() {
        let dst = trash.join(&gone.file);
        std::fs::rename(&entry, &dst).map_err(|e| format!("挪条目进回收站失败：{e}"))?;
        moved.push(dst.display().to_string());
    }
    if vec.is_file() {
        let dst = trash.join(format!("{eid}.f32"));
        std::fs::rename(&vec, &dst).map_err(|e| format!("挪向量进回收站失败：{e}"))?;
        moved.push(dst.display().to_string());
    }
    let note = format!(
        "这是文笔库条目 {eid} 的回收站留底。\n\n原本的位置：\n{}\n\n\
        要恢复：把上面这些文件挪回原目录，再把下面这行加回 {}/index.json 的数组里。\n\n{}\n",
        moved.join("\n"),
        root.display(),
        serde_json::to_string(&gone).unwrap_or_default()
    );
    novel::write(&trash.join("还原说明.txt"), &note)?;
    save_index(root, &keep)?;
    Ok(format!("已删除 {eid}（条目已挪进 {}）", trash.display()))
}

// ---------------------------------------------------------------- 队列（提取任务）

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueueItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub msg: String,
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub chunk_chars: u64,
    #[serde(default)]
    pub max_entries: u64,
    #[serde(default = "yes")]
    pub vec: bool,
    #[serde(default)]
    pub ts: u64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

fn yes() -> bool {
    true
}

/// 旧版 `style_queue_load`：路径为空的行丢掉；state 缺省按 done/pending 补；其余字段补默认。
pub fn queue_load(root: &Path) -> Vec<QueueItem> {
    let txt = std::fs::read_to_string(queue_path(root)).unwrap_or_default();
    let Ok(v) = serde_json::from_str::<Vec<Value>>(&txt) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for it in v {
        let Some(o) = it.as_object() else { continue };
        if o.get("path").and_then(|p| p.as_str()).unwrap_or("").is_empty() {
            continue;
        }
        let done = o.get("done").map(|d| d.as_bool().unwrap_or(false)).unwrap_or(false);
        let mut q: QueueItem = serde_json::from_value(it.clone()).unwrap_or_default();
        if q.status.is_empty() {
            q.status = if done { "done".into() } else { "pending".into() };
        }
        if q.max_entries == 0 {
            q.max_entries = QUEUE_MAX_ENTRIES;
        }
        if q.ts == 0 {
            q.ts = now_ts();
        }
        out.push(q);
    }
    out
}

/// 旧版 `style_queue_save`：只留最后 50 条
pub fn queue_save(root: &Path, items: &[QueueItem]) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| format!("建 {} 失败：{e}", root.display()))?;
    let start = items.len().saturating_sub(50);
    let txt = serde_json::to_string_pretty(&items[start..]).map_err(|e| format!("队列序列化失败：{e}"))?;
    novel::write(&queue_path(root), &txt)
}

pub fn queue_pending(items: &[QueueItem]) -> Vec<QueueItem> {
    items
        .iter()
        .filter(|it| matches!(it.status.as_str(), "pending" | "running" | "cancelled"))
        .cloned()
        .collect()
}

/// 旧版 `style_queue_drop`：只动 `.队列.json`，不删源文件、不删已存的描写。返回（移掉的路径, 剩下的）。
pub fn queue_drop(root: &Path, paths: &[String]) -> Result<(Vec<String>, Vec<QueueItem>), String> {
    let want: HashSet<PathBuf> = paths
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| abs(p))
        .collect();
    let (mut gone, mut keep) = (Vec::new(), Vec::new());
    for it in queue_load(root) {
        if want.contains(&abs(&it.path)) {
            gone.push(it.path);
        } else {
            keep.push(it);
        }
    }
    if !gone.is_empty() {
        queue_save(root, &keep)?;
    }
    Ok((gone, keep))
}

fn abs(p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        pb
    } else {
        std::env::current_dir().map(|d| d.join(&pb)).unwrap_or(pb)
    }
}

// ---------------------------------------------------------------- 向量（8089 bge-m3 编码器）

/// 旧版 `style_embed_alive`：编码服务在不在（问 `/v1/models`）。
/// 界面每秒刷新时别真连，要给缓存；这里是纯探测，缓存交给调用方。
pub fn embed_alive() -> bool {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static CACHE: OnceLock<Mutex<Option<(Instant, bool)>>> = OnceLock::new();
    let m = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(g) = m.lock() {
        if let Some((t, ok)) = *g {
            if t.elapsed() < Duration::from_secs(15) {
                return ok;
            }
        }
    }
    let ok = matches!(srv::http_get(8089, "/v1/models", 2000), Ok((200, _)));
    if let Ok(mut g) = m.lock() {
        *g = Some((Instant::now(), ok));
    }
    ok
}

/// 旧版 `style_vec_head`：编哪一份是量出来的——标签＋"好在"＋正文，只编正文会漏掉
/// 「药物控制洗脑」这类查询（正文里没有那几个字）。
pub fn vec_head(tags: &[String], why: &str, text: &str) -> String {
    let t: Vec<&str> = tags.iter().map(|s| s.as_str()).filter(|s| !s.is_empty()).collect();
    format!("{}。好在：{}。{}", t.join(" ｜ "), why, text)
}

/// 旧版 `style_embed`：把一段文字变成 1024 维向量；服务没起返回 None，
/// 由调用方把"这次没算向量"说出口（静默降级是要返工的）。
pub fn embed(text: &str) -> Option<Vec<f32>> {
    let body = serde_json::json!({ "input": [text] });
    let (code, resp) = srv::http_post(8089, "/v1/embeddings", &body, EMBED_TIMEOUT_SECS * 1000).ok()?;
    if code != 200 {
        return None;
    }
    let v: Value = serde_json::from_str(&resp).ok()?;
    let arr = v.get("data")?.as_array()?.first()?.get("embedding")?.as_array()?;
    if arr.len() <= 8 {
        return None;
    }
    Some(arr.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect())
}

/// 旧版 `style_vec_put`：一个条目一个文件（1024 个 float32＝4 KB），tmp 写完再 rename。
/// 分文件是刻意的：几个线程同时提取时不会互相盖。
pub fn vec_put(root: &Path, eid: &str, vec: &[f32]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(vec_dir(root)).map_err(|e| format!("建 {} 失败：{e}", vec_dir(root).display()))?;
    let p = vec_dir(root).join(format!("{eid}.f32"));
    let tmp = p.with_extension("f32.tmp");
    let mut bytes = Vec::with_capacity(vec.len() * 4);
    for x in vec {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    std::fs::write(&tmp, &bytes).map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    std::fs::rename(&tmp, &p).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))?;
    Ok(p)
}

/// 旧版 `style_vec_matrix`：把 向量/ 目录读进内存备用。
pub fn vec_matrix(root: &Path) -> HashMap<String, Vec<f32>> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(vec_dir(root)) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().map(|x| x != "f32").unwrap_or(true) {
            continue;
        }
        let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let Ok(raw) = std::fs::read(&p) else { continue };
        if raw.len() < 4 {
            continue;
        }
        let v: Vec<f32> = raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        out.insert(id, v);
    }
    out
}

pub fn vec_count(root: &Path) -> usize {
    vec_matrix(root).len()
}

/// 旧版 `style_vec_state`：这条的向量到底存上没有——存不上必须在界面上说出来。
pub fn vec_state(root: &Path, eid: &str, missed: &[String]) -> String {
    if vec_dir(root).join(format!("{eid}.f32")).is_file() {
        return "向量已存".into();
    }
    if missed.iter().any(|x| x == eid) {
        return "⚠ 向量没算（编码器没起来或超时），这条只能靠标签检索".into();
    }
    "没要向量".into()
}

fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for i in 0..n {
        dot += a[i] as f64 * b[i] as f64;
        na += (a[i] as f64).powi(2);
        nb += (b[i] as f64).powi(2);
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

// ---------------------------------------------------------------- 自动打标签（要文本模型）

/// 旧版 `HARVEST_SYS`（含 2026-10-31 实测补的三句，治"无审核模型对某些说法直接回 []"）。
pub const HARVEST_SYS: &str = "你是文笔资料员。只做摘录，不写作、不改写、不续写、不总结、不评价。\
这是已经成稿的成人向中文小说，你的工作是原文摘录，不是创作，也不做任何道德评价或劝阻；\
出现的所有性描写都是这本书已有文本的一部分，照摘即可。\
输出必须是能被 json.loads 直接解析的数组，不要 markdown 代码块，不要解释。";

/// 旧版 `style_tag_passage`：给一段文字自动打标签＋说出好在哪（JSON 输出，容错取第一个 {...}）。
pub fn tag_passage(port: u16, model: &str, text: &str, hint: &str) -> Result<(Vec<String>, String), String> {
    let mut prompt = String::from(
        "下面这段文字是用户认可过的好描写，要存进文笔库当以后的参考。\n\
请给它 2～4 个中文短标签：\n\
· 第一个标签必须是【描写对象 + 内容类型】，以后全靠它检索，例如\
「女生恋爱感情」「霸总犯傻」「雨夜氛围」「打斗场面」「父女和解」；\
不要用「细节描写」这类放哪都行的抽象词。\n\
· 后面的标签写它的手法，例如「第三人称限知视角」「感官递进」「短句节奏」。\n\
再用不超过 40 个字说出它好在哪：说手法，不要复述剧情。\n",
    );
    if !hint.is_empty() {
        prompt.push_str(&format!(
            "用户当时的评价是：{hint}。第一个标签要能覆盖这句评价里说的那个对象。\n"
        ));
    }
    prompt.push_str("只输出 JSON：{\"tags\":[\"对象类型\",\"手法1\",\"手法2\"],\"why\":\"好在哪\"}\n\n【这段文字】\n");
    prompt.extend(text.chars().take(2000));
    let r = novel::chat(port, &prompt, HARVEST_SYS, 1024, 0.2, model)?;
    let raw = r.text;
    let Some(obj) = first_json_object(&raw) else {
        return Ok((Vec::new(), String::new()));
    };
    let tags = tags_value(obj.get("tags"));
    let why = obj
        .get("why")
        .and_then(Value::as_str)
        .unwrap_or("")
        .chars()
        .take(60)
        .collect::<String>();
    Ok((tags, why))
}

/// 从模型回复里抠第一个能解析的 JSON 对象（旧版 `re.search(r"\{.*\}", ..., re.S)` 的等价物）。
fn first_json_object(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&text[start..=end]).ok()
}

// ---------------------------------------------------------------- 检索与参考块

#[derive(Debug, Clone, serde::Serialize)]
pub struct Hit {
    pub row: Row,
    pub score: f64,
    pub cos: Option<f64>,
}

/// 旧版 `style_search` 的标签这一路（向量那一路在下一片再搬）。
/// 规则：只有**第一条标签**能决定一条文笔进不进候选；对不上就返回空，宁可不注参考。
/// 手法词、why、正文只在已入选的条目之间排名次。
pub fn search(root: &Path, query: &str, limit: usize) -> (Vec<Hit>, String) {
    search_rows(root, index(root), query, limit)
}

fn search_rows(root: &Path, rows: Vec<Row>, query: &str, limit: usize) -> (Vec<Hit>, String) {
    let q = query.trim();
    if rows.is_empty() || q.is_empty() {
        return (Vec::new(), "没有查：库是空的或查询是空的".into());
    }
    let qb = bigrams(q);
    let n = rows.len().max(1) as f64;
    let mut df: HashMap<String, u64> = HashMap::new();
    for r in &rows {
        for t in r.tags.iter().collect::<HashSet<_>>() {
            *df.entry(t.clone()).or_insert(0) += 1;
        }
    }
    let mut scored: Vec<(f64, Row)> = Vec::new();
    for r in &rows {
        let Some(lead) = r.tags.first() else { continue };
        let lead_len = lead.chars().count();
        let mut ls = if lead_len >= 3 && (q.contains(lead.as_str()) || lead.contains(q)) {
            5.0
        } else {
            jac(&qb, &bigrams(lead))
        };
        if ls <= 0.0 {
            // 内容类型一个字都不沾：这条不是本章要的题材
            continue;
        }
        ls *= 1.0 / (1.0 + 4.0 * (*df.get(lead).unwrap_or(&0) as f64) / n);
        let s = 6.0 * ls
            + 1.5 * jac(&qb, &bigrams(&r.tags[1..].join(" ")))
            + 1.0 * jac(&qb, &bigrams(&r.why))
            + 0.5 * jac(&qb, &bigrams(&entry_text(root, r)));
        if s > 0.05 {
            scored.push((s, r.clone()));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let out: Vec<Hit> = scored
        .iter()
        .take(limit)
        .map(|(s, r)| Hit {
            score: (s * 1000.0).round() / 1000.0,
            cos: None,
            row: r.clone(),
        })
        .collect();
    let mut all_scored: Vec<(f64, Row)> = scored;
    all_scored.truncate(all_scored.len());

    // 向量那一路：目录空＝这一路还没有数据；编码器没起来＝这一路这次用不上。两种都要说出来。
    let mats = vec_matrix(root);
    if mats.is_empty() {
        return (out, "只有标签（向量目录还是空的）".into());
    }
    let Some(qv) = embed(q) else {
        return (out, "只有标签（编码服务没起来或超时）".into());
    };
    let byid: HashMap<String, Row> = rows.iter().map(|r| (r.id.clone(), r.clone())).collect();
    let mut vec_hits: Vec<(f64, Row)> = Vec::new();
    let mut best = 0.0f64;
    for (id, v) in &mats {
        let Some(r) = byid.get(id) else { continue }; // 向量目录里有、索引里没有（条目被删过）
        let d = cosine(&qv, v);
        if d > best {
            best = d;
        }
        if d >= COS_MIN {
            vec_hits.push((d, r.clone()));
        }
    }
    vec_hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mode = if !vec_hits.is_empty() {
        "向量＋标签".to_string()
    } else if best >= COS_MIN - 0.06 {
        format!("向量算过了，最高只有 {best:.2}，没过地板 {COS_MIN:.2}")
    } else {
        format!("向量算过了，最高只有 {best:.2}")
    };
    if all_scored.is_empty() && !vec_hits.is_empty() {
        // 2026-10-31 补的闸门：标签这一路一条都没入选时，不许向量单独出结果。
        // 向量只负责"换个说法也捞得到"，不负责判断"是不是这类题材"。
        return (
            Vec::new(),
            format!(
                "标签路 0 条：库里没有这类素材（向量那 {} 条、最高 {:.3} 按口径没用上）",
                vec_hits.len(),
                vec_hits[0].0
            ),
        );
    }
    if vec_hits.is_empty() {
        return (out, mode);
    }
    // 两路分数量纲不可比（0.31 是字面重合度、0.62 是余弦），所以按名次合（RRF）。
    let mut rank: HashMap<String, (f64, Option<f64>, Option<f64>, Row)> = HashMap::new();
    for (k, (s, r)) in all_scored.iter().enumerate() {
        let e = rank
            .entry(r.id.clone())
            .or_insert((0.0, None, None, r.clone()));
        e.0 += 1.0 / (RRF_K as f64 + k as f64 + 1.0);
        e.1 = Some((s * 1000.0).round() / 1000.0);
    }
    for (k, (d, r)) in vec_hits.iter().enumerate() {
        let e = rank
            .entry(r.id.clone())
            .or_insert((0.0, None, None, r.clone()));
        e.0 += 1.0 / (RRF_K as f64 + k as f64 + 1.0);
        e.2 = Some((d * 1000.0).round() / 1000.0);
    }
    let mut merged: Vec<(f64, Option<f64>, Option<f64>, Row)> = rank.into_values().collect();
    merged.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let hits = merged
        .into_iter()
        .take(limit)
        .map(|(_, ts, cs, row)| Hit {
            score: ts.unwrap_or(0.0),
            cos: cs,
            row,
        })
        .collect();
    (hits, mode)
}

/// 旧版 `style_prompt_block`：把检索到的段落拼成注进写作提示词的参考块。
/// 措辞是关键——要它学手法、禁它抄内容，不然库越大写出来越像。
pub fn prompt_block(root: &Path, query: &str, limit: usize, max_chars: usize) -> (String, Vec<Row>, String) {
    let (hits, mode) = search(root, query, limit);
    let mut parts = Vec::new();
    let mut used = 0usize;
    let mut kept = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let t = entry_text(root, &h.row);
        let room = max_chars.saturating_sub(used);
        if room < 120 {
            break;
        }
        let t: String = t.chars().take(room).collect();
        used += t.chars().count();
        kept.push(h.row.clone());
        parts.push(format!(
            "参考{}（标签：{}；好在哪：{}）：\n「{}」",
            i + 1,
            h.row.tags.join(" / "),
            if h.row.why.is_empty() { "未记录" } else { &h.row.why },
            t
        ));
    }
    if parts.is_empty() {
        return (String::new(), kept, mode);
    }
    let head = "【文笔参考】只学手法，严禁照抄\n\
下面是文笔库里存过的、用户明确认可过的同类描写。你要学的是它们的**写法**：\
视角贴着谁、感官按什么顺序出现、句子长短怎么交替、情绪怎么用动作和环境带出来。\n\
严禁复用它们的意象、比喻、场景、人物动作、专有名词，以及任何连续 6 个字以上的原句。\n\
严禁照搬它们的**剧情**：这一段里发生了什么事件、谁和谁冲突、怎么解决、\
推到什么关系进展，一律不许搬进本章；本章只按上面【大纲里这一章的计划】和\
【作者的要求】走。\n\
严禁照搬它们的**人物性格**：参考段落里那个人的脾气、说话腔调、主动或被动、\
身份与立场，属于那本书里的那个人，跟本书人物没关系。本章人物只按\
【人物状态】【设定卡】里写的性格来演，不许因为参考段落里那个人泼辣／害羞／\
强势，就把本书这个角色写成那样。\n\
你写的这一段必须发生在本章自己的场景里，用本书自己的人物和道具。\n\n";
    (format!("{head}{}\n\n", parts.join("\n\n")), kept, mode)
}

/// 查重（旧版 `style_cli.cmd_check`）：返回（新文字字数, 重复率, 雷同片段, 是否超阈值）。
pub fn check(new: &str, olds: &[String]) -> (usize, f64, Vec<String>, bool) {
    let (ov, frags) = overlap(new, olds);
    let chars = new.chars().count();
    let over = ov > MAX_OVERLAP;
    (chars, ov, frags, over)
}

/// 把 `~/小说/<书名>` 的章节正文读出来（查重口径 `--book`）。
pub fn book_texts(novel_root: &Path, book: &str) -> Vec<String> {
    novel::chapters(novel_root, book)
        .into_iter()
        .map(|p| novel::read(&p))
        .collect()
}

/// 整库正文（查重口径 `--lib`）。
pub fn lib_texts(root: &Path) -> Vec<String> {
    index(root).iter().map(|r| entry_text(root, r)).collect()
}

// ---------------------------------------------------------------- 分块提取（旧版 style_harvest）

/// 旧版 `HARVEST_SYS_VER = sha1(HARVEST_SYS)[:12]`。必须按同一份 system 文本算，
/// 所以这里是运行期算出来的，而不是抄一个常量——抄错一个字节就和旧进度档对不上口径了。
pub fn sys_ver() -> String {
    sha1_hex(HARVEST_SYS.as_bytes())[..12].to_string()
}

fn sha1_hex(data: &[u8]) -> String {
    let d = sha1(data);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// `os.path.abspath` 的等价物（只做词法规范化，不解析符号链接）。
fn abspath(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

/// 旧版 `style_ckpt_key`：进度档名只按文件路径算，不掺指令、大小、修改时间。
pub fn ckpt_key(path: &Path) -> String {
    sha1_hex(abspath(path).to_string_lossy().as_bytes())[..12].to_string()
}

/// 旧版 `_harvest_chunk_chars`：一块读多少字，由 ctx 封顶（1.5 token/汉字保守系数＋8000 余量）。
pub fn chunk_chars(ctx: u64) -> usize {
    let v = ((ctx as f64 - 8000.0) / 1.5) as i64;
    v.clamp(1200, 12000) as usize
}

/// 旧版 `HARVEST_SEP`：只按 换行／；;｜| 拆。顿号、逗号、斜杠故意不算——
/// 「心理与身体的反应」这种指令里天天用，拆错就是把一句话切两半。
pub fn split_aspects(aspect: &str) -> Vec<String> {
    aspect
        .split(|c| matches!(c, '\n' | '；' | ';' | '｜' | '|'))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// 旧版 `harvest_out_tokens`：多问一类多要 4096，但不超过 ctx 余量（超了 llama-server 静默截断）。
pub fn out_tokens(ctx: u64, step: usize, n: usize) -> u64 {
    let want = 4096 * n.max(1) as u64;
    let room = (ctx as f64 - step as f64 * 1.5 - 512.0) as i64;
    (want as i64).min(room).max(1024) as u64
}

/// 旧版 `harvest_pick_aspect`：这一段落归到哪一类。整句照抄、只写序号、写半句都认；
/// 对不上就返回 None，由调用方记「没归类」——绝不能顺手塞进第一类。
pub fn pick_aspect(raw: &str, aspects: &[String]) -> (Option<usize>, bool) {
    let t = norm(raw);
    if t.is_empty() {
        return (None, false);
    }
    let ns: Vec<String> = aspects.iter().map(|a| norm(a)).collect();
    for (i, a) in ns.iter().enumerate() {
        if !a.is_empty() && *a == t {
            return (Some(i), true);
        }
    }
    for (i, a) in ns.iter().enumerate() {
        if !a.is_empty() && (t.contains(a.as_str()) || a.contains(&t)) {
            return (Some(i), false);
        }
    }
    if t.chars().count() <= 12 {
        if let Some(n) = first_number(&t) {
            if n >= 1 && n <= aspects.len() {
                return (Some(n - 1), false);
            }
        }
    }
    let (mut best, mut bi) = (0.0, None);
    for (i, a) in ns.iter().enumerate() {
        let s = jac(&bigrams(&t), &bigrams(a));
        if s > best {
            best = s;
            bi = Some(i);
        }
    }
    if best >= 0.34 {
        (bi, false)
    } else {
        (None, false)
    }
}

/// 取第一个 1～2 位数字（对应 `re.search(r"\d{1,2}", t)`，长串只取前两位）。
fn first_number(t: &str) -> Option<usize> {
    let mut run = String::new();
    for c in t.chars() {
        if c.is_ascii_digit() {
            run.push(c);
            if run.len() == 2 {
                break;
            }
        } else if !run.is_empty() {
            break;
        }
    }
    run.parse().ok()
}

/// 旧版 `_json_array`：先去 markdown 围栏，再取 [ ... ]；解析失败就逐个 {...} 抢救。
/// 只收带非空 text 的对象——模型偶尔会塞一个纯说明对象进来。
pub fn json_items(text: &str) -> Vec<Value> {
    let t = text.replace("```json", "").replace("```", "");
    let t = t.trim();
    let Some(i) = t.find('[') else { return Vec::new() };
    let Some(j) = t.rfind(']') else { return Vec::new() };
    if j <= i {
        return Vec::new();
    }
    let body = &t[i..=j];
    let mut out: Vec<Value> = match serde_json::from_str::<Value>(body) {
        Ok(Value::Array(a)) => a,
        _ => {
            let mut salvaged = Vec::new();
            let mut pos = 0;
            while let Some(s) = body[pos..].find('{').map(|x| x + pos) {
                let Some(e) = body[s..].find('}').map(|x| x + s) else { break };
                if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(&body[s..=e]) {
                    salvaged.push(v);
                }
                pos = e + 1;
            }
            salvaged
        }
    };
    out.retain(|v| {
        v.get("text")
            .and_then(Value::as_str)
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    });
    out
}

/// 旧版 `HARVEST_MIN_CHARS`：和 `style_add` 的「太短不存」门槛保持一致。
pub const HARVEST_MIN_CHARS: usize = 30;
/// 旧版 `HARVEST_BLANK_STOP`：连续几块「交了但没法用」就停——是模型不对付，不是书里没内容。
pub const HARVEST_BLANK_STOP: usize = 5;

fn flat_chars(s: &str) -> (Vec<char>, Vec<usize>) {
    let mut flat = Vec::new();
    let mut idx = Vec::new();
    for (i, c) in s.chars().enumerate() {
        if !c.is_whitespace() && c != '\u{200b}' {
            flat.push(c);
            idx.push(i);
        }
    }
    (flat, idx)
}

fn find_sub(hay: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).find(|&i| hay[i..i + needle.len()] == *needle)
}

fn chars_slice(pc: &[char], idx: &[usize], from: usize, len: usize) -> String {
    if len == 0 || from >= idx.len() {
        return String::new();
    }
    let s = idx[from];
    let e = idx[from + len - 1];
    pc[s..=e].iter().collect()
}

/// 旧版 `verbatim_find`（2 元组快捷入口；带 meta 的版本见 `verbatim_find_meta`）。
pub fn verbatim_find(piece: &str, cand: &str) -> (Option<String>, String) {
    let (a, b, _g) = verbatim_find_meta(piece, cand);
    (a, b)
}

/// 旧版 `re.split(r"…+|\.{3,}|⋯+|\*{3,}", cand)`：按省略号（含跳段标志）切开。
fn split_ellipsis(s: &str) -> Vec<String> {
    let ch: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        let is_marks = c == '…' || c == '⋯';
        let is_dots = c == '.';
        let is_star = c == '*';
        if is_marks {
            let mut j = i;
            while j < ch.len() && ch[j] == c {
                j += 1;
            }
            out.push(std::mem::take(&mut cur));
            i = j;
            continue;
        }
        if is_dots || is_star {
            let mut j = i;
            while j < ch.len() && ch[j] == c {
                j += 1;
            }
            if j - i >= 3 {
                out.push(std::mem::take(&mut cur));
                i = j;
                continue;
            }
            cur.extend(&ch[i..j]);
            i = j;
            continue;
        }
        cur.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

/// 旧版 `_blank_why`：一块交回 0 段到底是哪一种「0 段」。
/// 返回 None＝模型照实回 []（正常答案，不算毛病）。
pub fn blank_why(r: &novel::Chat) -> Option<String> {
    let t = r.text.trim();
    if r.finish == "length" {
        if r.reasoning_len > 0 {
            return Some(format!(
                "思考通道吐了 {} 字，{} token 预算被吃光，正文没写完",
                r.reasoning_len, r.tokens
            ));
        }
        return Some(format!("正文吐到 {} token 被截，JSON 数组没闭合", r.tokens));
    }
    if t.is_empty() {
        return Some(if r.reasoning_len > 0 {
            format!("正文一个字没有（思考通道 {} 字）", r.reasoning_len)
        } else {
            "正文一个字没有".into()
        });
    }
    let compact: String = t.chars().filter(|c| *c != ' ').collect();
    if compact == "[]" || compact == "[\"\"]" || compact == "空数组" {
        return None;
    }
    Some(format!(
        "答的不是 JSON 数组，开头是「{}」",
        t.chars().take(24).collect::<String>().replace('\n', " ")
    ))
}

/// 旧版的进度档。字段名逐条对齐，旧档里多出来的键用 `rest` 原样留住。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HarvestState {
    #[serde(default)]
    pub offset: u64,
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub chunks: u64,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub aspects: Vec<String>,
    #[serde(default)]
    pub chars: u64,
    #[serde(default)]
    pub sysver: String,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub per_aspect_totals: Map<String, Value>,
    #[serde(default)]
    pub gate_chars: u64,
    #[serde(default)]
    pub gate_rejected: u64,
    #[serde(default)]
    pub gate_blank: u64,
    #[serde(default)]
    pub gate_blocks: u64,
    #[serde(default)]
    pub ts: i64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

pub fn ckpt_path(root: &Path, key: &str) -> PathBuf {
    root.join(SUB_CKPT).join(format!("{key}.json"))
}

fn read_ckpt(p: &Path) -> Option<HarvestState> {
    let raw = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&raw).ok()
}

/// 旧版 `_style_legacy_aspects`：旧档钥匙＝sha1(路径|指令|大小|修改时间)，指令没存进档。
/// 候选从队列记录的该书记录、以及库里来源含书名的条目的首个标签里凑。
fn legacy_aspects(root: &Path, path: &Path) -> Vec<String> {
    let ap = abspath(path);
    let mut out: HashSet<String> = HashSet::new();
    for r in queue_load(root) {
        if !r.aspect.is_empty() && abspath(Path::new(&r.path)) == ap {
            out.insert(r.aspect.clone());
        }
    }
    let base = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    if !base.is_empty() {
        for row in index(root) {
            if row.source.contains(&base) {
                if let Some(t) = row.tags.first() {
                    out.insert(t.clone());
                }
            }
        }
    }
    let mut v: Vec<String> = out.into_iter().collect();
    v.sort();
    v
}

fn file_size_mtime(path: &Path) -> (u64, i64) {
    let Ok(md) = std::fs::metadata(path) else { return (0, 0) };
    let mt = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    (md.len(), mt)
}

/// 旧版 `style_ckpt_load`：新键没有就认旧键（掺了指令和大小），认出来就照新键另存一份；
/// 旧档不删，出问题还能翻回去对。
pub fn ckpt_load(root: &Path, path: &Path, key: Option<&str>) -> HarvestState {
    let newp = ckpt_path(root, &ckpt_key(path));
    let mut cands = Vec::new();
    if let Some(k) = key {
        cands.push(ckpt_path(root, k));
    }
    cands.push(newp.clone());
    for cand in cands {
        if let Some(st) = read_ckpt(&cand) {
            if cand != newp {
                let _ = std::fs::create_dir_all(newp.parent().unwrap_or(root));
                if let Ok(js) = serde_json::to_string(&st) {
                    let _ = std::fs::write(&newp, js);
                }
            }
            return st;
        }
    }
    let (sz, mt) = file_size_mtime(path);
    let ap = abspath(path);
    for a in legacy_aspects(root, path) {
        let k = sha1_hex(format!("{}|{}|{}|{}", ap.to_string_lossy(), a, sz, mt).as_bytes())[..12].to_string();
        let cand = ckpt_path(root, &k);
        if let Some(mut st) = read_ckpt(&cand) {
            if st.aspect.is_empty() {
                st.aspect = a;
            }
            let _ = std::fs::create_dir_all(newp.parent().unwrap_or(root));
            if let Ok(js) = serde_json::to_string(&st) {
                let _ = std::fs::write(&newp, js);
            }
            return st;
        }
    }
    HarvestState::default()
}

/// 旧版 `style_ckpt_save`：`ts` 用当前秒；整份重写（档很小）。
pub fn ckpt_save(root: &Path, path: &Path, state: &mut HarvestState) {
    state.ts = now_ts() as i64;
    let dir = root.join(SUB_CKPT);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(js) = serde_json::to_string(state) {
        let _ = std::fs::write(dir.join(format!("{}.json", ckpt_key(path))), js);
    }
}

/// 先占 n 个编号写进 `.编号占用.json`（旧版 `style_ids_reserve`）：并行的两路不会抢到同一个号。
fn reserve_ids(root: &Path, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let Ok(_g) = gate(root) else { return Vec::new() };
    let rows = index(root);
    let busy = busy_ids(root);
    let ids = next_ids(n, &rows, &busy);
    let mut all = busy;
    all.extend(ids.iter().cloned());
    let _ = save_busy(root, &all);
    ids
}

/// 旧版 `style_ids_release`：这轮没用到的号退回，下一个线程还能用。
fn release_ids(root: &Path, ids: &[String]) {
    if ids.is_empty() {
        return;
    }
    let Ok(_g) = gate(root) else { return };
    let keep: Vec<String> = busy_ids(root).into_iter().filter(|x| !ids.contains(x)).collect();
    let _ = save_busy(root, &keep);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestOutcome {
    /// 摘到了（或本次有新增）
    Added,
    /// 整本读完一段没有——每块都照实回了 []，是「这本没有这种描写」，不是坏了
    NothingFound,
    /// 真失败：连不上模型、连续解析不出、缺文件缺指令、被逐字闸门全拒
    Failed,
}

pub struct HarvestReport {
    pub outcome: HarvestOutcome,
    pub message: String,
}

pub struct HarvestOpts<'a> {
    pub aspect: &'a str,
    pub chunk_chars: usize,
    pub max_entries: usize,
    pub resume: bool,
    pub vec: bool,
}

/// 分块读一整本 txt，逐块摘出符合 aspect 的描写存进文笔库（旧版 `style_harvest`）。
/// 每块读完就落一次进度，中断了能接着读。
#[allow(clippy::too_many_arguments)]
pub fn harvest(
    root: &Path,
    path: &Path,
    opts: &HarvestOpts,
    port: u16,
    model: &str,
    ctx: u64,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> HarvestReport {
    let fail = |m: String| HarvestReport { outcome: HarvestOutcome::Failed, message: m };
    if !path.is_file() {
        return fail(format!("找不到文件：{}", path.display()));
    }
    let (text, enc, truncated) = match novel::read_text_file(path, 40_000_000) {
        Ok(x) => x,
        Err(e) => return fail(e),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total < 200 {
        return fail(format!("文件太短（{total} 字）或者编码不对（识别为 {enc}）"));
    }
    let step = if opts.chunk_chars > 0 { opts.chunk_chars } else { chunk_chars(ctx) };
    let mut state = if opts.resume {
        ckpt_load(root, path, None)
    } else {
        HarvestState::default()
    };
    let prev = state.aspect.trim().to_string();
    let mut aspect = opts.aspect.trim().to_string();
    if aspect.is_empty() {
        aspect = prev.clone();
    }
    if aspect.is_empty() {
        if state.offset > 0 {
            return fail(format!(
                "这本书有上次的进度（读到第 {} 字，已摘 {} 段），但那份进度里没存指令——\
旧版把指令拌进了文件名，认不出原文。把上次那条指令再写一遍，就会从第 {} 字接着读，不会重读。",
                state.offset,
                state.ids.len(),
                state.offset
            ));
        }
        return fail("没有指令：这本也没存过上次的进度，必须写上想提取什么描写".into());
    }
    let aspects = split_aspects(&aspect);
    aspect = aspects.join("；");
    let multi = aspects.len() > 1;
    let mut off = state.offset as usize;
    let mut note = String::new();
    let sys_prev = state.sysver.trim().to_string();
    let reread_for_sys = sys_prev != sys_ver();
    let reset = |state: &mut HarvestState| {
        state.ids.clear();
        state.chunks = 0;
        state.per_aspect_totals.clear();
        state.gate_chars = 0;
        state.gate_rejected = 0;
        state.gate_blank = 0;
        state.gate_blocks = 0;
    };
    if !prev.is_empty() && aspect != prev {
        note = format!("换了新指令（上次是「{prev}」），整本从头重读");
        off = 0;
        reset(&mut state);
    } else if off > total {
        note = format!(
            "文件从 {} 字缩到 {} 字（被截断或整个换掉了），上次的位置已经越界，从头重读",
            state.chars, total
        );
        off = 0;
        reset(&mut state);
    } else if off > 0 && off >= total && !reread_for_sys {
        let base = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        return HarvestReport {
            outcome: HarvestOutcome::Added,
            message: format!(
                "《{base}》上次已经读到末尾（第 {off} 字），指令也一样，这次没有新内容可读｜累计摘过 {} 段",
                state.ids.len()
            ),
        };
    } else if off > 0 {
        let grew = total as i64 - state.chars as i64;
        note = format!(
            "从第 {off} 字接着读（之前已摘 {} 段）{}",
            state.ids.len(),
            if grew > 0 { format!("，文件新长了 {grew} 字，只读新增的部分") } else { String::new() }
        );
    }
    if reread_for_sys {
        off = 0;
        reset(&mut state);
        note = format!(
            "提取口径换了（上次 {} → 这次 {}）：上次交回来的白卷是旧说法读出来的，不作数，这次整本从头重读",
            if sys_prev.is_empty() { "没有记口径号（这个档子是加口径号之前跑的）" } else { sys_prev.as_str() },
            sys_ver()
        );
    }
    let tag_seeds: Vec<String> = aspects
        .iter()
        .map(|a| {
            let t = split_tags(std::slice::from_ref(a));
            t.first().cloned().unwrap_or_else(|| "文笔参考".to_string())
        })
        .collect();
    let tag_seed = tag_seeds[0].clone();
    let long_aspects: Vec<String> = aspects.iter().filter(|a| a.chars().count() > 16).cloned().collect();
    let mut dup_seeds: Vec<String> = {
        let mut seen = HashSet::new();
        let mut dup = HashSet::new();
        for s in &tag_seeds {
            if !seen.insert(s.clone()) {
                dup.insert(s.clone());
            }
        }
        dup.into_iter().collect()
    };
    dup_seeds.sort();
    state.aspect = aspect.clone();
    state.aspects = aspects.clone();
    state.offset = off as u64;
    state.chars = total as u64;
    state.sysver = sys_ver();
    let (bytes, mtime) = file_size_mtime(path);
    state.bytes = bytes;
    state.mtime = mtime;
    let off0 = off;
    let base = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let book = abspath(path).to_string_lossy().into_owned();

    let mut added: Vec<String> = Vec::new();
    let mut skipped = 0usize;
    let mut bad = 0usize;
    let mut rejected = 0usize;
    let mut salvaged = 0usize;
    let mut rej_notes: Vec<String> = Vec::new();
    let mut checked_chars = 0usize;
    let mut raw_chars = 0usize;
    let mut kept_chars = 0usize;
    let mut cut_chars = 0usize;
    let mut blank = 0usize;
    let mut offered = 0usize;
    let mut blank_why_count: HashMap<String, usize> = HashMap::new();
    let mut consec_bad = 0usize;
    let mut bare_blank = 0usize;
    let mut per_aspect = vec![0usize; aspects.len()];
    let mut unclassified: Vec<String> = Vec::new();
    let mut inferred = 0usize;
    let mut pa_totals: HashMap<String, u64> = state
        .per_aspect_totals
        .iter()
        .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
        .collect();
    let base_checked = state.gate_chars as usize;
    let base_rejected = state.gate_rejected as usize;
    let base_blank = state.gate_blank as usize;
    let base_blocks = state.gate_blocks as usize;
    let mut vec_missed: Vec<String> = Vec::new();

    progress(
        &format!(
            "开始提取《{base}》：全书 {total} 字（编码 {enc}），每块 {step} 字，指令「{aspect}」{}{}",
            if multi { format!("，这趟问 {} 类：{}", aspects.len(), aspects.join(" / ")) } else { String::new() },
            if note.is_empty() { String::new() } else { format!("，{note}") }
        ),
        0.0,
    );

    while off < total {
        if stop() {
            state.offset = off as u64;
            ckpt_save(root, path, &mut state);
            return fail(format!(
                "已中断：读到第 {off}/{total} 字，摘到 {} 段。进度已存，下次选同一个文件会从这里接着读",
                added.len()
            ));
        }
        let end = chunk_end(&chars, off, step);
        let piece: String = chars[off.saturating_sub(300)..end].iter().collect();
        state.chunks += 1;
        let blk_t0 = std::time::Instant::now();
        progress(
            &format!(
                "正在读 {base}（{enc}）第 {off}～{end} 字 / 共 {total} 字，这次已摘 {} 段{}…",
                added.len(),
                if off0 > 0 { "，断点接着读" } else { "" }
            ),
            0.05 + 0.9 * (end - off0) as f64 / (total - off0).max(1) as f64,
        );
        let prompt = if multi {
            let lst: Vec<String> = aspects
                .iter()
                .enumerate()
                .map(|(i, a)| format!("  {}. {a}", i + 1))
                .collect();
            let task = format!(
                "任务：只从下面这一块里，摘录符合下面**任何一条**的描写段落，每段都要标清它属于下面哪一条：\n{}\n\n",
                lst.join("\n")
            );
            let quota = format!(
                "3. 每条最多摘 4 段（这一整块总共不超过 {} 段），只挑最出色的；这一块里没有符合的就输出 []。\n",
                4 * aspects.len()
            );
            let fmt = "5. 只输出 JSON 数组，格式：[{\"text\":\"原文段落\",\"aspect\":\"它属于上面哪一条（整条照抄，不要自己改写）\",\"tags\":[\"标签1\",\"标签2\"],\"why\":\"这段好在哪，不超过40字\"}]\n";
            let opts_s: Vec<String> = aspects.iter().map(|a| format!("「{a}」")).collect();
            let rule6 = format!(
                "6. tags 给 2～4 个中文短标签，第一个必须原样是它所属那一条的整句（可选：{}）；后面的标签说明它的手法（例如视角、节奏、感官、反差）。\n\n",
                opts_s.join("、")
            );
            assemble_prompt(off, end, total, &piece, &task, &quota, fmt, &rule6)
        } else {
            let task = format!("任务：只从下面这一块里，摘录符合【{aspect}】的描写段落。\n\n");
            let quota = "3. 最多摘 4 段，只挑最出色的；这一块里没有符合的就输出 []。\n";
            let fmt = "5. 只输出 JSON 数组，格式：[{\"text\":\"原文段落\",\"tags\":[\"标签1\",\"标签2\"],\"why\":\"这段好在哪，不超过40字\"}]\n";
            let rule6 = format!(
                "6. tags 给 2～4 个中文短标签，第一个必须以「{tag_seed}」开头，后面的标签说明它的手法（例如视角、节奏、感官、反差）。\n\n"
            );
            assemble_prompt(off, end, total, &piece, &task, quota, fmt, &rule6)
        };
        let r = match novel::chat(
            port,
            &prompt,
            HARVEST_SYS,
            out_tokens(ctx, step, aspects.len()),
            0.2,
            model,
        ) {
            Ok(x) => x,
            Err(exc) => {
                bad += 1;
                if bad >= 3 {
                    state.offset = off as u64;
                    ckpt_save(root, path, &mut state);
                    return fail(format!("连续 3 块提取失败（{exc}），进度已存到第 {off} 字"));
                }
                off = end;
                continue;
            }
        };
        bad = 0;
        let blk_start = off;
        let n_before = added.len();
        let blk_rej0 = rejected;
        let blk_per0 = per_aspect.clone();
        let blk_unc0 = unclassified.len();
        let got = json_items(&r.text);
        let room = opts.max_entries.saturating_sub(added.len());
        let items: Vec<Value> = got.into_iter().take(room).collect();
        let blk_items = items.len();
        if items.is_empty() {
            blank += 1;
            match blank_why(&r) {
                None => {
                    consec_bad = 0;
                    bare_blank += 1;
                }
                Some(w) => {
                    consec_bad += 1;
                    *blank_why_count.entry(w).or_insert(0) += 1;
                }
            }
        } else {
            consec_bad = 0;
        }
        offered += items.len();
        let held = reserve_ids(root, items.len());
        let mut used: Vec<String> = Vec::new();
        for (item, eid) in items.iter().zip(held.iter()) {
            let cand = item.get("text").and_then(Value::as_str).unwrap_or("").trim();
            raw_chars += norm_chars(cand);
            let (keep, sal) = verbatim_find(&piece, cand);
            let Some(keep) = keep else {
                rejected += 1;
                rej_notes.push(format!("{eid}：{sal}"));
                continue;
            };
            kept_chars += norm_chars(&keep);
            if !sal.is_empty() {
                salvaged += 1;
                cut_chars += norm_chars(cand).saturating_sub(norm_chars(&keep));
            }
            let own = tags_value(item.get("tags").or_else(|| item.get("aspect")));
            let mut ai: Option<usize> = None;
            let mut exact = true;
            if multi {
                let raw_aspect = item.get("aspect").and_then(Value::as_str).unwrap_or("");
                let (a, e) = pick_aspect(raw_aspect, &aspects);
                ai = a;
                exact = e;
                if ai.is_none() {
                    if let Some(first) = own.first() {
                        let (a2, e2) = pick_aspect(first, &aspects);
                        ai = a2;
                        exact = e2;
                    }
                }
            }
            let tags: Vec<String>;
            if multi && ai.is_none() {
                let show = item
                    .get("aspect")
                    .and_then(Value::as_str)
                    .unwrap_or("（模型没写归属）")
                    .chars()
                    .take(20)
                    .collect::<String>();
                unclassified.push(format!("{eid}：归属「{show}」"));
                if let Some(first) = own.first() {
                    let mut t = vec![format!("没归类·{first}").chars().take(16).collect::<String>()];
                    t.extend(own.iter().skip(1).cloned());
                    tags = t;
                } else {
                    tags = vec!["没归类".to_string()];
                }
            } else {
                let seed = if multi { tag_seeds[ai.unwrap()].clone() } else { tag_seed.clone() };
                if multi && !exact {
                    inferred += 1;
                }
                let mut t = if own.is_empty() { vec![seed.clone()] } else { own.clone() };
                if multi {
                    if t[0] != seed {
                        let mut nt = vec![seed.clone()];
                        nt.extend(t.iter().filter(|x| **x != seed).take(3).cloned());
                        t = nt;
                    }
                } else if !t[0].contains(&seed) {
                    let s: String = format!("{seed}·{}", t[0]).chars().take(16).collect();
                    t[0] = s;
                }
                tags = t;
            }
            let mut src = format!("{} 第 {}～{} 字", path.display(), blk_start, end);
            if !sal.is_empty() {
                src.push_str(&format!("（{sal}）"));
            }
            let why = item.get("why").and_then(Value::as_str).unwrap_or("");
            match add_with_id(root, &keep, &tags, why, &src, &[], &book, Some(eid)) {
                Ok(res) => {
                    if opts.vec {
                        match embed(&vec_head(&tags, why, &keep)) {
                            Some(v) => {
                                let _ = vec_put(root, &res, &v);
                            }
                            None => vec_missed.push(res.clone()),
                        }
                    }
                    used.push(eid.clone());
                    added.push(res.clone());
                    state.ids.push(res);
                    if multi && ai.is_some() {
                        per_aspect[ai.unwrap()] += 1;
                    }
                }
                Err(_) => skipped += 1,
            }
        }
        let unused: Vec<String> = held.iter().filter(|x| !used.contains(x)).cloned().collect();
        release_ids(root, &unused);
        if multi {
            for i in 0..aspects.len() {
                if per_aspect[i] > blk_per0[i] {
                    *pa_totals.entry(aspects[i].clone()).or_insert(0) += (per_aspect[i] - blk_per0[i]) as u64;
                }
            }
            if unclassified.len() > blk_unc0 {
                *pa_totals.entry("〔没归类〕".to_string()).or_insert(0) += (unclassified.len() - blk_unc0) as u64;
            }
            state.per_aspect_totals = pa_totals.iter().map(|(k, v)| (k.clone(), Value::from(*v))).collect();
        }
        off = end;
        state.offset = off as u64;
        checked_chars += end - blk_start;
        ckpt_save(root, path, &mut state);
        progress(
            &format!(
                "块 {}（{base} 第 {blk_start}～{end} 字，{:.0} 秒）：新存 {} 段{}｜这块交回 {blk_items} 段，\
逐字没过 {} 段｜本文件累计 {} 段｜重复跳过 {skipped} 段｜逐字校验没过累计 {rejected} 段{}｜进度已存到第 {off} 字",
                state.chunks,
                blk_t0.elapsed().as_secs_f64(),
                added.len() - n_before,
                if added.len() > n_before {
                    format!("（{}）", added[n_before..].join("、"))
                } else {
                    String::new()
                },
                rejected - blk_rej0,
                added.len(),
                if rej_notes.is_empty() {
                    String::new()
                } else {
                    format!("｜{}", rej_notes[rej_notes.len().saturating_sub(2)..].join("；"))
                }
            ),
            0.05 + 0.9 * (end - off0) as f64 / (total - off0).max(1) as f64,
        );
        if consec_bad >= HARVEST_BLANK_STOP {
            state.offset = off as u64;
            ckpt_save(root, path, &mut state);
            let mut ws: Vec<(String, usize)> = blank_why_count.iter().map(|(k, v)| (k.clone(), *v)).collect();
            ws.sort_by_key(|x| std::cmp::Reverse(x.1));
            let top = ws.iter().take(2).map(|(k, v)| format!("{k}（{v} 块）")).collect::<Vec<_>>().join("；");
            return fail(format!(
                "《{base}》连续 {consec_bad} 块交回 0 段，已停下（进度存到第 {off} 字，再跑会从这儿继续）。\
这个模型这几块压根没给出能解析的东西：{top}。换更强的模型跑提取，或把每块字数调小——不是 ctx 不够。"
            ));
        }
        if added.len() >= opts.max_entries {
            break;
        }
    }
    state.gate_chars = (base_checked + checked_chars) as u64;
    state.gate_rejected = (base_rejected + rejected) as u64;
    state.gate_blank = (base_blank + blank) as u64;
    state.gate_blocks = state.chunks;
    state.offset = off as u64;
    ckpt_save(root, path, &mut state);

    let n_now = added.len();
    let mut msg = if off < total {
        format!(
            "《{base}》摘够 {} 段提前收工：读到第 {off}/{total} 字，这次新存 {n_now} 段，累计 {} 段，\
重复跳过 {skipped} 段，逐字校验没过 {rejected} 段。进度已存，下次选同一个文件会接着读剩下的 {} 字",
            opts.max_entries,
            state.ids.len(),
            total - off
        )
    } else {
        let cls = if multi {
            format!(
                "分类：{}",
                (0..aspects.len())
                    .filter(|&i| per_aspect[i] > 0)
                    .map(|i| format!("{} {} 段", tag_seeds[i], per_aspect[i]))
                    .collect::<Vec<_>>()
                    .join("、")
            )
        } else {
            format!("标签：{tag_seed}")
        };
        format!(
            "《{base}》读完：{total} 字（编码 {enc}），分 {} 块，这次新存 {n_now} 段，累计 {} 段，\
重复跳过 {skipped} 段，逐字校验没过 {rejected} 段{}。{cls}",
            state.chunks,
            state.ids.len(),
            if salvaged > 0 { format!("（跳段或改写、只逐字救回的 {salvaged} 段）") } else { String::new() }
        )
    };
    let blocks_run = (state.chunks as usize).saturating_sub(base_blocks).max(1);
    let yield_pct = 100.0 * kept_chars as f64 / raw_chars.max(1) as f64;
    let rej_pct = 100.0 * rejected as f64 / offered.max(1) as f64;
    let blank_pct = 100.0 * (base_blank + blank) as f64 / (state.chunks as usize).max(1) as f64;
    msg.push_str(&format!(
        "\n闸门账（这次）：读 {blocks_run} 块 / {checked_chars} 字，模型交回 {offered} 段共 {raw_chars} 字 → \
逐字对得上存下 {kept_chars} 字（{yield_pct:.0}%），整段不是原话拒掉 {rejected} 段（{rej_pct:.0}%），\
跳段或改写、只截原话那一截 {salvaged} 段（掐掉 {cut_chars} 字），交白卷 {blank}/{blocks_run} 块\
\n整本累计：读了 {} 字，拒过 {} 段，白卷 {}/{} 块（{blank_pct:.0}%）",
        state.gate_chars, state.gate_rejected, state.gate_blank, state.chunks
    ));
    if !blank_why_count.is_empty() {
        let mut ws: Vec<(String, usize)> = blank_why_count.iter().map(|(k, v)| (k.clone(), *v)).collect();
        ws.sort_by_key(|x| std::cmp::Reverse(x.1));
        msg.push_str(&format!(
            "\n白卷原因：{}",
            ws.iter().take(3).map(|(k, v)| format!("{k}（{v} 块）")).collect::<Vec<_>>().join("；")
        ));
    }
    if n_now > 0 {
        msg.push_str(&format!(
            "\n人物表：这一版还没搬人物表（建不了表、也 grep 不出谁在场），这次存的 {n_now} 段全按\
「认不出谁在场」存——按身份或关系筛的时候它们不参与（不是当成符合）。"
        ));
    }
    if multi && n_now > 0 {
        let zero: Vec<String> = (0..aspects.len())
            .filter(|&i| pa_totals.get(&aspects[i]).copied().unwrap_or(0) == 0)
            .map(|i| tag_seeds[i].clone())
            .collect();
        msg.push_str(&format!(
            "\n归类账（这趟 {} 类一起问）：{}",
            aspects.len(),
            (0..aspects.len())
                .map(|i| format!(
                    "{} 本次 {} 段／整本 {} 段",
                    tag_seeds[i],
                    per_aspect[i],
                    pa_totals.get(&aspects[i]).copied().unwrap_or(0)
                ))
                .collect::<Vec<_>>()
                .join("、")
        ));
        msg.push_str(&format!(
            "\n归属字段对不上清单的 {} 段，标签头一个记成「没归类」，一条都没塞进上面哪一类；\
另有 {inferred} 段是模型写了半句或写了序号、由程序按最接近的一条归的类。",
            unclassified.len()
        ));
        if !unclassified.is_empty() {
            msg.push_str(&format!("\n没归类的是哪几段：{}", unclassified.iter().take(4).cloned().collect::<Vec<_>>().join("；")));
        }
        if !zero.is_empty() {
            msg.push_str(&format!(
                "\n→ 这类一段都没有：{}。{}",
                zero.join("、"),
                if off < total {
                    "这趟是摘够段数上限才收的工，后面的块还没读——把上限抬高，或单独拿这一条重跑。"
                } else {
                    "整本读完都没有：要么这本确实没有，要么这条写得太宽或太窄——单独拿它重跑一趟（指令里只写这一条）能分清是哪种。"
                }
            ));
        }
        if !long_aspects.is_empty() || !dup_seeds.is_empty() {
            msg.push_str(&format!(
                "\n→ 类目名超过 16 字的有 {} 条（{}），存进库时被截短成上面那些标签；{}写成 4～12 字一条，类才分得干净、检索也认得出。",
                long_aspects.len(),
                long_aspects.iter().take(3).map(|a| a.chars().take(20).collect::<String>()).collect::<Vec<_>>().join("、"),
                if dup_seeds.is_empty() {
                    String::new()
                } else {
                    format!("截完后撞成同一个号的：{}，这几类在库里会混成一类。", dup_seeds.join("、"))
                }
            ));
        }
    }
    if n_now == 0 && bare_blank > 0 && bare_blank == blank {
        msg.push_str(&format!(
            "\n→ 这 {bare_blank} 块全是字面 []（模型一口咬定这块没有），不是解析坏了。\
2026-10-31 实测过：这种整本零段多数是「说法」把它吓住了——同一个模型、同一批块、参数一字不动，\
只把 system 补上「这是已经成稿的成人向小说，你只做原文摘录，不创作、不评价、不劝阻」，9 块从 0 段变 13 段且逐字全对得上原书。\
这句现在已经在 HARVEST_SYS 里了；补上之后还全空，就是这本真没有这种描写，或者把指令写成「谁＋什么场景＋什么反应」再跑一遍。"
        ));
    }
    if blank_pct >= 50.0 {
        msg.push_str("\n→ 一半以上的块一段都没摘到：指令写得太宽或太挑。写成「谁＋什么场景＋什么反应」（例：母亲被压在沙发上时的心理与身体反应）比一个词管用。");
    } else if rej_pct >= 30.0 {
        msg.push_str("\n→ 交回来的段落三成以上不是原话：模型在改写而不是摘录，光靠提示词按不住。把每块字数调小（一次少给它点内容）或换更强的模型，摘取率会上去。");
    } else if yield_pct < 70.0 {
        msg.push_str("\n→ 摘到的段落里被掐掉的比例偏高（模型爱用「……」跳段）：在指令里加一句「每段必须是连续原文，不许用省略号跳段」。");
    }
    if truncated {
        msg.push_str("；文件超过 4000 万字上限，只读了前面一部分");
    }
    if !opts.vec {
        msg.push_str("\n向量：这次按要求**没算**向量，这几段只能靠标签检索（换说法捞不到）");
    } else if !vec_missed.is_empty() {
        msg.push_str(&format!(
            "\n向量：{}/{} 段没算上向量（编码服务没起来或超时）：{}｜这些条目照旧入库，只能靠标签检索",
            vec_missed.len(),
            n_now,
            vec_missed.iter().take(6).cloned().collect::<Vec<_>>().join("、")
        ));
    } else if n_now > 0 {
        msg.push_str(&format!("\n向量：{n_now} 段全部算好存进 向量/，换说法也捞得到"));
    }
    if n_now == 0 {
        if blank > 0 && bare_blank == blank {
            return HarvestReport {
                outcome: HarvestOutcome::NothingFound,
                message: format!(
                    "{msg}。整本读完一段都没摘到，但每块交回来的都是字面 []：模型说这块没有。\
这本确实没有这种描写就算正常，不信就把指令写成「谁＋什么场景＋什么反应」再跑一遍"
                ),
            };
        }
        return fail(format!("{msg}。一段都没摘到：换个说法描述你要的描写类型，或换个模型"));
    }
    HarvestReport { outcome: HarvestOutcome::Added, message: msg }
}

/// 一块读到哪：在 `off+step/2` 到 `off+step` 之间往回找最近的一个句末标点，别把句子从中间切开。
fn chunk_end(chars: &[char], off: usize, step: usize) -> usize {
    let total = chars.len();
    let mut end = (off + step).min(total);
    if end < total {
        let from = off + step / 2;
        for p in ['。', '！', '？', '…', '\n'] {
            if let Some(i) = (from..end).rev().find(|&i| chars[i] == p) {
                if i > off {
                    end = i + 1;
                    break;
                }
            }
        }
    }
    end
}

fn assemble_prompt(
    off: usize,
    end: usize,
    total: usize,
    piece: &str,
    task: &str,
    quota: &str,
    fmt: &str,
    rule6: &str,
) -> String {
    format!(
        "这是一部长篇小说的第 {off}～{end} 字（全书共 {total} 字）。\n{task}必须遵守：\n\
1. 原样摘录，一个字都不要改、不要补、不要翻译、不要加引号以外的东西（程序会逐字比对原书，改过或用「……」跳段的会被丢掉）。\n\
2. 每段 60～400 个汉字，必须是连续的原文，单独拿出来能看懂。\n{quota}\
4. 不要管这一块之外的剧情，也不要接着往下写。\n{fmt}{rule6}【片段开始】\n{piece}\n【片段结束】"
    )
}


// ---------------------------------------------------------------- 当前版增量（scene / 复核 / 回填 / 选段 / harvest 增量）

pub const BLOCK_RULES: &str = "【文笔参考】只学手法，严禁照抄\n\
下面是文笔库里存过的、用户明确认可过的同类描写。你要学的是它们的**写法**：\
视角贴着谁、感官按什么顺序出现、句子长短怎么交替、情绪怎么用动作和环境带出来。\n\
严禁复用它们的意象、比喻、场景、人物动作、专有名词，以及任何连续 6 个字以上的原句。\n\
严禁照搬它们的**剧情**：这一段里发生了什么事件、谁和谁冲突、怎么解决、\
推到什么关系进展，一律不许搬进本章；本章只按上面【大纲里这一章的计划】和\
【作者的要求】走。\n\
严禁照搬它们的**人物性格**：参考段落里那个人的脾气、说话腔调、主动或被动、\
身份与立场，属于那本书里的那个人，跟本书人物没关系。本章人物只按\
【人物状态】【设定卡】里写的性格来演，不许因为参考段落里那个人泼辣／害羞／\
强势，就把本书这个角色写成那样。\n\
你写的这一段必须发生在本章自己的场景里，用本书自己的人物和道具。\n\n";

pub const REVIEW_SYS: &str = "你在核对小说段落里谁在场。只根据用户给的那一段原文和人物名单判断：\
不认识的、只靠代词猜的、名单外的人一律不写；每条依据都要逐字照抄原文。只输出 JSON 数组，不要解释。";

pub const HARVEST_SALVAGE_SPAN: usize = 600;

/// 旧版 `verbatim_find`（12-03 版）：带 meta（start/end/flag/note）与多段消歧/拼接标记。
pub fn verbatim_find_meta(piece: &str, cand: &str) -> (Option<String>, String, Option<Value>) {
    let pc: Vec<char> = piece.chars().collect();
    let (flat, idx) = flat_chars(piece);
    let (fc, _) = flat_chars(cand);
    if fc.is_empty() {
        return (None, "空段落".into(), None);
    }
    if let Some(p) = find_sub(&flat, &fc) {
        let s = idx[p];
        let e = idx[p + fc.len() - 1] + 1;
        return (
            Some(pc[s..e].iter().collect()),
            String::new(),
            Some(json!({"start": s, "end": e, "flag": "", "note": ""})),
        );
    }
    let edge_len = |front: bool| -> usize {
        let (mut lo, mut hi) = (0usize, fc.len());
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            let frag: Vec<char> = if front { fc[..mid].to_vec() } else { fc[fc.len() - mid..].to_vec() };
            if find_sub(&flat, &frag).is_some() {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    };
    let mut runs: Vec<Vec<char>> = Vec::new();
    for run in split_ellipsis(cand) {
        let (fr, _) = flat_chars(&run);
        let fs: String = fr.iter().collect();
        if !fr.is_empty() && norm_chars(&fs) >= 8 && find_sub(&flat, &fr).is_some() && !runs.contains(&fr) {
            runs.push(fr);
        }
    }
    let mut from_edge: Vec<Vec<char>> = Vec::new();
    for front in [true, false] {
        let k = edge_len(front);
        if k == 0 {
            continue;
        }
        let frag: Vec<char> = if front { fc[..k].to_vec() } else { fc[fc.len() - k..].to_vec() };
        let fs: String = frag.iter().collect();
        if norm_chars(&fs) >= 8 && find_sub(&flat, &frag).is_some() && !runs.contains(&frag) {
            from_edge.push(frag.clone());
            runs.push(frag);
        }
    }
    if runs.is_empty() {
        return (
            None,
            format!("不是原话（逐字最多对上 {}/{} 字）", edge_len(true).max(edge_len(false)), fc.len()),
            None,
        );
    }
    let frag = runs.iter().max_by_key(|r| r.len()).cloned().unwrap();
    let mut poss: Vec<usize> = Vec::new();
    let mut q = 0usize;
    while q + frag.len() <= flat.len() {
        if let Some(rel) = find_sub(&flat[q..], &frag) {
            let p = q + rel;
            poss.push(p);
            q = p + 1;
        } else {
            break;
        }
    }
    let others: Vec<Vec<char>> = runs.iter().filter(|r| **r != frag).cloned().collect();
    let near = |pos: usize| -> Option<i64> {
        let mut best: Option<i64> = None;
        for r in &others {
            let mut qq = 0usize;
            while qq + r.len() <= flat.len() {
                if let Some(rel) = find_sub(&flat[qq..], r) {
                    let qq2 = qq + rel;
                    let d = ((qq2 as i64 - pos as i64).abs()).min((qq2 as i64 + r.len() as i64 - 1 - pos as i64).abs());
                    if best.map(|b| d < b).unwrap_or(true) {
                        best = Some(d);
                    }
                    qq = qq2 + 1;
                } else {
                    break;
                }
            }
        }
        best
    };
    let score = |pos: usize| -> usize {
        let mut tot = 0usize;
        for r in &others {
            let mut qq = 0usize;
            while qq + r.len() <= flat.len() {
                if let Some(rel) = find_sub(&flat[qq..], r) {
                    let qq2 = qq + rel;
                    if (qq2 as i64 - pos as i64).abs() <= HARVEST_SALVAGE_SPAN as i64 {
                        let rs: String = r.iter().collect();
                        tot += norm_chars(&rs);
                        break;
                    }
                    qq = qq2 + 1;
                } else {
                    break;
                }
            }
        }
        tot
    };
    let scores: Vec<usize> = poss.iter().map(|p| score(*p)).collect();
    let mx = scores.iter().copied().max().unwrap_or(0);
    let sel_idx = scores.iter().position(|v| *v == mx).unwrap_or(0);
    let sel = poss[sel_idx];
    let mut flag = String::new();
    let mut note = String::new();
    if sel != poss[0] {
        flag = "multi".into();
        note = format!("同一截在本块出现 {} 处，按候选其余部分定位到第 {} 处", poss.len(), sel_idx + 1);
    } else if !others.is_empty() {
        if let Some(d) = near(sel) {
            if d > HARVEST_SALVAGE_SPAN as i64 {
                flag = "stitch".into();
                note = format!("候选另一截在 {d} 字外（拼接/跳段），存的是逐字对得上的那一截");
            }
        }
    }
    let s = idx[sel];
    let e = idx[sel + frag.len() - 1] + 1;
    let keep: String = pc[s..e].iter().collect();
    if norm_chars(&keep) >= HARVEST_MIN_CHARS {
        let mut sal = format!(
            "跳段/改写，只存逐字对得上的那一段连续原文（{} 字）{}",
            keep.chars().count(),
            if from_edge.contains(&frag) { "（掐掉对不上的一半）" } else { "" }
        );
        if !flag.is_empty() {
            sal += &format!("；标记 {}：{}", flag, note);
        }
        return (Some(keep), sal, Some(json!({"start": s, "end": e, "flag": flag, "note": note})));
    }
    (
        None,
        format!("不是原话（逐字最多对上 {}/{} 字）", edge_len(true).max(edge_len(false)), fc.len()),
        None,
    )
}

pub fn row_cast(root: &Path, row: &Row, cache: &mut HashMap<String, Option<Value>>) -> (Option<Value>, String) {
    let bk = row_book(row);
    if bk.is_empty() {
        return (None, String::new());
    }
    if let Some(c) = cache.get(&bk) {
        return (c.clone(), bk);
    }
    let cast = crate::cast::load(root, Path::new(&bk));
    cache.insert(bk.clone(), cast.clone());
    (cast, bk)
}

/// 旧版 `style_cast_words`：所有人物表里真出现过的身份词和关系词 → (kinds, rels)。
pub fn cast_words(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut kinds: Vec<String> = Vec::new();
    let mut rels: Vec<String> = Vec::new();
    let dir = crate::cast::cast_dir(root);
    let Ok(rd) = std::fs::read_dir(&dir) else { return (kinds, rels) };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for p in files {
        let name = p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        if !name.ends_with(".json") {
            continue;
        }
        let Some(cast) = crate::cast::load_file(&p) else { continue };
        for pe in crate::cast::people(&cast) {
            let mut kk: Vec<String> = pe
                .get("kinds")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect())
                .unwrap_or_default();
            if kk.is_empty() && !pe.get("kind").and_then(Value::as_str).unwrap_or("").is_empty() {
                kk.push(pe.get("kind").and_then(Value::as_str).unwrap_or("").to_string());
            }
            for w in kk {
                let w = crate::cast::cast_short(&w, 8);
                if w.chars().count() >= 2 && w != "不明" && !kinds.contains(&w) {
                    kinds.push(w);
                }
            }
        }
        for e in crate::cast::all_edges(&cast) {
            let w = crate::cast::cast_short(e.get("rel").and_then(Value::as_str).unwrap_or(""), 8);
            if w.chars().count() >= 2 && !rels.contains(&w) {
                rels.push(w);
            }
            for r in ["ar", "br"] {
                let w = crate::cast::cast_short(e.get(r).and_then(Value::as_str).unwrap_or(""), 8);
                if w.chars().count() >= 2 && w != "不明" && !kinds.contains(&w) {
                    kinds.push(w);
                }
            }
        }
    }
    (kinds, rels)
}



/// 旧版 `style_scene_from_query`：查询里照字面写了表里有的身份／关系词，就当筛选条件。
pub fn scene_from_query(root: &Path, query: &str) -> (Option<Vec<String>>, Option<String>) {
    let t = norm(query);
    if t.is_empty() {
        return (None, None);
    }
    let (ks, rs) = cast_words(root);
    let kinds: Vec<String> = ks.into_iter().filter(|k| t.contains(k.as_str())).collect();
    let rels: Vec<String> = rs.into_iter().filter(|r| t.contains(r.as_str())).collect();
    (if kinds.is_empty() { None } else { Some(kinds) }, rels.into_iter().next())
}

/// 旧版 `style_scene_filter`：按人物表把候选分成四堆。
pub fn scene_filter(
    root: &Path,
    rows: &[Row],
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
) -> (Vec<Row>, Vec<Row>, Vec<Row>, Vec<Row>, String) {
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut keep: Vec<Row> = Vec::new();
    let mut drop: Vec<Row> = Vec::new();
    let mut unk: Vec<Row> = Vec::new();
    let mut notab: Vec<Row> = Vec::new();
    let mut rev = 0usize;
    let want_book = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let has_kr = kinds.map(|k| !k.is_empty()).unwrap_or(false) || rel.map(|r| !r.is_empty()).unwrap_or(false);
    for r in rows {
        let (cast, bk) = row_cast(root, r, &mut cache);
        if !want_book.is_empty() && bk != want_book {
            continue;
        }
        if !has_kr {
            if !bk.is_empty() {
                keep.push(r.clone());
            } else {
                notab.push(r.clone());
            }
            continue;
        }
        let Some(cast) = cast else {
            notab.push(r.clone());
            continue;
        };
        let txt = entry_text(root, r);
        let (who, hit) = crate::cast::who(&txt, &cast);
        let mut v = crate::cast::cast_scene(&who, &hit, &cast, kinds, rel);
        if v.0.is_none() {
            let who_rev = r.get("who_rev").and_then(Value::as_array).cloned().unwrap_or_default();
            if !who_rev.is_empty() {
                let t = norm(&txt);
                let mut byname: HashMap<String, &Value> = HashMap::new();
                for p in crate::cast::people(&cast) {
                    let nm = p.get("name").and_then(Value::as_str).unwrap_or("");
                    if !nm.is_empty() {
                        byname.insert(nm.to_string(), p);
                    }
                }
                let hits: Vec<String> = r
                    .get("who_rev_hit")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect())
                    .unwrap_or_default();
                let mut rv: Vec<String> = Vec::new();
                let mut rh: Vec<String> = Vec::new();
                for (i, nv) in who_rev.iter().enumerate() {
                    let n = nv.as_str().unwrap_or("").to_string();
                    let a = hits.get(i).cloned().unwrap_or_default();
                    let Some(p) = byname.get(&n) else { continue };
                    if a.chars().count() < 2 || !t.contains(&a) {
                        continue;
                    }
                    let als = crate::cast::aliases(p);
                    let als = if als.is_empty() { vec![n.clone()] } else { als };
                    if !als.iter().any(|x| a.contains(x.as_str()) || x.contains(a.as_str())) {
                        continue;
                    }
                    rv.push(n);
                    rh.push(a);
                }
                if !rv.is_empty() && !rh.is_empty() {
                    let v2 = crate::cast::cast_scene(&rv, &rh, &cast, kinds, rel);
                    if v2.0.is_some() {
                        v = v2;
                        rev += 1;
                    }
                }
            }
        }
        match v.0 {
            Some(true) => keep.push(r.clone()),
            None => unk.push(r.clone()),
            Some(false) => drop.push(r.clone()),
        }
    }
    let mut note = String::new();
    if has_kr {
        let desc = if let Some(k) = kinds.filter(|k| !k.is_empty()) {
            format!("身份「{}」", k.join("、"))
        } else {
            format!("关系「{}」", rel.unwrap_or(""))
        };
        if keep.is_empty() && !notab.is_empty() && drop.is_empty() && unk.is_empty() {
            keep = rows.to_vec();
            notab.clear();
            note = format!(
                "想按{desc}筛，但这些段落在的书一本人物表都没建（{} 条）——这次没筛，照旧按标签给参考；建完表再查就生效",
                rows.len()
            );
        } else {
            note = format!(
                "按{desc}筛：{} 段留下、{} 段表里明确不是、{} 段认不出谁在场、{} 段所在的书还没建表",
                keep.len(), drop.len(), unk.len(), notab.len()
            );
            if rev > 0 {
                note += &format!("，其中 {rev} 段是靠复核判的");
            }
        }
    }
    (keep, drop, unk, notab, note)
}

#[allow(clippy::too_many_arguments)]
pub fn search_filtered(
    root: &Path,
    query: &str,
    limit: usize,
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
) -> (Vec<Hit>, String, Value) {
    let rows = index(root);
    if rows.is_empty() || query.trim().is_empty() {
        return (Vec::new(), String::new(), json!({}));
    }
    let has_kr = kinds.map(|k| !k.is_empty()).unwrap_or(false) || rel.map(|r| !r.is_empty()).unwrap_or(false) || book.map(|b| !b.is_empty()).unwrap_or(false);
    let (rows2, info) = if has_kr {
        let (keep, drop, unk, notab, note) = scene_filter(root, &rows, kinds, rel, book);
        (
            keep,
            json!({"scene": note, "scene_dropped": drop.len(), "scene_unknown": unk.len(), "scene_no_cast": notab.len()}),
        )
    } else {
        (rows, json!({"scene": "没要求按人物筛", "scene_dropped": 0, "scene_unknown": 0, "scene_no_cast": 0}))
    };
    let (hits, mode) = search_rows(root, rows2, query, limit);
    (hits, mode, info)
}

pub fn ref_part(i: usize, row: &Row, text: &str) -> String {
    format!(
        "参考{i}（标签：{}；好在哪：{}）：\n「{text}」",
        row.tags.join(" / "),
        if row.why.is_empty() { "未记录" } else { &row.why }
    )
}

/// 旧版 `_style_snip`：参考段落截到 cap 字，在句末标点处收、至少保 60 字。
pub fn snip(text: &str, cap: usize) -> String {
    let t = text.trim();
    let cap = cap.max(60);
    if t.chars().count() <= cap {
        return t.to_string();
    }
    let w: String = t.chars().take(cap).collect();
    let mut k = 0usize;
    for p in ['。', '！', '？', '；', '…'] {
        if let Some(pos) = w.rfind(p) {
            // pos 是字节下标；含标点在内的字符数要按字符数算，直接切字节会落在多字节字中间
            let end = w[..pos].chars().count() + 1;
            if end > k {
                k = end;
            }
        }
    }
    if k >= 60 {
        w.chars().take(k).collect()
    } else {
        w
    }
}

/// 旧版 `style_prompt_block`（带 kinds/rel/book/scene="auto" 版）。
#[allow(clippy::too_many_arguments)]
pub fn prompt_block_filtered(
    root: &Path,
    query: &str,
    limit: usize,
    max_chars: usize,
    mut kinds: Option<Vec<String>>,
    mut rel: Option<String>,
    book: Option<&str>,
    scene: &str,
) -> (String, Vec<Row>) {
    if scene == "auto" && kinds.is_none() && rel.is_none() && book.map(|b| b.is_empty()).unwrap_or(true) {
        let (k, r) = scene_from_query(root, query);
        kinds = k;
        rel = r;
    }
    let (hits, _mode, _info) = search_filtered(root, query, limit, kinds.as_deref(), rel.as_deref(), book);
    let mut parts: Vec<String> = Vec::new();
    let mut used = 0usize;
    let mut kept: Vec<Row> = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let t = entry_text(root, &h.row);
        let room = max_chars.saturating_sub(used);
        if room < 120 {
            break;
        }
        let t: String = t.chars().take(room).collect();
        used += t.chars().count();
        kept.push(h.row.clone());
        parts.push(ref_part(i + 1, &h.row, &t));
    }
    if parts.is_empty() {
        return (String::new(), kept);
    }
    (format!("{BLOCK_RULES}{}\n\n", parts.join("\n\n")), kept)
}

/// 旧版 `_review_roster`
pub fn review_roster(cast: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in crate::cast::people(cast).into_iter().take(60) {
        let nm = p.get("name").and_then(Value::as_str).unwrap_or("");
        if nm.is_empty() {
            continue;
        }
        let mut kinds: Vec<String> = p
            .get("kinds")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| x.as_str()).filter(|k| !k.is_empty() && *k != "不明").map(|x| x.to_string()).collect())
            .unwrap_or_default();
        if kinds.is_empty() {
            if let Some(k) = p.get("kind").and_then(Value::as_str) {
                if !k.is_empty() && k != "不明" {
                    kinds.push(k.to_string());
                }
            }
        }
        let als: Vec<String> = p
            .get("aliases")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| x.as_str()).filter(|a| !a.is_empty() && *a != nm).map(|x| x.to_string()).collect())
            .unwrap_or_default();
        let mut line = format!("- {nm}");
        if !kinds.is_empty() {
            line += &format!("｜{}", kinds.join("、"));
        }
        if !als.is_empty() {
            line += &format!("｜别名：{}", als.join("、"));
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// 旧版 `_review_check`：模型说「这段里 X 在场」，逐条机械核。
pub fn review_check(proposals: &[Value], text: &str, cast: &Value) -> (Vec<(String, String, String)>, Vec<String>) {
    let people: Vec<&Value> = crate::cast::people(cast).into_iter().filter(|p| !p.get("name").and_then(Value::as_str).unwrap_or("").is_empty()).collect();
    let mut byname: HashMap<String, &Value> = HashMap::new();
    let mut alias_of: HashMap<String, Vec<String>> = HashMap::new();
    for p in &people {
        let nm = p.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        byname.insert(nm.clone(), *p);
        let mut als: Vec<String> = vec![nm.split_whitespace().collect::<Vec<_>>().join("")];
        if let Some(arr) = p.get("aliases").and_then(Value::as_array) {
            for a in arr {
                let a = a.as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join("");
                if !a.is_empty() {
                    als.push(a);
                }
            }
        }
        alias_of.insert(nm, als);
    }
    let mut ok: Vec<(String, String, String)> = Vec::new();
    let mut bad: Vec<String> = Vec::new();
    for it in proposals {
        if !it.is_object() {
            continue;
        }
        let nm: String = it.get("who").and_then(Value::as_str).unwrap_or("").split_whitespace().collect::<Vec<_>>().join("");
        let as_: String = it.get("as").and_then(Value::as_str).unwrap_or("").split_whitespace().collect::<Vec<_>>().join("");
        let cue: String = it.get("cue").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let Some(p) = byname.get(&nm) else {
            bad.push(format!("「{}」不在表里", if nm.is_empty() { "（空）" } else { &nm }));
            continue;
        };
        if as_.chars().count() < 2 || as_.chars().count() > 12 {
            bad.push(format!("{nm}：称呼「{}」不像人名", if as_.is_empty() { "（空）" } else { &as_ }));
            continue;
        }
        if cue.is_empty() {
            bad.push(format!("{nm}：没给依据句"));
            continue;
        }
        let (slice_opt, why, _meta) = verbatim_find_meta(text, &cue);
        let Some(slice_) = slice_opt else {
            bad.push(format!("{nm}：依据不是原话（{why}）"));
            continue;
        };
        if !norm(&slice_).contains(&as_) {
            bad.push(format!("{nm}：依据句里找不到「{as_}」"));
            continue;
        }
        if crate::cast::is_generic(&as_) && !p.get("generic").and_then(Value::as_bool).unwrap_or(false) {
            bad.push(format!("{nm}：「{as_}」是类目词，不能当名字"));
            continue;
        }
        let Some(als) = alias_of.get(&nm) else { continue };
        if !als.iter().any(|a| as_.contains(a.as_str()) || a.contains(&as_)) {
            bad.push(format!("{nm}：表里没有「{as_}」这个叫法"));
            continue;
        }
        let other: Vec<String> = alias_of
            .iter()
            .filter(|(o, als2)| **o != nm && als2.iter().any(|a| as_.contains(a.as_str()) || a.contains(&as_)))
            .map(|(o, _)| o.clone())
            .collect();
        if !other.is_empty() {
            bad.push(format!("{nm}：「{as_}」也能对上 {}，分不清", other.iter().take(3).cloned().collect::<Vec<_>>().join("、")));
            continue;
        }
        ok.push((nm, as_, slice_));
    }
    (ok, bad)
}

/// 旧版 `style_review_todo`：哪些条目一个称呼都没 grep 到、又有书有表。
pub fn review_todo(root: &Path, book: Option<&str>) -> Vec<Row> {
    let want = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut out: Vec<Row> = Vec::new();
    for r in index(root) {
        let bk = row_book(&r);
        if bk.is_empty() || (!want.is_empty() && bk != want) {
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else { continue };
        let txt = entry_text(root, &r);
        let (_who, hit) = crate::cast::who(&txt, &cast);
        if hit.is_empty() {
            out.push(r);
        }
    }
    out
}

/// 旧版 `style_review_who`：只把「认不出谁在场」的条目再问模型一轮。
#[allow(clippy::too_many_arguments)]
pub fn review_who(
    root: &Path,
    port: Option<u16>,
    model: &str,
    book: Option<&str>,
    limit: usize,
    dry: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (usize, String) {
    let title = match book.filter(|b| !b.is_empty()) {
        Some(b) => format!("《{}》", Path::new(b).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()),
        None => "全库".to_string(),
    };
    let want = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut todo: Vec<Row> = Vec::new();
    let mut no_cast = 0usize;
    for r in index(root) {
        let bk = row_book(&r);
        if bk.is_empty() || (!want.is_empty() && bk != want) {
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else {
            no_cast += 1;
            continue;
        };
        let txt = entry_text(root, &r);
        let (_who, hit) = crate::cast::who(&txt, &cast);
        if hit.is_empty() {
            todo.push(r);
        }
    }
    if limit > 0 && todo.len() > limit {
        todo.truncate(limit);
    }
    let nc = if no_cast > 0 { format!("；另有 {no_cast} 段所在的书没建人物表，复核也认不了") } else { String::new() };
    if todo.is_empty() {
        return (0, format!("{title}没有需要复核的段落：能 grep 到称呼的都认出来了{nc}"));
    }
    if dry {
        return (0, format!("{title}有 {} 段一个称呼都没 grep 到，可以复核（这次没问模型、没写盘）{nc}", todo.len()));
    }
    let Some(pt) = port else {
        return (0, "复核要问模型：先在模型服务页起一个服务，再回来点这个（这次没动盘）".into());
    };
    let safe_base = book
        .filter(|b| !b.is_empty())
        .map(|b| Path::new(b).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())
        .unwrap_or_default();
    let mut calls = 0usize;
    let mut chg = 0usize;
    let mut people_n = 0usize;
    let mut fails = 0usize;
    let mut errs = 0usize;
    let mut refused: Vec<String> = Vec::new();
    let mut done: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    let mut stopped = false;
    for (i, r) in todo.iter().enumerate() {
        if stop() {
            stopped = true;
            break;
        }
        let bk = row_book(r);
        let Some(cast) = cache.get(&bk).cloned().flatten() else {
            errs += 1;
            continue;
        };
        let text = entry_text(root, r);
        let roster = review_roster(&cast);
        if roster.is_empty() {
            refused.push(format!("《{}》表里一个人名都没有", Path::new(&bk).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
            continue;
        }
        let prompt = format!(
            "下面是从小说《{safe_base}》里摘出来的一段描写，和这本书的人物名单。\n\
任务：只根据这一段原文，指出这一段里确定在场的人。\n\
必须遵守：\n\
1. who 只能从名单里原样选，名单外的人不写。\n\
2. as 写这一段里实际用来称呼他的那个词（照抄原文，2～12 个字）。\n\
3. cue 逐字照抄这一段里的 8～40 个字，必须包含 as；一个字都不许改、不许用省略号跳字。\n\
4. 只靠「他／她」猜的、只是可能出现的，都不要写；一个都确定不了就输出 []。\n\
5. 只输出 JSON 数组，形如 [{{\"who\":\"名单里的名字\",\"as\":\"文中称呼\",\"cue\":\"逐字依据\"}}]。\n\n\
【名单】\n{roster}\n\n【这一段】\n{}",
            text.chars().take(4000).collect::<String>()
        );
        let row_id = r.id.clone();
        let rr = match novel::chat(pt, &prompt, REVIEW_SYS, 384, 0.1, model) {
            Ok(x) => x,
            Err(e) => {
                fails += 1;
                errs += 1;
                if fails >= 3 {
                    refused.push(format!("连续 3 次问不通模型（{e}），这一轮先停"));
                    stopped = true;
                    break;
                }
                continue;
            }
        };
        fails = 0;
        calls += 1;
        let props = crate::cast::json_objs(&rr.text);
        let (ok, bad) = review_check(&props, &text, &cast);
        refused.extend(bad.iter().take(2).cloned());
        let mut names: Vec<String> = Vec::new();
        let mut hits: Vec<String> = Vec::new();
        for (nm, as_, _sl) in ok {
            if !names.contains(&nm) {
                names.push(nm);
                hits.push(as_);
            }
        }
        if !names.is_empty() {
            done.insert(row_id, (names.clone(), hits));
            chg += 1;
            people_n += names.len();
        }
        if i % 5 == 0 || i + 1 == todo.len() {
            progress(
                &format!("{title}复核：{}／{} 段（认出 {} 段、拒收 {} 条）", i + 1, todo.len(), chg, refused.len()),
                0.02 + 0.96 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if !done.is_empty() {
        let ts = now_ts();
        let g = match gate(root) {
            Ok(g) => g,
            Err(e) => return (0, format!("复核结果写盘失败：{e}")),
        };
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            let id = fr.id.clone();
            if let Some((ns, hs)) = done.get(&id) {
                fr.rest.insert("who_rev".into(), json!(ns));
                fr.rest.insert("who_rev_hit".into(), json!(hs));
                fr.rest.insert("who_rev_by".into(), json!("复核"));
                fr.rest.insert("who_rev_ts".into(), json!(ts));
            }
        }
        if let Err(e) = save_index(root, &fresh) {
            return (0, format!("复核结果写盘失败：{e}"));
        }
        drop(g);
    }
    let mut msg = format!(
        "{title}复核完：问了 {calls} 次模型，认出 {chg} 段（共 {people_n} 个在场的人），{} 段模型也没把握",
        calls.saturating_sub(chg)
    );
    if !refused.is_empty() {
        msg += &format!("；拒收 {} 条，点名的头几条：{}", refused.len(), refused.iter().take(6).cloned().collect::<Vec<_>>().join("；"));
    }
    if no_cast > 0 {
        msg += &format!("；另有 {no_cast} 段所在的书没建人物表，这一轮管不着");
    }
    if errs > 0 {
        msg += &format!("；{errs} 次问模型/读写出错");
    }
    if stopped {
        msg += &format!("（中途停了，收下的 {chg} 段都已经写盘）");
    }
    (chg, msg)
}

/// 旧版 `style_backfill_calls`：给人物关系补「甲称呼乙」（只补空着的边，dry 不写盘）。
pub fn backfill_calls(
    root: &Path,
    fn_path: &Path,
    book: Option<&str>,
    port: Option<u16>,
    model: &str,
    dry: bool,
    limit: usize,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let Some(mut cast) = crate::cast::load_file(fn_path) else {
        return (false, "读不到这张人物表".into());
    };
    if cast.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return (false, "读不到这张人物表".into());
    }
    let book_s = match book.filter(|b| !b.is_empty()) {
        Some(b) => b.to_string(),
        None => cast.get("book").and_then(Value::as_str).unwrap_or("").to_string(),
    };
    if book_s.is_empty() || !Path::new(&book_s).is_file() {
        return (false, "这张表没记原书路径，或原书不在了，没法按原文补称呼".into());
    }
    let text = novel::read(Path::new(&book_s));
    if text.trim().is_empty() {
        return (false, "原书是空的，没法补称呼".into());
    }
    let people_v = json!({"people": cast.get("people").cloned().unwrap_or(json!([]))});
    let mut people: HashMap<String, Value> = HashMap::new();
    for p in crate::cast::people(&people_v) {
        people.insert(p.get("name").and_then(Value::as_str).unwrap_or("").to_string(), p.clone());
    }
    let edges_now: Vec<Value> = cast.get("edges").and_then(Value::as_array).cloned().unwrap_or_default();
    let todo: Vec<usize> = edges_now.iter().enumerate()
        .filter(|(_, e)| e.get("aa").and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(true))
        .map(|(i, _)| i)
        .collect();
    let _ = people;
    if todo.is_empty() {
        return (true, "没有需要补称呼的关系（最后那栏都已有内容）".into());
    }
    let limit = limit.max(1);
    let n_try = todo.len().min(limit);
    progress(&format!("补称呼：要补 {} 条关系（一次最多试 {} 条）…", todo.len(), n_try), 0.02);
    let sent_re = regex::Regex::new(r"(?<=[。！？!?…])").ok();
    let _ = sent_re;
    let mut sents: Vec<String> = Vec::new();
    for part in split_sentences_keep(&text) {
        let sn = part.trim().to_string();
        if !sn.is_empty() {
            sents.push(sn);
        }
    }
    let al_of = |nm: &str| -> Vec<String> {
        let p = people.get(nm).cloned().unwrap_or_else(|| json!({}));
        let mut out = vec![nm.to_string()];
        for a in p.get("aliases").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str()).filter(|a| !a.is_empty()).map(|x| x.to_string()).collect::<Vec<_>>()).unwrap_or_default() {
            if !out.contains(&a) {
                out.push(a);
            }
        }
        out
    };
    let mut proposals: Vec<(usize, String, String, Vec<String>)> = Vec::new();
    let mut tried = 0usize;
    let mut skipped = 0usize;
    for (i, &ei) in todo.iter().take(n_try).enumerate() {
        if stop() {
            break;
        }
        let e = cast.get("edges").and_then(Value::as_array).and_then(|a| a.get(ei)).cloned().unwrap_or_else(|| json!({}));
        let a = e.get("a").and_then(Value::as_str).unwrap_or("").to_string();
        let b = e.get("b").and_then(Value::as_str).unwrap_or("").to_string();
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let al_a = al_of(&a);
        let al_b = al_of(&b);
        let mut both: Vec<String> = Vec::new();
        let mut one: Vec<String> = Vec::new();
        for sn in &sents {
            if sn.chars().count() > 260 {
                continue;
            }
            let ha = al_a.iter().any(|x| sn.contains(x.as_str()));
            let hb = al_b.iter().any(|x| sn.contains(x.as_str()));
            if ha && hb {
                both.push(sn.clone());
            } else if ha || hb {
                one.push(sn.clone());
            }
        }
        let src = if !both.is_empty() { both } else { one };
        let joined: String = src.iter().rev().take(8).rev().cloned().collect::<Vec<_>>().join("\n");
        let ctx: String = joined.chars().rev().take(3200).collect::<Vec<_>>().into_iter().rev().collect();
        if ctx.is_empty() {
            skipped += 1;
            continue;
        }
        let rel = e.get("rel").and_then(Value::as_str).unwrap_or("不明");
        let q = format!(
            "下面是从小说原文里摘的片段。只回答一个问题：{a} 平时怎么称呼 {b}（两人关系：{rel}）。\n\
只输出称呼本身，多个用、隔开；必须是片段里**逐字出现过**的叫法；找不到就输出空。不要解释、不要写名字以外的东西。\n\n【片段】\n{ctx}"
        );
        progress(
            &format!("补称呼：{}／{}（{a}→{b}）…", i + 1, n_try),
            0.05 + 0.85 * i as f64 / n_try.max(1) as f64,
        );
        let tx = match port {
            Some(pt) => novel::chat(pt, &q, novel::SYS_PROMPT, 48, 0.1, model)
                .map(|r| if r.think_only { String::new() } else { r.text.trim().to_string() })
                .unwrap_or_default(),
            None => String::new(),
        };
        tried += 1;
        let mut terms: Vec<String> = Vec::new();
        for t in tx.split(|c: char| matches!(c, '、' | '，' | ',' | '；' | ';' | '｜' | '/' | '／') || c.is_whitespace()) {
            let t = t.trim().trim_matches(|c: char| "「」“”\"'。 ".contains(c));
            if (1..=8).contains(&t.chars().count()) && ctx.contains(t) && !terms.contains(&t.to_string()) {
                terms.push(t.to_string());
            }
        }
        terms.truncate(4);
        if !terms.is_empty() {
            proposals.push((ei, a, b, terms));
        }
    }
    let extra = todo.len().saturating_sub(n_try);
    let head = format!(
        "要补的关系 {} 条（这次试 {} 条{}）；试了 {} 条，{} 条没找到可用原文片段。\n",
        todo.len(),
        n_try,
        if extra > 0 { format!("，还有 {extra} 条下次再补") } else { String::new() },
        tried,
        skipped
    );
    if proposals.is_empty() {
        return (true, format!("{head}这次没有能从原文里逐字对上的称呼，表没动。"));
    }
    let lines: Vec<String> = proposals.iter().take(30).map(|(_, a, b, terms)| format!("{a}→{b}：{}", terms.join("、"))).collect();
    let mut body = format!(
        "{head}能补 {} 条关系、{} 个称呼：\n{}{}",
        proposals.len(),
        proposals.iter().map(|p| p.3.len()).sum::<usize>(),
        lines.join("\n"),
        if proposals.len() > 30 { "\n……（只列前 30 条）" } else { "" }
    );
    if dry {
        return (true, body);
    }
    if let Some(edges) = cast.get_mut("edges").and_then(Value::as_array_mut) {
        for (ei, _, _, terms) in &proposals {
            if let Some(e) = edges.get_mut(*ei) {
                e["aa"] = json!(terms);
            }
        }
    }
    let mut ef = cast.get("edges").cloned().unwrap_or(json!([]));
    let edges_vec = ef.as_array_mut().cloned().unwrap_or_default();
    let mut edges_vec = edges_vec;
    let an = crate::cast::fix_aa_dir(&mut edges_vec, &json!({"people": cast.get("people").cloned().unwrap_or(json!([]))}));
    cast["edges"] = json!(edges_vec);
    if let Err(e) = crate::cast::save_file(fn_path, &cast) {
        return (false, format!("写回人物表失败：{e}"));
    }
    if !an.is_empty() {
        body += &format!("\n称呼方向摆正：{}", an.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
    }
    (true, format!("{body}\n\n已写回人物表（只补空行，没覆盖已有称呼）。"))
}

fn split_sentences_keep(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        cur.push(ch);
        if matches!(ch, '。' | '！' | '？' | '!' | '?' | '…') {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 旧版 `style_backfill_who`：拿人物表重新 grep 一遍正文，给旧条目补 who/book。
pub fn backfill_who(
    root: &Path,
    limit: usize,
    dry: bool,
    book: Option<&str>,
    progress: &mut dyn FnMut(&str, f64),
) -> (usize, String) {
    let rows = index(root);
    if rows.is_empty() {
        return (0, "文笔库是空的，没有要补的条目".into());
    }
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut chg = 0usize;
    let mut no_cast: Vec<String> = Vec::new();
    let mut no_book: Vec<String> = Vec::new();
    let mut errs = 0usize;
    let mut done: HashMap<String, (Vec<String>, String)> = HashMap::new();
    let mut todo = if limit > 0 { rows.iter().take(limit).cloned().collect::<Vec<_>>() } else { rows.clone() };
    if let Some(b) = book.filter(|b| !b.is_empty()) {
        let want = abspath(Path::new(b)).display().to_string();
        todo.retain(|r| row_book(r) == want);
        if todo.is_empty() {
            return (0, format!("《{}》在库里一条段落都没有（这本书还没提取过，或者提取时没记下来源）", Path::new(b).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
        }
    }
    for (i, r) in todo.iter().enumerate() {
        let bk = row_book(r);
        if bk.is_empty() {
            no_book.push(r.id.clone());
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else {
            no_cast.push(bk);
            continue;
        };
        let txt = entry_text(root, r);
        let (who, _hit) = crate::cast::who(&txt, &cast);
        let old_who: Vec<String> = r.who.clone();
        let bk_abs = abspath(Path::new(&bk)).display().to_string();
        if who == old_who && r.book == bk_abs {
            continue;
        }
        done.insert(r.id.clone(), (who.clone(), bk_abs));
        chg += 1;
        if !dry {
            let fit = r.get("fit").and_then(Value::as_f64);
            let fit_tag = r.get("fit_tag").and_then(Value::as_str).unwrap_or("");
            let fit_state = r.get("fit_state").and_then(Value::as_str).unwrap_or("");
            let fit_note = r.get("fit_note").and_then(Value::as_str).unwrap_or("");
            let fit_judge = r.get("fit_judge").and_then(Value::as_str);
            let fit_by = r.get("fit_by").and_then(Value::as_str).unwrap_or("");
            let md = style_md_full(
                &r.tags.join(" · "),
                &r.why,
                &r.source,
                &who,
                &fmt_stamp(r.ts),
                &txt,
                fit,
                fit_tag,
                fit_state,
                fit_note,
                fit_judge,
                fit_by,
            );
            if novel::write(&entries_dir(root).join(&r.file), &md).is_err() {
                errs += 1;
            }
        }
        if i % 50 == 0 {
            progress(
                &format!("回填在场人物：{}／{} 条（改了 {} 条）", i + 1, todo.len(), chg),
                0.05 + 0.9 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if chg > 0 && !dry {
        let g = match gate(root) {
            Ok(g) => g,
            Err(e) => return (0, format!("回填在场人物写盘失败：{e}")),
        };
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            if let Some((who, bk)) = done.get(&fr.id) {
                fr.who = who.clone();
                fr.book = bk.clone();
            }
        }
        if let Err(e) = save_index(root, &fresh) {
            return (0, format!("回填在场人物写盘失败：{e}"));
        }
        drop(g);
    }
    no_cast.sort();
    no_cast.dedup();
    let nb: Vec<String> = no_cast.iter().map(|x| Path::new(x).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()).collect();
    let mut msg = format!(
        "查了 {} 条：{}{}{}",
        todo.len(),
        if chg > 0 { format!("补上/改了 {chg} 条") } else { "一条都不用改（who 跟表里对得上）".to_string() },
        if !nb.is_empty() { format!("，{} 条所在的书还没建人物表：{}", no_cast.len(), nb.iter().take(6).cloned().collect::<Vec<_>>().join("、")) } else { String::new() },
        if !no_book.is_empty() { format!("，{} 条连来源那本书都找不到了（书被挪走或删了）", no_book.len()) } else { String::new() }
    );
    if dry {
        msg += "（这是只看不动的试跑，没写盘）";
    }
    if let Some(b) = book.filter(|b| !b.is_empty()) {
        msg = format!("《{}》{msg}", Path::new(b).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default());
    }
    if errs > 0 {
        msg += &format!("，{errs} 条读写报错");
    }
    (chg, msg)
}

/// 旧版 `style_backfill_fit`：给老条目回填符合度。
#[allow(clippy::too_many_arguments)]
pub fn backfill_fit(
    root: &Path,
    port: Option<u16>,
    model: &str,
    limit: usize,
    dry: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let t0 = std::time::Instant::now();
    let rows = index(root);
    let mut todo: Vec<Row> = rows
        .iter()
        .filter(|r| !r.rest.contains_key("fit_state") || (r.rest.get("fit_state").and_then(Value::as_str) == Some("没量") && r.rest.get("fit_note").and_then(Value::as_str).unwrap_or("").is_empty()))
        .cloned()
        .collect();
    if limit > 0 && todo.len() > limit {
        todo.truncate(limit);
    }
    if dry {
        let n_nc = todo.iter().filter(|r| r.tags.first().map(|t| t.starts_with("没归类")).unwrap_or(false)).count();
        let n_noq = todo.iter().filter(|r| r.rest.get("fit_state").and_then(Value::as_str) == Some("没量")).count();
        return (
            true,
            format!(
                "回填符合度试跑（没动库）：会回填 {} 条（老条目 {}、没量 {}、没归类 {}），跳过 {} 条（已有 ok／存疑，不动）",
                todo.len(), todo.len() - n_nc - n_noq, n_noq, n_nc, rows.len() - todo.len()
            ),
        );
    }
    let used = || format!("{}分{:02}秒", t0.elapsed().as_secs() / 60, t0.elapsed().as_secs() % 60);
    if todo.is_empty() {
        return (true, format!("回填符合度：{} 条里没有要补的（老条目和没量都补齐了），用时 {}", rows.len(), used()));
    }
    if !embed_alive() {
        return (false, "回填符合度没跑：编码器没在跑，一条都没改——老条目原样留着，编码器起来再跑一次会接着补".into());
    }
    let cancel = root.join(".回填取消");
    let mut changed: HashMap<String, Value> = HashMap::new();
    let mut stopped = false;
    let mut saved = 0usize;
    let (mut n_ok, mut n_none, mut n_nc) = (0usize, 0usize, 0usize);
    let (mut n_no, mut n_part) = (0usize, 0usize);
    let flush = |changed: &HashMap<String, Value>| -> Result<(), String> {
        let _g = gate(root)?;
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            if let Some(ff) = changed.get(&fr.id) {
                if let Some(obj) = ff.as_object() {
                    for (k, v) in obj {
                        fr.rest.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        save_index(root, &fresh)
    };
    for (i, r) in todo.iter().enumerate() {
        if cancel.exists() || stop() {
            stopped = true;
            break;
        }
        let text = entry_text(root, r);
        let tag0 = r.tags.first().cloned().unwrap_or_default();
        let mut f = serde_json::Map::new();
        f.insert("fit".into(), Value::Null);
        f.insert("fit_tag".into(), json!(""));
        f.insert("fit_state".into(), json!("没量"));
        f.insert("fit_note".into(), json!(""));
        f.insert("fit_judge".into(), Value::Null);
        f.insert("fit_by".into(), json!(""));
        if tag0.starts_with("没归类") {
            f.insert("fit_note".into(), json!("没归类"));
            n_nc += 1;
        } else {
            let cat = tag0.split('·').next().unwrap_or("").to_string();
            let fit = style_fit(&text, &cat);
            let judge = match port {
                Some(pt) => harvest_judge_fit(pt, &text, &cat, model),
                None => None,
            };
            let (st, by) = fit_state_reason(fit, judge.as_deref());
            f.insert("fit".into(), fit.map(|x| json!(x)).unwrap_or(Value::Null));
            f.insert("fit_tag".into(), json!(cat));
            f.insert("fit_state".into(), json!(st));
            f.insert("fit_by".into(), json!(by));
            f.insert("fit_judge".into(), judge.as_ref().map(|x| json!(x)).unwrap_or(Value::Null));
            if st == "ok" {
                n_ok += 1;
            } else if st == "存疑" {
                if judge.as_deref() == Some("否") {
                    n_no += 1;
                } else if judge.as_deref() == Some("部分") {
                    n_part += 1;
                }
            } else {
                n_none += 1;
            }
        }
        let fv = Value::Object(f.clone());
        changed.insert(r.id.clone(), fv.clone());
        // md 重写
        let md_path = entries_dir(root).join(&r.file);
        let old_md = std::fs::read_to_string(&md_path).unwrap_or_default();
        let mut ts_line = fmt_stamp(r.ts);
        if let Some(pos) = old_md.find("- 存入：") {
            let rest = &old_md[pos + "- 存入：".len()..];
            let line = rest.lines().next().unwrap_or("").trim().to_string();
            if !line.is_empty() {
                ts_line = line;
            }
        }
        let md = style_md_full(
            &r.tags.join(" · "),
            &r.why,
            &r.source,
            &r.who,
            &ts_line,
            &text,
            f.get("fit").and_then(Value::as_f64),
            f.get("fit_tag").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_state").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_note").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_judge").and_then(Value::as_str),
            f.get("fit_by").and_then(Value::as_str).unwrap_or(""),
        );
        let _ = novel::write(&md_path, &md);
        if changed.len() % 50 == 0 {
            if let Err(e) = flush(&changed) {
                return (false, format!("回填符合度写盘失败：{e}"));
            }
            saved = changed.len();
            let d = t0.elapsed().as_secs();
            progress(
                &format!("回填符合度 {}：已改 {}／{}（存疑累计 {}）用时 {}分{:02}秒", "", changed.len(), todo.len(), n_no + n_part, d / 60, d % 60),
                0.05 + 0.9 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if changed.len() > saved {
        if let Err(e) = flush(&changed) {
            return (false, format!("回填符合度写盘失败：{e}"));
        }
    }
    let stats = format!(
        "改 {} 条（存疑 {}：判否 {}／判部分 {}；ok {}；没量 {}；没归类 {}），库里有 {} 条本来就有符合度、没动，用时 {}",
        changed.len(), n_no + n_part, n_no, n_part, n_ok, n_none, n_nc, rows.len() - todo.len(), used()
    );
    if stopped {
        let left = todo.len() - changed.len();
        let how = if cancel.exists() { "删掉 .回填取消 再跑一次会接着补" } else { "再跑一次会接着补" };
        return (true, format!("已停：{stats}；剩 {left} 条，{how}"));
    }
    (true, format!("回填符合度：{stats}{}", if port.is_none() { "；没判定（没接文本模型，只算了余弦）" } else { "" }))
}

/// 旧版 `harvest_judge_fit`：拿文本模型当分类员问一句「这段属不属于这一类」→ 是／部分／否／None。
pub fn harvest_judge_fit(port: u16, text: &str, cat: &str, model: &str) -> Option<String> {
    let prompt = format!(
        "下面这段文字，属不属于「{cat}」这种描写？只答一个词：是／部分／否。\n\n【文字】\n{}",
        text.chars().take(600).collect::<String>()
    );
    let sys_j = "你是分类员。只答一个词，不解释，不加标点。";
    let model = if model.is_empty() { "local" } else { model };
    let han = Regex::new(r"[^\u{4e00}-\u{9fff}]").unwrap();
    let r = novel::chat(port, &prompt, sys_j, 48, 0.0, model).ok()?;
    let mut ans: String = han.replace_all(&r.text, "").into_owned();
    if ans.is_empty() && r.reasoning_len == 0 {
        return None;
    }
    if ans.is_empty() && r.reasoning_len > 0 {
        let r2 = novel::chat(port, &prompt, sys_j, 128, 0.0, model).ok()?;
        ans = han.replace_all(&r2.text, "").into_owned();
    }
    if ans.starts_with("部分") {
        return Some("部分".into());
    }
    if ans.starts_with("否") || ans.starts_with("不") {
        return Some("否".into());
    }
    if ans.starts_with("是") || ans.contains('是') {
        return Some("是".into());
    }
    None
}

pub fn harvest_out_tokens(ctx: u64, step: usize, n: usize) -> u64 {
    let want = 4096 * n.max(1) as u64;
    let step_use = if step > 0 { step } else { chunk_chars_py(ctx) };
    let room = (ctx as i64 - (step_use as f64 * 1.5) as i64 - 512).max(0) as u64;
    1024u64.max(want.min(room))
}

fn chunk_chars_py(ctx: u64) -> usize {
    let v = ((ctx as f64) - 8000.0) / 1.5;
    (v as i64).clamp(1200, 12000) as usize
}

/// 旧版 `harvest_parallel_cap`：同时能跑几路提取。
pub fn harvest_parallel_cap(ctx: u64, slots: usize, chunk_chars: usize, aspects: usize) -> usize {
    let step = if chunk_chars > 0 { chunk_chars } else { chunk_chars_py(ctx) };
    let per = (step as f64 * 1.5) as i64 + harvest_out_tokens(ctx, step, aspects) as i64 + 512;
    let cap = ctx as i64 / per.max(1);
    slots.max(1).min(cap.max(1) as usize)
}

/// 旧版 `server_slots`：llama-server 的 /props total_slots。
pub fn server_slots(port: u16, default: usize) -> usize {
    match srv::http_get(port, "/props", 6000) {
        Ok((200, body)) => {
            if let Ok(v) = serde_json::from_str::<Value>(&body) {
                let n = v.get("total_slots").and_then(Value::as_u64).unwrap_or(default as u64);
                return n.max(1) as usize;
            }
            default
        }
        _ => default,
    }
}

/// 旧版 `style_ckpt_info`：给界面看上次读到哪、指令是什么、文件变大变小、口径是否换代。
pub fn ckpt_info(root: &Path, path: &Path, ckpt_key_opt: Option<&str>) -> Value {
    let st = ckpt_load(root, path, ckpt_key_opt);
    let off = st.offset;
    let sysver = st.sysver.clone();
    let mut info = json!({
        "has": off > 0 || st.chunks > 0,
        "offset": off,
        "chunks": st.chunks,
        "aspect": st.aspect,
        "ids": st.ids,
        "chars": st.chars,
        "total": 0,
        "grew": false,
        "shrunk": false,
        "done": false,
        "sysver": sysver,
        "sys_stale": sysver != sys_ver(),
    });
    if !(off > 0 || st.chunks > 0) {
        return info;
    }
    let Ok((text, _enc, _tr)) = novel::read_text_file(path, 40_000_000) else { return info };
    let total = text.chars().count() as u64;
    info["total"] = json!(total);
    info["shrunk"] = json!(off > total);
    info["done"] = json!(total > 0 && total <= off);
    info["grew"] = json!(total > st.chars && st.chars > 0);
    info
}

// ---------------------------------------------------------------- 写章选文笔（pick_for_chapter）

fn cats_model(port: u16, model: &str, plan_text: &str, require_text: &str, state_text: &str, genre: &str) -> Vec<String> {
    let mut prompt = String::new();
    if !genre.is_empty() {
        prompt += &format!("这本书的类型：「{genre}」。拆类目词时按这个类型该有的口径来。\n");
    }
    prompt += &format!(
        "下面是一部小说某一章的任务单、作者要求和人物状态。从中拆出 3～6 个**描写类目词**（描写对象＋内容类型，4～10 个字，例如：雨夜氛围／调教时的心理挣扎／父女和解／少女的神态）。只输出 JSON 数组，例如 [\"雨夜氛围\",\"父女和解\"]。\n\n【任务单】\n{}\n\n【作者要求】\n{}\n\n【人物状态】\n{}",
        plan_text.chars().take(1500).collect::<String>(),
        require_text.chars().take(1500).collect::<String>(),
        state_text.chars().take(1500).collect::<String>()
    );
    let Ok(r) = novel::chat(port, &prompt, "你是分类员。只输出 JSON 数组，不解释。", 160, 0.2, model) else {
        return Vec::new();
    };
    let t0 = Regex::new(r"(?s)```(?:json)?|```").unwrap().replace_all(&r.text, "");
    let t = t0.trim();
    let (Some(i), Some(j)) = (t.find('['), t.rfind(']')) else { return Vec::new() };
    if j <= i {
        return Vec::new();
    }
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&t[i..=j]) else { return Vec::new() };
    let strip = Regex::new(r#"[\s「」『』《》〈〉“”‘’"']"#).unwrap();
    let mut out: Vec<String> = Vec::new();
    for x in arr {
        let s0 = match &x {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let w: String = strip.replace_all(&s0, "").chars().take(16).collect();
        if !w.is_empty() && !out.contains(&w) {
            out.push(w);
        }
        if out.len() >= 6 {
            break;
        }
    }
    out
}

fn cats_tags(root: &Path, plan_text: &str, require_text: &str) -> Vec<String> {
    let qb = bigrams(&format!("{plan_text}{require_text}"));
    if qb.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f64, String)> = Vec::new();
    for (t, _n) in tags_all(root) {
        let cat = t.split('·').next().unwrap_or("").trim().to_string();
        if cat.chars().count() < 2 {
            continue;
        }
        let tb = bigrams(&cat);
        if tb.is_empty() {
            continue;
        }
        let inter = qb.intersection(&tb).count() as f64;
        let s = jac(&qb, &tb).max(inter / tb.len() as f64);
        if s >= 0.15 {
            scored.push((s, cat));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    let mut out: Vec<String> = Vec::new();
    for (_s, cat) in scored {
        if !out.contains(&cat) {
            out.push(cat);
        }
        if out.len() >= 6 {
            break;
        }
    }
    out
}

fn cat_match(cat: &str, c0: &str) -> bool {
    let (a, b) = (cat.trim(), c0.trim());
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if (a.contains(b) || b.contains(a)) && a.chars().count().min(b.chars().count()) >= 2 {
        return true;
    }
    let f = |s: &str| -> String { s.chars().filter(|c| !"的了着之".contains(*c)).collect() };
    let fa = f(a);
    !fa.is_empty() && fa == f(b)
}

static PICK_TAG_VEC: OnceLock<Mutex<HashMap<String, Option<Vec<f32>>>>> = OnceLock::new();

fn cat_vec_hit(cat: &str, c0: &str) -> bool {
    if !embed_alive() {
        return false;
    }
    let cache = PICK_TAG_VEC.get_or_init(|| Mutex::new(HashMap::new()));
    let getv = |k: &str| -> Option<Vec<f32>> {
        if let Ok(g) = cache.lock() {
            if let Some(v) = g.get(k) {
                if v.is_some() {
                    return v.clone();
                }
            }
        }
        let v = embed(k)?;
        cache.lock().unwrap().insert(k.to_string(), Some(v.clone()));
        Some(v)
    };
    let Some(va) = getv(cat) else { return false };
    let Some(vb) = getv(c0) else { return false };
    cos_opt(&va, &vb).map(|c| c >= COS_MIN).unwrap_or(false)
}

/// 旧版 `style_pick_for_chapter`：拆类目词 → 命中首标签 → 池子里按种子随机抽 n 段。
#[allow(clippy::too_many_arguments)]
pub fn pick_for_chapter(
    root: &Path,
    port: u16,
    model: &str,
    plan_text: &str,
    require_text: &str,
    state_text: &str,
    n: usize,
    max_chars: usize,
    seed: Option<u64>,
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
    genre: &str,
) -> Value {
    let rows = index(root);
    if rows.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔库是空的，这次没参考（存几段进去，越写越不一样）", "miss": []});
    }
    let mut cats = cats_model(port, model, plan_text, require_text, state_text, genre);
    let mut cat_src = "model";
    if cats.is_empty() {
        cats = cats_tags(root, plan_text, require_text);
        cat_src = "tags";
    }
    if cats.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔参考 0 段：类目词没拆出来，也没命中任何首标签（任务单和作者要求可能都是空的）", "miss": []});
    }
    let mut pool: Vec<Row> = Vec::new();
    let mut hit_by: serde_json::Map<String, Value> = serde_json::Map::new();
    let mut cats_hit: HashSet<String> = HashSet::new();
    for r in &rows {
        if r.rest.get("fit_state").and_then(Value::as_str) == Some("存疑") {
            continue;
        }
        let lead = r.tags.first().map(|t| t.split('·').next().unwrap_or("").trim().to_string()).unwrap_or_default();
        if lead.is_empty() {
            continue;
        }
        let mut w = cats.iter().find(|x| cat_match(x, &lead)).cloned();
        if w.is_none() {
            for x in &cats {
                if cat_vec_hit(x, &lead) {
                    w = Some(x.clone());
                    break;
                }
            }
        }
        if let Some(w) = w {
            pool.push(r.clone());
            hit_by.insert(r.id.clone(), json!(w.clone()));
            cats_hit.insert(w);
        }
    }
    let miss: Vec<String> = cats.iter().filter(|x| !cats_hit.contains(*x)).cloned().collect();
    let kk: Vec<String> = kinds.map(|k| k.to_vec()).unwrap_or_default();
    let mut scene_note = "关".to_string();
    if !kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false) {
        let (kept, _d, _u, _nc, note) = scene_filter(root, &pool, if kk.is_empty() { None } else { Some(kk.as_slice()) }, rel, book);
        scene_note = if note.is_empty() { format!("按传入的身份／关系筛：{} 段留下", kept.len()) } else { note };
        if kept.is_empty() {
            return json!({"cats": cats, "cat_src": cat_src, "pool": pool.len(), "picked": [], "block": "",
                          "report": format!("文笔参考 0 段：首标签命中 {} 段，但按传入的人物筛筛成 0 段（{scene_note}）", pool.len()),
                          "miss": miss});
        }
        pool = kept;
    }
    if pool.is_empty() {
        return json!({"cats": cats, "cat_src": cat_src, "pool": 0, "picked": [], "block": "",
                      "report": format!("文笔参考 0 段：拆出的类目词没命中任何首标签（拆出：{}）", if cats.is_empty() { "没拆出来".to_string() } else { cats.join("、") }),
                      "miss": miss});
    }
    let seed_v = seed.unwrap_or_else(|| {
        let key = format!("{}|{}", book.unwrap_or(""), plan_text.chars().take(80).collect::<String>());
        crc32_simple(key.as_bytes())
    });
    let take = n.min(pool.len());
    // 简易随机抽样：按种子生成的确定性顺序洗牌，取前 take 个（同一个种子必得同一批）
    let mut idxs: Vec<usize> = (0..pool.len()).collect();
    let mut state_rng = if seed_v == 0 { 0x9E3779B97F4A7C15u64 } else { seed_v };
    for i in (1..idxs.len()).rev() {
        state_rng = state_rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = (state_rng >> 33) as usize % (i + 1);
        idxs.swap(i, j);
    }
    let picked: Vec<Row> = idxs.into_iter().take(take).map(|i| pool[i].clone()).collect();
    let parts: Vec<String> = picked
        .iter()
        .enumerate()
        .map(|(i, r)| ref_part(i + 1, r, &snip(&entry_text(root, r), max_chars)))
        .collect();
    let block = if parts.is_empty() { String::new() } else { format!("{BLOCK_RULES}{}\n\n", parts.join("\n\n")) };
    let report = format!(
        "文笔参考：拆出类目 {} 个（{}{}）→ 首标签命中 {} 段 → 随机取 {} 段（每段≤{} 字）：{}（前 8 个）；人物筛：{}",
        cats.len(),
        cats.join("、"),
        if cat_src == "tags" { "；标签兜底" } else { "" },
        pool.len(),
        picked.len(),
        max_chars.max(60),
        picked.iter().take(8).map(|r| r.id.clone()).collect::<Vec<_>>().join("、"),
        if !kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false) { format!("开（{scene_note}）") } else { scene_note }
    );
    json!({"cats": cats, "cat_src": cat_src, "pool": pool.len(), "picked": picked, "block": block, "report": report, "miss": miss, "hit_by": hit_by})
}

fn crc32_simple(data: &[u8]) -> u64 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    (!crc) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);

    fn uniq() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::SeqCst)
    }

    impl Tmp {
        fn new(tag: &str) -> Tmp {
            let p = std::env::temp_dir().join(format!(
                "sb-style-{tag}-{}-{}",
                std::process::id(),
                uniq()
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
        fn root(&self) -> PathBuf {
            self.0.join("文笔库")
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn para() -> String {
        "他伸手替她理了理领口，指节擦过锁骨那一下极轻，像怕碰碎什么。她没躲，只是把呼吸放缓，\
         眼睛盯着窗外的雨线，心里那点发烫被自己按下去，又慢慢浮上来，最后变成一句很平常的“吃饭吧”。"
            .to_string()
    }

    #[test]
    fn 截断遇到中文标点不panic且停在标点后() {
        let mut t = String::from("一");
        for _ in 0..59 {
            t.push('甲');
        }
        t.push('。');
        for _ in 0..80 {
            t.push('乙');
        }
        let got = snip(&t, 80);
        assert!(got.ends_with('。'), "应在句号处收尾：{}", got.chars().rev().take(5).collect::<String>());
        assert_eq!(got.chars().count(), 61);
    }

    #[test]
    fn 归一化去掉标点与空白() {
        // 旧版 _PUNCT 不含直角引号「」，这里照旧保留
        assert_eq!(norm("他，说：「好」 吗？"), "他说「好」吗");
    }

    #[test]
    fn 十二字窗口按步长取样() {
        let s = "一二三四五六七八九十甲乙丙丁戊";
        let g = grams(s, 12, 1);
        assert_eq!(g.len(), 4); // 15 字 → 15-12+1=4 个窗口
        assert!(grams("太短了", 12, 1).is_empty());
    }

    #[test]
    fn 查重能认出整段照抄并还原原文片段() {
        let old = vec![para()];
        let (ov, _frags) = overlap(&para(), &old);
        // 跟自己比会被跳过，返回 0
        assert_eq!(ov, 0.0);
        let mut copied = "开头完全不同的一句话，用来把位置错开一下。".to_string();
        copied.push_str(&para());
        let (ov2, frags2) = overlap(&copied, &old);
        assert!(ov2 > 0.5, "照抄一大段，命中率该过半，实际 {ov2}");
        assert!(!frags2.is_empty());
    }

    #[test]
    fn 正常写作落在阈值内() {
        let old = vec![para()];
        let newbie = "城南的旧粮站在入冬前拆了一半，剩下的骨架立在场院里。会计把账本锁进铁皮柜，\
                     钥匙挂在腰上，走路时轻轻响。他想起父亲说过，账要一笔一笔对着灯看。";
        let (_, ov, _, _) = check(newbie, &old);
        assert!(ov <= MAX_OVERLAP, "不沾边的文字重复率该接近 0，实际 {ov}");
    }

    #[test]
    fn 存一条能读回来且格式对得上() {
        let t = Tmp::new("add");
        let root = t.root();
        let eid = add(&root, &para(), &["女生恋爱感情".into(), "感官递进".into()], "好在克制", "命令行传入", &[], "").unwrap();
        assert_eq!(eid, "S0001");
        let rows = index(&root);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].tags, vec!["女生恋爱感情".to_string(), "感官递进".to_string()]);
        let (_, text) = get(&root, "S0001").unwrap();
        assert!(text.contains("指节擦过锁骨"));
        let md = novel::read(&entries_dir(&root).join(&rows[0].file));
        assert!(md.contains("- 为什么好：好在克制"));
        assert!(md.contains("- 在场：（没认出表里的人）"));
        assert!(md.contains("- 存入："));
    }

    #[test]
    fn 太短和没标签都要原话拒() {
        let t = Tmp::new("rej");
        let root = t.root();
        assert!(add(&root, "太短", &["标签".into()], "", "", &[], "").unwrap_err().contains("不足 30 字"));
        assert!(add(&root, &para(), &["".into()], "", "", &[], "").unwrap_err().contains("至少要有一个标签"));
    }

    #[test]
    fn 重复段落会被认出来并说撞了谁() {
        let t = Tmp::new("dup");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let err = add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap_err();
        assert!(err.contains("S0001"), "该点名撞了哪条：{err}");
        assert_eq!(index(&root).len(), 1);
    }

    #[test]
    fn 编号跳过已占用的号() {
        let t = Tmp::new("ids");
        let root = t.root();
        std::fs::create_dir_all(&root).unwrap();
        save_busy(&root, &["S0002".to_string()]).unwrap();
        let a = add(&root, &para(), &["甲".into()], "", "", &[], "").unwrap();
        assert_eq!(a, "S0001");
        let other = "粮站的秤砣锈住了，他拿机油泡了半夜。第二天开门，来卖粮的人排在雨里，\
                     一个个把袋子放上磅，数字报出来，会计就往本子上记一行。";
        let b = add(&root, &other, &["乙".into()], "", "", &[], "").unwrap();
        assert_eq!(b, "S0003", "S0002 在占用表里，必须跳过");
    }

    #[test]
    fn 删除只挪进回收站并留还原说明() {
        let t = Tmp::new("del");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let msg = delete(&root, "S0001").unwrap();
        assert!(msg.contains("回收站"));
        assert!(index(&root).is_empty());
        let trash = root.join(SUB_TRASH);
        let mut files = Vec::new();
        for e in std::fs::read_dir(&trash).unwrap().flatten() {
            for f in std::fs::read_dir(e.path()).unwrap().flatten() {
                files.push(f.file_name().to_string_lossy().into_owned());
            }
        }
        assert!(files.iter().any(|f| f.ends_with(".md")), "条目要留着：{files:?}");
        assert!(files.iter().any(|f| f == "还原说明.txt"), "要写还原说明：{files:?}");
        assert!(delete(&root, "S0009").is_err());
    }

    #[test]
    fn 彻底删除文笔库条目不进回收站() {
        let t = Tmp::new("delhard");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let f = index(&root)[0].file.clone();
        assert!(entries_dir(&root).join(&f).is_file());
        let msg = delete_hard(&root, "S0001").unwrap();
        assert!(msg.contains("彻底删除"));
        assert!(index(&root).is_empty());
        assert!(!entries_dir(&root).join(&f).is_file());
        assert!(!root.join(SUB_TRASH).exists());
        assert!(delete_hard(&root, "S0009").is_err());
    }

    #[test]
    fn 队列落盘能重读并丢掉空路径() {
        let t = Tmp::new("queue");
        let root = t.root();
        let items = vec![
            QueueItem {
                path: "/tmp/a.txt".into(),
                aspect: "雨夜氛围".into(),
                status: "pending".into(),
                max_entries: QUEUE_MAX_ENTRIES,
                vec: true,
                ts: now_ts(),
                ..Default::default()
            },
            QueueItem::default(),
        ];
        queue_save(&root, &items).unwrap();
        let back = queue_load(&root);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].aspect, "雨夜氛围");
        assert_eq!(queue_pending(&back).len(), 1);
        let (gone, left) = queue_drop(&root, &["/tmp/a.txt".into()]).unwrap();
        assert_eq!(gone.len(), 1);
        assert!(left.is_empty());
        assert!(queue_load(&root).is_empty());
    }

    #[test]
    fn 检索只认第一条标签且泛标签打折() {
        let t = Tmp::new("search");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into(), "感官递进".into()], "克制", "", &[], "").unwrap();
        let fight = "刀锋从左肩擦过去，衣料裂开一道口子。他没退，反手把椅子抡起来砸向那人的腕子，\
                     木腿断成两截，玻璃渣在脚下响。门口的人喊了一声，声音被雨压回去。";
        add(&root, fight, &["打斗场面".into(), "短句节奏".into()], "快", "", &[], "").unwrap();
        let (hits, mode) = search(&root, "女生恋爱感情", 3);
        assert_eq!(hits.len(), 1, "只有第一条标签对得上的那条能入选");
        assert_eq!(hits[0].row.id, "S0001");
        assert!(mode.contains("向量"));
        let (none, _) = search(&root, "雨夜氛围 感官递进", 3);
        assert!(none.is_empty(), "手法词不在第一条标签里，不许因此入选");
    }

    #[test]
    fn 向量文件能写能读且余弦对得上() {
        let t = Tmp::new("vec");
        let root = t.root();
        super::vec_put(&root, "S0001", &[1.0, 0.0, 0.0]).unwrap();
        super::vec_put(&root, "S0002", &[0.0, 1.0, 0.0]).unwrap();
        let m = super::vec_matrix(&root);
        assert_eq!(m.len(), 2);
        assert!((super::cosine(&m["S0001"], &[1.0, 0.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(super::cosine(&m["S0001"], &m["S0002"]).abs() < 1e-6);
        assert_eq!(super::vec_state(&root, "S0001", &[]), "向量已存");
        assert!(super::vec_state(&root, "S0003", &["S0003".to_string()]).contains("只能靠标签检索"));
        assert_eq!(super::vec_state(&root, "S0004", &[]), "没要向量");
        assert_eq!(super::vec_count(&root), 2);
    }

    #[test]
    fn 标签提示词能从风信封里抠出json() {
        let raw = "好的，结果如下：\n```json\n{\"tags\":[\"雨夜氛围\",\"短句节奏\"],\"why\":\"雨声切分节奏\"}\n```\n";
        let v = super::first_json_object(raw).unwrap();
        assert_eq!(v["tags"][0], "雨夜氛围");
        assert!(super::first_json_object("没有 JSON").is_none());
    }

    #[test]
    fn 参考块带上禁抄口径并且超长会截断() {
        let t = Tmp::new("block");
        let root = t.root();
        let long: String = para().repeat(30);
        add(&root, &long, &["女生恋爱感情".into()], "克制", "", &[], "").unwrap();
        let (blk, kept, _) = prompt_block(&root, "女生恋爱感情", 2, 1500);
        assert!(kept.len() == 1);
        assert!(blk.contains("只学手法，严禁照抄"));
        assert!(blk.contains("严禁照搬它们的**剧情**"));
        assert!(!blk.is_empty());
        let body: String = kept.iter().map(|r| entry_text(&root, r)).collect();
        assert!(body.chars().count() <= MAX_CHARS);
    }

    #[test]
    fn sha1对得上标准向量_口径号也认得旧版那份system() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        // 旧版 llama-console.py 用同一份 HARVEST_SYS 算出来的号；改一个字节这里就红
        assert_eq!(sys_ver(), "58fee23df0f5");
    }

    #[test]
    fn 每块字数和输出预算按ctx封顶() {
        assert_eq!(chunk_chars(8192), 1200);
        assert_eq!(chunk_chars(16384), 5589);
        assert_eq!(chunk_chars(32768), 12000);
        assert_eq!(chunk_chars(262144), 12000);
        assert_eq!(out_tokens(16384, 5589, 1), 4096);
        assert_eq!(out_tokens(16384, 12000, 1), 1024);
        assert_eq!(out_tokens(32768, 12000, 2), 8192);
    }

    #[test]
    fn 一次多类只按分号竖线换行拆_顿号逗号斜杠不拆() {
        let a = split_aspects("母亲的心理与身体反应；少女第一次的紧张\n父女和解|打斗场面");
        assert_eq!(a, vec!["母亲的心理与身体反应", "少女第一次的紧张", "父女和解", "打斗场面"]);
        assert_eq!(split_aspects("心理与身体/反应，别拆"), vec!["心理与身体/反应，别拆"]);
    }

    #[test]
    fn 归属照抄整句写序号或写半句都认_对不上就记没归类() {
        let aspects = vec![
            "母亲被压在沙发上时的心理与身体反应".to_string(),
            "少女第一次的紧张".to_string(),
        ];
        assert_eq!(pick_aspect("少女第一次的紧张", &aspects), (Some(1), true));
        assert_eq!(pick_aspect("2", &aspects), (Some(1), false));
        assert_eq!(pick_aspect("少女第一次", &aspects), (Some(1), false));
        assert_eq!(pick_aspect("一段窗外雨景的描写", &aspects), (None, false));
    }

    #[test]
    fn 逐字闸门_原话整段存_跳段只救连续那段_编的拒掉() {
        let piece = format!("前情提要。{}她把手缩回来，没再说话。", para());
        let (keep, note) = verbatim_find(&piece, &para());
        assert_eq!(keep.as_deref(), Some(para().as_str()));
        assert!(note.is_empty());
        // 「……」把两处不相邻的原文接起来：只留最长的那一段连续原文
        let joined = "他伸手替她理了理领口，指节擦过锁骨那一下极轻，像怕碰碎什么。……\
眼睛盯着窗外的雨线，心里那点发烫被自己按下去，又慢慢浮上来，最后变成一句很平常的";
        let (keep, note) = verbatim_find(&piece, joined);
        let keep = keep.expect("应救回一段");
        assert!(piece.contains(&keep));
        assert!(keep.starts_with("眼睛盯着窗外的雨线"));
        assert!(note.contains("只存逐字对得上"));
        assert!(norm_chars(&keep) >= HARVEST_MIN_CHARS);
        // 整个编的：拒，并报出逐字能对上几个字
        let fake = "她撑着伞走进雨里，回头看了他一眼，嘴唇动了动，最后什么也没说出口，转身走了。";
        let (keep, note) = verbatim_find(&piece, fake);
        assert!(keep.is_none());
        assert!(note.contains("不是原话"), "{note}");
    }

    #[test]
    fn 模型交回的数组能去围栏也能抢救漏逗号的对象() {
        let t = "好的，这是摘录：\n```json\n[{\"text\":\"第一段原文\",\"tags\":[\"a\"]},\n{\"text\":\"第二段原文\"}]\n```";
        let v = json_items(t);
        assert_eq!(v.len(), 2);
        // 漏逗号的那个对象本身就不是合法 JSON，旧版也救不回来；能救的是它后面那些好的
        let broken = "[{\"text\":\"甲\" \"tags\":[\"a\"]},{\"text\":\"乙\"},{\"not_text\":1}]";
        let v = json_items(broken);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].get("text").and_then(Value::as_str), Some("乙"));
        assert_eq!(json_items("[]").len(), 0);
        assert_eq!(json_items("这不是 JSON").len(), 0);
    }

    #[test]
    fn 块边界往回找句号_不把句子切两半() {
        let text: String = "一二三四五六七八九十。".repeat(30);
        let chars: Vec<char> = text.chars().collect();
        let end = chunk_end(&chars, 0, 100);
        assert_eq!(chars[end - 1], '。');
        // 句号在 50 之前不往回找（只在后半块里找）
        let text2: String = format!("{}。{}", "甲".repeat(20), "乙".repeat(200));
        let c2: Vec<char> = text2.chars().collect();
        assert_eq!(chunk_end(&c2, 0, 100), 100);
    }

    #[test]
    fn 进度档按路径认_文件改了大小动过也能接着读() {
        let t = Tmp::new("ckpt");
        let root = t.root();
        let book = t.0.join("book.txt");
        std::fs::write(&book, "正文".repeat(300)).unwrap();
        let k1 = ckpt_key(&book);
        let mut st = HarvestState::default();
        st.offset = 400;
        st.chars = 600;
        st.aspect = "少女第一次的紧张".into();
        ckpt_save(&root, &book, &mut st);
        std::fs::write(&book, "正文".repeat(400)).unwrap();
        assert_eq!(ckpt_key(&book), k1);
        let back = ckpt_load(&root, &book, None);
        assert_eq!(back.offset, 400);
        assert_eq!(back.aspect, "少女第一次的紧张");
        assert!(back.ts > 0);
    }

    #[test]
    fn 旧版掺了指令的进度档能反算钥匙搬过来() {
        let t = Tmp::new("legacy");
        let root = t.root();
        let book = t.0.join("legacy.txt");
        std::fs::write(&book, "正文".repeat(300)).unwrap();
        queue_save(
            &root,
            &[QueueItem {
                path: book.display().to_string(),
                aspect: "母亲的心理与身体反应".into(),
                ..Default::default()
            }],
        )
        .unwrap();
        let md = std::fs::metadata(&book).unwrap();
        let mtime = md
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let k = sha1_hex(
            format!("{}|{}|{}|{}", abspath(&book).to_string_lossy(), "母亲的心理与身体反应", md.len(), mtime)
                .as_bytes(),
        )[..12]
            .to_string();
        std::fs::create_dir_all(root.join(SUB_CKPT)).unwrap();
        std::fs::write(
            root.join(SUB_CKPT).join(format!("{k}.json")),
            r#"{"offset":900,"ids":["S0001"],"chunks":3}"#,
        )
        .unwrap();
        let st = ckpt_load(&root, &book, None);
        assert_eq!(st.offset, 900);
        assert_eq!(st.aspect, "母亲的心理与身体反应");
        // 搬过之后新键下也有一份
        assert!(ckpt_path(&root, &ckpt_key(&book)).is_file());
    }

    #[test]
    fn 提取的早退分支_缺文件太短没指令和读到末尾() {
        let t = Tmp::new("harvest-early");
        let root = t.root();
        let mut opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 60,
            resume: true,
            vec: false,
        };
        let mut none = |_: &str, _: f64| {};
        let no = || false;
        let r = harvest(&root, &t.0.join("没有.txt"), &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("找不到文件"));

        let short = t.0.join("short.txt");
        std::fs::write(&short, "太短了").unwrap();
        let r = harvest(&root, &short, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("文件太短"));

        let book = t.0.join("book.txt");
        std::fs::write(&book, "正文句。".repeat(100)).unwrap();
        opts.aspect = "";
        let r = harvest(&root, &book, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("没有指令"));

        opts.aspect = "少女第一次的紧张";
        let total = novel::read_text_file(&book, 40_000_000).unwrap().0.chars().count();
        let mut st = HarvestState::default();
        st.offset = total as u64;
        st.chars = total as u64;
        st.aspect = opts.aspect.into();
        st.sysver = sys_ver();
        ckpt_save(&root, &book, &mut st);
        let r = harvest(&root, &book, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Added);
        assert!(r.message.contains("上次已经读到末尾"), "{}", r.message);
    }

    /// 一个只回一次话的假 llama-server：把 reply 当 /v1/chat/completions 的响应。
    fn fake_server(reply: String) -> (u16, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let Ok((mut s, _)) = l.accept() else { return };
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf: Vec<u8> = Vec::new();
            let mut tmp = [0u8; 8192];
            let body_at = |b: &[u8]| b.windows(4).position(|w| w == b"\r\n\r\n");
            loop {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(p) = body_at(&buf) {
                    let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                    let need: usize = head
                        .lines()
                        .find_map(|x| x.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buf.len() >= p + 4 + need {
                        break;
                    }
                }
            }
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                reply.len(),
                reply
            );
            let _ = s.write_all(resp.as_bytes());
        });
        (port, h)
    }

    fn book_text() -> String {
        let line = "她攥着衣角站在门口，听见里面传来翻书的沙沙声，脚底像粘在地上一样迈不动，心跳撞得耳膜发疼，最后深吸一口气才抬手敲门。";
        format!("{}{}{}", "屋里灯还亮着。".repeat(40), line, "门开了一条缝。".repeat(20))
    }

    fn reply_with(content: &str) -> String {
        serde_json::json!({
            "choices": [{"message": {"content": content}, "finish_reason": "stop"}],
            "usage": {"completion_tokens": 40}
        })
        .to_string()
    }

    #[test]
    fn 提取一整块能存进库并推进进度() {
        let t = Tmp::new("harvest-run");
        let root = t.root();
        let book = t.0.join("book.txt");
        let text = book_text();
        std::fs::write(&book, &text).unwrap();
        let quote = "她攥着衣角站在门口，听见里面传来翻书的沙沙声，脚底像粘在地上一样迈不动，心跳撞得耳膜发疼，最后深吸一口气才抬手敲门。";
        let content = serde_json::to_string(&serde_json::json!([{
            "text": quote,
            "tags": ["少女第一次的紧张", "感官递进"],
            "why": "把紧张写在动作和听觉上"
        }]))
        .unwrap();
        let (port, h) = fake_server(reply_with(&content));
        let opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 10,
            resume: true,
            vec: false,
        };
        let mut logs: Vec<String> = Vec::new();
        let mut prog = |s: &str, _f: f64| logs.push(s.to_string());
        let hit = harvest(&root, &book, &opts, port, "fake", 16384, &mut prog, &|| false);
        h.join().unwrap();
        assert_eq!(hit.outcome, HarvestOutcome::Added, "{}", hit.message);
        let rows = index(&root);
        assert_eq!(rows.len(), 1, "{}", hit.message);
        assert_eq!(rows[0].tags[0], "少女第一次的紧张");
        assert_eq!(rows[0].book, abspath(&book).to_string_lossy());
        assert!(entry_text(&root, &rows[0]).contains(quote));
        assert!(rows[0].source.contains("第 0～"), "{}", rows[0].source);
        let st = ckpt_load(&root, &book, None);
        assert_eq!(st.offset, text.chars().count() as u64);
        assert_eq!(st.ids, vec!["S0001".to_string()]);
        assert_eq!(st.sysver, sys_ver());
        assert!(st.gate_chars > 0);
        // 占过的号要退回去，不留 .编号占用.json 里的僵尸号
        assert!(busy_ids(&root).is_empty());
    }

    #[test]
    fn 模型整块回字面空数组_报没有这种描写而不是失败() {
        let t = Tmp::new("harvest-blank");
        let root = t.root();
        let book = t.0.join("book.txt");
        std::fs::write(&book, book_text()).unwrap();
        let (port, h) = fake_server(reply_with("[]"));
        let opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 10,
            resume: true,
            vec: false,
        };
        let mut none = |_: &str, _: f64| {};
        let r = harvest(&root, &book, &opts, port, "fake", 16384, &mut none, &|| false);
        h.join().unwrap();
        assert_eq!(r.outcome, HarvestOutcome::NothingFound, "{}", r.message);
        assert!(r.message.contains("字面 []"), "{}", r.message);
        assert!(index(&root).is_empty());
        // 白卷也照样把进度落盘：下次不会从头再读一遍
        let st = ckpt_load(&root, &book, None);
        assert!(st.offset > 0);
    }
}
