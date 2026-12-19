//! n18::lead_items
use super::*;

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
