//! 独立时间线：结构化时间轴（故事日/时段/事件/人物状态变化）+ 写章注入与章后更新。
use super::*;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;

pub const TIMELINE_FILE: &str = "时间线.json";

pub fn timeline_path(name: &str) -> std::path::PathBuf {
    _novel_dir(name).join(TIMELINE_FILE)
}

pub fn timeline_empty() -> Value {
    json!({
        "version": 1,
        "current": {"day": 1, "time": "", "place": ""},
        "events": []
    })
}

fn v_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x as i64))
            .unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn clean_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => s
            .split(|c| c == '、' || c == ',' || c == '，' || c == ';' || c == '；')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// 整理成稳定、可排序的结构；事件按 (故事日, 当日序号, 章号, id) 排。
pub fn timeline_normalize(mut v: Value) -> Value {
    if !v.is_object() {
        return timeline_empty();
    }
    v["version"] = json!(1);
    let raw_events = v
        .get("events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut events: Vec<Value> = Vec::new();
    for (idx, e) in raw_events.iter().enumerate() {
        if !e.is_object() {
            continue;
        }
        let day = v_i64(e.get("day")).max(1);
        let order = {
            let o = v_i64(e.get("order"));
            if o <= 0 { (idx + 1) as i64 } else { o }
        };
        let id0 = e
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let id = if id0.is_empty() {
            format!("T{:03}", idx + 1)
        } else {
            id0
        };
        let status = match e.get("status").and_then(Value::as_str).unwrap_or("actual") {
            "planned" | "计划" => "planned",
            "flashback" | "回忆" => "flashback",
            "jump" | "time_jump" | "时间跳转" | "穿越" => "jump",
            "preview" | "flashforward" | "闪前" | "序章" | "预告" => "preview",
            _ => "actual",
        };
        let mut o = json!({
            "id": id,
            "day": day,
            "time": e.get("time").and_then(Value::as_str).unwrap_or("").trim(),
            "order": order,
            "chapter": v_i64(e.get("chapter")).max(0),
            "scene": v_i64(e.get("scene")).max(0),
            "place": e.get("place").and_then(Value::as_str).unwrap_or("").trim(),
            "who": clean_list(e.get("who")),
            "event": e.get("event").and_then(Value::as_str).unwrap_or("").trim(),
            "state_changes": clean_list(e.get("state_changes")),
            "status": status,
            "locked": e.get("locked").and_then(Value::as_bool).unwrap_or(false),
            "source": e.get("source").and_then(Value::as_str).unwrap_or("正文").trim(),
        });
        if o["source"].as_str().unwrap_or("").is_empty() {
            o["source"] = json!("正文");
        }
        events.push(o);
    }
    // 主排序按叙事顺序（章节→场次→章内序），故事日只是节点标签；
    // 这样时间穿越/回忆回到更早的“第X天”不会被插回前面，过去的时间线也不会被改动。
    events.sort_by(|a, b| {
        let key = |x: &Value| {
            let ch = v_i64(x.get("chapter"));
            let sc = v_i64(x.get("scene"));
            let ord = v_i64(x.get("order"));
            let day = v_i64(x.get("day"));
            let id = x
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if ch > 0 {
                (ch, sc, ord, day, id)
            } else {
                (i64::MAX, 0, ord, day, id)
            }
        };
        key(a).cmp(&key(b))
    });
    // 当前故事时间：优先取最后一个已发生（非回忆）节点；没有就从已有 current 兜底。
    let last_actual = events.iter().rev().find(|e| {
        let st = e.get("status").and_then(Value::as_str).unwrap_or("actual");
        st != "flashback" && st != "planned" && st != "preview"
    });
    let cur_raw = v.get("current").cloned().unwrap_or(json!({}));
    let mut day = v_i64(cur_raw.get("day"));
    let mut time = cur_raw
        .get("time")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut place = cur_raw
        .get("place")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if let Some(la) = last_actual {
        let ld = v_i64(la.get("day"));
        if ld >= day {
            day = ld;
            time = la
                .get("time")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            place = la
                .get("place")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
        }
    }
    if day <= 0 {
        day = events
            .first()
            .map(|e| v_i64(e.get("day")))
            .unwrap_or(1)
            .max(1);
    }
    v["events"] = Value::Array(events);
    v["current"] = json!({"day": day, "time": time, "place": place});
    v
}

pub fn timeline_load(name: &str) -> Value {
    let raw = _read(&timeline_path(name));
    let v = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| timeline_empty());
    timeline_normalize(v)
}

pub fn timeline_save(name: &str, v: &Value) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (false, format!("没有《{}》这本书", name));
    }
    let norm = timeline_normalize(v.clone());
    let old = _read(&timeline_path(name));
    if !old.trim().is_empty() {
        let bak_dir = d.join("回收站").join("修改前").join("时间线");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|x| x.as_secs())
            .unwrap_or(0);
        let _ = std::fs::write(bak_dir.join(format!("{}.json", ts)), &old);
    }
    let txt = serde_json::to_string_pretty(&norm).unwrap_or_else(|_| "{}".to_string());
    match _write(&timeline_path(name), &format!("{}\n", txt.trim_end())) {
        Ok(_) => {
            let n = norm["events"].as_array().map(|a| a.len()).unwrap_or(0);
            let cur = &norm["current"];
            act_log(
                "小说工坊",
                &format!(
                    "《{}》时间线已保存：{} 条节点，当前第{}天 {}",
                    name,
                    n,
                    cur["day"].as_i64().unwrap_or(1),
                    cur["time"].as_str().unwrap_or("")
                ),
            );
            (true, format!("时间线已保存：{} 条节点", n))
        }
        Err(e) => (false, e),
    }
}

pub fn timeline_clear(name: &str) -> (bool, String) {
    timeline_save(name, &timeline_empty())
}

pub fn story_day_label(day: i64) -> String {
    let d = day.max(1);
    let year = (d - 1) / 365 + 1;
    let dor = (d - 1) % 365 + 1;
    format!("第{}年 第{}天", year, dor)
}

fn ev_line(e: &Value) -> String {
    let day = e["day"].as_i64().unwrap_or(1);
    let time = e["time"].as_str().unwrap_or("");
    let ch = e["chapter"].as_i64().unwrap_or(0);
    let sc = e["scene"].as_i64().unwrap_or(0);
    let place = e["place"].as_str().unwrap_or("");
    let who = clean_list(e.get("who")).join("、");
    let event = e["event"].as_str().unwrap_or("");
    let scs = clean_list(e.get("state_changes"));
    let mut tag = String::new();
    if e["status"].as_str() == Some("planned") {
        tag.push_str("[计划] ");
    }
    if e["status"].as_str() == Some("flashback") {
        tag.push_str("[回忆] ");
    }
    if e["status"].as_str() == Some("jump") {
        tag.push_str("[时间跳转] ");
    }
    if e["status"].as_str() == Some("preview") {
        tag.push_str("[闪前/序章] ");
    }
    if e["locked"].as_bool().unwrap_or(false) {
        tag.push_str("[作者锁定] ");
    }
    let loc = if ch > 0 {
        if sc > 0 {
            format!("第{}章第{}场", ch, sc)
        } else {
            format!("第{}章", ch)
        }
    } else {
        "未绑章".to_string()
    };
    format!(
        "- {}（第{}天）{}{}｜{}｜{}｜人物：{}｜事件：{}{}",
        story_day_label(day),
        day,
        if time.is_empty() { "" } else { " " },
        time,
        loc,
        if place.is_empty() {
            "（地点空）"
        } else {
            place
        },
        if who.is_empty() { "（未写）" } else { &who },
        {
            let t = format!("{}{}", tag, event.trim());
            t
        },
        if scs.is_empty() {
            String::new()
        } else {
            format!("｜状态变化：{}", scs.join("；"))
        }
    )
}

/// 写章/草稿检查注入的时间线块。
pub fn timeline_block(name: &str, _n: i64) -> String {
    let tl = timeline_load(name);
    let events = tl["events"].as_array().cloned().unwrap_or_default();
    if events.is_empty() {
        return String::new();
    }
    let cur = &tl["current"];
    let cur_day = cur["day"].as_i64().unwrap_or(1);
    let cur_time = cur["time"].as_str().unwrap_or("");
    let cur_place = cur["place"].as_str().unwrap_or("");
    let mut recent: Vec<Value> = events.clone();
    if recent.len() > 16 {
        recent = recent.split_off(recent.len() - 16);
    }
    let lines = recent.iter().map(ev_line).collect::<Vec<_>>().join("\n");
    format!(
        "【时间线（唯一时间真源；写章必须遵守）】\n\
当前故事时间：{}（第{}天）{}{}\n\
最近节点（按时间顺序）：\n{}\n\
规则：下一章默认从当前故事时间往后推进；正文里的「次日/三天后/一周后」等相对时间必须按当前故事时间换算成绝对故事日；普通叙述不得让故事日倒退；回忆标「【回忆】」不改当前时间；时间穿越/回到过去标「【时间跳转】」并在当前位置记录跳到第几天，之后从该天继续；序章/闪前/未来预告标「【闪前】」，仍记在它出现的章节位置并把故事日写成未来那天，但**不改变当前故事时间**，之后主线可以回到更早的起点继续；旧节点不重排不改写。\n\n",
        story_day_label(cur_day),
        cur_day,
        if cur_time.is_empty() {
            String::new()
        } else {
            format!(" {}", cur_time)
        },
        if cur_place.is_empty() {
            String::new()
        } else {
            format!("｜{}", cur_place)
        },
        lines
    )
}

fn parse_day(s: &str) -> Option<i64> {
    let t = s.trim();
    if let Ok(re) = Regex::new(r"第\s*(-?\d+)\s*天") {
        if let Some(c) = re.captures(t) {
            return c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
        }
    }
    if let Ok(re) = Regex::new(r"-?\d+") {
        if let Some(m) = re.find(t) {
            return m.as_str().parse::<i64>().ok();
        }
    }
    None
}

fn parse_scene_no(s: &str) -> i64 {
    let t = s.trim();
    if let Ok(re) = Regex::new(r"第\s*\d+\s*章\s*第?\s*(\d+)\s*场") {
        if let Some(c) = re.captures(t) {
            return c
                .get(1)
                .and_then(|m| m.as_str().parse::<i64>().ok())
                .unwrap_or(0);
        }
    }
    if let Ok(re) = Regex::new(r"第?\s*(\d+)\s*场") {
        if let Some(c) = re.captures(t) {
            return c
                .get(1)
                .and_then(|m| m.as_str().parse::<i64>().ok())
                .unwrap_or(0);
        }
    }
    if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
        return t.parse::<i64>().unwrap_or(0);
    }
    0
}

fn split_label(part: &str) -> Option<(String, String)> {
    let p = part.trim();
    for sep in ['=', '＝'] {
        if let Some((k, v)) = p.split_once(sep) {
            let k = k.trim().to_string();
            if !k.is_empty() && k.chars().count() <= 8 {
                return Some((k, v.trim().to_string()));
            }
        }
    }
    None
}

fn parse_timeline_line(ln: &str, chapter: i64, idx: usize) -> Option<Value> {
    let body = ln
        .trim()
        .trim_start_matches('-')
        .trim()
        .trim_start_matches('*')
        .trim();
    if body.is_empty() {
        return None;
    }
    let parts: Vec<&str> = body
        .split(|c| c == '｜' || c == '|')
        .map(|x| x.trim())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let labeled = parts.iter().any(|x| split_label(x).is_some());
    let mut day: Option<i64> = None;
    let mut time = String::new();
    let mut scene = 0i64;
    let mut place = String::new();
    let mut who_raw = String::new();
    let mut event = String::new();
    let mut states_raw = String::new();
    if labeled {
        for part in &parts {
            let Some((k, v)) = split_label(part) else {
                continue;
            };
            match k.as_str() {
                "故事日" | "日" | "天" | "第几天" => day = parse_day(&v),
                "时段" | "时间" => time = v,
                "场次" | "场" | "第几场" => scene = parse_scene_no(&v),
                "地点" | "位置" => place = v,
                "人物" | "涉及人物" => who_raw = v,
                "事件" | "最重要的事" | "重要的事" => event = v,
                "状态变化" | "人物状态变化" | "状态" => states_raw = v,
                _ => {}
            }
        }
    } else if parts.len() >= 7 {
        day = parse_day(parts[0]);
        time = parts[1].to_string();
        scene = parse_scene_no(parts[2]);
        place = parts[3].to_string();
        who_raw = parts[4].to_string();
        event = parts[5].to_string();
        states_raw = parts[6].to_string();
    } else if parts.len() == 6 {
        // 旧格式偶尔漏时段、第2段直接写第X章第Y场：认回场次，时段留空。
        day = parse_day(parts[0]);
        if parse_scene_no(parts[1]) > 0 && parts[1].contains('场') {
            scene = parse_scene_no(parts[1]);
        } else {
            time = parts[1].to_string();
        }
        place = parts[2].to_string();
        who_raw = parts[3].to_string();
        event = parts[4].to_string();
        states_raw = parts[5].to_string();
    } else {
        return None;
    }
    if let Some(s) = day {
        day = Some(s);
    }
    let mut day = day?;
    if day < 1 {
        return None;
    }
    // 模型偶尔把“第5章第1场”塞进时段或场次：纠正成场次，避免 51/151 这种假场次。
    if !time.is_empty() && parse_scene_no(&time) > 0 && time.contains('场') {
        if scene <= 0 {
            scene = parse_scene_no(&time);
        }
        time.clear();
    }
    if scene <= 0 && !place.is_empty() && place.contains('场') {
        let s = parse_scene_no(&place);
        if s > 0 {
            scene = s;
        }
    }
    let mut event = event.trim().to_string();
    if event.is_empty() {
        return None;
    }
    let mut status = "actual";
    if event.contains("【闪前】")
        || event.contains("[闪前]")
        || event.contains("【序章】")
        || event.contains("[序章]")
        || event.contains("【未来预告】")
        || event.contains("[未来预告]")
    {
        status = "preview";
        event = event
            .replace("【闪前】", "")
            .replace("[闪前]", "")
            .replace("【序章】", "")
            .replace("[序章]", "")
            .replace("【未来预告】", "")
            .replace("[未来预告]", "")
            .trim()
            .trim_start_matches(['：', ':'])
            .trim()
            .to_string();
    } else if event.contains("【时间跳转】")
        || event.contains("[时间跳转]")
        || event.contains("【穿越】")
        || event.contains("[穿越]")
        || event.starts_with("时间跳转")
    {
        status = "jump";
        event = event
            .replace("【时间跳转】", "")
            .replace("[时间跳转]", "")
            .replace("【穿越】", "")
            .replace("[穿越]", "")
            .trim()
            .trim_start_matches(['：', ':'])
            .trim_start_matches("时间跳转")
            .trim()
            .to_string();
    } else if event.contains("【回忆】") || event.contains("[回忆]") || event.starts_with("回忆")
    {
        status = "flashback";
        event = event
            .replace("【回忆】", "")
            .replace("[回忆]", "")
            .trim()
            .trim_start_matches(['：', ':'])
            .trim()
            .to_string();
    }
    let who = clean_list(Some(&Value::String(who_raw)));
    let state_changes = clean_list(Some(&Value::String(states_raw)))
        .into_iter()
        .filter(|x| x != "无" && x != "没有" && x != "无变化")
        .collect::<Vec<_>>();
    let _ = &mut day;
    Some(json!({
        "id": format!("T{:03}-{:02}", chapter, idx + 1),
        "day": day,
        "time": time.trim().to_string(),
        "order": idx + 1,
        "chapter": chapter,
        "scene": scene.max(0),
        "place": place.trim().to_string(),
        "who": who,
        "event": event,
        "state_changes": state_changes,
        "status": status,
        "locked": false,
        "source": "正文",
    }))
}

/// 解析模型按行返回的时间节点；兼容带字段名格式和旧的位置格式。
pub fn parse_timeline_nodes(text: &str, chapter: i64) -> (Vec<Value>, bool) {
    let mut out: Vec<Value> = Vec::new();
    let mut saw_none = false;
    for raw in text.lines() {
        let ln = raw.trim().trim_start_matches('`').trim();
        if ln.is_empty() {
            continue;
        }
        if matches!(ln, "无" | "没有" | "无重要节点" | "无时间节点" | "无节点")
            || ln.starts_with("无（")
            || ln.starts_with("无(")
        {
            saw_none = true;
            continue;
        }
        if let Some(node) = parse_timeline_line(ln, chapter, out.len()) {
            out.push(node);
            if out.len() >= 8 {
                break;
            }
        }
    }
    (out, saw_none)
}

fn validate_node_times(nodes: &[Value]) -> Option<String> {
    let mut first_actual = true;
    for n in nodes {
        let st = n.get("status").and_then(Value::as_str).unwrap_or("actual");
        if st != "actual" {
            continue;
        }
        let t = n.get("time").and_then(Value::as_str).unwrap_or("").trim();
        if first_actual {
            if time_slot_index(t).is_none() {
                return Some(format!(
                    "时间线时段校验未过：本章开头时段「{}」无效，必须写清晨/上午/中午/下午/傍晚/夜里之一；正文没写时根据上一章结尾与本章事件推断，不能留空或写数字",
                    t
                ));
            }
            first_actual = false;
        } else if !t.is_empty() && time_slot_index(t).is_none() {
            return Some(format!(
                "时间线时段校验未过：节点时段「{}」无效，必须写清晨/上午/中午/下午/傍晚/夜里之一",
                t
            ));
        }
    }
    None
}

fn validate_node_fields(nodes: &[Value]) -> Result<(), String> {
    for n in nodes {
        let time = n.get("time").and_then(Value::as_str).unwrap_or("").trim();
        if time.chars().count() > 14
            || time.contains('｜')
            || time.contains('=')
            || time.contains('章')
            || time.contains('场')
        {
            return Err(format!("时段字段异常（像是把章/场串进来了）：{}", time));
        }
        let scene = v_i64(n.get("scene"));
        if scene < 0 || scene > 30 {
            return Err(format!("场次字段异常：{}（应为本章第几场的小整数）", scene));
        }
        let place = n.get("place").and_then(Value::as_str).unwrap_or("").trim();
        if place.contains('｜') || place.contains('=') || place.chars().count() > 48 {
            return Err("地点字段异常（像是把整段/人物/事件串进来了）".to_string());
        }
        if let Some(who) = n.get("who").and_then(Value::as_array) {
            for w in who {
                let s = w.as_str().unwrap_or("").trim();
                if s.is_empty()
                    || s.chars().count() > 24
                    || s.contains('｜')
                    || s.contains('=')
                    || s.contains("地点")
                    || s.contains("时间")
                    || s.contains("事件")
                {
                    return Err(format!("人物字段异常：{}", s));
                }
            }
        }
        let ev = n.get("event").and_then(Value::as_str).unwrap_or("");
        if ev.trim().is_empty() || ev.chars().count() > 200 {
            return Err("事件字段为空或过长".to_string());
        }
    }
    Ok(())
}

fn validate_monotonic_nodes(nodes: &[Value], base_day: i64) -> Result<(), String> {
    let mut prev = base_day;
    let mut jumped = false;
    for n in nodes {
        let st = n.get("status").and_then(Value::as_str).unwrap_or("actual");
        if st == "flashback" || st == "preview" {
            continue;
        }
        let d = v_i64(n.get("day"));
        if st == "jump" {
            // 时间穿越/回到过去：允许故事日跳回更早，但只在当前位置记一条，之后从该天继续。
            jumped = true;
            prev = d;
            continue;
        }
        if !jumped && d < base_day {
            return Err(format!(
                "故事日倒退：当前已经是第{}天，却有节点写成第{}天（除非标【回忆】或【时间跳转】）",
                base_day, d
            ));
        }
        if d < prev {
            return Err(format!(
                "章内故事日倒退：上一节点第{}天，后面节点却写成第{}天",
                prev, d
            ));
        }
        prev = d;
    }
    Ok(())
}

/// 时段先后：清晨=0 … 夜里=5；认不出返回 None（不猜）。
fn time_slot_index(t: &str) -> Option<i64> {
    let t = t.trim();
    if t.is_empty() {
        return None;
    }
    if t.contains("凌晨")
        || t.contains("黎明")
        || t.contains("拂晓")
        || t.contains("清晨")
        || t.contains("早晨")
        || t.contains("早上")
    {
        Some(0)
    } else if t.contains("上午") {
        Some(1)
    } else if t.contains("中午") || t.contains("正午") {
        Some(2)
    } else if t.contains("下午") {
        Some(3)
    } else if t.contains("傍晚") || t.contains("黄昏") || t.contains("晚上") {
        Some(4)
    } else if t.contains("夜里")
        || t.contains("夜晚")
        || t.contains("深夜")
        || t.contains("半夜")
        || t.contains("夜间")
    {
        Some(5)
    } else {
        None
    }
}

/// 同一故事日内时段倒退（如夜里→清晨）说明跨夜到了第二天。
fn time_crosses_next_day(prev_time: &str, cur_time: &str) -> bool {
    match (time_slot_index(prev_time), time_slot_index(cur_time)) {
        (Some(p), Some(c)) => c < p,
        _ => false,
    }
}

/// 时间线跨夜校验：交给模型判断/重写，程序这里只返回“需要模型修正”的规则命中。
fn needs_time_rollover_review(adv: Option<i64>, base_time: &str, first_time: &str) -> bool {
    adv.unwrap_or(0) <= 0 && time_crosses_next_day(base_time, first_time)
}

fn parse_timeline_advance(text: &str) -> Option<i64> {
    let re = Regex::new(
        r"时间推进\s*[=＝:：]\s*(?:约|大约|近|将近)?\s*(-?\d+(?:\.\d+)?)\s*(个月|月|年|周|天|日)?",
    )
    .ok()?;
    let caps = re.captures(text)?;
    let n: f64 = caps.get(1)?.as_str().parse().ok()?;
    let mult = match caps.get(2).map(|m| m.as_str()).unwrap_or("") {
        "个月" | "月" => 30.0,
        "年" => 365.0,
        "周" => 7.0,
        _ => 1.0,
    };
    Some((n * mult).round() as i64)
}

fn apply_chapter_advance(nodes: &mut [Value], base_day: i64, advance: Option<i64>) {
    let Some(adv) = advance.map(|x| x.max(0)) else {
        return;
    };
    let first_day = nodes
        .iter()
        .find(|n| n.get("status").and_then(Value::as_str).unwrap_or("actual") == "actual")
        .map(|n| v_i64(n.get("day")));
    let Some(first) = first_day else { return };
    let expected = base_day + adv;
    let delta = expected - first;
    if delta == 0 {
        return;
    }
    for n in nodes.iter_mut() {
        let st = n.get("status").and_then(Value::as_str).unwrap_or("actual");
        if st == "flashback" || st == "preview" {
            continue;
        }
        let d = v_i64(n.get("day")) + delta;
        if let Some(o) = n.as_object_mut() {
            o.insert("day".to_string(), json!(d.max(1)));
        }
    }
}

fn canonical_period(t: &str) -> &'static str {
    match time_slot_index(t) {
        Some(0) => "清晨",
        Some(1) => "上午",
        Some(2) => "中午",
        Some(3) => "下午",
        Some(4) => "傍晚",
        _ => "夜里",
    }
}

fn parse_review_period(text: &str) -> Option<String> {
    let re = Regex::new(
        r#"时段\s*[=＝:：]\s*[「\"']?\s*(凌晨|黎明|拂晓|清晨|早晨|早上|上午|中午|正午|下午|傍晚|黄昏|晚上|夜里|夜晚|深夜|半夜|夜间)"#,
    )
    .ok()?;
    let caps = re.captures(text)?;
    Some(canonical_period(caps.get(1)?.as_str()).to_string())
}

/// 让模型专门校验“本章开头相对上一章最后过了几天、是哪个时段”，
/// 尤其是正文没写时间、或提取结果时段为空/数字/跨夜没顺延时。
fn timeline_review_time(
    name: &str,
    chapter: i64,
    base_day: i64,
    base_time: &str,
    prev_tail: &str,
    body: &str,
    draft_time: &str,
    draft_adv: Option<i64>,
) -> Option<(i64, String)> {
    let q = format!(
        "你是《{name}》的时间线时间校验员。请根据上一章结尾和本章正文，判断第 {chapter} 章开头相对上一章最后过了几天、开头是什么时段。\n\
上一章结束：第{base_day}天 {base_time}\n\
上一章提取结果的开头时段是「{draft_time}」，时间推进={draft_adv:?}。\n\
规则：时间推进是从上一章最后到本章开头过了多少天（整数，同日=0，跨夜/次日至少=1）；时段只能选 清晨/上午/中午/下午/傍晚/夜里 之一。\n\
即使本章正文没有明确写时段，也要根据上一章结尾和本章事件连续性推断一个合理时段（例如上一章夜里结束、本章天亮/上学/白天活动，就是次日清晨或上午），不能留空或写数字。\n\
上一章结尾：\n{}\n\n本章正文节选：\n{}\n\n\
只输出两行，不要解释：\n时间推进=X\n时段=……",
        prev_tail.trim(),
        tchars_local(body.trim(), 4000),
    );
    let r = chat_auto(
        &q,
        "你是中文小说时间线时间校验员，只输出指定的两行，不写正文，不解释。",
        1024,
        0.1,
    )
    .ok()?;
    if r.think_only || r.text.trim().is_empty() {
        return None;
    }
    let adv = parse_timeline_advance(&r.text)?.max(0);
    let period = parse_review_period(&r.text)?;
    Some((adv, period))
}

/// 从一章正文提取/替换该章时间线节点，并更新当前故事时间。
pub fn timeline_apply_chapter(name: &str, chapter: i64, body: &str) -> (bool, String) {
    if chapter <= 0 || body.trim().is_empty() {
        return (false, String::new());
    }
    if cur_port() == 0 {
        return (false, String::new());
    }
    let tl = timeline_load(name);
    let cur = &tl["current"];
    let base_day = v_i64(cur.get("day")).max(1);
    let base_time = cur
        .get("time")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let existing = {
        let mut all = tl["events"].as_array().cloned().unwrap_or_default();
        all.retain(|e| v_i64(e.get("chapter")) != chapter);
        if all.len() > 24 {
            let start = all.len() - 24;
            all.split_off(start)
        } else {
            all
        }
    };
    let hist = existing.iter().map(ev_line).collect::<Vec<_>>().join("\n");
    let prev_tail = if chapter > 1 {
        novel_chapters(name)
            .into_iter()
            .find(|p| novel_chapter_no(p) == Some(chapter - 1))
            .map(|p| last_n(_read(&p).trim(), 1200))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let prev_blk = if prev_tail.trim().is_empty() {
        String::new()
    } else {
        format!(
            "【上一章结尾（用于判断跨夜和本章开头时间）】\n{}\n\n",
            prev_tail.trim()
        )
    };
    let cur_txt = format!(
        "第{}天 {}｜{}",
        base_day,
        if base_time.is_empty() {
            "（时段未写）"
        } else {
            &base_time
        },
        cur["place"].as_str().unwrap_or("")
    );
    let base_q = format!(
        "下面是《{name}》已有时间线和第 {chapter} 章正文。请只提取本章最重要的时间线节点（最多 8 条）。\n\
要求：\n\
0. **第一行必须先写**：时间推进=X（X=从上一章最后节点到本章**开头**过了多少天，整数；本章开头之后发生的事只体现在节点故事日里，不要算进 X）。**第二行写**：时间依据=正文中决定本章开头时间的那句原文和换算过程（只给作者核对，不写成节点）。先把正文里的时间词、年龄、时长逐项换算再相加减（年×365、月×30、周×7、日×1），最后只取整数天；同日=0；次日/第二天=1；几天按实际天数。换算参考：孕育/十月怀胎≈280天；满月≈30；周岁=365；从2岁长到10岁=8×365=2920；闭关/沉睡/衰老/成长/恢复期/周期循环等任何持续或周期状态，都按正文写明的时长或周期换算（几百年=年数×365，几千年=年数×365，一个月=30，一周=7），并按每次发生/结束记录，不能把一次性/周期性状态写成永久状态；正文明确写了持续多久或过了多久就按该时长换算（年数×365、月数×30），绝不能把多月/多年/几百年压缩成几天或几十天；正文没有依据时不要编造精确时长；没有任何时间线索才写0或1。**跨夜规则**：上一章最后时段是夜里/深夜/晚上，而本章开头是清晨/早上/上午/下午等更早时段时，视为跨到第二天，时间推进至少=1（夜里→清晨不能记成同一天清晨）。**缺时段规则**：本章正文没写时段时，必须根据上一章结尾和本章事件连续性推断时段，只能写清晨/上午/中午/下午/傍晚/夜里之一，不能留空或写数字；上一章夜里结束后本章出现天亮/次日活动，故事日必须顺延到下一天。\n\
1. 只记重要事件和会改变人物状态/关系/身份/地点的事，不要记闲聊和重复描写；\n\
2. 本章必须从【当前故事时间】接着往后推进，**不能每章都重新从起始日算**：正文里出现「次日/第二天/三天后/一周后/一个月后/几年后/新的一天」等时间，必须按当前故事时间 + 时间推进换算成绝对故事日；故事日=第X天必须等于「当前第{base_day}天 + 时间推进 + 本章内后续相对时间」；\n\
3. 故事日只能是整数「第X天」，不要写日期或模糊词；普通推进不得早于当前第{base_day}天；章内普通推进后面节点不得比前面更早；\n\
4. 普通回忆/倒叙在事件前加「【回忆】」，故事日可早于当前，但不改当前故事时间；如果剧情真的发生时间穿越/回到过去，在事件前加「【时间跳转】」并写跳到「第X天」——只在当前位置记录“回到第X天”，不要把节点插到前面；之后节点从跳到的日期继续；如果本章是序章/闪前/未来预告（发生在后面），事件前加「【闪前】」并把故事日写成未来那天，但当前故事时间不变，下一章可以回到起点继续；\n\
5. **每条节点一行，必须带字段名，固定这 7 段，用全角竖线「｜」分隔，不要改字段名、不要少字段、不要 JSON**：\n\
故事日=第X天｜时段=清晨/上午/中午/下午/傍晚/夜里｜场次=数字｜地点=……｜人物=甲、乙｜事件=……（不超过60字）｜状态变化=人物：旧→新（多条用分号，没有写无）\n\
6. 时段只写时段（如「傍晚」），场次只写数字（不要写成「第5章第1场」）；地点只写场所（不要把人物名/事件写进地点）；人物只写本场在场角色标准姓名、用顿号分隔（不要把地点/时间/事件写进人物）；\n\
7. 本章没有任何值得记的重要节点，只输出第一行「时间推进=X」和下一行「无」。\n\n\
【当前故事时间】\n{cur_txt}\n\n\
【已有时间线（最近节点）】\n{}\n\n\
{}{}【第 {chapter} 章正文】\n{}",
        if hist.is_empty() {
            "（暂无）"
        } else {
            &hist
        },
        prev_blk,
        "",
        tchars_local(body, 12000)
    );
    let mut last_err = String::new();
    let mut last_txt = String::new();
    for attempt in 0..4 {
        let q = if attempt == 0 {
            base_q.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格】{}\n请严格按上面的字段名格式重新输出完整节点；上一次输出片段：{}",
                base_q,
                last_err,
                tchars_local(&last_txt, 500)
            )
        };
        let r = match chat_auto(
            &q,
            "你是中文网络小说的细纲编辑，只输出时间线节点，不写正文，不解释，不用客套话。",
            8192,
            0.2,
        ) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("调用失败：{}", e);
                continue;
            }
        };
        if r.think_only {
            last_err = "只输出了思考块，没有时间线节点".to_string();
            continue;
        }
        let text = r.text.trim().to_string();
        last_txt = text.clone();
        let mut adv = parse_timeline_advance(&text);
        let (mut nodes, saw_none) = parse_timeline_nodes(&text, chapter);
        if nodes.is_empty() {
            if saw_none && body.chars().count() > 80 {
                last_err =
                    "本章正文有实际事件，不能输出「无」；请至少提取 1 条重要时间线节点".to_string();
                continue;
            }
            if !saw_none {
                last_err = "没按「字段名=值｜…」格式返回可解析节点".to_string();
                continue;
            }
        }
        let mut first_time = nodes
            .iter()
            .find(|n| n.get("status").and_then(Value::as_str).unwrap_or("actual") == "actual")
            .and_then(|n| n.get("time").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let time_bad = validate_node_times(&nodes).is_some();
        let need_roll = needs_time_rollover_review(adv, &base_time, &first_time);
        if time_bad || need_roll {
            if let Some((radv, rperiod)) = timeline_review_time(
                name,
                chapter,
                base_day,
                &base_time,
                &prev_tail,
                body,
                &first_time,
                adv,
            ) {
                for n in nodes.iter_mut() {
                    let st = n.get("status").and_then(Value::as_str).unwrap_or("actual");
                    if st != "actual" {
                        continue;
                    }
                    let t = n.get("time").and_then(Value::as_str).unwrap_or("").trim();
                    if t.is_empty() || time_slot_index(t).is_none() {
                        if let Some(o) = n.as_object_mut() {
                            o.insert("time".to_string(), json!(rperiod));
                        }
                    }
                }
                adv = Some(radv);
                apply_chapter_advance(&mut nodes, base_day, adv);
                first_time = nodes
                    .iter()
                    .find(|n| {
                        n.get("status").and_then(Value::as_str).unwrap_or("actual") == "actual"
                    })
                    .and_then(|n| n.get("time").and_then(Value::as_str))
                    .unwrap_or("")
                    .to_string();
            }
        }
        if let Some(err) = validate_node_times(&nodes) {
            last_err = err;
            continue;
        }
        if needs_time_rollover_review(adv, &base_time, &first_time) {
            last_err = format!(
                "时间线跨夜校验未过：上一章最后时段是「{}」，本章开头是「{}」，已经跨到第二天；但你给的时间推进是 0/缺失，节点故事日仍写成第{}天。请把时间推进改为至少 1，并把本章节点故事日改成第{}天或更晚，再重新输出完整节点",
                base_time,
                first_time,
                base_day,
                base_day + 1
            );
            continue;
        }
        apply_chapter_advance(&mut nodes, base_day, adv);
        if let Err(e) = validate_node_fields(&nodes) {
            last_err = e;
            continue;
        }
        let nonflash: Vec<Value> = nodes
            .iter()
            .filter(|e| {
                let st = e.get("status").and_then(Value::as_str).unwrap_or("actual");
                st != "flashback" && st != "preview"
            })
            .cloned()
            .collect();
        if let Err(e) = validate_monotonic_nodes(&nonflash, base_day) {
            last_err = e;
            continue;
        }
        // 通过：替换本章节点（包含旧的计划节点），更新 current。
        let mut merged = tl["events"].as_array().cloned().unwrap_or_default();
        merged.retain(|e| v_i64(e.get("chapter")) != chapter);
        merged.extend(nodes.clone());
        let mut next = tl.clone();
        next["events"] = Value::Array(merged);
        let mut cur_day = base_day;
        if let Some(last) = nonflash.last() {
            let d = v_i64(last.get("day")).max(base_day);
            cur_day = d;
            next["current"] = json!({
                "day": d,
                "time": last.get("time").and_then(Value::as_str).unwrap_or(""),
                "place": last.get("place").and_then(Value::as_str).unwrap_or("")
            });
        }
        let _ = cur_day;
        let (ok, msg) = timeline_save(name, &next);
        if ok && !nodes.is_empty() {
            act_log(
                "小说工坊",
                &format!(
                    "‖ 第 {} 章时间线：{} 条节点，当前第{}天 {}（{}）",
                    chapter,
                    nodes.len(),
                    next["current"]["day"].as_i64().unwrap_or(base_day),
                    next["current"]["time"].as_str().unwrap_or(""),
                    tchars_local(
                        &nonflash
                            .iter()
                            .rev()
                            .take(1)
                            .map(ev_line)
                            .collect::<Vec<_>>()
                            .join("；"),
                        120
                    )
                ),
            );
        }
        return (
            ok,
            if nodes.is_empty() {
                "时间线：本章无重要节点".to_string()
            } else {
                format!("时间线：{} 条节点", nodes.len())
            },
        );
    }
    let err = if last_err.is_empty() {
        "时间线提取失败".to_string()
    } else {
        format!("时间线：{}", last_err)
    };
    act_log(
        "小说工坊",
        &format!("‖ 第 {} 章时间线提取失败：{}", chapter, err),
    );
    (false, err)
}

fn tchars_local(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn parse_plan_timeline_nodes(text: &str, allowed: &HashSet<i64>, base_order: i64) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let num_re = Regex::new(r"-?\d+").unwrap();
    for raw in text.lines() {
        let ln = raw.trim().trim_start_matches('`').trim();
        if ln.is_empty() || matches!(ln, "无" | "没有" | "无计划节点") {
            continue;
        }
        let parts: Vec<&str> = ln
            .split(|c| c == '｜' || c == '|')
            .map(|x| x.trim())
            .collect();
        let mut chapter = 0i64;
        let mut scene = 0i64;
        let mut day: Option<i64> = None;
        let mut time = String::new();
        let mut place = String::new();
        let mut who_raw = String::new();
        let mut event = String::new();
        let mut states_raw = String::new();
        for part in &parts {
            let Some((k, v)) = split_label(part) else {
                continue;
            };
            match k.as_str() {
                "章" | "章节" | "第几章" => {
                    chapter = num_re
                        .find(&v)
                        .and_then(|m| m.as_str().parse::<i64>().ok())
                        .unwrap_or(0)
                }
                "场" | "场次" | "第几场" => scene = parse_scene_no(&v),
                "故事日" | "日" | "天" | "第几天" => day = parse_day(&v),
                "时段" | "时间" => time = v,
                "地点" | "位置" => place = v,
                "人物" | "涉及人物" => who_raw = v,
                "事件" | "最重要的事" | "重要的事" => event = v,
                "状态变化" | "人物状态变化" | "状态" => states_raw = v,
                _ => {}
            }
        }
        if chapter <= 0 || !allowed.contains(&chapter) {
            continue;
        }
        let Some(day) = day else { continue };
        if day < 1 || event.trim().is_empty() {
            continue;
        }
        if scene <= 0 {
            scene = 1;
        }
        let who = clean_list(Some(&Value::String(who_raw)));
        let state_changes = clean_list(Some(&Value::String(states_raw)))
            .into_iter()
            .filter(|x| x != "无" && x != "没有" && x != "无变化")
            .collect::<Vec<_>>();
        let idx = out.len() as i64;
        out.push(json!({
            "id": format!("P{:03}-{:02}", chapter, scene),
            "day": day,
            "time": time.trim().to_string(),
            "order": base_order + idx + 1,
            "chapter": chapter,
            "scene": scene,
            "place": place.trim().to_string(),
            "who": who,
            "event": event.trim().to_string(),
            "state_changes": state_changes,
            "status": "planned",
            "locked": false,
            "source": "计划",
        }));
    }
    out
}

fn validate_plan_nodes(nodes: &[Value], base_day: i64, chapters: &[i64]) -> Result<(), String> {
    let mut prev = base_day;
    let mut seen: HashSet<i64> = HashSet::new();
    for n in nodes {
        let ch = v_i64(n.get("chapter"));
        seen.insert(ch);
        let d = v_i64(n.get("day"));
        if d < base_day {
            return Err(format!(
                "计划故事日倒退：当前/上一批已到第{}天，这里却写成第{}天",
                base_day, d
            ));
        }
        if d < prev {
            return Err(format!(
                "计划故事日倒退：上一节点第{}天，后面节点却写成第{}天",
                prev, d
            ));
        }
        prev = d;
    }
    for ch in chapters {
        if !seen.contains(ch) {
            return Err(format!("第{}章计划没有排出任何时间线节点", ch));
        }
    }
    Ok(())
}

/// 把未写章节的章节计划同步成 `[计划]` 时间线节点；已写章节的真实节点与作者锁定节点不动。
pub fn novel_timeline_plan_sync(name: &str) -> (bool, String) {
    novel_timeline_plan_sync_scope(name, None, None)
}

/// 只刷新某一章的计划时间线节点（写章回答回写计划后同步，避免旧计划时间继续冲突）。
pub fn novel_timeline_plan_sync_one(name: &str, no: i64) -> (bool, String) {
    novel_timeline_plan_sync_scope(name, Some(no), None)
}

/// 从指定章号起（含该章）往后同步未写章节的计划节点；用于重新细化某一卷时只对齐该卷及后续，
/// 不重排更早卷的计划节点。
pub fn novel_timeline_plan_sync_from(name: &str, from_no: i64) -> (bool, String) {
    novel_timeline_plan_sync_scope(name, None, Some(from_no.max(1)))
}

fn novel_timeline_plan_sync_scope(
    name: &str,
    only: Option<i64>,
    from: Option<i64>,
) -> (bool, String) {
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    let plan_obj = novel_plan(name);
    let total = v_i64(plan_obj.get("total"));
    let written: HashSet<i64> = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .collect();
    let rows = novel_plan_rows(name);
    let row_nos: HashSet<i64> = rows.iter().filter_map(|r| r["no"].as_i64()).collect();
    let mut pending: Vec<(i64, String)> = Vec::new();
    for r in rows.into_iter() {
        let no = r["no"].as_i64().unwrap_or(0);
        if no <= 0 || written.contains(&no) || r["written"].as_bool().unwrap_or(false) {
            continue;
        }
        if only.map_or(false, |x| no != x) || from.map_or(false, |f| no < f) {
            continue;
        }
        let title = r["title"].as_str().unwrap_or("");
        let events: Vec<String> = r["events"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let line = r["line"].as_str().unwrap_or("");
        let plan_line = if events.is_empty() {
            format!("第{}章 {}｜{}", no, title, line)
        } else {
            let evs = events
                .iter()
                .enumerate()
                .map(|(i, x)| format!("{}（场{}）{}", i + 1, i + 1, x))
                .collect::<Vec<_>>()
                .join("；");
            format!("第{}章 {}｜{}场｜{}", no, title, events.len(), evs)
        };
        pending.push((no, plan_line));
    }
    if total > 0 {
        let upper = total.max(row_nos.iter().copied().max().unwrap_or(0));
        for no in 1..=upper {
            if written.contains(&no) || row_nos.contains(&no) {
                continue;
            }
            if only.map_or(false, |x| no != x) || from.map_or(false, |f| no < f) {
                continue;
            }
            let hint = novel_plan_hint(name, no, Some(&plan_obj)).replace('\n', " ");
            pending.push((
                no,
                format!(
                    "第{}章（尚未细化章节计划，只有全书分卷规划）｜{}",
                    no,
                    hint.trim()
                ),
            ));
        }
    }
    pending.sort_by_key(|(no, _)| *no);
    if pending.is_empty() {
        return (
            true,
            if only.is_some() {
                "这一章不需要补计划时间线".to_string()
            } else if from.is_some() {
                "该卷及后续没有未写章节，时间线不用补计划节点".to_string()
            } else {
                "计划里没有未写章节，时间线不用补计划节点".to_string()
            },
        );
    }
    let mut total_added = 0usize;
    let base_tl = timeline_load(name);
    let mut last_day = v_i64(base_tl.get("current").and_then(|c| c.get("day"))).max(1);
    let mut last_tail = String::new();
    let boundary = only.or(from);
    if let Some(cut) = boundary {
        let mut prev_planned: Option<Value> = None;
        for e in base_tl["events"].as_array().cloned().unwrap_or_default() {
            if e.get("status").and_then(Value::as_str) == Some("planned")
                && e.get("chapter").and_then(Value::as_i64).unwrap_or(0) < cut
            {
                // 取叙事顺序上最后一个（timeline_load 已按叙事顺序排）
                prev_planned = Some(e);
            }
        }
        if let Some(e) = prev_planned {
            last_day = last_day.max(v_i64(e.get("day")));
            last_tail = format!(
                "第{}天 {}｜第{}章第{}场｜{}",
                e["day"].as_i64().unwrap_or(1),
                e["time"].as_str().unwrap_or(""),
                e["chapter"].as_i64().unwrap_or(0),
                e["scene"].as_i64().unwrap_or(0),
                e["event"].as_str().unwrap_or("")
            );
        }
    }
    let mut order_base = base_tl["events"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| e.get("order").and_then(Value::as_i64))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    for batch in pending.chunks(8) {
        let allowed: HashSet<i64> = batch.iter().map(|(no, _)| *no).collect();
        let chapters: Vec<i64> = batch.iter().map(|(no, _)| *no).collect();
        let plan_lines = batch
            .iter()
            .map(|(_, line)| line.clone())
            .collect::<Vec<_>>()
            .join("\n");
        let tl_now = timeline_load(name);
        let cur = &tl_now["current"];
        let cur_txt = format!(
            "第{}天 {}｜{}",
            v_i64(cur.get("day")).max(1),
            cur.get("time").and_then(Value::as_str).unwrap_or(""),
            cur.get("place").and_then(Value::as_str).unwrap_or("")
        );
        let base_q = format!(
            "下面是《{name}》已发生时间线、上一批已排计划时间线和未写章节计划。请给这些未写章节生成「计划时间线」（只是计划，不写正文）。\n\
要求：\n\
1. 故事时间必须从【当前真实故事时间】和【上一批计划末段】往后顺排：不能倒退；同一章内按场次顺序；跨章要按计划内容合理推进（次日/几天后/同一天），**不要把所有章都卡在同一天**；\n\
2. 每章按计划的事件/场数拆成对应行，每场一行；\n\
3. **每条一行，必须带字段名，固定这 8 段，用全角竖线「｜」分隔，不要改字段名、不要少字段、不要 JSON**：\n\
章=数字｜场=数字｜故事日=第X天｜时段=清晨/上午/中午/下午/傍晚/夜里｜地点=……｜人物=甲、乙｜事件=这一场要发生的核心事件（不超过40字）｜状态变化=人物：旧→新（多条用分号，没有写无）\n\
4. 场次从 1 开始；人物只写本场在场角色标准姓名（顿号分隔）；地点按计划/上下文推断且只写场所（不要把人物名/事件写进地点或人物）；\n\
5. 本批若某章标了「尚未细化章节计划，只有全书分卷规划」：不要跳过该章，也不要编出新分卷；按该章所在分卷规划和前后计划衔接，只生成 1 条概略计划节点（场=1），事件写该章要推进的核心节点；\n\
6. 不要解释、不要标题、不要写正文；没有计划只输出「无」。\n\n\
【当前真实故事时间】\n{cur_txt}\n\n\
【上一批计划末段】\n{}\n\n\
【本批未写章节计划】\n{}\n",
            if last_tail.is_empty() {
                "（无）"
            } else {
                &last_tail
            },
            plan_lines
        );
        let mut last_err = String::new();
        let mut last_txt = String::new();
        let mut nodes: Vec<Value> = Vec::new();
        for attempt in 0..3 {
            let q = if attempt == 0 {
                base_q.clone()
            } else {
                format!(
                    "{}\n\n【上一次输出不合格】{}\n请严格按「章=｜场=｜故事日=｜时段=｜地点=｜人物=｜事件=｜状态变化=」重新输出；上一次输出片段：{}",
                    base_q,
                    last_err,
                    tchars_local(&last_txt, 500)
                )
            };
            let r = match chat_auto(
                &q,
                "你是中文网络小说的细纲编辑，只输出计划时间线节点，不写正文，不解释，不用客套话。",
                MAX_OUT,
                0.25,
            ) {
                Ok(r) => r,
                Err(e) => {
                    last_err = format!("调用失败：{}", e);
                    continue;
                }
            };
            if r.think_only {
                last_err = "只输出了思考块，没有计划节点".to_string();
                continue;
            }
            if r.finish == "length" {
                last_err = format!(
                    "计划时间线输出到上限被截断（finish=length，{} token）",
                    r.tokens
                );
                continue;
            }
            let text = r.text.trim().to_string();
            last_txt = text.clone();
            let parsed = parse_plan_timeline_nodes(&text, &allowed, order_base);
            if parsed.is_empty() {
                last_err = "没按「字段名=值｜…」格式返回可解析计划节点".to_string();
                continue;
            }
            if let Err(e) = validate_node_fields(&parsed) {
                last_err = e;
                continue;
            }
            if let Err(e) = validate_plan_nodes(&parsed, last_day, &chapters) {
                last_err = e;
                continue;
            }
            nodes = parsed;
            break;
        }
        if nodes.is_empty() {
            return (
                false,
                format!(
                    "计划时间线生成失败（第{}章起）：{}",
                    chapters.first().copied().unwrap_or(0),
                    last_err
                ),
            );
        }
        let mut tl = timeline_load(name);
        let mut evs = tl["events"].as_array().cloned().unwrap_or_default();
        let locked_ch: HashSet<i64> = evs
            .iter()
            .filter(|e| e.get("status").and_then(Value::as_str) == Some("planned"))
            .filter(|e| e.get("locked").and_then(Value::as_bool).unwrap_or(false))
            .filter_map(|e| e.get("chapter").and_then(Value::as_i64))
            .collect();
        evs.retain(|e| {
            let is_planned = e.get("status").and_then(Value::as_str) == Some("planned");
            let ch = e.get("chapter").and_then(Value::as_i64).unwrap_or(0);
            !(is_planned && allowed.contains(&ch) && !locked_ch.contains(&ch))
        });
        let mut added = 0usize;
        for n in nodes {
            let ch = n.get("chapter").and_then(Value::as_i64).unwrap_or(0);
            if locked_ch.contains(&ch) {
                continue;
            }
            if let Some(d) = n.get("day").and_then(Value::as_i64) {
                last_day = d;
            }
            last_tail = format!(
                "第{}天 {}｜第{}章第{}场｜{}",
                n["day"].as_i64().unwrap_or(1),
                n["time"].as_str().unwrap_or(""),
                n["chapter"].as_i64().unwrap_or(0),
                n["scene"].as_i64().unwrap_or(0),
                n["event"].as_str().unwrap_or("")
            );
            order_base += 1;
            let mut node = n;
            node["order"] = json!(order_base);
            evs.push(node);
            added += 1;
        }
        tl["events"] = Value::Array(evs);
        let (ok, msg) = timeline_save(name, &tl);
        if !ok {
            return (false, msg);
        }
        total_added += added;
    }
    if total_added == 0 {
        return (true, "计划时间线没有新增节点".to_string());
    }
    act_log(
        "小说工坊",
        &format!(
            "‖ 《{}》计划时间线：已生成 {} 条计划节点",
            name, total_added
        ),
    );
    (
        true,
        format!("已按计划补齐时间线：{} 条计划节点", total_added),
    )
}

/// 从头重建整本书的时间线（导入/重读/手动点重建）；之后按未写章节计划补 [计划] 节点。
pub fn novel_timeline_rebuild(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节", name));
    }
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    let old_tl = timeline_load(name);
    let written_set: HashSet<i64> = chs.iter().filter_map(|p| novel_chapter_no(p)).collect();
    let old_events = old_tl["events"].as_array().cloned().unwrap_or_default();
    let old_planned: Vec<Value> = old_events
        .iter()
        .cloned()
        .filter(|e| e.get("status").and_then(Value::as_str) == Some("planned"))
        .filter(|e| !written_set.contains(&e.get("chapter").and_then(Value::as_i64).unwrap_or(0)))
        .collect();
    let _ = timeline_clear(name);
    let mut okn = 0usize;
    let mut fails: Vec<String> = Vec::new();
    let mut keep_failed: Vec<Value> = Vec::new();
    for (i, p) in chs.iter().enumerate() {
        if stop() {
            return (false, format!("已取消：时间线只建到第 {} 章", i));
        }
        let no = novel_chapter_no(p).unwrap_or(0);
        progress(
            &format!("时间线：正在读第 {}/{} 章…", i + 1, chs.len()),
            0.04 + 0.86 * (i as f64) / (chs.len() as f64),
        );
        let body = _read(p);
        let (ok, msg) = timeline_apply_chapter(name, no, &body);
        if ok {
            okn += 1;
        } else if !msg.is_empty() {
            fails.push(format!("第{}章：{}", no, msg));
            for e in &old_events {
                if v_i64(e.get("chapter")) == no
                    && e.get("status").and_then(Value::as_str) != Some("planned")
                {
                    keep_failed.push(e.clone());
                }
            }
        }
    }
    if !old_planned.is_empty() || !keep_failed.is_empty() {
        let mut tl = timeline_load(name);
        let mut evs = tl["events"].as_array().cloned().unwrap_or_default();
        evs.extend(keep_failed);
        evs.extend(old_planned);
        tl["events"] = Value::Array(evs);
        let _ = timeline_save(name, &tl);
    }
    progress("时间线：正在按未写章节计划补齐计划节点…", 0.93);
    let (plan_ok, plan_msg) = novel_timeline_plan_sync(name);
    progress("时间线：已保存", 1.0);
    if okn == 0 {
        let extra = if plan_msg.is_empty() {
            String::new()
        } else {
            format!("；{}", plan_msg)
        };
        return (
            false,
            format!(
                "时间线重建没有成功提取任何章节{}{}",
                if fails.is_empty() {
                    String::new()
                } else {
                    format!(
                        "（{}）",
                        fails.iter().take(2).cloned().collect::<Vec<_>>().join("；")
                    )
                },
                extra
            ),
        );
    }
    let plan_note = if plan_msg.is_empty() {
        String::new()
    } else if plan_ok {
        format!("；{}", plan_msg)
    } else {
        format!("；⚠ 计划时间线没补完：{}", plan_msg)
    };
    act_log(
        "小说工坊",
        &format!(
            "《{}》时间线重建完成：{} 章处理成功{}",
            name, okn, plan_note
        ),
    );
    if !plan_ok {
        return (
            false,
            format!(
                "时间线已重建 {} 章，但{}",
                okn,
                plan_note.trim_start_matches('；')
            ),
        );
    }
    (
        true,
        format!(
            "时间线已重建：{} 章处理成功{}{}",
            okn,
            if fails.is_empty() {
                String::new()
            } else {
                format!("（{} 章失败）", fails.len())
            },
            plan_note
        ),
    )
}

#[cfg(test)]
mod timeline_tests {
    use super::*;

    #[test]
    fn 时间线节点解析与排序() {
        let t = "第3天｜下午｜2｜书房｜张三、李四｜张三把钥匙交给李四｜张三：怀疑→放心；李四：紧张→安心\n第2天｜夜里｜1｜客厅｜张三｜张三发现门锁被换｜无\n无";
        let (nodes, _) = parse_timeline_nodes(t, 12);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0]["day"], 3);
        assert_eq!(nodes[0]["chapter"], 12);
        assert_eq!(nodes[0]["scene"], 2);
        assert_eq!(nodes[0]["who"][1], "李四");
        assert_eq!(nodes[0]["state_changes"][0], "张三：怀疑→放心");
        let tl = timeline_normalize(
            json!({"events": [nodes[0].clone(), nodes[1].clone()], "current": {}}),
        );
        assert_eq!(tl["events"][0]["day"], 2);
        assert_eq!(tl["current"]["day"], 3);
        assert_eq!(tl["current"]["time"], "下午");
    }

    #[test]
    fn 带字段名格式与串场纠正() {
        let t = "故事日=第5天｜时段=傍晚｜场次=第5章第1场｜地点=书房｜人物=甲、乙｜事件=甲把钥匙交给乙｜状态变化=甲：怀疑→放心\n第5天｜第5章第2场｜走廊｜甲、乙｜争执结束｜无";
        let (nodes, _) = parse_timeline_nodes(t, 5);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0]["day"], 5);
        assert_eq!(nodes[0]["scene"], 1);
        assert_eq!(nodes[0]["time"], "傍晚");
        assert_eq!(nodes[1]["scene"], 2);
        assert_eq!(nodes[1]["time"], "");
        assert_eq!(nodes[0]["event"], "甲把钥匙交给乙");
    }

    #[test]
    fn 计划节点不推进当前故事时间() {
        let tl = timeline_normalize(json!({"events": [
            json!({"day": 3, "time": "傍晚", "chapter": 5, "event": "已发生"}),
            json!({"day": 8, "time": "上午", "chapter": 9, "status": "planned", "event": "计划"})
        ]}));
        assert_eq!(tl["current"]["day"], 3);
        assert_eq!(tl["events"][1]["status"], "planned");
    }

    #[test]
    fn 故事日显示第几年第几天() {
        assert_eq!(story_day_label(1), "第1年 第1天");
        assert_eq!(story_day_label(280), "第1年 第280天");
        assert_eq!(story_day_label(365), "第1年 第365天");
        assert_eq!(story_day_label(366), "第2年 第1天");
        assert_eq!(story_day_label(731), "第3年 第1天");
        assert_eq!(story_day_label(3650000), "第10000年 第365天");
    }

    #[test]
    fn 时间校验解析只认有效时段() {
        assert_eq!(
            parse_review_period("时间推进=1\n时段=清晨").as_deref(),
            Some("清晨")
        );
        assert_eq!(parse_review_period("时段：夜里").as_deref(), Some("夜里"));
        assert!(parse_review_period("时段=3").is_none());
        assert!(parse_review_period("时段=").is_none());
    }

    #[test]
    fn 缺时段或数字时段会被模型校验打回() {
        let bad_missing = parse_timeline_nodes(
            "时间推进=0\n故事日=第2天｜时段=｜场次=1｜地点=车内｜人物=甲｜事件=甲开车｜状态变化=无",
            14,
        )
        .0;
        assert!(validate_node_times(&bad_missing).is_some());
        let bad_num = parse_timeline_nodes(
            "故事日=第2天｜时段=3｜场次=1｜地点=车内｜人物=甲｜事件=甲开车｜状态变化=无",
            14,
        )
        .0;
        assert!(validate_node_times(&bad_num).is_some());
        let good = parse_timeline_nodes(
            "故事日=第3天｜时段=上午｜场次=1｜地点=车内｜人物=甲｜事件=甲开车｜状态变化=无",
            14,
        )
        .0;
        assert!(validate_node_times(&good).is_none());
    }

    #[test]
    fn 跨夜规则交给模型校验而不是程序改数据() {
        assert!(time_crosses_next_day("夜里", "清晨"));
        assert!(time_crosses_next_day("深夜", "上午"));
        assert!(!time_crosses_next_day("清晨", "上午"));
        assert!(needs_time_rollover_review(Some(0), "夜里", "清晨"));
        assert!(needs_time_rollover_review(None, "夜里", "清晨"));
        assert!(!needs_time_rollover_review(Some(1), "夜里", "清晨"));
        assert!(!needs_time_rollover_review(Some(5), "夜里", "清晨"));
        assert!(!needs_time_rollover_review(Some(0), "清晨", "上午"));
        let tl = timeline_normalize(json!({"events": [
            {"day": 2, "time": "夜里", "chapter": 12, "scene": 1, "event": "a", "status": "actual"},
            {"day": 2, "time": "清晨", "chapter": 13, "scene": 1, "event": "b", "status": "actual"}
        ], "current": {"day": 2, "time": "清晨"}}));
        assert_eq!(tl["events"][0]["day"], 2);
        assert_eq!(tl["events"][1]["day"], 2);
        assert_eq!(tl["current"]["day"], 2);
    }

    #[test]
    fn 本章推进天数按现实换算校正节点() {
        assert_eq!(
            parse_timeline_advance("时间推进=280\n故事日=第2天｜..."),
            Some(280)
        );
        assert_eq!(parse_timeline_advance("时间推进=10个月"), Some(300));
        assert_eq!(parse_timeline_advance("时间推进=约2年"), Some(730));
        assert_eq!(parse_timeline_advance("时间推进=3周"), Some(21));
        assert_eq!(parse_timeline_advance("时间推进=2.5个月"), Some(75));
        let mut nodes = vec![
            json!({"day": 2, "chapter": 10, "scene": 1, "status": "actual"}),
            json!({"day": 3, "chapter": 10, "scene": 2, "status": "actual"}),
        ];
        apply_chapter_advance(&mut nodes, 100, Some(280));
        assert_eq!(nodes[0]["day"], 380);
        assert_eq!(nodes[1]["day"], 381);
        let mut fb = vec![
            json!({"day": 5, "chapter": 10, "scene": 1, "status": "flashback"}),
            json!({"day": 2, "chapter": 10, "scene": 2, "status": "actual"}),
        ];
        apply_chapter_advance(&mut fb, 10, Some(30));
        assert_eq!(fb[0]["day"], 5);
        assert_eq!(fb[1]["day"], 40);
    }

    #[test]
    fn 序章闪前节点不改主线当前时间() {
        let (nodes, _) = parse_timeline_nodes(
            "故事日=第100天｜时段=夜里｜场次=1｜地点=战场｜人物=甲｜事件=【闪前】大战｜状态变化=无",
            1,
        );
        assert_eq!(nodes[0]["status"], "preview");
        assert!(!nodes[0]["event"].as_str().unwrap_or("").contains("闪前"));
        let tl = timeline_normalize(json!({"events": [
            json!({"day":100,"chapter":1,"scene":1,"event":"序章大战","status":"preview"}),
            json!({"day":1,"chapter":2,"scene":1,"event":"回到起点","status":"actual"})
        ], "current": {}}));
        assert_eq!(tl["current"]["day"], 1);
        assert_eq!(tl["events"][0]["chapter"], 1);
        assert_eq!(tl["events"][1]["chapter"], 2);
    }

    #[test]
    fn 时间跳转按叙事顺序记录且不重排旧节点() {
        let tl = timeline_normalize(json!({"events": [
            json!({"id":"T010-01","day":5,"time":"傍晚","chapter":10,"scene":1,"order":1,"event":"正常推进","status":"actual"}),
            json!({"id":"T010-02","day":2,"time":"上午","chapter":10,"scene":2,"order":2,"event":"回到第2天","status":"jump"}),
            json!({"id":"T010-03","day":2,"time":"傍晚","chapter":10,"scene":3,"order":3,"event":"从第2天继续","status":"actual"})
        ], "current": {}}));
        assert_eq!(tl["events"][0]["day"], 5);
        assert_eq!(tl["events"][1]["day"], 2);
        assert_eq!(tl["events"][1]["status"], "jump");
        assert_eq!(tl["current"]["day"], 2);
        let (nodes, _) = parse_timeline_nodes(
            "故事日=第2天｜时段=上午｜场次=2｜地点=旧宅｜人物=甲｜事件=【时间跳转】回到过去｜状态变化=无",
            10,
        );
        assert_eq!(nodes[0]["status"], "jump");
        assert!(
            !nodes[0]["event"]
                .as_str()
                .unwrap_or("")
                .contains("时间跳转")
        );
    }

    #[test]
    fn 时间线回忆不倒退当前故事时间() {
        let t = "第1天｜夜里｜1｜旧宅｜张三｜【回忆】张三小时候搬进旧宅｜无";
        let (nodes, _) = parse_timeline_nodes(t, 13);
        assert_eq!(nodes[0]["status"], "flashback");
        assert!(!nodes[0]["event"].as_str().unwrap_or("").contains("回忆"));
        let tl = timeline_normalize(
            json!({"events": [json!({"day":4,"time":"傍晚","chapter":12,"event":"前事"}), nodes[0].clone()], "current":{"day":4,"time":"傍晚","place":"家"}}),
        );
        assert_eq!(tl["current"]["day"], 4);
    }
}
