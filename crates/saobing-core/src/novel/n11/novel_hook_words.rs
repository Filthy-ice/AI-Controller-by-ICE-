//! n11::novel_hook_words
use super::*;

// ---------------------------------------------------------------- 章末钩子

/// 旧版 `novel_hook_words`：钩子那句话里的实词（≥2 字的汉字串）。
pub fn novel_hook_words(hook: &str) -> Vec<String> {
    let stop = [
        "这一章",
        "章末",
        "钩子",
        "留下",
        "悬念",
        "读者",
        "这一场",
        "最后",
    ];
    let split_re = Regex::new(r"[的了上里中和与、，,。；;：:！？\s]+").unwrap();
    let word_re = Regex::new(r"[\u{4e00}-\u{9fff}]{2,}").unwrap();
    let mut out: Vec<String> = Vec::new();
    for seg in split_re.split(hook) {
        for m in word_re.find_iter(seg) {
            let w = m.as_str();
            if !stop.contains(&w) && !out.iter().any(|x| x == w) {
                out.push(w.to_string());
            }
        }
    }
    out
}

/// 旧版 `novel_hook_in_text`：钩子有没有在整章里写到。
pub fn novel_hook_in_text(body: &str, hook: &str) -> bool {
    let h = _style_norm(hook);
    let b = _style_norm(body);
    if h.is_empty() {
        return true;
    }
    let hc: Vec<char> = h.chars().collect();
    if hc.len() < 4 {
        return b.contains(&h);
    }
    let mut grams: HashSet<String> = HashSet::new();
    for i in 0..hc.len() - 1 {
        grams.insert(hc[i..i + 2].iter().collect::<String>());
    }
    let hit = grams.iter().filter(|g| b.contains(g.as_str())).count();
    (hit as f64) / (grams.len() as f64) >= 0.5
}

/// 旧版 `novel_hook_at_end`：章末钩子有没有落在篇尾。→ (ok, 说明, 命中的词)。
pub fn novel_hook_at_end(body: &str, hook: &str, tail: usize) -> (bool, String, Vec<String>) {
    let ws = novel_hook_words(hook);
    if ws.is_empty() {
        return (true, String::new(), Vec::new());
    }
    let para_re = Regex::new(r"\n\s*\n").unwrap();
    let paras: Vec<&str> = para_re
        .split(body.trim())
        .filter(|p| !p.trim().is_empty())
        .collect();
    let last = paras
        .last()
        .map(|p| ws_re().replace_all(p, "").into_owned())
        .unwrap_or_default();
    let end = if tail == 0 {
        last.clone()
    } else {
        tail_n(&last, tail)
    };
    let date_re = Regex::new(
        r"\d{1,4}\s*月\s*\d{1,2}\s*日|\d{4}[-/.]\d{1,2}[-/.]\d{1,2}|「?[\d一二三四五六七八九十]{1,4}月[\d一二三四五六七八九十]{1,2}日",
    )
    .unwrap();
    let dm: Option<String> = if !last.is_empty() && ch_len(&last) <= 12 {
        date_re.find(&last).map(|m| m.as_str().to_string())
    } else {
        None
    };
    let mut hit: Vec<String> = Vec::new();
    let mut miss: Vec<String> = Vec::new();
    for w in &ws {
        if end.contains(w.as_str()) {
            hit.push(w.clone());
        } else if dm.is_some() && (w == "日期" || w == "日子" || w == "时间") {
            hit.push(w.clone());
        } else {
            miss.push(w.clone());
        }
    }
    if miss.is_empty() {
        let mut why = format!(
            "篇尾那一段（{} 字）里提到：{}",
            ch_len(&end),
            hit.join("、")
        );
        if let Some(d) = &dm {
            why.push_str(&format!("（篇尾以日期落钩：{}）", d));
        }
        return (true, why, hit);
    }
    (
        false,
        format!(
            "计划要的章末钩子是「{}」，可篇尾那一段（{} 字）里没提到：{}——最后一句落在别的事上了",
            hook,
            ch_len(&end),
            miss.join("、")
        ),
        hit,
    )
}

/// 旧版 `novel_hook_last_line`：把章末钩子那条提醒放到提示词最末一行。
pub fn novel_hook_last_line(task: Option<&Value>) -> String {
    let h = task
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if h.is_empty() {
        return String::new();
    }
    format!(
        "\n\n最后再提醒一次：这一章的钩子是「{}」——整章里要写到这件事（放在哪一场都行）；\
如果前面还没写到，就写在这一场里，写完就停在钩子带来的那个局面上，\
不要再补一段景物、抒情概括或心理感叹。",
        h
    )
}

#[cfg(test)]
mod storyboard_emotion_tests {
    use super::*;

    #[test]
    fn storyboard_per_person_emotions_roundtrip_table_and_check() {
        let task = json!({
            "events": ["周伯在客厅宣布家宴"],
            "moods": ["周伯：平静→严肃；小陈：轻松→紧张"],
            "mood": "",
            "hook": "家宴怎么定"
        });
        let rows = _novel_storyboard_check(
            vec![json!({
                "time": "傍晚（依据：上一章结尾天黑）",
                "place": "客厅",
                "who": ["周伯", "小陈"],
                "emotions": "周伯：平静→严肃；小陈：轻松→紧张",
                "transition": "直接接",
                "words": 500
            })],
            &task,
            &["周伯".to_string(), "小陈".to_string()],
            500,
        );
        assert_eq!(rows[0]["mood_owner"].as_str(), Some("周伯"));
        assert_eq!(rows[0]["mood_how"].as_str(), Some("平静→严肃"));
        assert_eq!(
            rows[0]["emotions"].as_str(),
            Some("周伯：平静→严肃；小陈：轻松→紧张")
        );
        let table =
            _novel_storyboard_table(&rows, &["周伯在客厅宣布家宴".to_string()], "家宴怎么定");
        assert!(table.contains("人物情绪变化（谁：起→终）"));
        assert!(table.contains("周伯：平静→严肃；小陈：轻松→紧张"));
        let back = _novel_storyboard_parse_table(&table);
        assert_eq!(back.len(), 1);
        assert_eq!(
            back[0]["emotions"].as_str(),
            Some("周伯：平静→严肃；小陈：轻松→紧张")
        );
    }
}
