//! 独立时间线：结构化时间轴（故事日/时段/事件/人物状态变化）+ 写章注入与章后更新。
use super::*;
use regex::Regex;
use serde_json::{json, Value};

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
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|x| x as i64)).unwrap_or(0),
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
    let raw_events = v.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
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
        let id0 = e.get("id").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let id = if id0.is_empty() { format!("T{:03}", idx + 1) } else { id0 };
        let status = match e.get("status").and_then(Value::as_str).unwrap_or("actual") {
            "planned" | "计划" => "planned",
            "flashback" | "回忆" => "flashback",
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
    events.sort_by(|a, b| {
        let ka = (
            v_i64(a.get("day")),
            v_i64(a.get("order")),
            v_i64(a.get("chapter")),
            a.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
        );
        let kb = (
            v_i64(b.get("day")),
            v_i64(b.get("order")),
            v_i64(b.get("chapter")),
            b.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
        );
        ka.cmp(&kb)
    });
    // 当前故事时间：优先取最后一个已发生（非回忆）节点；没有就从已有 current 兜底。
    let last_actual = events
        .iter()
        .rev()
        .find(|e| e.get("status").and_then(Value::as_str) != Some("flashback"));
    let cur_raw = v.get("current").cloned().unwrap_or(json!({}));
    let mut day = v_i64(cur_raw.get("day"));
    let mut time = cur_raw.get("time").and_then(Value::as_str).unwrap_or("").to_string();
    let mut place = cur_raw.get("place").and_then(Value::as_str).unwrap_or("").to_string();
    if let Some(la) = last_actual {
        let ld = v_i64(la.get("day"));
        if ld >= day {
            day = ld;
            time = la.get("time").and_then(Value::as_str).unwrap_or("").to_string();
            place = la.get("place").and_then(Value::as_str).unwrap_or("").to_string();
        }
    }
    if day <= 0 {
        day = events.first().map(|e| v_i64(e.get("day"))).unwrap_or(1).max(1);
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
    if e["locked"].as_bool().unwrap_or(false) {
        tag.push_str("[作者锁定] ");
    }
    let loc = if ch > 0 {
        if sc > 0 { format!("第{}章第{}场", ch, sc) } else { format!("第{}章", ch) }
    } else {
        "未绑章".to_string()
    };
    format!(
        "- 第{}天 {}{}｜{}｜{}｜人物：{}｜事件：{}{}",
        day,
        time,
        if time.is_empty() { "" } else { "" },
        loc,
        if place.is_empty() { "（地点空）" } else { place },
        if who.is_empty() { "（未写）" } else { &who },
        { let t = format!("{}{}", tag, event.trim()); t },
        if scs.is_empty() { String::new() } else { format!("｜状态变化：{}", scs.join("；")) }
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
当前故事时间：第{}天{}{}\n\
最近节点（按时间顺序）：\n{}\n\
规则：下一章默认从当前故事时间往后推进；正文里的「次日/三天后/一周后」等相对时间必须按当前故事时间换算成绝对故事日；没有明确回忆/倒叙标记，不得让故事日倒退，不得重复已发生的同一事件；本章计划/草稿的时间若与当前时间冲突，必须先在草稿问题里指出并由作者拍板。\n\n",
        cur_day,
        if cur_time.is_empty() { String::new() } else { format!(" {}", cur_time) },
        if cur_place.is_empty() { String::new() } else { format!("｜{}", cur_place) },
        lines
    )
}

fn parse_day(s: &str) -> Option<i64> {
    let re = Regex::new(r"(?:第\s*)?(-?\d+)\s*天?").ok()?;
    re.captures(s.trim()).and_then(|c| c.get(1)).and_then(|m| m.as_str().parse::<i64>().ok())
}

/// 解析模型按行返回的时间节点：`第X天｜时段｜场次｜地点｜人物｜事件｜状态变化`
pub fn parse_timeline_nodes(text: &str, chapter: i64) -> (Vec<Value>, bool) {
    let mut out: Vec<Value> = Vec::new();
    let mut saw_none = false;
    for raw in text.lines() {
        let ln = raw.trim().trim_start_matches('-').trim().trim_start_matches('*').trim();
        if ln.is_empty() {
            continue;
        }
        if matches!(ln, "无" | "没有" | "无重要节点" | "无时间节点") || ln.starts_with("无（") {
            saw_none = true;
            continue;
        }
        let parts: Vec<&str> = ln.split(|c| c == '｜' || c == '|').map(|x| x.trim()).collect();
        if parts.len() < 6 {
            continue;
        }
        let Some(day) = parse_day(parts[0]) else { continue };
        if day < 1 {
            continue;
        }
        let time = parts[1].to_string();
        let scene = parts[2]
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<i64>()
            .unwrap_or(0);
        let place = parts[3].to_string();
        let who = clean_list(Some(&Value::String(parts[4].to_string())));
        let mut event = parts[5].trim().to_string();
        if event.is_empty() {
            continue;
        }
        let mut status = "actual";
        if event.contains("【回忆】") || event.contains("[回忆]") || event.starts_with("回忆") {
            status = "flashback";
            event = event
                .replace("【回忆】", "")
                .replace("[回忆]", "")
                .trim()
                .trim_start_matches(['：', ':'])
                .trim()
                .to_string();
        }
        let state_changes = if parts.len() >= 7 {
            clean_list(Some(&Value::String(parts[6].to_string())))
                .into_iter()
                .filter(|x| x != "无" && x != "没有")
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        out.push(json!({
            "id": format!("T{:03}-{:02}", chapter, out.len() + 1),
            "day": day,
            "time": time,
            "order": out.len() + 1,
            "chapter": chapter,
            "scene": scene,
            "place": place,
            "who": who,
            "event": event,
            "state_changes": state_changes,
            "status": status,
            "locked": false,
            "source": "正文",
        }));
        if out.len() >= 8 {
            break;
        }
    }
    (out, saw_none)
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
    let cur_txt = format!(
        "第{}天 {}｜{}",
        cur["day"].as_i64().unwrap_or(1),
        cur["time"].as_str().unwrap_or(""),
        cur["place"].as_str().unwrap_or("")
    );
    let q = format!(
        "下面是《{name}》已有时间线和第 {chapter} 章正文。请只提取本章最重要的时间线节点（最多 8 条）。\n\
要求：\n\
1. 只记重要事件和会改变人物状态/关系/身份/地点的事，不要记闲聊和重复描写；\n\
2. 故事日必须写成整数「第X天」，并根据当前故事时间和正文里的「次日/第二天/三天后/一周后」等相对时间推算绝对故事日；没有明确依据不要乱跳；\n\
3. 如果正文明确是回忆/倒叙，事件前加「【回忆】」，故事日可早于当前；\n\
4. 每条一行，严格 7 段，用全角竖线「｜」分隔：\n\
第X天｜时段｜场次｜地点｜人物1、人物2｜最重要的事件（不超过60字）｜人物状态变化（人物：旧→新，多条用分号；没有写无）\n\
5. 场次写本章第几场（整数）；人物写标准姓名；不要输出解释、标题或 JSON。\n\
6. 本章没有任何值得记的重要节点，只输出「无」。\n\n\
【当前故事时间】\n{cur_txt}\n\n\
【已有时间线（最近节点）】\n{}\n\n\
【第 {chapter} 章正文】\n{}",
        if hist.is_empty() { "（暂无）" } else { &hist },
        tchars_local(body, 12000)
    );
    let r = match chat_auto(
        &q,
        "你是中文网络小说的细纲编辑，只输出时间线节点，不写正文，不解释，不用客套话。",
        1400,
        0.2,
    ) {
        Ok(r) => r,
        Err(e) => return (false, format!("时间线提取调用失败：{}", e)),
    };
    if r.think_only {
        return (false, "时间线提取没有返回内容".to_string());
    }
    let text = r.text.trim().to_string();
    let (nodes, saw_none) = parse_timeline_nodes(&text, chapter);
    if nodes.is_empty() && !saw_none {
        return (false, format!("时间线没按格式返回：{}", tchars_local(&text, 80)));
    }
    let mut merged = tl["events"].as_array().cloned().unwrap_or_default();
    merged.retain(|e| v_i64(e.get("chapter")) != chapter);
    merged.extend(nodes.clone());
    let mut next = tl.clone();
    next["events"] = Value::Array(merged);
    // current 由 normalize 按最后非回忆节点推导；如果模型只给了回忆，current 保持原样。
    let mut cur_day = v_i64(cur.get("day")).max(1);
    if let Some(last) = nodes
        .iter()
        .rev()
        .find(|e| e.get("status").and_then(Value::as_str) != Some("flashback"))
    {
        let d = v_i64(last.get("day"));
        if d > cur_day {
            cur_day = d;
        }
        next["current"] = json!({
            "day": d,
            "time": last.get("time").and_then(Value::as_str).unwrap_or(""),
            "place": last.get("place").and_then(Value::as_str).unwrap_or("")
        });
    }
    let (ok, msg) = timeline_save(name, &next);
    if ok && !nodes.is_empty() {
        act_log(
            "小说工坊",
            &format!(
                "‖ 第 {} 章时间线：{} 条节点（{}）",
                chapter,
                nodes.len(),
                tchars_local(&nodes.iter().map(ev_line).collect::<Vec<_>>().join("；"), 180)
            ),
        );
    }
    (ok, if nodes.is_empty() { "时间线：本章无重要节点".to_string() } else { format!("时间线：{} 条节点", nodes.len()) })
}

fn tchars_local(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// 从头重建整本书的时间线（导入/重读/手动点重建）。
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
    let _ = timeline_clear(name);
    let mut okn = 0usize;
    let mut nodes_n = 0usize;
    for (i, p) in chs.iter().enumerate() {
        if stop() {
            return (false, format!("已取消：时间线只建到第 {} 章", i));
        }
        let no = novel_chapter_no(p).unwrap_or(0);
        progress(
            &format!("时间线：正在读第 {}/{} 章…", i + 1, chs.len()),
            (i as f64) / (chs.len() as f64),
        );
        let body = _read(p);
        let (ok, msg) = timeline_apply_chapter(name, no, &body);
        if ok {
            okn += 1;
            if let Some(x) = msg.chars().find(|c| c.is_ascii_digit()) {
                let _ = x;
            }
        }
    }
    if let Ok(tl) = serde_json::from_str::<Value>(&_read(&timeline_path(name))) {
        nodes_n = tl["events"].as_array().map(|a| a.len()).unwrap_or(0);
    }
    progress("时间线：已保存", 1.0);
    let _ = nodes_n;
    if okn == 0 {
        return (false, "时间线重建没有成功提取任何章节".to_string());
    }
    act_log(
        "小说工坊",
        &format!("《{}》时间线重建完成：{} 章处理成功", name, okn),
    );
    (true, format!("时间线已重建：{} 章处理成功", okn))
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
        let tl = timeline_normalize(json!({"events": [nodes[0].clone(), nodes[1].clone()], "current": {}}));
        assert_eq!(tl["events"][0]["day"], 2);
        assert_eq!(tl["current"]["day"], 3);
        assert_eq!(tl["current"]["time"], "下午");
    }

    #[test]
    fn 时间线回忆不倒退当前故事时间() {
        let t = "第1天｜夜里｜1｜旧宅｜张三｜【回忆】张三小时候搬进旧宅｜无";
        let (nodes, _) = parse_timeline_nodes(t, 13);
        assert_eq!(nodes[0]["status"], "flashback");
        assert!(!nodes[0]["event"].as_str().unwrap_or("").contains("回忆"));
        let tl = timeline_normalize(json!({"events": [json!({"day":4,"time":"傍晚","chapter":12,"event":"前事"}), nodes[0].clone()], "current":{"day":4,"time":"傍晚","place":"家"}}));
        assert_eq!(tl["current"]["day"], 4);
    }
}
