//! n18::plot_fact_merge
use super::*;

// ---------------------------------------------------------------- 物品/时间线与故事线清洗（旧版 15370–15586）

/// 旧版 `_plot_fact_merge`：物品/时间线按行合并。
pub fn _plot_fact_merge(old: &str, new: &str, limit: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for src in [old, new] {
        for ln in src.split('\n') {
            let ln = Regex::new(r"^\s*[-*·、]\s*")
                .unwrap()
                .replace(ln, "")
                .trim()
                .to_string();
            if ln.is_empty() || ln == "（没有）" || ln == "（空的）" || ln == "（暂无）"
            {
                continue;
            }
            let key = Regex::new(r"\s+")
                .unwrap()
                .replace_all(&ln, "")
                .into_owned();
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key);
            out.push(ln);
        }
    }
    let start = out.len().saturating_sub(limit);
    let body: Vec<String> = out[start..].iter().map(|x| format!("- {}", x)).collect();
    if body.is_empty() {
        "（没有）".to_string()
    } else {
        body.join("\n")
    }
}

/// 旧版 `novel_other_facts_block`：写章提示词里的【物品与资源·时间线】。
pub fn novel_other_facts_block(name: &str, cap: usize) -> String {
    let txt = _read(&_novel_dir(name).join("其他.md"));
    let mut got: Vec<String> = Vec::new();
    for key in NOVEL_FACT_SECTIONS {
        let sec = plot_section(&txt, key);
        if !sec.is_empty() && sec != "（没有）" && sec != "（空的）" && sec != "（暂无）"
        {
            got.push(format!("【{}】\n{}", key, sec));
        }
    }
    if got.is_empty() {
        return String::new();
    }
    let _ = cap;
    let body = got.join("\n\n");
    format!(
        "{}\n\n（这两节是前面章节已经写定的事实，只许顺着用：物品不能凭空多出来、\
丢了/用掉/送人的不能又在原主手里；时间顺序不能倒退或重复。\
注意：这些是旧章记录，不是本章必须照写的场景，也不要求本章沿用旧章的时间地点；\
本章可以推进到新的时间、地点和场景，只要不倒退、不重复旧事、不与旧事实矛盾即可。\
带章号的行是按时间累积的记录：可变属性（如穿着、携带/持有物、位置、情绪、身体状况）以最新那条为准，\
没有改变交代的持续状态默认延续到本章；数量与不可逆事实仍按已写定的记录核对。）\n\n",
        body
    )
}

pub(super) fn drop_plot_section(txt: &str, name: &str, stops: &[&str]) -> String {
    let starts = line_starts(txt);
    let mut out = String::new();
    let mut cursor = 0usize;
    let mut search_from = 0usize;
    loop {
        let mut found: Option<(usize, usize)> = None;
        for &i in &starts {
            if i < search_from {
                continue;
            }
            if i >= txt.len() {
                break;
            }
            if let Some(after_colon) = match_names_colon(txt, i, &[name], true, true) {
                let end = find_section_end(txt, after_colon, stops, true, true, &starts);
                found = Some((i, end));
                break;
            }
        }
        let Some((i, end)) = found else { break };
        out.push_str(&txt[cursor..i]);
        cursor = end;
        search_from = end.max(i + 1);
    }
    out.push_str(&txt[cursor..]);
    out.trim().to_string()
}

/// 旧版 `plot_no_other`：去掉「其他」杂项。
pub fn plot_no_other(txt: &str) -> String {
    drop_plot_section(txt, "其他", &["主线", "已发生", "在跑的线索", "下一章接点"])
}

/// 旧版 `plot_no_leads`：去掉「在跑的线索」。
pub fn plot_no_leads(txt: &str) -> String {
    drop_plot_section(txt, "在跑的线索", &["主线", "已发生", "下一章接点"])
}

/// 旧版 `plot_no_hook`：去掉「下一章接点」。
pub fn plot_no_hook(txt: &str) -> String {
    drop_plot_section(txt, "下一章接点", &["主线", "已发生", "在跑的线索"])
}

/// 旧版 `plot_happened`：「已发生」直接从 大纲.md 的【已写章节】取。
pub fn plot_happened(name: &str, max_lines: usize) -> String {
    let plan = novel_plan(name);
    let plan_txt = plan.get("txt").and_then(Value::as_str).unwrap_or("");
    let txt = _outline_cut(plan_txt, "已写章节");
    let txt = Regex::new(r"(?m)^【已写章节】\s*")
        .unwrap()
        .replace_all(&txt, "")
        .into_owned();
    let mut rows = _chap_lines(&txt);
    rows.sort();
    if rows.len() > max_lines {
        let head_rows = &rows[..rows.len() - max_lines];
        let joined: Vec<String> = head_rows
            .iter()
            .map(|(_, ln)| ln.splitn(2, '：').last().unwrap_or(ln).to_string())
            .collect();
        let head = format!(
            "第{}～{}章：{}",
            rows[0].0,
            rows[rows.len() - max_lines - 1].0,
            joined.join("／")
        );
        let mut next: Vec<(i64, String)> = vec![(-1, head)];
        next.extend(rows[rows.len() - max_lines..].iter().cloned());
        rows = next;
    }
    rows.into_iter()
        .map(|(_, ln)| ln)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 旧版 `_happened_merge`：「已发生」以大纲【已写章节】为准，旧卡里有的章补回来。
pub fn _happened_merge(old_sec: &str, rebuilt: &str) -> String {
    let mut rows: BTreeMap<i64, String> = BTreeMap::new();
    let mut loose: Vec<String> = Vec::new();
    for ln in rebuilt
        .split('\n')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
    {
        let re = Regex::new(r"^第\s*(\d+)").unwrap();
        if let Some(c) = re.captures(ln) {
            let no = c[1].parse::<i64>().unwrap_or(0);
            rows.insert(no, ln.to_string()); // 大纲优先
        }
    }
    for ln in old_sec
        .split('\n')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
    {
        let re = Regex::new(r"第\s*(\d+)").unwrap();
        let ms: Vec<_> = re.captures_iter(ln).collect();
        if ms.is_empty() {
            if ln.chars().count() <= 150 && !loose.iter().any(|x| x == ln) {
                loose.push(ln.to_string());
            }
        } else if ms.len() == 1 {
            let no = ms[0][1].parse::<i64>().unwrap_or(0);
            rows.entry(no).or_insert_with(|| ln.to_string());
        } else {
            let mpos: Vec<(usize, i64)> = ms
                .iter()
                .map(|m| {
                    let no = m[1].parse::<i64>().unwrap_or(0);
                    (m.get(0).unwrap().start(), no)
                })
                .collect();
            for i in 0..mpos.len() {
                let (start, no) = mpos[i];
                let end = if i + 1 < mpos.len() {
                    mpos[i + 1].0
                } else {
                    ln.len()
                };
                let seg = ln[start..end].trim();
                if !seg.is_empty() {
                    rows.entry(no).or_insert_with(|| seg.to_string());
                }
            }
        }
    }
    let mut out: Vec<String> = loose;
    for (_, v) in rows {
        out.push(v);
    }
    out.join("\n")
}

/// 旧版 `plot_tail_hook`：模型没交「下一章接点」时的兜底，直接取这一章结尾原文。
pub fn plot_tail_hook(body: &str, limit: usize) -> String {
    let no_ws = Regex::new(r"\s+")
        .unwrap()
        .replace_all(body, "")
        .into_owned();
    let mut t = tail_chars(&no_ws, limit);
    let len = t.chars().count();
    let mut found: Option<(usize, usize)> = None; // (end byte, end char idx)
    for (bidx, ch) in t.char_indices() {
        if ch == '。' || ch == '！' || ch == '？' {
            let end_bytes = bidx + ch.len_utf8();
            let cidx = t[..end_bytes].chars().count();
            found = Some((end_bytes, cidx));
            break;
        }
    }
    if let Some((end_bytes, cidx)) = found {
        if (cidx as i64) < (len as i64) - 40 {
            t = t[end_bytes..].to_string();
        }
    }
    t.trim().to_string()
}

/// 旧版 `plot_build`：拼一张新的故事线卡。
pub fn plot_build(
    name: &str,
    old: &str,
    new: &str,
    tail: Option<&str>,
) -> (String, String, usize, usize, usize, usize, String) {
    let tail_s = tail.unwrap_or("");
    let has_tail = tail.map(|t| !t.is_empty()).unwrap_or(false);
    let _old_lead_txt = plot_section(old, "在跑的线索");
    let _new_lead_txt = plot_section(new, "在跑的线索");
    let _oi = _lead_items(&_old_lead_txt);
    let _old_keys: HashSet<String> = _oi.iter().map(|x| _lead_key(x)).collect();
    let mut _kept: Vec<String> = Vec::new();
    let mut _rej = 0usize;
    for _it in _lead_items(&_new_lead_txt) {
        let _line = if lead_tag(&_it).is_some() {
            _it.clone()
        } else {
            format!("[未回收] {}", _it)
        };
        if _old_keys.contains(&_lead_key(&_line)) {
            // 旧线索的更新，不再核对
            _kept.push(_line);
            continue;
        }
        let mut _ok = true;
        if cur_port() != 0 && has_tail {
            // 新线索要有正文依据：语义判断交给模型，只答 是/否。
            let _q = format!(
                "只回答一个字：是 或 否。这条**新线索**在这一章正文里有没有明确写出/交代？\
正文里找不到依据、或者只是推测，答 否。\n\n\
【本章正文】\n{}\n\n【线索】\n{}\n",
                take_chars(tail_s, 8000),
                lead_tag_remove(&_line)
            );
            let _a = match chat_auto(&_q, SYS_PROMPT, 8, 0.1) {
                Ok(_r) => {
                    if !_r.think_only {
                        _r.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if _a.starts_with("否") {
                _ok = false;
            }
        }
        if _ok {
            _kept.push(_line);
        } else {
            _rej += 1;
        }
    }
    let (mut leads, added, upd, dedup, reverted) = leads_merge(&_old_lead_txt, &_kept.join("\n"));
    // 老的、没有标签的线索：逐条问模型“到本章结尾是否已解决”，是就标[已回收]；
    // 没解决的补上[未回收]，以后不再是无标签的活线索。
    let _untagged: Vec<String> = _oi
        .iter()
        .filter(|x| lead_tag(x).is_none())
        .take(6)
        .cloned()
        .collect();
    let mut _resolved: HashSet<String> = HashSet::new();
    if cur_port() != 0 && has_tail && !_untagged.is_empty() {
        for _it in &_untagged {
            let _q = format!(
                "只回答一个字：是 或 否。这条线索到本章结尾时是否已经明确解决/揭晓？\n\n\
【本章结尾】\n{}\n\n【线索】\n{}\n",
                tail_chars(tail_s, 1200),
                _it
            );
            let _a = match chat_auto(&_q, SYS_PROMPT, 8, 0.1) {
                Ok(_r) => {
                    if !_r.think_only {
                        _r.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if _a.starts_with("是") {
                _resolved.insert(_lead_key(_it));
            }
        }
    }
    let mut _tagged: Vec<String> = Vec::new();
    for _it in &leads {
        if _resolved.contains(&_lead_key(_it)) {
            _tagged.push(format!("[已回收] {}", lead_tag_remove(_it)));
        } else if lead_tag(_it).is_some() {
            _tagged.push(_it.clone());
        } else {
            _tagged.push(format!("[未回收] {}", _it));
        }
    }
    leads = _tagged;
    let mut main = plot_section(new, "主线");
    if main.is_empty() {
        main = plot_section(old, "主线");
    }
    let mut hook = plot_section(new, "下一章接点");
    let mut src = "模型".to_string();
    if !hook.is_empty() && has_tail {
        let _th = plot_tail_hook(tail_s, NOVEL_HOOK_CHARS);
        let mut _same = true;
        if cur_port() != 0 {
            // 语义判断交给本地模型：这条接点是不是本章结尾那一刻？只答 是/否。
            let qc = format!(
                "只回答一个字：是 或 否。\n\n【这一章的结尾】\n{}\n\n\
【模型写的下一章接点】\n{}\n\n\
问题：这条接点描述的是不是本章结尾那一刻（同一场景、同一动作或最后一句）？\
如果它写的是本章中间发生过的事、不是结尾，答 否。",
                tail_chars(tail_s, 800),
                hook
            );
            let ac = match chat_auto(&qc, SYS_PROMPT, 8, 0.1) {
                Ok(rc) => {
                    if !rc.think_only {
                        rc.text.trim().to_string()
                    } else {
                        String::new()
                    }
                }
                Err(_) => String::new(),
            };
            if ac.starts_with("否") {
                _same = false;
            }
        }
        if !_same && !_th.is_empty() {
            hook = _th;
            src = "章节结尾（接点对不上）".to_string();
        }
    }
    if hook.is_empty() {
        hook = plot_tail_hook(tail_s, NOVEL_HOOK_CHARS);
        src = if !hook.is_empty() {
            "章节结尾".to_string()
        } else {
            "旧卡沿用".to_string()
        };
    }
    if hook.is_empty() {
        hook = plot_section(old, "下一章接点");
    }
    if hook.chars().count() > NOVEL_HOOK_CHARS {
        hook = tail_chars(&hook, NOVEL_HOOK_CHARS);
        let re = Regex::new(r"^.*?[。！？]").unwrap();
        let stripped = re.replace(&hook, "").into_owned();
        if !stripped.is_empty() {
            hook = stripped;
        }
    }
    let happened = _happened_merge(&plot_section(old, "已发生"), &plot_happened(name, 40));
    // 故事线只留主线和已发生；线索/接点/杂项放「其他.md」，卡结构不再被撑乱。
    let body = format!(
        "主线：{}\n已发生：\n{}",
        if main.is_empty() {
            "（还没定）"
        } else {
            &main
        },
        if happened.is_empty() {
            "（还没写）"
        } else {
            &happened
        }
    );
    let misc_src = format!(
        "{}\n{}",
        plot_section(old, "其他"),
        plot_section(new, "其他")
    );
    let mut misc: Vec<String> = Vec::new();
    for _ln in misc_src.split('\n') {
        let _ln = _ln.trim().trim_start_matches(|c| "-*·、 ".contains(c));
        if !_ln.is_empty() && !misc.iter().any(|x| x == _ln) {
            misc.push(_ln.to_string());
        }
    }
    // 物品/资源、时间线：旧行保留，新行只添没见过的；模型这两节漏交也不会把旧事实洗掉。
    let items = _plot_fact_merge(
        &plot_section(old, "物品与资源"),
        &plot_section(new, "物品与资源"),
        40,
    );
    let timeline = _plot_fact_merge(
        &plot_section(old, "时间线"),
        &plot_section(new, "时间线"),
        60,
    );
    let leads_txt = if leads.is_empty() {
        "（还没有线索）".to_string()
    } else {
        leads.join("\n")
    };
    let misc_txt = if misc.is_empty() {
        "（没有）".to_string()
    } else {
        misc.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
    };
    let other_body = format!(
        "在跑的线索：\n{}\n下一章接点：{}\n物品与资源：\n{}\n时间线：\n{}\n其他：\n{}",
        leads_txt,
        if hook.is_empty() {
            "（还没写）"
        } else {
            &hook
        },
        items,
        timeline,
        misc_txt
    );
    (body, other_body, added, upd, dedup, reverted, src)
}
