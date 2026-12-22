//! 旧版 llama-console.py 4463–5550 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Python `str(x)` 的味道：None→""，字符串原样，别的按 JSON 文本。
fn py_str(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Python `int(v)`：数（含小数截断）或数字字符串。
fn py_int_v(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// 旧版 `re.search(r"\[.*\]", txt, re.S)` + `json.loads`：抠出数组；失败就是空表。
fn parse_json_array(txt: &str) -> Vec<Value> {
    let re = Regex::new(r"(?s)\[.*\]").unwrap();
    let Some(m) = re.find(txt) else {
        return Vec::new();
    };
    match serde_json::from_str::<Value>(m.as_str()) {
        Ok(v) => v.as_array().cloned().unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

/// `s[start..]` 再取 n 个字之后的字节位置（等价 Python `s[start:start+n]` 的右端）。
fn char_window_end(s: &str, start: usize, nchars: usize) -> usize {
    start
        + s[start..]
            .chars()
            .take(nchars)
            .map(|c| c.len_utf8())
            .sum::<usize>()
}

/// 等价 `re.search(r"(?ms)^【{key}】.*?(?=^【|\Z)", txt)` 的字节区间 (起, 止)。
fn outline_sec_span(txt: &str, key: &str) -> Option<(usize, usize)> {
    let head = format!("【{}】", key);
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let mut p = 0usize;
    loop {
        let e = txt[p..].find('\n').map(|i| p + i).unwrap_or(txt.len());
        lines.push((p, e));
        if e >= txt.len() {
            break;
        }
        p = e + 1;
    }
    let idx = lines
        .iter()
        .position(|&(s, e)| txt[s..e].starts_with(&head))?;
    let start = lines[idx].0;
    let mut stop = txt.len();
    for &(s, e) in &lines[idx + 1..] {
        if txt[s..e].starts_with('【') {
            stop = s;
            break;
        }
    }
    Some((start, stop))
}

/// 旧版 `re.split(r"[。！？…]"...)` 那一类「在编号前断开」：等价 `re.split(r"\s*(?=\d+\s*[.．、]\s*)", body)`。
fn numbered_head_at(chars: &[char], start: usize) -> bool {
    let mut k = start;
    while k < chars.len() && chars[k].is_ascii_digit() {
        k += 1;
    }
    if k == start {
        return false;
    }
    while k < chars.len() && chars[k].is_whitespace() {
        k += 1;
    }
    k < chars.len() && (chars[k] == '.' || chars[k] == '．' || chars[k] == '、')
}

fn split_before_numbered(body: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut segs: Vec<String> = Vec::new();
    let mut prev = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        let mut k = i;
        while k < chars.len() && chars[k].is_whitespace() {
            k += 1;
        }
        if numbered_head_at(&chars, k) {
            segs.push(chars[prev..i].iter().collect());
            prev = k;
            if k == i {
                i += 1;
            } else {
                i = k;
            }
        } else {
            i += 1;
        }
    }
    segs.push(chars[prev..].iter().collect());
    segs
}

/// `^第(\d+)章` 里的章号。
fn beats_line_no(ln: &str) -> Option<i64> {
    let re = Regex::new(r"^第(\d+)章").unwrap();
    re.captures(ln).and_then(|c| c[1].parse::<i64>().ok())
}

/// `re.search(r"【head】(.*?)(?=【|\Z)", txt, re.S)` 的 group(1)。
fn section_lazy(txt: &str, head: &str) -> Option<String> {
    let start = txt.find(head)? + head.len();
    let rest = &txt[start..];
    let end = rest.find('【').unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

/// 旧版 5010 `_plan_volume_lines`：大纲【全书计划】里「分卷」下面每卷一行的原文（保持顺序）。
pub fn _plan_volume_lines(txt: &str) -> Vec<String> {
    let body: String = match outline_sec_span(txt, "全书计划") {
        Some((a, b)) => txt[a..b].to_string(),
        None => txt.to_string(),
    };
    let re_single = Regex::new(r"^\s*分卷[:：]\s*(\S.*)$").unwrap();
    for ln in body.split('\n') {
        if let Some(c) = re_single.captures(ln) {
            return vec![c[1].trim().to_string()];
        }
    }
    let lines: Vec<&str> = body.split('\n').collect();
    let re_hdr = Regex::new(r"^\s*分卷[:：]?\s*$").unwrap();
    let mut start: Option<usize> = None;
    for (i, ln) in lines.iter().enumerate() {
        if re_hdr.is_match(ln) {
            start = Some(i + 1);
            break;
        }
    }
    let re_range = Regex::new(r"第\s*\d+\s*[-~～—–－―到至]\s*\d+\s*章[^\n]{0,8}?[:：]").unwrap();
    let pick_range = || -> Vec<String> {
        lines
            .iter()
            .map(|l| l.trim())
            .filter(|s| re_range.is_match(s))
            .map(|s| s.to_string())
            .collect()
    };
    let Some(start) = start else {
        return pick_range();
    };
    let re_stop = Regex::new(r"^(总章数|结局)[:：]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for ln in &lines[start..] {
        let s = ln.trim();
        if re_stop.is_match(s) {
            break;
        }
        if !s.is_empty() {
            out.push(s.to_string());
        }
    }
    if !out.is_empty() {
        return out;
    }
    // 没有「分卷：」标题也认：全书计划里直接写「第16-25章：…」的卷行
    pick_range()
}

/// 旧版 5041 `_plan_volume_split`：卷行 → (头, 正文)。头到范围后的第一个冒号（含）；
/// 没有冒号就是 (前缀+范围, 范围后面的字)。
pub fn _plan_volume_split(line: &str) -> (String, String) {
    let re = Regex::new(r"第\s*\d+\s*[-~～—–－―到至]\s*\d+\s*章").unwrap();
    let Some(m) = re.find(line) else {
        return (String::new(), line.trim().to_string());
    };
    let end = m.end();
    let seg_end = char_window_end(line, end, 10);
    let re_colon = Regex::new(r"[:：]").unwrap();
    if let Some(c) = re_colon.find(&line[end..seg_end]) {
        let cut = end + c.start() + c.as_str().len();
        return (line[..cut].to_string(), line[cut..].trim().to_string());
    }
    (line[..end].to_string(), line[end..].trim().to_string())
}

/// 旧版 5054 `_plan_volume_replace`：把【全书计划】分卷里第 idx 行换成 new，别的字节不动；
/// idx 不合法返回 None。
pub fn _plan_volume_replace(txt: &str, idx: i64, new: &str) -> Option<String> {
    let (start, stop) = outline_sec_span(txt, "全书计划")?;
    let mut lines: Vec<String> = txt[start..stop]
        .split('\n')
        .map(|s| s.to_string())
        .collect();
    let re_single = Regex::new(r"^\s*分卷[:：]\s*(\S.*)$").unwrap();
    let re_hdr = Regex::new(r"^\s*分卷[:：]?\s*$").unwrap();
    let re_stop = Regex::new(r"^(总章数|结局)[:：]").unwrap();
    let re_range = Regex::new(r"第\s*\d+\s*[-~～—–－―到至]\s*\d+\s*章[^\n]{0,8}?[:：]").unwrap();
    let mut cand: Vec<usize> = Vec::new();
    let mut started = false;
    let mut single: Option<usize> = None;
    for (i, ln) in lines.iter().enumerate() {
        if re_single.is_match(ln) {
            single = Some(i);
            break;
        }
        if re_hdr.is_match(ln) {
            started = true;
            continue;
        }
        if started {
            let s = ln.trim();
            if re_stop.is_match(s) {
                break;
            }
            if !s.is_empty() {
                cand.push(i);
            }
        }
    }
    if let Some(single) = single {
        if idx != 0 {
            return None;
        }
        lines[single] = format!("分卷：{}", new.trim());
    } else {
        if cand.is_empty() {
            cand = lines
                .iter()
                .enumerate()
                .filter(|(_, ln)| re_range.is_match(ln.trim()))
                .map(|(i, _)| i)
                .collect();
        }
        if idx < 0 || idx as usize >= cand.len() {
            return None;
        }
        let at = cand[idx as usize];
        lines[at] = new.trim().to_string();
    }
    let block = lines.join("\n");
    Some(format!("{}{}{}", &txt[..start], block, &txt[stop..]))
}

/// 旧版 5090 `_split_numbered`：「1.松 2.紧」→ ["松","紧"]；没有编号返回 []。
pub fn _split_numbered(s: &str) -> Vec<String> {
    let t = s.trim();
    let re = Regex::new(r"\d+\s*[.、．)]\s*").unwrap();
    let parts: Vec<&str> = re.split(t).collect();
    if parts.len() > 1 {
        parts[1..]
            .iter()
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| x.to_string())
            .collect()
    } else {
        Vec::new()
    }
}

/// 旧版 5097 `novel_calibrate_plan`：校准大纲：以已写章节和全书计划为准，**只修正**还没写的计划行
/// （时间、场景增减、人物状态），不重编、不改已排内容的意图、不动已写章节和【全书计划】。
/// → (ok, patches, msg)；patches=[{no,field,old,new,why,old_line,new_line}]，预览确认后才落盘。
pub fn novel_calibrate_plan(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, Vec<Value>, String) {
    let d = _novel_dir(name);
    let p = novel_plan(name);
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have: i64 = nos.iter().copied().max().unwrap_or(0);
    let all_rows = novel_plan_rows(name);
    let mut rows: Vec<Value> = all_rows
        .iter()
        .filter(|r| r["no"].as_i64().unwrap_or(0) > have)
        .cloned()
        .collect();
    if rows.len() > 60 {
        // 长篇只校准接下来的 60 行，整本上万行不塞进一次提示词
        rows.truncate(60);
    }
    let pmax: i64 = p["planned_max"].as_i64().unwrap_or(0);
    let txt = novel_outline_read(name);
    let vols: Vec<String> = _plan_volume_lines(&txt);
    if rows.is_empty() && vols.is_empty() {
        if pmax != 0 && pmax <= have {
            return (
                false,
                Vec::new(),
                format!(
                    "计划只排到第 {} 章，正文已经写到第 {} 章——没有还没写的计划行。\
先点「排大纲」从第 {} 章往后排，再点「校准大纲」。",
                    pmax,
                    have,
                    have + 1
                ),
            );
        }
        return (
            false,
            Vec::new(),
            "计划里没有已写之后的章，也没什么可校准的".to_string(),
        );
    }
    let full_plan = _outline_cut(&txt, "全书计划");
    let wsec = _outline_cut(&txt, "已写章节");
    let re_ch_line = Regex::new(r"^\s*第\s*\d+\s*章").unwrap();
    let wlines_all: Vec<String> = wsec
        .split('\n')
        .map(|ln| ln.trim().to_string())
        .filter(|ln| re_ch_line.is_match(ln))
        .collect();
    let wlines: Vec<String> = if wlines_all.len() > 8 {
        wlines_all[wlines_all.len() - 8..].to_vec()
    } else {
        wlines_all.clone()
    };
    let row_line = |r: &Value| -> String { vstr(&r["line"]) };
    let lst = {
        let s = rows.iter().map(row_line).collect::<Vec<_>>().join("\n");
        if s.is_empty() {
            "（还没排后面的章；这次只校分卷说明）".to_string()
        } else {
            s
        }
    };
    let vlist = {
        let s = vols
            .iter()
            .enumerate()
            .map(|(i, ln)| format!("{}. {}", i, ln))
            .collect::<Vec<_>>()
            .join("\n");
        if s.is_empty() {
            "（没写分卷）".to_string()
        } else {
            s
        }
    };
    let wrows_all: Vec<Value> = all_rows
        .iter()
        .filter(|r| r["no"].as_i64().unwrap_or(0) <= have)
        .cloned()
        .collect();
    let wrows: Vec<Value> = if wrows_all.len() > 12 {
        wrows_all[wrows_all.len() - 12..].to_vec()
    } else {
        wrows_all.clone()
    };
    let wlst = {
        // QCK-238：已写计划行最多 12 章且总长 ≤1500 字，超出从最近一章往前截
        let mut acc: Vec<String> = Vec::new();
        let mut chars = 0usize;
        for r in wrows.iter().rev() {
            let ln = row_line(r);
            let c = ln.chars().count();
            if chars + c > 1500 && !acc.is_empty() {
                break;
            }
            chars += c;
            acc.push(ln);
        }
        acc.reverse();
        let s = acc.join("\n");
        if s.is_empty() {
            "（没有）".to_string()
        } else {
            s
        }
    };
    let _state = _read(&d.join("人物状态.md"));
    let _cast_blk: String = novel_cast_block(name, "", &vstr(&p["plan_all"]), &_state, "", "").0;
    let mut _last_tail = String::new();
    let chs = novel_chapters(name);
    if let Some(c) = chs.last() {
        _last_tail = tail_chars(_read(c).trim(), 1200);
    }

    let mut bounds: Vec<String> = Vec::new();
    let mut bdat: Vec<Value> = Vec::new();
    if vols.len() >= 2 {
        for i in 0..(vols.len() - 1) {
            let ra = match _vol_range(&vols[i]) {
                Some(x) => x,
                None => continue,
            };
            let rb = match _vol_range(&vols[i + 1]) {
                Some(x) => x,
                None => continue,
            };
            let la: Vec<&Value> = all_rows
                .iter()
                .filter(|r| {
                    let n = r["no"].as_i64().unwrap_or(0);
                    ra.0 <= n && n <= ra.1
                })
                .collect();
            let fb: Vec<&Value> = all_rows
                .iter()
                .filter(|r| {
                    let n = r["no"].as_i64().unwrap_or(0);
                    rb.0 <= n && n <= rb.1
                })
                .collect();
            let prev_line = match la.last() {
                Some(r) => vstr(&r["line"]),
                None => "（这一卷还没排）".to_string(),
            };
            let next_first = match fb.first() {
                Some(r) => vstr(&r["line"]),
                None => "（这一卷还没排）".to_string(),
            };
            bounds.push(format!(
                "第{}卷→第{}卷\n  上一卷最后一行：{}\n  下一卷第一行：{}",
                i + 1,
                i + 2,
                prev_line,
                next_first
            ));
            bdat.push(json!({"idx": i + 1, "prev": prev_line, "next": next_first}));
        }
    }
    let blist = {
        let s = bounds.join("\n\n");
        if s.is_empty() {
            "（只有一卷，或卷行没写范围）".to_string()
        } else {
            s
        }
    };
    progress(
        &format!("正在对照已写章节校计划（{} 行）…", rows.len()),
        0.4,
    );
    let wlines_txt = if wlines.is_empty() {
        "（没有）".to_string()
    } else {
        wlines.join("\n")
    };
    let cast_part = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let tail_part = if _last_tail.is_empty() {
        String::new()
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n",
            have, _last_tail
        )
    };
    let bp_part = novel_blueprint_block(name);
    let q = crate::prompts::render(
        &crate::novel::novel_root(),
        "plan_calibrate",
        &[
            ("name", name.to_string()),
            ("full_plan", full_plan),
            ("written_chapters", wlines_txt),
            ("state", _state),
            ("cast", cast_part),
            ("last_tail", tail_part),
            ("summary", _read(&d.join("前情摘要.md"))),
            ("plot", _novel_plot_card(&d, 4000)),
            ("blueprint", bp_part),
            ("written_rows", wlst),
            ("volumes", vlist),
            ("boundaries", blist),
            ("have_next", (have + 1).to_string()),
            ("future_rows", lst),
            // QCK-276：校准大纲的连续性口径占位符（章节计划版）。
            ("continuity_plan", CONTINUITY_RULES_PLAN.to_string()),
        ],
    );
    let q = format!(
        "{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        q
    );
    let r = match chat_opt_auto(&q, SYS_PROMPT, MAX_OUT, 0.2, Some(true), None, None, None) {
        Ok(r) => r,
        Err(e) => return (false, Vec::new(), e),
    };
    let txt_out = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let arr: Vec<Value> = parse_json_array(&txt_out);
    let allowed: HashSet<i64> = rows.iter().filter_map(|r0| r0["no"].as_i64()).collect();
    let by_no: HashMap<i64, Value> = rows
        .iter()
        .filter_map(|r0| r0["no"].as_i64().map(|n| (n, r0.clone())))
        .collect();
    let mut patches: Vec<Value> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    let re_ws = Regex::new(r"\s+").unwrap();
    let re_range = Regex::new(r"第\s*\d+\s*[-~～—–－―到至]\s*\d+\s*章").unwrap();
    let re_colon = Regex::new(r"[:：]").unwrap();
    let re_starts_ch = Regex::new(r"^\s*第\s*\d+\s*章").unwrap();
    for it in &arr {
        if !it.is_object() {
            continue;
        }
        if py_str(it.get("kind")) == "volume" {
            let Some(idx) = it.get("idx").and_then(py_int_v) else {
                skipped.push(it.clone());
                continue;
            };
            let raw = py_str(it.get("new")).trim().to_string();
            let why = take_chars(&re_ws.replace_all(&py_str(it.get("why")), " "), 30);
            if idx < 0 || idx >= vols.len() as i64 {
                skipped.push(it.clone());
                continue;
            }
            let (head, old_tail) = _plan_volume_split(&vols[idx as usize]);
            let mut tail = raw.clone();
            if let Some(m0) = re_range.find(&raw) {
                if !head.is_empty() {
                    let seg_end = char_window_end(&raw, m0.end(), 10);
                    if let Some(c0) = re_colon.find(&raw[m0.end()..seg_end]) {
                        let cut = m0.end() + c0.start() + c0.as_str().len();
                        tail = raw[cut..].trim().to_string();
                    }
                }
            }
            let old_len = old_tail.chars().count() as i64;
            let cap = std::cmp::max(120, (old_len as f64 * 1.3) as i64);
            if tail.is_empty()
                || tail.chars().count() as i64 > 240
                || tail == old_tail
                || re_starts_ch.is_match(&tail)
                || (!old_tail.is_empty() && tail.starts_with(&old_tail))
                || tail.chars().count() as i64 > cap
            {
                skipped.push(it.clone());
                continue;
            }
            patches.push(json!({
                "kind": "volume",
                "idx": idx,
                "old": vols[idx as usize],
                "new": tail,
                "new_line": format!("{}{}", head, tail),
                "why": why
            }));
            continue;
        }
        let Some(no) = it.get("no").and_then(py_int_v) else {
            continue;
        };
        let field = py_str(it.get("field")).trim().to_string();
        let new = py_str(it.get("new")).trim().to_string();
        let why = take_chars(&re_ws.replace_all(&py_str(it.get("why")), " "), 30);
        if !allowed.contains(&no)
            || !by_no.contains_key(&no)
            || !(field == "事件" || field == "情绪" || field == "钩子")
            || new.is_empty()
        {
            skipped.push(it.clone());
            continue;
        }
        let row_line = vstr(&by_no[&no]["line"]);
        let Some(task) = novel_task_parse(&row_line) else {
            skipped.push(it.clone());
            continue;
        };
        let ev0 = vstrs(&task["events"]);
        let moods0 = vstrs(&task["moods"]);
        let hook0 = vstr(&task["hook"]);
        let mut ev = ev0.clone();
        let mut moods = moods0.clone();
        let mut hook = hook0.clone();
        if field == "事件" {
            ev = _split_numbered(&new);
        } else if field == "情绪" {
            moods = _split_numbered(&new);
        } else {
            hook = take_chars(&new, 60);
        }
        if ev.is_empty() || hook.is_empty() || (!moods.is_empty() && moods.len() != ev.len()) {
            skipped.push(it.clone());
            continue;
        }
        if field == "事件" && !moods.is_empty() && moods.len() != ev.len() {
            skipped.push(it.clone());
            continue;
        }
        let ev_s = ev
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        let md_s = if !moods.is_empty() {
            moods
                .iter()
                .enumerate()
                .map(|(i, m0)| format!("{}.{}", i + 1, m0))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            let t = vstr(&task["mood"]);
            if t.is_empty() {
                "（没定）".to_string()
            } else {
                t
            }
        };
        let title = {
            let t = vstr(&task["title"]);
            if t.is_empty() {
                "章名".to_string()
            } else {
                t
            }
        };
        let line = format!(
            "第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}",
            no, title, ev_s, md_s, hook
        );
        let old_val = if field == "事件" {
            ev0.iter()
                .enumerate()
                .map(|(i, e)| format!("{}.{}", i + 1, e))
                .collect::<Vec<_>>()
                .join(" ")
        } else if field == "情绪" {
            if !moods0.is_empty() {
                moods0
                    .iter()
                    .enumerate()
                    .map(|(i, m0)| format!("{}.{}", i + 1, m0))
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                vstr(&task["mood"])
            }
        } else {
            hook0.clone()
        };
        patches.push(json!({
            "kind": "chapter",
            "no": no,
            "field": field,
            "old": old_val,
            "new": new,
            "why": why,
            "old_line": row_line,
            "new_line": line
        }));
    }
    if patches.is_empty() {
        let tail = if skipped.is_empty() {
            String::new()
        } else {
            format!("（模型答了 {} 条，都不合格已丢）", skipped.len())
        };
        return (
            true,
            Vec::new(),
            format!("校准大纲：没有需要修正的行{}", tail),
        );
    }
    // 卷界复核：主轮常常只改已写那一卷，漏掉"下一卷从旧地点/旧状态开始"。
    // 单独把每条交界拿出来问一遍，接不上就改后一卷说明。
    if !bdat.is_empty() {
        let seen: HashSet<i64> = patches
            .iter()
            .filter(|x| py_str(x.get("kind")) == "volume")
            .filter_map(|x| x["idx"].as_i64())
            .collect();
        let todo: Vec<&Value> = bdat
            .iter()
            .filter(|b| !seen.contains(&b["idx"].as_i64().unwrap_or(0)))
            .collect();
        if !todo.is_empty() {
            progress("正在复核卷与卷的交界…", 0.8);
        }
        if !todo.is_empty() {
            let mut lines_q: Vec<String> = Vec::new();
            for b in &todo {
                let idx = b["idx"].as_i64().unwrap_or(0);
                lines_q.push(format!(
                    "上一卷最后一行：{}\n下一卷说明（idx={}）：{}",
                    vstr(&b["prev"]),
                    idx,
                    vols.get(idx.max(0) as usize).cloned().unwrap_or_default()
                ));
            }
            let q2 = format!(
                "{}下面是卷与卷的交界。每条的「上一卷最后一行」是已经写完/排好的事实。\n\
逐条检查：下一卷说明里开始时的时间、地点、人物状态、手里有什么线索/东西，\
能不能接得上上一卷最后一行？能接上就跳过；接不上就只改接不上的起点，\
**保留这一卷原本的主线/目的地（原来说去北境就还是去北境）**，不许换方向；\
也保持原来的计划写法（一句计划，不写场景/对白/心理描写），只改几个词；\
写的是整卷，不许只写某一章，也不许以「第N章…」开头。\n\n{}\n\n\
只输出 JSON 数组，元素 {{\"kind\":\"volume\",\"idx\":编号,\"new\":\"只写冒号后面那段新正文\",\"why\":\"…\"}}；\
都能接上就输出 []。",
                // QCK-285 REQ-005：校准卷边界是子步独立提示词（主入口 :497 已注入不影响这里）。
                novel_requirements_block(name),
                lines_q.join("\n\n")
            );
            let arr2: Vec<Value> = match chat_auto(&q2, SYS_PROMPT, 4096, 0.2) {
                Ok(r2) => {
                    let tx2 = if r2.think_only {
                        String::new()
                    } else {
                        r2.text.trim().to_string()
                    };
                    parse_json_array(&tx2)
                }
                Err(_) => Vec::new(),
            };
            for it in &arr2 {
                if !it.is_object() || py_str(it.get("kind")) != "volume" {
                    continue;
                }
                let Some(idx) = it.get("idx").and_then(py_int_v) else {
                    continue;
                };
                if idx < 0 || idx >= vols.len() as i64 {
                    continue;
                }
                let mut raw = py_str(it.get("new")).trim().to_string();
                let why = take_chars(&re_ws.replace_all(&py_str(it.get("why")), " "), 30);
                let (head, old_tail) = _plan_volume_split(&vols[idx as usize]);
                if let Some(m0) = re_range.find(&raw) {
                    if !head.is_empty() {
                        let seg_end = char_window_end(&raw, m0.end(), 10);
                        if let Some(c0) = re_colon.find(&raw[m0.end()..seg_end]) {
                            let cut = m0.end() + c0.start() + c0.as_str().len();
                            raw = raw[cut..].trim().to_string();
                        }
                    }
                }
                let old_len = old_tail.chars().count() as i64;
                let cap = std::cmp::max(120, (old_len as f64 * 1.3) as i64);
                if raw.is_empty()
                    || raw.chars().count() as i64 > 240
                    || raw == old_tail
                    || re_starts_ch.is_match(&raw)
                    || (!old_tail.is_empty() && raw.starts_with(&old_tail))
                    || raw.chars().count() as i64 > cap
                {
                    continue;
                }
                patches.retain(|x| {
                    !(py_str(x.get("kind")) == "volume" && x["idx"].as_i64().unwrap_or(0) == idx)
                });
                patches.push(json!({
                    "kind": "volume",
                    "idx": idx,
                    "old": vols[idx as usize],
                    "new": raw,
                    "new_line": format!("{}{}", head, raw),
                    "why": why
                }));
            }
        }
    }
    let cn: Vec<i64> = patches
        .iter()
        .filter(|x| py_str(x.get("kind")) == "chapter")
        .filter_map(|x| x["no"].as_i64())
        .collect();
    let vn: Vec<i64> = patches
        .iter()
        .filter(|x| py_str(x.get("kind")) == "volume")
        .filter_map(|x| x["idx"].as_i64())
        .collect();
    let mut bits: Vec<String> = Vec::new();
    if !cn.is_empty() {
        bits.push(format!(
            "第 {} 章",
            cn.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join("、")
        ));
    }
    if !vn.is_empty() {
        bits.push(format!("{} 条分卷说明", vn.len()));
    }
    let tail = if skipped.is_empty() {
        String::new()
    } else {
        format!("；另有 {} 条不合格已丢", skipped.len())
    };
    (
        true,
        patches,
        format!("校准大纲：{}要修正{}", bits.join("、"), tail),
    )
}

/// 旧版 5349 `novel_calibrate_plan_apply`：应用校准补丁：只替换被点名的那几行，
/// 别的字节不动；先整份 大纲.md 留底。
pub fn novel_calibrate_plan_apply(name: &str, patches: &[Value]) -> (usize, String) {
    if patches.is_empty() {
        return (0, "没有要改的行".to_string());
    }
    let d = _novel_dir(name);
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("大纲.{}.md", ts)),
        &format!("{}\n", novel_outline_read(name)),
    );
    let vols: Vec<&Value> = patches
        .iter()
        .filter(|x| py_str(x.get("kind")) == "volume")
        .collect();
    let chs: Vec<&Value> = patches
        .iter()
        .filter(|x| py_str(x.get("kind")) != "volume")
        .collect();
    let mut vhit = 0usize;
    if !vols.is_empty() {
        let mut txt = novel_outline_read(name);
        let mut vs = vols.clone();
        vs.sort_by_key(|x| -x["idx"].as_i64().unwrap_or(0));
        for v in vs {
            let idx = v["idx"].as_i64().unwrap_or(0);
            let nl = {
                let s = py_str(v.get("new_line"));
                if s.is_empty() {
                    py_str(v.get("new"))
                } else {
                    s
                }
            };
            if let Some(t2) = _plan_volume_replace(&txt, idx, &nl) {
                txt = t2;
                vhit += 1;
            }
        }
        let _ = novel_outline_write(name, &txt);
    }
    let hits = if chs.is_empty() {
        0
    } else {
        let mut map: BTreeMap<i64, String> = BTreeMap::new();
        for x in &chs {
            map.insert(x["no"].as_i64().unwrap_or(0), py_str(x.get("new_line")));
        }
        novel_plan_set_lines(name, &map)
    };
    act_log(
        "小说工坊",
        &format!(
            "《{}》校准大纲：改掉 {} 行计划、{} 条分卷说明",
            name, hits, vhit
        ),
    );
    (
        hits + vhit,
        format!(
            "校准大纲：{} 行计划、{} 条分卷说明已修正（原大纲留底在 回收站/修改前/记忆卡/）",
            hits, vhit
        ),
    )
}

/// 旧版 5376 `_vol_range`：卷行里的（起章号, 止章号）。
pub fn _vol_range(line: &str) -> Option<(i64, i64)> {
    let re = Regex::new(r"第\s*(\d+)\s*[-~～—–－―到至]\s*(\d+)\s*章").unwrap();
    let c = re.captures(line)?;
    Some((c[1].parse().ok()?, c[2].parse().ok()?))
}

/// 旧版 5381 `novel_detail_beats`：细化第一步：只把这一卷拆成节拍，不动章节计划。
/// overwrite=False 时只给还没计划行的章按章拆节拍；已有计划行的章不重复拆。
/// → (ok, data, msg)；data={"vol_idx","vol_old","beats","todo","a","b"}
pub fn novel_detail_beats(
    name: &str,
    vol_idx: i64,
    progress: &mut dyn FnMut(&str, f64),
    overwrite: bool,
) -> (bool, Option<Value>, String) {
    let d = _novel_dir(name);
    let txt = novel_outline_read(name);
    let vols = _plan_volume_lines(&txt);
    if vols.is_empty() {
        return (
            false,
            None,
            "大纲里没有卷行（要写成「第16-25章：…」或「续写第一卷（第16-25章）：…」）".to_string(),
        );
    }
    if vol_idx < 0 || vol_idx as usize >= vols.len() {
        return (false, None, "卷编号不对".to_string());
    }
    let Some((a, b)) = _vol_range(&vols[vol_idx as usize]) else {
        return (false, None, "这一卷没写章号范围，没法细化".to_string());
    };
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have: i64 = nos.iter().copied().max().unwrap_or(0);
    let rows = novel_plan_rows(name);
    let by_no: HashMap<i64, Value> = rows
        .iter()
        .filter_map(|r| r["no"].as_i64().map(|n| (n, r.clone())))
        .collect();
    let targets: Vec<i64> = (a..=b).filter(|no| *no > have).collect();
    if targets.is_empty() {
        return (
            false,
            None,
            "这一卷的章都已经写完了，没什么可细化的".to_string(),
        );
    }
    let mut existing: BTreeMap<i64, Value> = BTreeMap::new();
    if !overwrite {
        for no in &targets {
            if let Some(r) = by_no.get(no) {
                existing.insert(*no, r.clone());
            }
        }
    }
    let free_nos: Vec<i64> = targets
        .iter()
        .filter(|no| !existing.contains_key(no))
        .copied()
        .collect();
    let beat_nos: Vec<i64> = if free_nos.is_empty() {
        targets.clone()
    } else {
        free_nos.clone()
    };
    let fixed: Vec<&Value> = rows
        .iter()
        .filter(|r| {
            let n = r["no"].as_i64().unwrap_or(0);
            a - 2 <= n && n <= b + 1 && n <= have
        })
        .collect();
    let fixed_txt = {
        let s = fixed
            .iter()
            .map(|r| vstr(&r["line"]))
            .collect::<Vec<_>>()
            .join("\n");
        if s.is_empty() {
            "（这一卷前后还没有别的计划行）".to_string()
        } else {
            s
        }
    };
    let skel_txt = {
        let s = existing
            .values()
            .map(|r| vstr(&r["line"]))
            .collect::<Vec<_>>()
            .join("\n");
        if s.is_empty() {
            "（这一卷还没有计划行）".to_string()
        } else {
            s
        }
    };
    let k_all = b - a + 1;
    let written_in_vol = if have >= a {
        std::cmp::max(0, std::cmp::min(b, have) - a + 1)
    } else {
        0
    };
    let _state = _read(&d.join("人物状态.md"));
    let _cast_blk: String = novel_cast_block(
        name,
        "",
        &format!("{}\n{}", vols[vol_idx as usize], skel_txt),
        &_state,
        "",
        "",
    )
    .0;
    let mut _last_tail = String::new();
    let _adjacent = have == a - 1;
    if _adjacent {
        let chs = novel_chapters(name);
        if let Some(c) = chs.last() {
            _last_tail = tail_chars(_read(c).trim(), 1200);
        }
    }
    let _prev_row: Option<&Value> = if _adjacent { None } else { by_no.get(&(a - 1)) };
    progress(&format!("正在拆第 {} 卷的节拍…", vol_idx + 1), 0.3);
    let plot_card = _novel_plot_card(&d, 4000);
    let outline_plan = _outline_cut(&txt, "全书计划");
    let prev_part = match _prev_row {
        Some(r) => format!("【本卷前一章的计划行·必须接上】\n{}\n\n", vstr(&r["line"])),
        None => String::new(),
    };
    let tail_part = if _last_tail.is_empty() {
        String::new()
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n",
            have, _last_tail
        )
    };
    let cast_part = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let q = format!(
        "{req}你是《{name}》的编辑。现在只把第 {vol_no} 卷的说明拆成节拍，先不排章节计划。\n\n\
【全书计划】\n{full}\n\n\
【这一卷的说明】\n{vol_line}\n\n\
{tail_part}{prev_part}【人物状态】\n{state}\n\n\
{cast_part}【前情摘要】\n{prev}\n\n\
【故事线】\n{plot}\n\n\
【这一卷前后的计划行】（已经写死/已经排好的，不许改；新计划必须接得上）\n{fixed_txt}\n\n\
【这一卷已有的计划行】（这些章已经有计划：已有计划覆盖过的事不要再拆成新节拍，\
新节拍要能接得上它们）\n{skel_txt}\n\n\
要拆节拍的是第 {a}～{b} 章里这些还没写的章：{beats_list}。\n\
这一卷共 {k_all} 章（已写 {written} 章，现在要为 {n_beats} 章拆节拍）。\n\
步骤：每个要拆的章号写一行「第N章：…」，**一章只写 1 条节拍**，不要拆成两条；\
按【这一卷的说明】里的时间顺序推进；节拍写清「谁 · 在哪 · 想干什么 · 卡在哪 · 结果/转折」。\n\
**节拍必须挂在章号上**：这一行写的节拍就是那一章要落实的内容，不许把前一章的事挂到后一章；\
已经有计划行的章不要给它们写节拍（那些章原样保留，不许重排、不许加新场）。\n\
节拍必须：① 全部来自卷说明和这本书已写的事实，顺序照卷说明，不许自己另起一条线；\
② 不重复已有计划行已经覆盖过的事；③ 不跨到下一卷、不提前写结局；\
④ 只用已有的人/地点/规则，新人物只能是次要配角。\n\n\
只输出按章标注的节拍，不要章节计划、不要解释：\n\
【本卷节拍】\n第17章：阿青 · 城门 · 想混进城 · 卡在盘查 · 结果亮腰牌过关\n第18章：……",
        // QCK-285 REQ-005：细化章节计划拆节拍是排计划，注入本书硬性要求。
        req = novel_requirements_block(name),
        name = name,
        vol_no = vol_idx + 1,
        full = outline_plan,
        vol_line = vols[vol_idx as usize],
        tail_part = tail_part,
        prev_part = prev_part,
        state = _state,
        cast_part = cast_part,
        prev = _read(&d.join("前情摘要.md")),
        plot = plot_card,
        fixed_txt = fixed_txt,
        skel_txt = skel_txt,
        a = a,
        b = b,
        beats_list = beat_nos
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、"),
        k_all = k_all,
        written = written_in_vol,
        n_beats = beat_nos.len()
    );
    let r = match chat_opt_auto(&q, SYS_PROMPT, MAX_OUT, 0.6, Some(true), None, None, None) {
        Ok(r) => r,
        Err(e) => return (false, None, e),
    };
    let fin = if r.finish.is_empty() {
        "None".to_string()
    } else {
        r.finish.clone()
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            None,
            format!("模型没吐出节拍（finish={}），大纲没改", fin),
        );
    }
    let out = r.text.trim().to_string();
    if r.finish == "length" {
        return (false, None, "节拍输出被截断了，再点一次试试".to_string());
    }
    let beats = match section_lazy(&out, "【本卷节拍】") {
        Some(s) => s.trim().to_string(),
        None => out.clone(),
    };

    // 按章收节拍：一章只留一条（多给的编号并进同一条），返回 (行列表, 已有章号集)
    let merge_beats = |text: &str| -> (Vec<String>, HashSet<i64>) {
        let mut got: HashSet<i64> = HashSet::new();
        let mut rows: Vec<String> = Vec::new();
        let re_line = Regex::new(r"^\s*第\s*(\d+)\s*章\s*[：:]\s*(.+)$").unwrap();
        let re_num_head = Regex::new(r"^\d+\s*[.．、]\s*").unwrap();
        for ln in text.split('\n') {
            let s = ln.trim();
            let Some(c) = re_line.captures(s) else {
                continue;
            };
            let no: i64 = c[1].parse().unwrap_or(0);
            let mut body = c[2].trim().to_string();
            let parts = split_before_numbered(&body);
            if parts.len() > 1 {
                body = parts[0].trim().to_string();
                for p in &parts[1..] {
                    let p = re_num_head.replace(p, "").trim().to_string();
                    if !p.is_empty() {
                        body.push('；');
                        body.push_str(&p);
                    }
                }
            }
            if got.contains(&no) {
                continue;
            }
            got.insert(no);
            rows.push(format!("第{}章：{}", no, body));
        }
        rows.sort_by_key(|x| beats_line_no(x).unwrap_or(0));
        (rows, got)
    };

    let (mut merged, mut got) = merge_beats(&beats);
    if merged.is_empty() {
        return (false, None, "模型没给出按章的节拍，大纲没改".to_string());
    }
    // 每个还没写的章号都必须有节拍；缺的先整批补问一次
    let miss: Vec<i64> = beat_nos
        .iter()
        .filter(|no| !got.contains(no))
        .copied()
        .collect();
    if !miss.is_empty() {
        progress(
            &format!(
                "还缺第 {} 章的节拍，正在补问…",
                miss.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            0.5,
        );
        let qb = format!(
            "继续给《{}》第 {} 卷拆节拍。这些章号还没有节拍：{}。\n\
每个章号只写 1 行：第N章：谁·在哪·想干什么·卡在哪·结果/转折；\
已有计划行的章只写新增的场，不重复原事件；顺序照卷说明，不许跨卷。\n\n\
【这一卷的说明】\n{}\n\n【已经有的节拍】\n{}\n\n\
只输出还缺的这些章，每章一行，不要解释。",
            name,
            vol_idx + 1,
            miss.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join("、"),
            vols[vol_idx as usize],
            merged.join("\n")
        );
        if let Ok(r2) = chat_auto(&qb, SYS_PROMPT, 8192, 0.5) {
            let tx2 = if r2.think_only {
                String::new()
            } else {
                r2.text.trim().to_string()
            };
            let (more, _got2) = merge_beats(&tx2);
            for ln in more {
                if let Some(no) = beats_line_no(&ln) {
                    if miss.contains(&no) && !got.contains(&no) {
                        got.insert(no);
                        merged.push(ln);
                    }
                }
            }
            merged.sort_by_key(|x| beats_line_no(x).unwrap_or(0));
        }
    }
    // 还缺、且真的要新排计划行的章：逐章单独要一条节拍
    let mut still: Vec<i64> = beat_nos
        .iter()
        .filter(|x| !got.contains(x))
        .copied()
        .collect();
    still.truncate(6);
    for no in still {
        progress(&format!("第 {} 章还没有节拍，单独问…", no), 0.6);
        let qc = format!(
            "只写第 {} 章的一条节拍，照这一卷的说明往前走，接得上前后章。\n\
格式：第{}章：谁·在哪·想干什么·卡在哪·结果/转折\n\n\
【这一卷的说明】\n{}\n\n【前后章已有的节拍】\n{}\n\n\
只输出这一行，不要解释。",
            no,
            no,
            vols[vol_idx as usize],
            merged.join("\n")
        );
        if let Ok(r3) = chat_auto(&qc, SYS_PROMPT, 1024, 0.5) {
            let tx3 = if r3.think_only {
                String::new()
            } else {
                r3.text.trim().to_string()
            };
            let (one, _g) = merge_beats(&tx3);
            for ln in one {
                if beats_line_no(&ln) == Some(no) {
                    got.insert(no);
                    merged.push(ln);
                    break;
                }
            }
        }
    }
    // 已有计划行的章原样钉进节拍清单：当锚点，写行时不许改
    if !free_nos.is_empty() {
        for no in existing.keys() {
            if !got.contains(no) {
                merged.push(format!("第{}章：（已有计划·不改，只作锚点）", no));
                got.insert(*no);
            }
        }
    }
    merged.sort_by_key(|x| beats_line_no(x).unwrap_or(0));
    let beats_txt = merged.join("\n");
    let data = json!({
        "vol_idx": vol_idx,
        "vol_old": vols[vol_idx as usize],
        "beats": beats_txt,
        "todo": targets,
        "a": a,
        "b": b
    });
    (
        true,
        Some(data),
        format!("第 {} 卷拆出 {} 条节拍", vol_idx + 1, merged.len()),
    )
}

/// 解析【全书计划】里现有的分卷行 → [{start,end,content}]（给「全书计划…」表单预填）。
pub fn novel_plan_volumes(name: &str) -> Vec<Value> {
    let txt = novel_outline_read(name);
    let lines = _plan_volume_lines(&txt);
    let re = Regex::new(r"第\s*(\d+)\s*[-~～—–－―到至]\s*(\d+)\s*章").unwrap();
    lines
        .iter()
        .filter_map(|l| {
            let c = re.captures(l)?;
            let a: u64 = c[1].parse().ok()?;
            let b: u64 = c[2].parse().ok()?;
            let content = _plan_volume_split(l).1;
            Some(json!({"start": a, "end": b, "content": content}))
        })
        .collect()
}
