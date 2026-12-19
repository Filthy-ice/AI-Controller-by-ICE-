//! n11::novel_scene_ledger
use super::*;

// ---------------------------------------------------------------- 场景账

/// 旧版 `novel_scene_ledger`：任务单 → 逐场账。
pub fn novel_scene_ledger(task: Option<&Value>, people: &[Value]) -> Vec<Value> {
    let mut scenes: Vec<Value> = Vec::new();
    let mut carry: Vec<Value> = Vec::new();
    let events: Vec<Value> = task
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for (idx, evv) in events.iter().enumerate() {
        let i = idx + 1;
        let ev = evv.as_str().unwrap_or("").to_string();
        let mut who: Vec<Value> = people
            .iter()
            .filter(|p| {
                let nm = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
                !nm.is_empty() && ev.contains(nm)
            })
            .cloned()
            .collect();
        if who.is_empty() && !carry.is_empty() {
            who = carry.clone();
        }
        if !who.is_empty() {
            carry = who.clone();
        }
        let moods: Vec<Value> = task
            .and_then(|t| t.get("moods"))
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let mood: String = if i <= moods.len() {
            moods[i - 1].as_str().unwrap_or("").to_string()
        } else {
            task.and_then(|t| t.get("mood"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let mut places: Vec<String> = Vec::new();
        for p in &who {
            if let Some(pl) = p.get("place").and_then(|v| v.as_str()) {
                if !pl.is_empty() && !places.contains(&pl.to_string()) {
                    places.push(pl.to_string());
                }
            }
        }
        let pnames: Vec<String> = who
            .iter()
            .map(|p| {
                p.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            })
            .collect();
        scenes.push(json!({
            "no": i,
            "event": ev,
            "mood": mood,
            "people": pnames,
            "place": places.join("、")
        }));
    }
    scenes
}

/// 旧版 `novel_scene_block`：注入提示词用的场景账＋位置约束。→ (文本块, info{scenes,people,hook})。
pub fn novel_scene_block(name: &str, n: i64, task: Option<&Value>, c: &Value) -> (String, Value) {
    let _ = (name, n);
    let state_txt = c.get("人物状态").and_then(|v| v.as_str()).unwrap_or("");
    let people = state_people(state_txt);
    let scenes = novel_scene_ledger(task, &people);
    let hook = task
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let info = json!({
        "scenes": scenes.len(),
        "people": people.len(),
        "hook": hook
    });
    if scenes.is_empty() {
        return (String::new(), info);
    }
    let mut rows: Vec<String> = Vec::new();
    for s in &scenes {
        let ppl: Vec<String> = s
            .get("people")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let ppl_s = ppl.join("、");
        let mood_s = vstr(&s["mood"]);
        let place_s = vstr(&s["place"]);
        rows.push(format!(
            "第{}场｜事件：{}｜要演：{}｜在场：{}｜地点：{}",
            vi(&s["no"]),
            vstr(&s["event"]),
            if mood_s.is_empty() {
                "（没定）"
            } else {
                &mood_s
            },
            if ppl_s.is_empty() {
                "（事件里没点名，承上一场）"
            } else {
                &ppl_s
            },
            if place_s.is_empty() {
                "（人物状态里没写位置，按事件里写的地方）"
            } else {
                &place_s
            }
        ));
    }
    let mut blk = format!(
        "【这一章的场景账——按这个顺序演，一场都不许少、不许重、不许调换】\n{}\n\
每一场至少做两件事：推进这件事 ＋ 让一个人的想法或关系变一点。已经演过的那一场不许再演一遍。\
每一场开头先把上一场还悬着的人、话、事交代完，再进这一场的事件（本章第一场接的是上一章末尾那一场）；\
已经收干净的不许重复交代。场与场之间的切换要在时间、地点、因果上接得住，跳了时间就在开头那一笔里交代。\n",
        rows.join("\n")
    );
    if !hook.is_empty() {
        blk.push_str(&format!(
            "这一章的钩子：{} —— 整章里要写到这件事（放在哪一场都行，不必是最后一句）；\
写到自然的地方就带出来，别用写景或抒情概括（「小镇显得格外安静又冷清」这类）去冲它。\n",
            hook
        ));
    }
    let placed: Vec<&Value> = people
        .iter()
        .filter(|p| {
            p.get("place")
                .and_then(|v| v.as_str())
                .map(|s| !s.is_empty())
                .unwrap_or(false)
        })
        .collect();
    if !placed.is_empty() {
        blk.push_str("\n【人物现在在哪——不许凭空换地方】\n");
        blk.push_str(
            &placed
                .iter()
                .map(|p| {
                    format!(
                        "{}（{}）：{}",
                        p.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                        p.get("role").and_then(|v| v.as_str()).unwrap_or(""),
                        p.get("place").and_then(|v| v.as_str()).unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"),
        );
        blk.push_str(
            "\n谁要从一个地方到另一个地方，正文里必须写出他怎么去的、什么时候到的；\
不许上一句还在家里、下一句已经在店里说话。位置只作参考：剧情需要他再次进门，就写清他什么时候出去、怎么回来的；\
不许凭空换地方，也不许一句话里从别处出现。\n",
        );
    }
    (format!("{}\n", blk), info)
}
