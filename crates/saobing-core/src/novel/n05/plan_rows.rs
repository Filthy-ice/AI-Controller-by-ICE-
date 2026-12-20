//! n05::plan_rows
use super::*;

/// 旧版 `novel_plan_health`：计划体检（纯代码）：缺行、超范围、卷重叠、重复章号、已写超出计划。
/// → (issues, summary)；issues=[{"kind","where","text"}]，只报告不改盘。

pub fn novel_plan_health(name: &str) -> (Vec<Value>, String) {
    let plan = novel_plan(name);
    let txt = novel_outline_read(name);
    let vols = _plan_volume_lines(&txt);
    let rows = novel_plan_rows(name);
    let mut by: Vec<(i64, Vec<Value>)> = Vec::new();
    for r in &rows {
        let no = v_i64(&r["no"]);
        match by.iter_mut().find(|(k, _)| *k == no) {
            Some((_, v)) => v.push(r.clone()),
            None => by.push((no, vec![r.clone()])),
        }
    }
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    let mut issues: Vec<Value> = Vec::new();
    let total = if plan["total"].is_null() {
        0
    } else {
        v_i64(&plan["total"])
    };
    // 重复章号
    for (no, rs) in &by {
        if rs.len() > 1 {
            issues.push(json!({"kind": "dup_no", "where": format!("第{}章", no),
                               "text": format!("第 {} 章在计划里出现了 {} 次", no, rs.len())}));
        }
    }
    // 超总章数
    let mut sorted_nos: Vec<i64> = by.iter().map(|(k, _)| *k).collect();
    sorted_nos.sort();
    if total != 0 {
        for no in &sorted_nos {
            if *no > total {
                issues.push(json!({"kind": "over_total", "where": format!("第{}章", no),
                                   "text": format!("第 {} 章超过总章数 {}", no, total)}));
            }
        }
    }
    // 卷范围
    let mut rngs: Vec<(usize, i64, i64, String)> = Vec::new();
    for (i, ln) in vols.iter().enumerate() {
        if let Some(rg) = _vol_range(ln) {
            rngs.push((i, rg.0, rg.1, format!("第{}卷", i + 1)));
        }
    }
    for i in 0..rngs.len() {
        for j in (i + 1)..rngs.len() {
            let a = &rngs[i];
            let b = &rngs[j];
            if a.1.max(b.1) <= a.2.min(b.2) {
                issues.push(json!({"kind": "vol_overlap", "where": a.3,
                                   "text": format!("{}（第{}-{}章）和{}（第{}-{}章）范围重叠",
                                                   a.3, a.1, a.2, b.3, b.1, b.2)}));
            }
        }
    }
    for no in &sorted_nos {
        if *no > have
            && !rngs.is_empty()
            && !rngs.iter().any(|(_i, a, b, _n)| *a <= *no && *no <= *b)
        {
            issues.push(json!({"kind": "out_vol", "where": format!("第{}章", no),
                               "text": format!("第 {} 章不在任何分卷范围里", no)}));
        }
    }
    // 缺口：每个卷里、已写之后、没行的章
    let by_nos: HashSet<i64> = by.iter().map(|(k, _)| *k).collect();
    for (_i, a, b, vn) in &rngs {
        let lo = (*a).max(have + 1);
        for no in lo..=(*b) {
            if !by_nos.contains(&no) {
                issues.push(json!({"kind": "gap", "where": vn,
                                   "text": format!("第 {} 章缺计划行（{} 第{}-{}章）", no, vn, a, b)}));
            }
        }
    }
    if total != 0 && have > total {
        issues.push(json!({"kind": "written_over", "where": "全书",
                           "text": format!("正文已写到第 {} 章，超过总章数 {}", have, total)}));
    }
    let planned_max = v_i64(&plan["planned_max"]);
    if planned_max != 0 && have > planned_max {
        issues.push(json!({"kind": "written_over_plan", "where": "全书",
                           "text": format!("正文已写到第 {} 章，计划只排到第 {} 章", have, planned_max)}));
    }
    let summary = if issues.is_empty() {
        "计划体检：没发现问题".to_string()
    } else {
        format!("计划体检：{} 个问题", issues.len())
    };
    (issues, summary)
}

/// 旧版 `novel_plan_rows`：界面「章节计划」那张表的行：已写／未写＋计划行内容＋有没有任务单。
/// 只读盘不问模型。→ [{"no","title","line","task","written","events","mood","moods","hook"}]
/// mood 是显示用的：按场编号时给「1.松 2.空」，整章弧线时给原话。
/// QCK-238：union 读【章节计划】＋【已写计划】两段（章号去重，源段在前），written 仍按正文文件推导。
pub fn novel_plan_rows(name: &str) -> Vec<Value> {
    let p = novel_plan(name);
    let chs = novel_chapters(name);
    let _wn: Vec<i64> = chs
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let written: HashSet<i64> = _wn.iter().copied().collect();
    let mut rows: Vec<Value> = Vec::new();
    let mut seen: HashSet<i64> = HashSet::new();
    let plan_txt = v_str(&p["plan_all"]).to_string();
    let re_line = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章\s*(.*)$").unwrap();
    for ln in plan_txt.split('\n') {
        let Some(m) = re_line.captures(ln) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if seen.contains(&no) {
            continue;
        }
        seen.insert(no);
        let t = novel_task_parse(ln);
        let moods: Vec<String> = t.as_ref().map(|t| arr_str(&t["moods"])).unwrap_or_default();
        let show = {
            let arc = t
                .as_ref()
                .map(|t| v_str(&t["mood"]).to_string())
                .unwrap_or_default();
            if !arc.is_empty() {
                arc
            } else {
                moods
                    .iter()
                    .enumerate()
                    .filter(|(_i, x)| !x.is_empty())
                    .map(|(i, x)| format!("{}.{}", i + 1, x))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        };
        let rest = m
            .get(2)
            .map(|x| x.as_str().trim().to_string())
            .unwrap_or_default();
        let title = match &t {
            Some(t) => v_str(&t["title"]).to_string(),
            None => {
                let first = rest
                    .split(|c| c == '：' || c == ':')
                    .next()
                    .unwrap_or("")
                    .to_string();
                head_chars(&first, PLAN_TITLE_MAX).trim().to_string()
            }
        };
        rows.push(json!({
            "no": no,
            "line": ln,
            "task": t.is_some(),
            "written": written.contains(&no),
            "title": title,
            "events": t.as_ref().map(|t| arr_str(&t["events"])).unwrap_or_default(),
            "mood": show,
            "moods": moods,
            "hook": t.as_ref().map(|t| v_str(&t["hook"]).to_string()).unwrap_or_default()
        }));
    }
    rows.sort_by_key(|r| v_i64(&r["no"]));
    rows
}

/// 旧版 `novel_task_block`：任务单 → 给模型看的**分场**说明块（2026-11-04 他问"每章的情感表达怎么拆开"）。
/// → 一块文字（含末尾换行）；不是任务单给空串。
pub fn novel_task_block(t: &Value) -> String {
    if t.is_null() || !t.is_object() {
        return String::new();
    }
    let moods = arr_str(&t["moods"]);
    let events = arr_str(&t["events"]);
    let mut rows: Vec<String> = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let idx = i;
        let mood = moods.get(idx).cloned().unwrap_or_default();
        rows.push(format!(
            "第{}场 {}{}",
            i + 1,
            e,
            if !mood.is_empty() {
                format!("——这一场人物情绪变化「{}」", mood)
            } else {
                String::new()
            }
        ));
    }
    if rows.is_empty() {
        return String::new();
    }
    let mut out: Vec<String> = Vec::new();
    out.push(format!(
        "大纲里这一章的计划（{}{}）：",
        format!("第{}章 ", v_i64(&t["no"])),
        v_str(&t["title"])
    ));
    out.extend(rows);
    if !v_str(&t["mood"]).is_empty() && !moods.iter().any(|m| !m.is_empty()) {
        out.push(format!(
            "整章的情绪：{}（第一场是这个样子，往最后一场走过去）",
            v_str(&t["mood"])
        ));
    }
    if !v_str(&t["hook"]).is_empty() {
        out.push(format!("结尾钩子：{}", v_str(&t["hook"])));
    }
    out.push("演法：上面每场标的人物情绪变化（人物：起→终），要在**那一场的**动作、对话、身体反应、看见的东西里按人物演出从起始到结束的变化；不许用「她很失落」「心里一沉」这种旁白报情绪，不许提前演后面那场的变化，也不许把几场的变化挤在一句里说完。".to_string());
    format!("{}\n", out.join("\n"))
}

/// 旧版 `novel_plan_hint`：给模型看的"这一章要发生什么"。**只给那一行，不给整份大纲**。
pub fn novel_plan_hint(name: &str, n: i64, plan: Option<&Value>) -> String {
    let p: Value = match plan {
        Some(v) if v.is_object() && !v.as_object().map(|o| o.is_empty()).unwrap_or(true) => {
            v.clone()
        }
        _ => novel_plan(name),
    };
    // QCK-238：已写完的章计划行搬在【已写计划】，查行要走两段合并文本
    let line = novel_outline_line(v_str(&p["plan_all"]), n as u64);
    if !line.is_empty() {
        let blk = novel_task_block(&novel_task_parse(&line).unwrap_or(Value::Null));
        return if !blk.is_empty() {
            blk
        } else {
            format!("大纲里这一章的计划：{}\n", line)
        };
    }
    let search_txt = v_str(&p["search_txt"]).to_string();
    if !search_txt.is_empty() {
        // 老书的大纲没有分段，或者这一章已经写完了（写完的账记在【已写章节】里）：
        // 那就把它记的那一行给模型，措辞得跟"计划"分开，不然模型以为还要再写一遍
        let re = Regex::new(&format!(r"(?m)^.*第\s*{}\s*章.*$", n)).unwrap();
        if let Some(m) = re.find(&search_txt) {
            return format!("大纲里这一章记的是：{}\n", m.as_str().trim());
        }
    }
    let total = if p["total"].is_null() {
        0
    } else {
        v_i64(&p["total"])
    };
    if total == 0 {
        return String::new();
    }
    let mut vol = String::new();
    let re_range = Regex::new(r"第\s*(\d+)\s*[-~～—–－―到至]\s*(\d+)\s*章").unwrap();
    for ln in v_str(&p["txt"]).split('\n') {
        if let Some(mm) = re_range.captures(ln) {
            let lo: i64 = mm.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            let hi: i64 = mm.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            if lo <= n && n <= hi {
                vol = head_chars(ln.trim(), VOL_LINE_MAX);
                break;
            }
        }
    }
    let planned_max = v_i64(&p["planned_max"]);
    format!(
        "大纲只排到第 {} 章，还没细排到这一章。全书计划里管着这一章的是这一段：\n{}\n按这一段往下推，别开新支线，写完这一章离结局还剩 {} 章。\n",
        planned_max,
        if vol.is_empty() {
            "（【全书计划】里没写分卷，按结局那段收着推）"
        } else {
            &vol
        },
        (total - n).max(0)
    )
}
