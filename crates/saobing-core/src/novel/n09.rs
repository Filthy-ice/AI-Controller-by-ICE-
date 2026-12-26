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
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

// ---------------------------------------------------------------- 本片常量（旧版 8796–8800 / 9200 段）

/// 旧版 `NOVEL_RETR_FILE`：每本书在书目录里存一份按章切块的向量索引。
pub const NOVEL_RETR_FILE: &str = ".章节检索.json";

/// 旧版 `NOVEL_RETR_MAX_CHAPTERS`：只索引最近的章。
pub const NOVEL_RETR_MAX_CHAPTERS: usize = 80;

/// 旧版 `NOVEL_RETR_CHUNK`：一章切成块的每块字数上限。
pub const NOVEL_RETR_CHUNK: usize = 700;

/// 旧版 `NOVEL_RETR_TOP`：最多召回几段。
pub const NOVEL_RETR_TOP: usize = 5;

/// 旧版 `NOVEL_RETR_MIN_COS`：相似度门槛。
pub const NOVEL_RETR_MIN_COS: f64 = 0.28;

/// 旧版 `NOVEL_RETR_CHARS`：召回块的总字数上限。
pub const NOVEL_RETR_CHARS: usize = 3400;

/// 旧版 `FORESHADOW_MARK`：手改版标记行。
pub const FORESHADOW_MARK: &str = "<!-- 手改版：程序只改 [已回收]/[未回收] 标记，不新增伏笔 -->";

// ---------------------------------------------------------------- 文本小工具（按 chars 语义）

/// 旧版 `_chapter_no`：从文件名里 `re.search(r"第\s*(\d+)\s*章", …)` 取章号，取不到给 0。
fn _chapter_no(path: &Path) -> i64 {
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

/// Python 真值判断（None／False／0／""／[]／{} 为假）。

/// 旧版 `int(v or 0)`：数字／数字字符串也算，其它给 0。
fn py_int(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().map(|x| x as i64).unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        Some(Value::Bool(b)) => {
            if *b {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// 旧版 `json.dumps` 读回来的向量字段 → Vec<f32>。
fn as_vec_f32(v: Option<&Value>) -> Vec<f32> {
    match v {
        Some(x) => serde_json::from_value::<Vec<f32>>(x.clone()).unwrap_or_default(),
        None => Vec::new(),
    }
}

/// 旧版 `re.search(r"\{.*\}", txt, re.S)`：拿那段 JSON 原文。
pub fn brace_json(txt: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?s)\{.*\}").unwrap());
    re.find(txt).map(|m| m.as_str().to_string())
}

// ---------------------------------------------------------------- 文风底数用的正则（旧版 9180–9185）

fn novel_simile_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"仿佛|宛如|犹如|好似|恍若|像是|像一|像只|像块|像条|像个|像在|像要").unwrap()
    })
}

fn novel_sent_split(s: &str) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"[。！？…；]").unwrap());
    re.split(s).map(|x| x.to_string()).collect()
}

fn novel_dialog_res() -> &'static Vec<Regex> {
    static V: OnceLock<Vec<Regex>> = OnceLock::new();
    V.get_or_init(|| {
        vec![
            Regex::new(r"“([^”]*)”").unwrap(),
            Regex::new(r"「([^」]*)」").unwrap(),
            Regex::new(r#""([^"]*)""#).unwrap(),
        ]
    })
}

/// 旧版 `_NOVEL_FOURCHAR_RE = (?<![一-鿿])[一-鿿]{4}(?![一-鿿])` 的手写版：
/// Rust 正则没有环视；这个模式只命中「恰好 4 个连续汉字」的整段，数这种段就是 findall。
fn fourchar_findall(t: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut run: Vec<char> = Vec::new();
    let flush = |run: &mut Vec<char>, out: &mut Vec<String>| {
        if run.len() == 4 {
            out.push(run.iter().collect());
        }
        run.clear();
    };
    for ch in t.chars() {
        if ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            run.push(ch);
        } else {
            flush(&mut run, &mut out);
        }
    }
    flush(&mut run, &mut out);
    out
}

// ---------------------------------------------------------------- 8740

/// 旧版 `novel_context`：喂给模型的长期记忆：三张卡 + 前情摘要等。
pub fn novel_context(name: &str) -> Value {
    let d = _novel_dir(name);
    let chs = novel_chapters(name);
    let nos: Vec<i64> = chs
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .filter(|x| *x != 0)
        .collect();
    let any_no = chs
        .iter()
        .any(|p| novel_chapter_no(p).map(|x| x != 0).unwrap_or(false));
    let next_no: i64 = if any_no {
        nos.iter().copied().max().unwrap_or(0) + 1
    } else {
        chs.len() as i64 + 1
    };
    let last = chs
        .last()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    json!({
        "设定卡": _read(&d.join("设定卡.md")),
        "人物状态": _read(&d.join("人物状态.md")),
        "大纲": novel_outline_read(name),
        "前情摘要": _read(&d.join("前情摘要.md")),
        // 故事线会越写越长，掐头留尾：开头的「主线」和结尾的「下一章接点」最有用
        "故事线": _novel_plot_card(&d, 4000),
        // 只喂还没回收的那几行：整张伏笔清单（含已回收）太长
        "伏笔清单": _novel_open_threads(&d, 800),
        "next_no": next_no,
        "last": last
    })
}

// ---------------------------------------------------------------- 8761

/// 旧版 `novel_prev_chapter_block`：写章前喂的【上一章全文】：
/// 第 no-1 章的正文（章节文件去掉首行标题），cap 字封顶。→ (文本, 报数)。
pub fn novel_prev_chapter_block(name: &str, no: i64, cap: usize) -> (String, String) {
    let no = if no < 0 { 0 } else { no };
    if no <= 1 {
        return (String::new(), String::new());
    }
    let mut found: Option<PathBuf> = None;
    for ch in novel_chapters(name) {
        if _chapter_no(&ch) == no - 1 {
            found = Some(ch);
            break;
        }
    }
    let Some(p) = found else {
        return (String::new(), String::new());
    };
    let raw = _read(&p);
    let t = raw
        .split('\n')
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    let n = ch_len(&t);
    let _ = cap;
    (t, format!("上一章全文 {} 字", n))
}

// ---------------------------------------------------------------- 8801 跨章检索

/// 旧版 `_novel_retr_on`：环境变量 NOVEL_RETRIEVE 关掉就整条链路停。
pub fn _novel_retr_on() -> bool {
    let v = std::env::var("NOVEL_RETRIEVE").unwrap_or_else(|_| "1".to_string());
    !matches!(
        v.trim().to_lowercase().as_str(),
        "0" | "off" | "false" | "no"
    )
}

// ---------------------------------------------------------------- 8807

/// 旧版 `_novel_retr_chunks`：一章正文切成至多 3 块：章首、章中、章尾。
pub fn _novel_retr_chunks(body: &str, cap: usize) -> Vec<String> {
    let t = body
        .split('\n')
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    if t.is_empty() {
        return Vec::new();
    }
    let blocks: Vec<String> = Regex::new(r"\n+")
        .unwrap()
        .split(&t)
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let mut chunks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for p0 in blocks {
        let mut p = p0;
        if ch_len(&cur) + ch_len(&p) + 1 <= cap {
            cur = if cur.is_empty() {
                p
            } else {
                format!("{}\n{}", cur, p)
            };
            continue;
        }
        if !cur.is_empty() {
            chunks.push(std::mem::take(&mut cur));
        }
        while ch_len(&p) > cap {
            let chars: Vec<char> = p.chars().collect();
            let lim = cap.min(chars.len());
            let found = (0..lim).rev().find(|&i| chars[i] == '。');
            let cut = match found {
                Some(i) if i >= cap / 3 => i + 1,
                _ => cap,
            };
            let cut = cut.min(chars.len());
            chunks.push(chars[..cut].iter().collect::<String>().trim().to_string());
            p = chars[cut..]
                .iter()
                .collect::<String>()
                .trim_start()
                .to_string();
        }
        cur = p;
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    if chunks.len() <= 3 {
        return chunks.into_iter().filter(|x| !x.is_empty()).collect();
    }
    vec![
        chunks[0].clone(),
        chunks[chunks.len() / 2].clone(),
        chunks[chunks.len() - 1].clone(),
    ]
}

// ---------------------------------------------------------------- 8835

/// 旧版 `_novel_retr_path`：书目录下的 .章节检索.json。
pub fn _novel_retr_path(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_RETR_FILE)
}

// ---------------------------------------------------------------- 8839

/// 旧版 `_novel_retr_load`：读出索引 dict；坏文件、版本不对都当空表。
pub fn _novel_retr_load(name: &str) -> Value {
    let raw = _read(&_novel_retr_path(name));
    let txt = if raw.is_empty() { "{}" } else { raw.as_str() };
    let d: Value = serde_json::from_str(txt).unwrap_or_else(|_| json!({}));
    if d.is_object() && d.get("v").and_then(Value::as_i64) == Some(1) {
        d
    } else {
        json!({})
    }
}

// ---------------------------------------------------------------- 8847

/// 旧版 `_novel_retr_save`：先写 .tmp 再整份换上去（ensure_ascii=False，紧凑分隔符）。
pub fn _novel_retr_save(name: &str, data: &Value) -> bool {
    let p = _novel_retr_path(name);
    let tmp = PathBuf::from(format!("{}.tmp", p.to_string_lossy()));
    let body = match serde_json::to_string(data) {
        Ok(s) => s,
        Err(_) => return false,
    };
    if std::fs::write(&tmp, body.as_bytes()).is_err() {
        return false;
    }
    std::fs::rename(&tmp, &p).is_ok()
}

// ---------------------------------------------------------------- 8859

/// 旧版 `novel_retrieve_index`：保证这本书的章节向量索引是新的。
/// 返回索引 dict；编码服务没起返回 {}。只重编 mtime/size 变过或新增的章。
pub fn novel_retrieve_index(name: &str, report: Option<&mut Vec<String>>) -> Value {
    if !_novel_retr_on() || !style_embed_alive() {
        return json!({});
    }
    let mut chs = novel_chapters(name);
    if chs.is_empty() {
        return json!({});
    }
    if chs.len() > NOVEL_RETR_MAX_CHAPTERS {
        chs = chs[chs.len() - NOVEL_RETR_MAX_CHAPTERS..].to_vec();
    }
    let old = _novel_retr_load(name);
    let mut old_by: HashMap<i64, Value> = HashMap::new();
    if let Some(arr) = old.get("chapters").and_then(Value::as_array) {
        for x in arr {
            if !x.is_object() {
                continue;
            }
            let no = py_int(x.get("no"));
            if no != 0 {
                old_by.insert(no, x.clone());
            }
        }
    }
    let mut out: Vec<Value> = Vec::new();
    let mut changed = false;
    let mut failed = 0usize;
    for p in &chs {
        if failed > 0 {
            break;
        }
        let no = match novel_chapter_no(p) {
            Some(n) if n != 0 => n,
            _ => continue,
        };
        let md = match std::fs::metadata(p) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let mtime = md
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let size = md.len() as i64;
        let prev = old_by.get(&no).cloned();
        if let Some(prev) = prev.as_ref() {
            let pm = py_int(prev.get("mtime"));
            let ps = py_int(prev.get("size"));
            let has_parts = prev.get("parts").map(py_truthy).unwrap_or(false);
            if pm == mtime && ps == size && has_parts {
                out.push(prev.clone());
                continue;
            }
        }
        let mut parts: Vec<Value> = Vec::new();
        for txt in _novel_retr_chunks(&_read(p), NOVEL_RETR_CHUNK) {
            match style_embed(&txt) {
                Some(vec) => parts.push(json!({"text": txt, "vec": vec})),
                None => {
                    failed += 1;
                    break;
                }
            }
        }
        if failed > 0 || parts.is_empty() {
            if let Some(prev) = prev.as_ref() {
                if prev.get("parts").map(py_truthy).unwrap_or(false) {
                    out.push(prev.clone()); // 这一趟编不出来，先拿旧的顶住，下次再编
                }
            }
            continue;
        }
        out.push(json!({"no": no, "mtime": mtime, "size": size, "parts": parts}));
        changed = true;
    }
    let mut out_sorted = out.clone();
    out_sorted.sort_by_key(|x| py_int(x.get("no")));
    let out_nos: Vec<i64> = out.iter().map(|x| py_int(x.get("no"))).collect();
    let mut old_nos: Vec<i64> = old
        .get("chapters")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|x| py_int(x.get("no"))).collect())
        .unwrap_or_default();
    old_nos.sort();
    // 章被删/被移出窗口就跟着清掉，索引不背上已不存在的正文
    if failed == 0 && (changed || out_nos != old_nos) {
        let _ = _novel_retr_save(name, &json!({"v": 1, "chapters": out_sorted}));
    }
    if let Some(rep) = report {
        rep.push(format!(
            "索引 {} 章{}",
            out.len(),
            if failed > 0 {
                format!("（新编 {} 段失败）", failed)
            } else {
                String::new()
            }
        ));
    }
    json!({"v": 1, "chapters": out_sorted})
}

// ---------------------------------------------------------------- 8911

/// 旧版 `novel_retrieve_block`：给第 n 章的写前提示词召回旧章片段。
/// 返回 (提示词块, 一句话报告)。只取 n-2 章以前的段落；每章最多进一段。
pub fn novel_retrieve_block(
    name: &str,
    n: i64,
    query: &str,
    report: Option<&mut Vec<String>>,
) -> (String, String) {
    let mut report = report;
    let n = if n < 0 { 0 } else { n };
    if !_novel_retr_on() {
        return (String::new(), "跨章检索已关闭".to_string());
    }
    if n <= 2 || query.trim().is_empty() {
        return (
            String::new(),
            if n <= 2 {
                "没有可检索的旧章".to_string()
            } else {
                "没有检索词".to_string()
            },
        );
    }
    let idx = novel_retrieve_index(name, report.as_mut().map(|x| &mut **x));
    if idx.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return (String::new(), "编码服务没起或没有章节".to_string());
    }
    let mut cand: Vec<(i64, Value)> = Vec::new();
    for ch in idx
        .get("chapters")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let no = py_int(ch.get("no"));
        if no == 0 || no > n - 2 {
            continue;
        }
        for pt in ch
            .get("parts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            if pt.get("vec").map(py_truthy).unwrap_or(false) {
                cand.push((no, pt));
            }
        }
    }
    if cand.is_empty() {
        return (String::new(), "旧章里没有可检索的段落".to_string());
    }
    let qv = match style_embed(query) {
        Some(v) => v,
        None => return (String::new(), "编码服务没起（查询没编成向量）".to_string()),
    };
    let mut scored: Vec<(f64, i64, String)> = Vec::new();
    for (no, pt) in &cand {
        let vec = as_vec_f32(pt.get("vec"));
        if let Some(c) = _style_cos(&qv, &vec) {
            scored.push((
                c,
                *no,
                pt.get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut picked: Vec<(i64, String, f64)> = Vec::new();
    let mut seen: HashSet<i64> = HashSet::new();
    for (c, no, txt) in &scored {
        if *c < NOVEL_RETR_MIN_COS {
            break;
        }
        if seen.contains(no) || txt.trim().is_empty() {
            continue;
        }
        seen.insert(*no);
        picked.push((*no, txt.trim().to_string(), *c));
        if picked.len() >= NOVEL_RETR_TOP {
            break;
        }
    }
    if picked.is_empty() {
        let hi = scored.first().map(|x| x.0).unwrap_or(0.0);
        return (
            String::new(),
            format!(
                "没有相似度达标的旧章（最高 {:.2}，门槛 {:.2}）",
                hi, NOVEL_RETR_MIN_COS
            ),
        );
    }
    let mut body = String::new();
    let mut used = 0usize;
    for (no, txt, _c) in &picked {
        let piece = format!("第{:03}章｜{}", no, txt);
        if used + ch_len(&piece) > NOVEL_RETR_CHARS && !body.is_empty() {
            break;
        }
        if !body.is_empty() {
            body.push('\n');
        }
        body.push_str(&piece);
        used += ch_len(&piece);
    }
    let block = format!(
        "【前文相关片段】（按相似度从旧章召回，只用来对齐旧事实、旧场景和旧称呼，\
不是这一章的计划；不要照抄，不要因为召回就重复写过的情节）\n{}\n\n",
        body
    );
    let rep = format!(
        "召回 {} 段（{}，最高余弦 {:.2}）",
        picked.len(),
        picked
            .iter()
            .map(|x| format!("第{:03}章", x.0))
            .collect::<Vec<_>>()
            .join("、"),
        picked[0].2
    );
    (block, rep)
}

// ---------------------------------------------------------------- 8983

/// 旧版 `novel_style_stats`：六项文风底数 → dict（sent_len/para_len/short_para/dialog/simile/fourchar）。
pub fn novel_style_stats(text: &str) -> Value {
    let t = text;
    let ws = Regex::new(r"\s").unwrap();
    let total = ch_len(&ws.replace_all(t, ""));
    let sents: Vec<String> = novel_sent_split(t)
        .iter()
        .map(|x| ws.replace_all(x, "").into_owned())
        .filter(|s| !s.is_empty())
        .collect();
    let paras: Vec<String> = Regex::new(r"\n+")
        .unwrap()
        .split(t)
        .map(|x| ws.replace_all(x, "").into_owned())
        .filter(|p| !p.is_empty())
        .collect();
    let mut dchars = 0usize;
    for rx in novel_dialog_res() {
        for c in rx.captures_iter(t) {
            dchars += c.get(1).map(|m| ch_len(m.as_str())).unwrap_or(0);
        }
    }
    let nsim = novel_simile_re().find_iter(&t.replace("好像", "")).count();
    let k = total as f64 / 1000.0;
    let sent_len = if sents.is_empty() {
        0.0
    } else {
        sents.iter().map(|s| ch_len(s)).sum::<usize>() as f64 / sents.len() as f64
    };
    let para_len = if paras.is_empty() {
        0.0
    } else {
        paras.iter().map(|p| ch_len(p)).sum::<usize>() as f64 / paras.len() as f64
    };
    let short_para = if paras.is_empty() {
        0.0
    } else {
        paras.iter().filter(|p| ch_len(p) <= 30).count() as f64 / paras.len() as f64
    };
    let dialog = if total > 0 {
        dchars as f64 / total as f64
    } else {
        0.0
    };
    let simile = if k > 0.0 { nsim as f64 / k } else { 0.0 };
    let fourchar = if k > 0.0 {
        fourchar_findall(t).len() as f64 / k
    } else {
        0.0
    };
    json!({
        "sent_len": sent_len,
        "para_len": para_len,
        "short_para": short_para,
        "dialog": dialog,
        "simile": simile,
        "fourchar": fourchar
    })
}

// ---------------------------------------------------------------- 9005

/// 旧版 `novel_style_std_line`：写章提示词里那行"文风标准"：有上一章全文才有得照。
pub fn novel_style_std_line(prev_text: &str) -> String {
    if prev_text.trim().is_empty() {
        return String::new();
    }
    let st = novel_style_stats(prev_text);
    let g = |k: &str| -> f64 { st.get(k).and_then(Value::as_f64).unwrap_or(0.0) };
    format!(
        "文风标准：上面【上一章全文】是这本书文风的唯一标准——句长、段落长短、\
对白比例、用词都照它（上一章：段均 {:.0} 字、句均 {:.1} 字、对白占 {:.0}%）；\
段落按\"一个小镜头\"分：同一镜头里的人、动作和要说的话放一段，换镜头就另起一段，\
单独强调的一句独白或反应可以自成一段；段均只作参考，别按句数机械切，也别整章一句一段；\
这些数字只作参考：剧情需要长短变化时按场面来，别为凑数字切段。\
【文笔参考】只学手法；写作技能跟上一章文风冲突时，\
以上一章为准。别比上一章更文艺：比喻和四字词别多过上一章。\n",
        g("para_len"),
        g("sent_len"),
        g("dialog") * 100.0
    )
}

// ---------------------------------------------------------------- 9023

/// 旧版 `novel_style_drift`：文风偏移核对：拿上一章当尺，只报偏离项 → list[str]。
pub fn novel_style_drift(prev_text: &str, new_text: &str) -> Vec<String> {
    let p = novel_style_stats(prev_text);
    let q = novel_style_stats(new_text);
    let gp = |k: &str| -> f64 { p.get(k).and_then(Value::as_f64).unwrap_or(0.0) };
    let gq = |k: &str| -> f64 { q.get(k).and_then(Value::as_f64).unwrap_or(0.0) };
    let mut out: Vec<String> = Vec::new();
    let ps = gp("sent_len");
    let qs = gq("sent_len");
    if ps > 0.0 && qs > 0.0 {
        let r = qs / ps;
        if !(0.6 <= r && r <= 1.67) {
            out.push(format!(
                "句均长 上章 {:.1} 字 → 本章 {:.1} 字（×{:.1}）",
                ps, qs, r
            ));
        }
    }
    let pd = gp("dialog");
    let qd = gq("dialog");
    let dd = (qd - pd).abs();
    let crash = pd > 0.0 && qd < 0.5 * pd;
    if dd > 0.10 || crash {
        out.push(format!(
            "对白占比 上章 {:.1}% → 本章 {:.1}%（差 {:.1} 点{}）",
            pd * 100.0,
            qd * 100.0,
            dd * 100.0,
            if crash { "，往下崩" } else { "" }
        ));
    }
    let pp = gp("para_len");
    let qp = gq("para_len");
    if pp > 0.0 && qp > 0.0 {
        let pr = qp / pp;
        if !(0.6 <= pr && pr <= 1.67) {
            out.push(format!(
                "段均字数 上章 {:.0} 字 → 本章 {:.0} 字（×{:.1}）",
                pp, qp, pr
            ));
        }
    }
    let psim = gp("simile");
    let qsim = gq("simile");
    if qsim >= 2.0 && qsim >= 2.0 * psim {
        out.push(format!(
            "比喻词 上章 {:.1}/千字 → 本章 {:.1}/千字（过了 2/千字这道线）",
            psim, qsim
        ));
    }
    let pfc = gp("fourchar");
    let qfc = gq("fourchar");
    if qfc >= 3.0 && qfc >= 2.0 * pfc {
        // 这条正则数的是「孤立的四字段」，不是成语；笼统报成「在堆四字词」就是谎报，
        // 所以把两者分开说。栏名仍叫「四字词」。
        let fc = fourchar_findall(new_text);
        let mut cnt: HashMap<String, usize> = HashMap::new();
        for w in &fc {
            *cnt.entry(w.clone()).or_insert(0) += 1;
        }
        let rep: usize = cnt.values().filter(|c| **c > 1).map(|c| c - 1).sum();
        out.push(format!(
            "四字词 上章 {:.1}/千字 → 本章 {:.1}/千字（本章 {} 处、重复出现的 {} 处{}）",
            pfc,
            qfc,
            fc.len(),
            rep,
            if rep * 2 < fc.len() {
                "——不是同一批成语在反复堆，是四字短句用得多、句子碎"
            } else {
                "——同一批四字词在反复出现"
            }
        ));
    }
    let psp = gp("short_para");
    let qsp = gq("short_para");
    if (qsp - psp).abs() > 0.2 {
        out.push(format!(
            "短段占比 上章 {:.0}% → 本章 {:.0}%（差出两成）",
            psp * 100.0,
            qsp * 100.0
        ));
    }
    out
}

// ---------------------------------------------------------------- 9075 伏笔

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

/// 旧版 `difflib.SequenceMatcher(None, a, b, autojunk=False).get_matching_blocks()` 的手写版：
/// 递归找最长匹配块（不含 junk），返回 (i, j, size) 列表。
fn fs_matching_blocks(a: &[char], b: &[char]) -> Vec<(usize, usize, usize)> {
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (j, ch) in b.iter().enumerate() {
        b2j.entry(*ch).or_default().push(j);
    }
    fn find_longest(
        a: &[char],
        b: &[char],
        b2j: &HashMap<char, Vec<usize>>,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let mut besti = alo;
        let mut bestj = blo;
        let mut bestsize = 0usize;
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len: HashMap<usize, usize> = HashMap::new();
            if let Some(js) = b2j.get(&a[i]) {
                for &j in js.iter() {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let prev = if j > 0 {
                        j2len.get(&(j - 1)).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    let k = prev + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && a[besti + bestsize] == b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }
    let (la, lb) = (a.len(), b.len());
    let mut queue: Vec<(usize, usize, usize, usize)> = vec![(0, la, 0, lb)];
    let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = find_longest(a, b, &b2j, alo, ahi, blo, bhi);
        if k > 0 {
            blocks.push((i, j, k));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    blocks.sort();
    let mut non_adjacent: Vec<(usize, usize, usize)> = Vec::new();
    let (mut i1, mut j1, mut k1) = (0usize, 0usize, 0usize);
    for (i2, j2, k2) in blocks {
        if i1 + k1 == i2 && j1 + k1 == j2 {
            k1 += k2;
        } else {
            if k1 > 0 {
                non_adjacent.push((i1, j1, k1));
            }
            i1 = i2;
            j1 = j2;
            k1 = k2;
        }
    }
    if k1 > 0 {
        non_adjacent.push((i1, j1, k1));
    }
    non_adjacent
}

/// 旧版 `_fs_ev_ok`：证据句核对。去标点后八成以上的字能按原顺序在正文里连着找到
/// （每段 ≥4 字）、最长一段 ≥8 字才算；整句编出来的过不了。
pub fn _fs_ev_ok(ev_norm: &str, body_norm: &str) -> bool {
    let ev: Vec<char> = ev_norm.chars().collect();
    let body: Vec<char> = body_norm.chars().collect();
    if ev.len() < 8 || body.is_empty() {
        return false;
    }
    let blocks: Vec<usize> = fs_matching_blocks(&ev, &body)
        .into_iter()
        .map(|(_, _, k)| k)
        .filter(|k| *k >= 4)
        .collect();
    if blocks.is_empty() {
        return false;
    }
    let sum: usize = blocks.iter().sum();
    let maxb = blocks.iter().copied().max().unwrap_or(0);
    sum as f64 >= 0.8 * ev.len() as f64 && maxb >= 8
}

// ---------------------------------------------------------------- 9088

/// 旧版 `str(v)`（复核回包里的值可能不是字符串）。
fn py_str_value(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => (if *b { "True" } else { "False" }).to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// 旧版 `_fs_verdicts`：复核回包解析：{"1":"有","2":"没有"} → {"1": True, "2": False}。
pub fn _fs_verdicts(question: &str, keys: &[&str], yes: &str, no: &str) -> HashMap<String, bool> {
    let mut out: HashMap<String, bool> = HashMap::new();
    let r = match chat_auto(question, "你是伏笔复核员。只输出 JSON。", 1024, 0.0) {
        Ok(r) => r,
        Err(_) => return out,
    };
    let txt = r.text.trim().to_string();
    let data: Value = match brace_json(&txt) {
        Some(m) => match serde_json::from_str::<Value>(&m) {
            Ok(v) => v,
            Err(_) => return out,
        },
        None => json!({}),
    };
    if !data.is_object() {
        return out;
    }
    for k in keys {
        let raw = match data.get(*k) {
            None => String::new(),
            Some(Value::Null) => "None".to_string(),
            Some(v) => py_str_value(v),
        };
        let v = _style_norm(&raw);
        if v.starts_with(no) {
            out.insert(k.to_string(), false);
        } else if v.starts_with(yes) {
            out.insert(k.to_string(), true);
        }
    }
    out
}

// ---------------------------------------------------------------- 9110

/// 旧版 `_fs_names`：报告里点名用：去掉行首标记取前 width 字，超过 most 条写"等"。
pub fn _fs_names(lines: &[String], idxs: &[usize], width: usize, most: usize) -> String {
    let strip_re =
        Regex::new(r"^\[(?:未回收|已回收)\]\s*(?:第\s*\d+\s*章\s*(?:埋\s*[：:]?|[：:])?\s*)?")
            .unwrap();
    let mut out: Vec<String> = Vec::new();
    for i in idxs.iter().take(most) {
        let s = lines.get(*i).map(|x| x.as_str()).unwrap_or("");
        let cleaned = strip_re.replace(s, "");
        let cleaned = cleaned.trim();
        out.push(cleaned.chars().take(width).collect());
    }
    if out.is_empty() {
        return String::new();
    }
    format!(
        "（{}{}）",
        out.join("、"),
        if idxs.len() > most { " 等" } else { "" }
    )
}

// ---------------------------------------------------------------- 9121

/// 旧版 `novel_foreshadow_update`：写完一章核伏笔清单（回收＋新埋，两道闸）。→ 一行说明
pub fn novel_foreshadow_update(
    name: &str,
    n: i64,
    body: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> String {
    let d = _novel_dir(name);
    let p = d.join("伏笔清单.md");
    if !p.is_file() {
        return "伏笔：这本书没有伏笔清单，没更新".to_string();
    }
    let old = _read(&p);
    let mut meta = novel_meta(name);
    let sha = sha1_hex8(old.as_bytes());
    let hand = old.contains(FORESHADOW_MARK)
        || meta
            .get("foreshadow_sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            != sha;
    let mut lines: Vec<String> = old.split('\n').map(|s| s.to_string()).collect();
    // 只认行首的 [未回收]：手改标记行里也有"[未回收]"四个字，不能把它当成一条伏笔
    let open_idx: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, ln)| ln.starts_with("[未回收]"))
        .map(|(i, _)| i)
        .collect();
    if open_idx.is_empty() {
        _fs_mark_done(name, n);
        return "伏笔：清单里没有未回收的，没更新".to_string();
    }
    let lst = open_idx
        .iter()
        .enumerate()
        .map(|(k, &i)| format!("第{}条｜{}", k + 1, lines[i].trim()))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "下面是一本小说的伏笔清单（只列了还没回收的，条号在最前）和刚写完的第 {} 章正文。\n\
做两件事（第一件宁缺勿滥；第二件宁可多列，后面还有一道复核）：\n\
一、这一章把哪几条伏笔**回收**了。「回收」判全跨度：线索在任何已写章（含埋它的当章）被揭晓／兑现／解决、到这一章结尾已经收口就算收，当章了结的也按回收标收章；\
只是又提了一遍、有人答应以后再做、还没兑现的**不算**。每条必须从正文里逐字抄 12～40 字\
当证据（只抄连着的一句，不要把两处拼起来），程序会核对；拿不准就不列。\n\
二、这一章**新埋**了哪些伏笔——这一章正文里真埋下、后文有明确兑现或揭晓安排的未决悬念：没揭开的谜（不知道是谁、\
在哪、为什么）、说好以后要做的约定、关键信物、身份秘密。\
威胁、逼迫、条件式狠话，当场景内生效并了结的（对方当场就范、条件当场解决）不算伏笔，只有明确挂到后文、至今没兑现的约定才算；\
只为解释当前剧情/设定/背景、没有未决悬念的解释性提及不算；情绪宣泄、普通事件场景都不算；\
只存在于章节计划、续写蓝图而正文还没出现的安排不列（归章节计划模块）；本章埋下本章就了结的（当章自埋自收）也不列。最多 3 条，每条不超过 40 字，\
每条从正文里逐字抄一句埋它的原句当证据。跟上面已有的伏笔明显是同一件事的不要列。\n\
只输出 JSON：{{\"recycled\":[{{\"no\":条号,\"evidence\":\"正文原句\"}}],\
\"new\":[{{\"text\":\"新埋的伏笔\",\"evidence\":\"埋它的正文原句\"}}]}}\n\n\
{}【未回收的伏笔】\n{}\n\n【第 {} 章正文】\n{}",
        n,
        novel_requirements_ref_block(name),
        lst,
        n,
        body
    );
    progress("正在核伏笔清单（这一章回收了哪几条）…", 0.92);
    let r = match chat_auto(&prompt, "你是伏笔核对员。只输出 JSON。", 4096, 0.2) {
        Ok(r) => r,
        Err(e) => return format!("伏笔：核对模型调用失败（{}），没更新", e),
    };
    let txt = r.text.trim().to_string();
    let data: Value = match brace_json(&txt) {
        Some(m) => serde_json::from_str::<Value>(&m).unwrap_or_else(|_| json!({})),
        None => json!({}),
    };
    let data = if data.is_object() { data } else { json!({}) };
    let body_norm = _style_norm(body);
    // 一、回收：条号有效＋证据在正文里对得上，才拿去让模型复核"到结尾真兑现了吗"
    let mut ev_info: HashMap<i64, (bool, String)> = HashMap::new();
    let mut ev_order: Vec<i64> = Vec::new();
    for it in data
        .get("recycled")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        if !it.is_object() {
            continue;
        }
        let no = match it.get("no") {
            Some(Value::Number(x)) => x.as_f64().map(|f| f as i64),
            Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
            _ => None,
        };
        let Some(no) = no else { continue };
        if !(no >= 1 && no <= open_idx.len() as i64) {
            continue;
        }
        if ev_info.contains_key(&no) {
            continue;
        }
        let ev = it
            .get("evidence")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        ev_info.insert(
            no,
            (_fs_ev_ok(&_style_norm(&ev), &body_norm), first_n(&ev, 60)),
        );
        ev_order.push(no);
    }
    let cand: Vec<i64> = ev_order
        .iter()
        .copied()
        .filter(|no| ev_info[no].0)
        .collect();
    let bad: Vec<i64> = ev_order
        .iter()
        .copied()
        .filter(|no| !ev_info[no].0)
        .collect();
    // 二、新埋：文案 ≤40 字、不跟清单重复、附了正文里对得上的原句
    let mut new_entries: Vec<(String, String)> = Vec::new();
    let mut new_noev = 0usize;
    let ws_re = Regex::new(r"\s+").unwrap();
    let new_arr = data
        .get("new")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for it in new_arr.iter().take(8) {
        let (x_raw, ev_raw): (String, String) = if it.is_object() {
            (
                it.get("text")
                    .filter(|v| py_truthy(v))
                    .map(py_str_value)
                    .unwrap_or_default(),
                it.get("evidence")
                    .filter(|v| py_truthy(v))
                    .map(py_str_value)
                    .unwrap_or_default(),
            )
        } else {
            (
                if py_truthy(it) {
                    py_str_value(it)
                } else {
                    String::new()
                },
                String::new(),
            )
        };
        let x: String = ws_re
            .replace_all(&x_raw, " ")
            .trim()
            .chars()
            .take(40)
            .collect();
        if x.is_empty() || old.contains(&x) || new_entries.iter().any(|y| y.0 == x) {
            continue;
        }
        if !_fs_ev_ok(&_style_norm(&ev_raw), &body_norm) {
            new_noev += 1;
            continue;
        }
        new_entries.push((x, first_n(&ev_raw, 60)));
        if new_entries.len() >= 3 {
            break;
        }
    }
    // 三、复核，一条一问（正文放最前，同一章多次问，前面那段是共用的）
    let mut recycled: Vec<i64> = Vec::new();
    let mut unconf: Vec<i64> = Vec::new();
    if !cand.is_empty() {
        progress(
            &format!("正在核伏笔清单（复核回收 {} 条）…", cand.len()),
            0.92,
        );
    }
    let open_strip_re = Regex::new(r"^\[未回收\]\s*").unwrap();
    for (idx0, &no) in cand.iter().enumerate() {
        let k = idx0 + 1;
        let ev_txt = ev_info.get(&no).map(|x| x.1.clone()).unwrap_or_default();
        let li = open_idx[(no - 1) as usize];
        let line_txt = open_strip_re.replace(&lines[li], "").trim().to_string();
        let question = format!(
            "【第 {} 章正文】\n{}\n\n【伏笔复核·回收】（第 {} 条，共 {} 条）\n\
【要核的伏笔】\n1｜{}｜第一遍引的证据句：{}\n\n\
第一遍认为这条伏笔被这一章回收了。请读完整章再判断：这条伏笔悬着的事，\
到这一章结尾有没有结果或答案？\n\
「有」＝这一章把它兑现、揭晓或解决了：东西交到了、事办成了、谜底或答案（谁做的／在哪里／是什么）交代了。\n\
「没有」＝还悬着：只是又提了一遍、有人答应以后再做、到结尾还没发生。\n\
证据句只是帮你定位，判断以整章正文为准。\n\
只输出一个 JSON 对象，形如 {{\"1\":\"…\"}}，把 … 换成 有 或 没有",
            n,
            body,
            k,
            cand.len(),
            line_txt,
            ev_txt
        );
        let v = _fs_verdicts(&question, &["1"], "有", "没有");
        if v.get("1") != Some(&true) {
            unconf.push(no);
            continue;
        }
        // 连后面的空格一起换，格式定死：[已回收] 第N章：文案（不留双空格）
        let repl = format!("[已回收] 第{}章：", n);
        if lines[li].contains("[未回收] ") {
            lines[li] = lines[li].replacen("[未回收] ", &repl, 1);
        } else {
            lines[li] = lines[li].replacen("[未回收]", &repl, 1);
        }
        recycled.push(no);
    }
    let mut new_ok: Vec<String> = new_entries.iter().map(|x| x.0.clone()).collect();
    let mut new_rej: Vec<String> = Vec::new();
    if !new_entries.is_empty() && !hand {
        progress(
            &format!("正在核伏笔清单（复核新埋 {} 条）…", new_entries.len()),
            0.93,
        );
        let lst_o = open_idx
            .iter()
            .enumerate()
            .map(|(k, &i)| format!("{}. {}", k + 1, open_strip_re.replace(&lines[i], "").trim()))
            .collect::<Vec<_>>()
            .join("\n");
        new_ok = Vec::new();
        for (idx0, (x, ev)) in new_entries.iter().enumerate() {
            let k = idx0 + 1;
            let question = format!(
                "【第 {} 章正文】\n{}\n\n【伏笔复核·新埋】（第 {} 条，共 {} 条）\n\
【清单里还没回收的伏笔】\n{}\n\n【这一章新埋的候选】\na｜{}｜埋它的原句：{}\n\n\
第一遍认为这是这一章新埋下的伏笔。请读完整章再判断：它是不是这一章刻意埋下、\
后文有明确兑现或揭晓安排的伏笔（悬念：没揭开的谜、不知道是谁／在哪／为什么；约定：说好以后要做的事；关键信物；身份秘密）？\n\
「是」＝这一章新埋的、后文有明确兑现或揭晓安排；「不是」＝跟上面已有的某一条是同一件事，或者只是一笔带过没有后续安排、情绪宣泄或条件式狠话（条件后文没触发也没兑现安排）、普通事件、场景描写。\n\
只输出一个 JSON 对象，形如 {{\"a\":\"…\"}}，把 … 换成 是 或 不是",
                n,
                body,
                k,
                new_entries.len(),
                lst_o,
                x,
                ev
            );
            let v = _fs_verdicts(&question, &["a"], "是", "不是");
            if v.get("a") == Some(&true) {
                new_ok.push(x.clone());
            } else {
                new_rej.push(x.clone());
            }
        }
    }
    let mut dropped = 0usize;
    let mut drop_names = String::new();
    if !new_ok.is_empty() && hand {
        // 手改版不加新伏笔，可模型想加什么得让他看见，想留他自己加
        let idxs: Vec<usize> = (0..new_ok.len()).collect();
        let dn = _fs_names(&new_ok, &idxs, 10, 2);
        dropped = new_ok.len();
        drop_names = if dn.is_empty() {
            String::new()
        } else {
            let n_keep = dn.chars().count().saturating_sub(2);
            dn.chars().skip(1).take(n_keep).collect()
        };
        new_ok = Vec::new();
    }
    for x in &new_ok {
        lines.push(format!("[未回收] 第{}章 埋：{}", n, x));
    }
    let at =
        |nos: &[i64]| -> Vec<usize> { nos.iter().map(|&i| open_idx[(i - 1) as usize]).collect() };
    let mut note = format!(
        "伏笔：回收 {} 条{}",
        recycled.len(),
        _fs_names(&lines, &at(&recycled), 10, 2)
    );
    if !new_ok.is_empty() || dropped > 0 {
        note += &format!(
            "／新埋 {} 条{}",
            new_ok.len() + dropped,
            if dropped > 0 && !drop_names.is_empty() {
                format!("（手改版只改标记，没加：{}）", drop_names)
            } else if dropped > 0 {
                "（手改版只改标记，没加）".to_string()
            } else {
                String::new()
            }
        );
    }
    if !bad.is_empty() {
        note += &format!(
            "／证据不够没改 {} 条{}",
            bad.len(),
            _fs_names(&lines, &at(&bad), 10, 2)
        );
    }
    if !unconf.is_empty() {
        note += &format!(
            "／复核没过 {} 条{}",
            unconf.len(),
            _fs_names(&lines, &at(&unconf), 10, 2)
        );
    }
    if new_noev > 0 {
        note += &format!("／新埋没引到原句丢弃 {} 条", new_noev);
    }
    if !new_rej.is_empty() {
        let idxs: Vec<usize> = (0..new_rej.len()).collect();
        note += &format!(
            "／新埋候选没过复核 {} 条{}",
            new_rej.len(),
            _fs_names(&new_rej, &idxs, 10, 2)
        );
    }
    if recycled.len() + new_ok.len() + dropped + bad.len() + unconf.len() + new_noev + new_rej.len()
        == 0
    {
        note += "（这章没回收，也没新埋）";
    }
    if hand && !old.contains(FORESHADOW_MARK) {
        // 标记行插在标题下面：他一打开文件就能看到这张表是手改版
        let k = if !lines.is_empty() && lines[0].starts_with('#') {
            1
        } else {
            0
        };
        lines.insert(k, FORESHADOW_MARK.to_string());
        lines.insert(k, String::new());
        note += "；已打上手改版标记";
    }
    let mut new_txt = lines.join("\n");
    if !new_txt.ends_with('\n') {
        new_txt.push('\n'); // 导入写出来的清单末尾带换行；不补的话下次手写追加会粘到最后一行上
    }
    if new_txt != old {
        let _ = _write(&PathBuf::from(format!("{}.bak", p.to_string_lossy())), &old);
        let _ = _write(&p, &new_txt);
        // 指纹恒等于 sha1(_read(文件))：_read 会 strip 首尾空白，按写入前的文本算会对不上
        meta["foreshadow_sha"] = json!(sha1_hex8(_read(&p).as_bytes()));
        let _ = _novel_save_meta(name, &meta);
    }
    // CHG-028 G2 挂载②：应用完回收/新埋后再跑一次状态复核（章摘要＋新章正文追加行，兜全跨度漏标）。
    let rc = foreshadow_recheck(name, Some((n, body)), progress);
    if !rc.is_empty() {
        note += &format!("；{}", rc);
    }
    _fs_mark_done(name, n);
    act_log("小说工坊", &format!("伏笔（第 {} 章）：{}", n, note));
    note
}

// ---------------------------------------------------------------- 9288

/// CHG-019：伏笔单一来源——存量书一次性迁移：备份后移除 其他.md/故事线.md 的旧「在跑的线索」节。
/// 伏笔只认伏笔清单.md；不动清单与前情摘要，旧线索不自动并回清单（漏的靠补核/手加）。
pub fn novel_foreshadow_single_source(name: &str) -> String {
    let mut meta = novel_meta(name);
    if meta
        .get("foreshadow_single_source")
        .and_then(|v| v.as_i64())
        == Some(1)
    {
        return String::new();
    }
    let d = _novel_dir(name);
    let mut moved: Vec<&str> = Vec::new();
    for f in ["其他.md", "故事线.md"] {
        let p = d.join(f);
        let txt = _read(&p);
        if plot_section(&txt, "在跑的线索").is_empty() {
            continue;
        }
        let _ = _write(&PathBuf::from(format!("{}.bak", p.to_string_lossy())), &txt);
        let _ = _write(&p, &plot_no_leads(&txt));
        moved.push(f);
    }
    meta["foreshadow_single_source"] = json!(1);
    let _ = _novel_save_meta(name, &meta);
    if moved.is_empty() {
        return String::new();
    }
    let note = format!(
        "伏笔单一来源：{} 的旧线索节已备份后移除，伏笔只认伏笔清单.md",
        moved.join("、")
    );
    act_log("小说工坊", &note);
    note
}

/// 旧版 `novel_foreshadow_backfill`：补核伏笔：把第 lo～hi 章逐章过一遍 `novel_foreshadow_update`。
/// → (是否核到了范围里的最后一章, 多行说明：第一行是合计，后面每章一行)
pub fn novel_foreshadow_backfill(
    name: &str,
    lo: &str,
    hi: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.join("伏笔清单.md").is_file() {
        return (
            false,
            format!(
                "《{}》没有伏笔清单，没什么可补核的：导入或「让模型重读全书」之后才有",
                name
            ),
        );
    }
    let mut rows: Vec<(i64, PathBuf)> = novel_chapters(name)
        .iter()
        .filter_map(|p| {
            let no = novel_chapter_no(p).unwrap_or(0);
            if no != 0 { Some((no, p.clone())) } else { None }
        })
        .collect();
    rows.sort_by_key(|x| x.0);
    if rows.is_empty() {
        return (false, format!("《{}》还没有章节，没什么可补核的", name));
    }
    let last = rows.last().map(|x| x.0).unwrap_or(0);
    let (lo_i, hi_i) = match (lo.trim().parse::<i64>(), hi.trim().parse::<i64>()) {
        (Ok(a), Ok(b)) => (a, b),
        _ => return (false, format!("范围要填章号：第 {}～{} 章看不懂", lo, hi)),
    };
    let (lo_ask, hi_ask) = (lo_i, hi_i);
    let lo = lo_i.max(1);
    let hi = hi_i.min(last);
    if lo > hi {
        return (
            false,
            format!(
                "《{}》写到第 {} 章，没有第 {}～{} 章可核",
                name, last, lo_ask, hi_ask
            ),
        );
    }
    rows.retain(|(no, _)| *no >= lo && *no <= hi);
    let mut notes: Vec<String> = Vec::new();
    let mut done = 0i64;
    let mut ran = 0usize;
    {
        let _lock = match novel_book_lock(name, false) {
            Ok(g) => g,
            Err(_) => return (false, novel_lock_msg(name)),
        };
        for (idx0, (no, p)) in rows.iter().enumerate() {
            let i = idx0 + 1;
            if stop() {
                break;
            }
            ran = i;
            progress(
                &format!("正在核第 {} 章的伏笔（{}／{}）…", no, i, rows.len()),
                0.05 + 0.9 * (i as f64 - 1.0) / rows.len().max(1) as f64,
            );
            let body = _read(p);
            if body.trim().is_empty() {
                notes.push(format!("第 {} 章：正文是空的，跳过", no));
                continue;
            }
            notes.push(format!(
                "第 {} 章：{}",
                no,
                novel_foreshadow_update(name, *no, &body, progress)
            ));
            done = *no;
        }
    }
    let first_no = rows.first().map(|x| x.0).unwrap_or(lo);
    let last_no = rows.last().map(|x| x.0).unwrap_or(hi);
    let ok = ran == rows.len();
    let head = if ok {
        format!(
            "伏笔补核完成：第 {}～{} 章，共 {} 章",
            first_no,
            last_no,
            rows.len()
        )
    } else {
        format!(
            "伏笔补核被中断：{}（范围第 {}～{} 章，核了 {} 章）",
            if done == 0 {
                "一章都没核".to_string()
            } else {
                format!("核到第 {} 章", done)
            },
            first_no,
            last_no,
            ran
        )
    };
    (ok, format!("{}\n{}", head, notes.join("\n")))
}

// ---------------------------------------------------------------- 9339

/// 旧版 `_fs_mark_done`：记下伏笔核到第几章了（补核的范围默认从它往后起）。
pub fn _fs_mark_done(name: &str, n: i64) {
    let mut meta = novel_meta(name);
    let cur = py_int(meta.get("foreshadow_done"));
    if cur < n {
        meta["foreshadow_done"] = json!(n);
        let _ = _novel_save_meta(name, &meta);
    }
}

// ---------------------------------------------------------------- 9347

/// 旧版 `_novel_open_threads`：伏笔清单.md 里挑出[未回收]的行（按行首标记挑，不按位置）。
pub fn _novel_open_threads(d: &Path, max_chars: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    for ln in _read(&d.join("伏笔清单.md")).split('\n') {
        let t = ln
            .trim()
            .trim_start_matches(|c: char| matches!(c, '-' | '*' | '·' | '、' | ' '))
            .trim()
            .to_string();
        if t.starts_with("[未回收]") {
            out.push(t);
        }
    }
    let txt = out.join("\n");
    first_n(&txt, max_chars)
}

#[cfg(test)]
mod chg019_tests {
    use super::*;

    /// CHG-019 源码守卫：伏笔判定口径收紧——四提示词入口统一口径，「威胁」类条目删除。
    /// 断言字面量用 split 拼接构造，防守卫测试自身污染计数。
    #[test]
    fn chg019_src_guard_口径() {
        let n09 = include_str!("./n09.rs");
        let kw = ["条件式", "狠话"].concat();
        assert!(
            n09.matches(&kw).count() >= 2,
            "n09 新埋判词与复核判词必须都含口径排除句"
        );
        let t1 = ["、威胁", "、"].concat();
        let t2 = ["；威胁", "；"].concat();
        assert!(
            !n09.contains(&t1) && !n09.contains(&t2),
            "n09 判词不得残留「威胁」类条目"
        );
        let ex = include_str!("./n08/novel_extract_prompt.rs");
        assert!(ex.contains(&kw), "逐章提料必须含口径排除句");
        // CHG-022：伏笔清单提示词已外置为默认模板（novel_ledger_cards.rs 改走 prompts::render），
        // 口径字面守卫随之指向出厂模板文件，判定口径本身逐字未动。
        let lc = include_str!("./../prompt_defaults/foreshadow_ledger.md");
        assert!(
            lc.contains(&["拿不准的保持[未回收]", ""].concat()),
            "素材整理模板必须含拿不准口径"
        );
        assert!(
            !lc.contains(&["只有素材里真写了「收=」的才这么标", ""].concat()),
            "旧「只有收=才标」字面必须删除"
        );
    }

    /// CHG-019 源码守卫：伏笔第二本账（在跑的线索）生成与维护链路已拆。
    #[test]
    fn chg019_src_guard_单一来源() {
        let ck = include_str!("./n18/memory_ckpt.rs");
        assert!(
            ck.contains(&["只输出下面", "四节"].concat()),
            "故事线提示词只剩四节"
        );
        assert!(
            !ck.contains(&["一章最多标 ", "2 条"].concat()),
            "线索回收上限说明必须删除"
        );
        let pfm = include_str!("./n18/plot_fact_merge.rs");
        assert!(
            !pfm.contains(&["leads_merge", "("].concat()),
            "plot_build 不得再调线索合并"
        );
        assert!(
            !pfm.contains(&["在跑的线索：", "\\n{}"].concat()),
            "其他.md 不得再拼线索节"
        );
        let n01 = include_str!("./n01.rs");
        assert!(n01.contains(&["三个", "小标题"].concat()));
        assert!(!n01.contains(&["回收了的也要留着标清楚", ""].concat()));
        let nc = include_str!("./n06/novel_create.rs");
        assert!(nc.contains(&["不要单列", "线索"].concat()));
        let ps = include_str!("./n06/plan_state.rs");
        assert!(!ps.contains(&["保留未回收", "线索"].concat()));
    }

    /// CHG-019 源码守卫：前情摘要三处不再要求罗列伏笔。
    #[test]
    fn chg019_src_guard_摘要不罗列伏笔() {
        let mp = include_str!("./n06/novel_memory_prompt.rs");
        assert!(!mp.contains(&["保留所有没揭晓的伏笔", ""].concat()));
        let ck = include_str!("./n18/memory_ckpt.rs");
        assert!(!ck.contains(&["保留所有还没揭晓的伏笔", ""].concat()));
        let ps = include_str!("./n06/plan_state.rs");
        assert!(!ps.contains(&["未解决", "线索"].concat()));
    }

    /// CHG-019 源码守卫：伏笔清单主链路只新增与更新，禁止删除/翻回类操作回归。
    #[test]
    fn chg019_src_guard_清单只增改不删() {
        let n09 = include_str!("./n09.rs");
        let st = n09
            .find(&["pub fn novel_foreshadow", "_update("].concat())
            .expect("主链路函数必须在");
        let en = st
            + 10
            + n09[st + 10..]
                .find("pub fn ")
                .expect("下一个 pub fn 边界必须在");
        let region = &n09[st..en];
        assert!(
            region.contains(r#"starts_with("[未回收]")"#),
            "主链路必须只认行首未回收标记"
        );
        assert!(
            region.contains(&["lines.pu", "sh("].concat()),
            "新埋必须走追加"
        );
        for banned in [
            &["lines.reta", "in"].concat(),
            &["lines.remo", "ve"].concat(),
            &["lines.dra", "in"].concat(),
            &["lines.trun", "cate"].concat(),
        ] {
            assert!(
                !region.contains(banned),
                "主链路区域不得出现删行类操作：{banned}"
            );
        }
    }

    fn chg019_env_at(root: &std::path::Path) {
        crate::novel::set_env(crate::novel::Env {
            home: root.to_path_buf(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port: 0,
            model: "假模型".to_string(),
            ctx: 8192,
        });
    }

    /// CHG-019 行为测试：存量书迁移——备份后删旧线索节、其余节原样、flag 幂等。
    #[test]
    fn chg019_迁移备份删节幂等() {
        let tag = format!("{:?}", std::thread::current().id())
            .replace('(', "-")
            .replace(')', "-");
        let root = std::env::temp_dir().join(format!("sb-chg019-{}", tag));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("小说/测试书甲")).unwrap();
        std::fs::create_dir_all(root.join("小说/测试书乙")).unwrap();
        std::fs::create_dir_all(root.join("文笔库")).unwrap();
        chg019_env_at(&root);
        let d = root.join("小说/测试书甲");
        let other = "在跑的线索：\n[未回收] 物品甲的下落（第1章埋）\n\
下一章接点：人物甲握着信物推门进屋\n物品与资源：\n人物甲｜物品甲｜持有（第1章）\n\
时间线：\n第1章｜夜｜人物甲进屋\n其他：\n- 测试书甲的称呼习惯\n";
        let story = "主线：人物甲查明物品甲来历。\n已发生：\n第1章：人物甲进屋 → 发现物品甲不见了\n\
在跑的线索：\n[未回收] 物品甲的下落（第1章埋）\n";
        std::fs::write(d.join("其他.md"), other).unwrap();
        std::fs::write(d.join("故事线.md"), story).unwrap();
        let note = novel_foreshadow_single_source("测试书甲");
        assert!(
            note.contains("其他.md") && note.contains("故事线.md"),
            "{note}"
        );
        let got_other = std::fs::read_to_string(d.join("其他.md")).unwrap();
        assert!(!got_other.contains("在跑的线索") && !got_other.contains("[未回收]"));
        assert!(got_other.contains("下一章接点：人物甲握着信物推门进屋"));
        assert!(got_other.contains("人物甲｜物品甲｜持有（第1章）"));
        assert!(got_other.contains("- 测试书甲的称呼习惯"));
        let got_story = std::fs::read_to_string(d.join("故事线.md")).unwrap();
        assert!(!got_story.contains("在跑的线索"));
        assert!(got_story.contains("主线：人物甲查明物品甲来历。"));
        assert!(got_story.contains("第1章：人物甲进屋 → 发现物品甲不见了"));
        // _read 会 strip 首尾空白：.bak 存的是 _read 口径的原文（去尾换行）
        assert_eq!(
            std::fs::read_to_string(d.join("其他.md.bak")).unwrap(),
            other.trim()
        );
        assert_eq!(
            std::fs::read_to_string(d.join("故事线.md.bak")).unwrap(),
            story.trim()
        );
        assert_eq!(
            novel_meta("测试书甲")
                .get("foreshadow_single_source")
                .and_then(Value::as_i64),
            Some(1)
        );
        // 第二次调用：flag 守卫，返回空、零文件写
        let note2 = novel_foreshadow_single_source("测试书甲");
        assert!(note2.is_empty());
        assert_eq!(
            std::fs::read_to_string(d.join("其他.md")).unwrap(),
            got_other
        );
        // 无线节的书：不产生 .bak，flag 照置
        let d2 = root.join("小说/测试书乙");
        std::fs::write(
            d2.join("其他.md"),
            "下一章接点：人物甲出门\n其他：\n- 只有杂项\n",
        )
        .unwrap();
        let note3 = novel_foreshadow_single_source("测试书乙");
        assert!(note3.is_empty());
        assert!(!d2.join("其他.md.bak").exists());
        assert_eq!(
            novel_meta("测试书乙")
                .get("foreshadow_single_source")
                .and_then(Value::as_i64),
            Some(1)
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
