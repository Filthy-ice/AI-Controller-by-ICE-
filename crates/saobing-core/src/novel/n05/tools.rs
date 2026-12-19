//! n05::tools
use super::*;

pub(super) fn v_i64(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|x| x as i64))
        .unwrap_or(0)
}

pub(super) fn v_str(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

pub(super) fn arr_str(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    x.as_str()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| x.to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn join_nos(nos: &[i64]) -> String {
    nos.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("、")
}

pub(super) fn lstrip_chap(s: &str) -> &str {
    s.trim_start_matches(['-', '*', '·', '、', ' '])
}

pub(super) fn row_norm(s: &str) -> String {
    s.replace('|', "｜").replace(':', "：")
}

pub(super) fn chap_no(s: &str) -> Option<i64> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)\s*章").unwrap());
    re.captures(s)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
}

/// 取 `text` 里从 `marker` 起、到 `ends` 里最早出现者（或结尾）为止的那截（旧版 `re.search(marker + '(.*?)(?=ends|\Z)', re.S)`）。
pub(super) fn cut_block(text: &str, marker: &str, ends: &[&str]) -> Option<String> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let mut cut = rest.len();
    for e in ends {
        if let Some(p) = rest.find(e) {
            if p < cut {
                cut = p;
            }
        }
    }
    Some(rest[..cut].to_string())
}

/// 中文字符切片：末尾 n 个字。

/// 中文字符切片：开头 n 个字。
pub(super) fn head_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub(super) fn dedupe_by_no(made: Vec<Value>) -> Vec<Value> {
    let mut seen: HashSet<i64> = HashSet::new();
    let mut out: Vec<Value> = Vec::new();
    for x in made {
        if seen.insert(v_i64(&x["no"])) {
            out.push(x);
        }
    }
    out
}

pub(super) fn sort_rows(mut made: Vec<Value>) -> Vec<Value> {
    made.sort_by_key(|y| v_i64(&y["no"]));
    made
}

pub(super) fn existing_line(existing: &BTreeMap<i64, Value>, no: i64) -> String {
    existing
        .get(&no)
        .map(|r| v_str(&r["line"]).to_string())
        .unwrap_or_default()
}

pub(super) fn title_norm(s: &str) -> String {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"[\s，。、；：:、“”‘’"'！？…—\-（）()]"#).unwrap());
    re.replace_all(s, "").into_owned()
}

pub(super) fn find_either(s: &str, a: &str, b: &str) -> Option<usize> {
    match (s.find(a), s.find(b)) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_enrich_blocks`。
pub(super) fn enrich_blocks(text: &str, existing: &BTreeMap<i64, Value>) -> Vec<Value> {
    let mut got: Vec<Value> = Vec::new();
    let mut got_nos: HashSet<i64> = HashSet::new();
    let re_no = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
    let re_ap_end = Regex::new(r"[｜|]\s*心情").unwrap();
    for ln in text.split('\n') {
        let s = row_norm(lstrip_chap(ln.trim()));
        let Some(m) = re_no.captures(&s) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if !existing.contains_key(&no) || got_nos.contains(&no) {
            continue;
        }
        let oldt = match novel_task_parse(&existing_line(existing, no)) {
            Some(t) => t,
            None => continue,
        };
        let old_moods = arr_str(&oldt["moods"]);
        let old_events = arr_str(&oldt["events"]);
        if old_moods.is_empty() || old_moods.len() != old_events.len() {
            continue;
        }
        let adds: Vec<String> = match find_either(&s, "新增：", "新增:") {
            Some(p) => {
                let rest = &s[p + "新增：".len()..];
                let seg = match re_ap_end.find(rest) {
                    Some(mm) => &rest[..mm.start()],
                    None => rest,
                };
                _split_numbered(seg)
            }
            None => Vec::new(),
        };
        let adds_md: Vec<String> = match find_either(&s, "心情：", "心情:") {
            Some(p) => _split_numbered(&s[p + "心情：".len()..]),
            None => Vec::new(),
        };
        if adds.is_empty()
            || adds.len() > 3
            || adds_md.len() != adds.len()
            || adds_md
                .iter()
                .any(|x| x.trim().is_empty() || x.chars().count() > NOVEL_TASK_MOOD_CHARS)
        {
            continue;
        }
        let mut ev: Vec<String> = old_events.clone();
        ev.extend(adds.clone());
        let mut md: Vec<String> = old_moods.clone();
        md.extend(adds_md.clone());
        if ev.len() > 6 {
            continue;
        }
        let ev_s = ev
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        let md_s = md
            .iter()
            .enumerate()
            .map(|(i, m0)| format!("{}.{}", i + 1, m0))
            .collect::<Vec<_>>()
            .join(" ");
        got_nos.insert(no);
        got.push(json!({"no": no, "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", no, v_str(&oldt["title"]), ev_s, md_s, v_str(&oldt["hook"]))}));
    }
    got
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_rows_of`。
#[allow(clippy::too_many_arguments)]
pub(super) fn rows_of(
    text: &str,
    allowed: &HashSet<i64>,
    existing: &BTreeMap<i64, Value>,
    keep_old: bool,
    diag: &mut Vec<String>,
    cand: &mut Vec<Value>,
) -> Vec<Value> {
    let re_no = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
    let re_mood_sep = Regex::new(r"[、，,；;／/\s]+").unwrap();
    // 模型有时把一行任务单折成好几行：只要下一行不是新的「第N章」/小标题，就接上
    let mut blocks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for raw in text.split('\n') {
        let s = raw.trim();
        if re_no.is_match(lstrip_chap(s)) {
            if !cur.is_empty() {
                blocks.push(cur.clone());
            }
            cur = s.to_string();
        } else if !cur.is_empty() && !s.is_empty() && !s.starts_with('【') {
            cur.push_str(s);
        } else if s.starts_with('【') {
            if !cur.is_empty() {
                blocks.push(cur.clone());
            }
            cur = String::new();
        }
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    let mut got: Vec<Value> = Vec::new();
    if blocks.is_empty() {
        diag.push("输出里没有以「第N章」开头的计划行".to_string());
    }
    for ln0 in &blocks {
        let ln = row_norm(lstrip_chap(ln0.trim()));
        let Some(m) = re_no.captures(&ln) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if !allowed.contains(&no) {
            continue;
        }
        let mut task = match novel_task_parse(&ln) {
            Some(t) => t,
            None => {
                diag.push(format!("第{}章：解析不出「事件/情绪/钩子」三段", no));
                continue;
            }
        };
        if arr_str(&task["events"]).is_empty() || v_str(&task["hook"]).is_empty() {
            diag.push(format!("第{}章：解析不出「事件/情绪/钩子」三段", no));
            continue;
        }
        let oldt: Option<Value> = if keep_old && existing.contains_key(&no) {
            novel_task_parse(&existing_line(existing, no))
        } else {
            None
        };
        let mut title_use = if v_str(&task["title"]).is_empty() {
            "章名".to_string()
        } else {
            v_str(&task["title"]).to_string()
        };
        let mut hook_use = v_str(&task["hook"]).to_string();
        if let Some(oldt) = &oldt {
            // 扩写：章名必须不变；钩子由程序强制沿用原值（模型爱改）；
            // 原事件允许换说法（回城→穿过荒野回到县城边缘），按二字词组覆盖 ≥35% 算保住
            if title_norm(v_str(&task["title"])) != title_norm(v_str(&oldt["title"])) {
                diag.push(format!(
                    "第{}章：章名被改了（要保留「{}」）",
                    no,
                    v_str(&oldt["title"])
                ));
                continue;
            }
            let old_ev = arr_str(&oldt["events"]);
            if arr_str(&task["events"]).len() < old_ev.len().max(3) {
                diag.push(format!(
                    "第{}章：事件比原来还少（原 {} 场）",
                    no,
                    old_ev.len()
                ));
                continue;
            }
            let mut new_grams: HashSet<String> = HashSet::new();
            for e in arr_str(&task["events"]) {
                new_grams.extend(_audit_grams(&e));
            }
            let mut old_grams: HashSet<String> = HashSet::new();
            for oe in &old_ev {
                old_grams.extend(_audit_grams(oe));
            }
            let hit = old_grams.intersection(&new_grams).count() as f64;
            if new_grams.is_empty() || hit / (old_grams.len().max(1) as f64) < 0.35 {
                diag.push(format!("第{}章：原事件被改掉了（要保留原来的事）", no));
                continue;
            }
            title_use = v_str(&oldt["title"]).to_string();
            hook_use = v_str(&oldt["hook"]).to_string();
        }
        if arr_str(&task["moods"]).is_empty() && !v_str(&task["mood"]).is_empty() {
            // 模型有时没编号，只给「情绪：慌、急、怕」；条数对得上就按顺序用
            let mood = v_str(&task["mood"]).to_string();
            let parts: Vec<String> = re_mood_sep
                .split(&mood)
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            if parts.len() == arr_str(&task["events"]).len() {
                task["moods"] = json!(parts);
            }
        }
        let evs = arr_str(&task["events"]);
        if !(3..=6).contains(&evs.len()) {
            diag.push(format!("第{}章：事件 {} 场（要 3～5 场）", no, evs.len()));
            continue;
        }
        let mds = arr_str(&task["moods"]);
        if mds.is_empty()
            || mds.len() != evs.len()
            || mds
                .iter()
                .any(|x| x.trim().is_empty() || x.chars().count() > NOVEL_TASK_MOOD_CHARS)
        {
            if (3..=6).contains(&evs.len()) {
                cand.push(json!({"no": no, "title": title_use, "hook": hook_use, "events": evs}));
            }
            diag.push(format!(
                "第{}章：情绪条数和事件对不上（{} 对 {}）",
                no,
                mds.len(),
                evs.len()
            ));
            continue;
        }
        let ev_s = evs
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        let md_s = mds
            .iter()
            .enumerate()
            .map(|(i, m0)| format!("{}.{}", i + 1, m0))
            .collect::<Vec<_>>()
            .join(" ");
        got.push(json!({"no": no, "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", no, title_use, ev_s, md_s, hook_use)}));
    }
    got
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_sim_rows`（相邻章事件撞车）。
pub(super) fn sim_rows(a: &[String], b: &[String]) -> f64 {
    let mut ga: HashSet<String> = HashSet::new();
    let mut gb: HashSet<String> = HashSet::new();
    for e in a {
        ga.extend(_audit_grams(e));
    }
    for e in b {
        gb.extend(_audit_grams(e));
    }
    let inter = ga.intersection(&gb).count() as f64;
    let uni = ga.union(&gb).count().max(1) as f64;
    inter / uni
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_bgrams`。
pub(super) fn bgrams(s: &str) -> HashSet<String> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re =
        RE.get_or_init(|| Regex::new(r#"[\s，。、；：:、“”‘’"'！？…—\-（）()0-9.．]"#).unwrap());
    let t = re.replace_all(s, "").into_owned();
    let ch: Vec<char> = t.chars().collect();
    let mut out: HashSet<String> = HashSet::new();
    if ch.len() > 1 {
        for i in 0..ch.len() - 1 {
            out.insert(ch[i..i + 2].iter().collect::<String>());
        }
    }
    out
}
