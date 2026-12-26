//! n11::novel_storyboard_dir
use super::*;

// ---------------------------------------------------------------- 分镜表

/// 旧版 `_novel_storyboard_dir`：分镜目录。
pub fn _novel_storyboard_dir(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_STORYBOARD_DIR)
}

/// 旧版 `_novel_storyboard_title`：关联文件名里的标题。
pub fn _novel_storyboard_title(name: &str, no: i64) -> String {
    for ch in novel_chapters(name) {
        if novel_chapter_no(&ch) == Some(no) {
            let stem = ch
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if stem.contains('·') {
                return stem.splitn(2, '·').nth(1).unwrap_or("").to_string();
            }
            return "未写".to_string();
        }
    }
    let row = _novel_storyboard_row_text(name, no, None);
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*\d+\s*章\s*([^｜:：\n]*)").unwrap();
    let raw = re
        .captures(&row)
        .map(|m| m[1].trim().to_string())
        .unwrap_or_default();
    let clean_re = Regex::new(r#"[/\\:*?"<>|\s]"#).unwrap();
    let t = first_n(&clean_re.replace_all(&raw, ""), 40);
    if t.is_empty() {
        "未写".to_string()
    } else {
        t
    }
}

/// 旧版 `_novel_storyboard_find`：按章号找关联文件 → 路径或 None。
pub fn _novel_storyboard_find(name: &str, no: i64) -> Option<PathBuf> {
    let dir = _novel_storyboard_dir(name);
    let prefix = format!("第{:03}章·", no);
    let mut hits: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str()) {
                if fname.starts_with(&prefix) && fname.ends_with(".md") {
                    hits.push(p);
                }
            }
        }
    }
    hits.sort();
    hits.into_iter().next()
}

/// 旧版 `_novel_storyboard_ensure`：分镜/ 目录建好；老单文件 分镜.md 拆成每章一个文件。
pub fn _novel_storyboard_ensure(name: &str) -> PathBuf {
    let d = _novel_dir(name);
    let sbd = d.join(NOVEL_STORYBOARD_DIR);
    let old = d.join(NOVEL_STORYBOARD_FILE);
    if sbd.is_dir() && !old.exists() {
        return sbd;
    }
    let _ = std::fs::create_dir_all(&sbd);
    if !old.exists() {
        return sbd;
    }
    let txt = _read(&old);
    let ts = stamp();
    let mut moved = 0usize;
    let hdr = Regex::new(r"(?m)^## 第 (\d+) 章｜任务单指纹 ([0-9a-f]{8})[^\n]*\n").unwrap();
    let boundary = Regex::new(r"(?m)^## ").unwrap();
    let mut search_from = 0usize;
    while search_from < txt.len() {
        let Some(c) = hdr.captures(&txt[search_from..]) else {
            break;
        };
        let whole = c.get(0).unwrap();
        let abend = search_from + whole.end();
        let sno: i64 = c[1].parse().unwrap_or(0);
        let fp = c[2].to_string();
        let rest = &txt[abend..];
        let cut = boundary.find(rest).map(|m| m.start()).unwrap_or(rest.len());
        let body = rest[..cut].trim().to_string();
        search_from = abend;
        if body.is_empty() {
            continue;
        }
        let title = _novel_storyboard_title(name, sno);
        let mut p = sbd.join(format!("第{:03}章·{}.md", sno, title));
        let mut n = 2;
        while p.exists() {
            p = sbd.join(format!("第{:03}章·{}-{}.md", sno, title, n));
            n += 1;
        }
        let _ = _write(
            &p,
            &format!("# 第 {} 章｜任务单指纹 {}\n\n{}\n", sno, fp, body),
        );
        moved += 1;
    }
    let trash = d.join(NOVEL_TRASH);
    let _ = std::fs::create_dir_all(&trash);
    let mut dst = trash.join(format!("分镜-合并文件-{}.md", ts));
    let mut n = 2;
    while dst.exists() {
        dst = trash.join(format!("分镜-合并文件-{}-{}.md", ts, n));
        n += 1;
    }
    if std::fs::rename(&old, &dst).is_err() {
        if std::fs::copy(&old, &dst).is_err() {
            return sbd;
        }
        let _ = std::fs::remove_file(&old);
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》分镜改每章一个关联文件：老 {} 里 {} 章拆进了 分镜/，旧文件挪进 回收站/{}",
            name,
            NOVEL_STORYBOARD_FILE,
            moved,
            basename(&dst)
        ),
    );
    sbd
}

/// 旧版 `_novel_storyboard_prev_fp`：关联文件头里记的“前情指纹”。
pub fn _novel_storyboard_prev_fp(name: &str, no: i64) -> String {
    let Some(p) = _novel_storyboard_find(name, no) else {
        return String::new();
    };
    let txt = _read(&p);
    let first = txt.splitn(2, '\n').next().unwrap_or("");
    let re = Regex::new(r"前情指纹\s*([0-9a-f]{8})").unwrap();
    re.captures(first)
        .map(|m| m[1].to_string())
        .unwrap_or_default()
}

/// 旧版 `_novel_storyboard_load`：按章号读关联文件 → (表体文本, 指纹, 种类)。
pub fn _novel_storyboard_load(name: &str, no: i64) -> (String, String, String) {
    let Some(p) = _novel_storyboard_find(name, no) else {
        return (String::new(), String::new(), String::new());
    };
    let txt = _read(&p);
    let re = Regex::new(r"^#\s*第\s*\d+\s*章｜(任务单|原文)指纹\s*([0-9a-f]{8})").unwrap();
    let Some(m) = re.captures(&txt) else {
        return (txt, String::new(), String::new());
    };
    let body = if txt.contains('\n') {
        txt.splitn(2, '\n').nth(1).unwrap_or("").to_string()
    } else {
        String::new()
    };
    let kind = if &m[1] == "任务单" { "task" } else { "text" };
    (body, m[2].to_string(), kind.to_string())
}

/// QCK-295：已写正文拆镜的场景表内容指纹＝正文＋人物表文件内容＋人物状态.md 内容（一律现读盘）。
/// 分段导入暂停期间用户改表/改状态卡 → 指纹必变 → only_stale 重拆按新内容重出场景表；
/// 文件缺失按空串参与（不炸）。存盘（novel_storyboard_from_text）与过期判定（decompose_book）共用本函数。
pub fn _novel_storyboard_text_fp(name: &str, body: &str) -> String {
    let mut cast_s = String::new();
    if let Some((store, anchor)) = novel_cast_store_local(name) {
        if let Ok(b) = std::fs::read(crate::cast::cast_file(&store, &anchor)) {
            cast_s = String::from_utf8_lossy(&b).to_string();
        }
    }
    let state = _read(&_novel_dir(name).join("人物状态.md"));
    sha1_hex8(format!("{}\u{1}{}\u{1}{}", body.trim(), cast_s.trim(), state.trim()).as_bytes())
}

/// 旧版 `_novel_storyboard_sync_name`：章节文件在而关联文件跟它不同名 → 改成同名。
pub fn _novel_storyboard_sync_name(name: &str, no: i64) {
    let Some(sbp) = _novel_storyboard_find(name, no) else {
        return;
    };
    let want = _novel_storyboard_dir(name).join(format!(
        "第{:03}章·{}.md",
        no,
        _novel_storyboard_title(name, no)
    ));
    if sbp != want && !want.exists() {
        let _ = std::fs::rename(&sbp, &want);
    }
}

/// 旧版 `_novel_storyboard_row_text`：大纲【章节计划】或【已写计划】里第 no 章那一行的原文。
pub fn _novel_storyboard_row_text(name: &str, no: i64, plan: Option<&Value>) -> String {
    let owned = novel_plan(name);
    let p = plan.unwrap_or(&owned);
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    for ln in vstr(&p["plan_all"]).split('\n') {
        if let Some(m) = re.captures(ln) {
            if m[1].parse::<i64>().unwrap_or(-1) == no {
                return ln.trim().to_string();
            }
        }
    }
    String::new()
}

/// CHG-020：逐章分镜摘要（已写章节表的事件/情绪/钩子列用）。
/// 事件＝「- 事件（原话）：」行按场拆；情绪＝7 列表逐场情绪过渡（编号拼接，与计划行 mood 同形）；
/// 钩子＝「- 钩子（原话）：」行。只读文件，不改任何分镜。
pub fn novel_storyboard_summaries(name: &str) -> Vec<Value> {
    let dir = _novel_storyboard_dir(name);
    let mut out: Vec<Value> = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return out;
    };
    let re_no = Regex::new(r"^第(\d+)章·").unwrap();
    let re_num = Regex::new(r"^\d+\.").unwrap();
    for e in rd.flatten() {
        let p = e.path();
        let Some(fname) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !fname.ends_with(".md") {
            continue;
        }
        let Some(m) = re_no.captures(fname) else {
            continue;
        };
        let no: i64 = m[1].parse().unwrap_or(0);
        if no <= 0 {
            continue;
        }
        let txt = _read(&p);
        let rows = _novel_storyboard_parse_table(&txt);
        let moods: Vec<String> = rows
            .iter()
            .map(|r| {
                let emo = vstr(&r["emotions"]);
                if !emo.trim().is_empty() {
                    emo.trim().to_string()
                } else {
                    format!("{}→{}", vstr(&r["mood_owner"]), vstr(&r["mood_how"]))
                }
            })
            .collect();
        let mut events: Vec<String> = Vec::new();
        let mut hook = String::new();
        for ln in txt.lines() {
            let t = ln.trim();
            if let Some(rest) = t.strip_prefix("- 事件（原话）：") {
                // 正则 crate 不支持前后瞻：手写扫描，在「空白串＋紧跟 数字.」处切开
                // （空白归分隔符；编号可为多位数，如 10.；只认「数字.」样式，与分镜落盘格式一致）。
                let rest = rest.trim();
                let cs: Vec<(usize, char)> = rest.char_indices().collect();
                let mut pieces: Vec<&str> = Vec::new();
                let mut seg_start = 0usize;
                let mut k = 0usize;
                while k < cs.len() {
                    if cs[k].1.is_whitespace() {
                        let mut m = k + 1;
                        while m < cs.len() && cs[m].1.is_whitespace() {
                            m += 1;
                        }
                        let mut d = m;
                        while d < cs.len() && cs[d].1.is_ascii_digit() {
                            d += 1;
                        }
                        if d > m && d < cs.len() && cs[d].1 == '.' {
                            pieces.push(&rest[seg_start..cs[k].0]);
                            seg_start = cs[m].0;
                        }
                        k = m;
                    } else {
                        k += 1;
                    }
                }
                pieces.push(&rest[seg_start..]);
                events = pieces
                    .iter()
                    .map(|x| re_num.replace(x.trim(), "").trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect();
            } else if let Some(rest) = t.strip_prefix("- 钩子（原话）：") {
                hook = rest.trim().to_string();
            }
        }
        if events.is_empty() && moods.is_empty() && hook.is_empty() {
            continue;
        }
        let mood = moods
            .iter()
            .enumerate()
            .map(|(i, x)| format!("{}.{}", i + 1, x))
            .collect::<Vec<_>>()
            .join(" ");
        out.push(json!({"no": no, "events": events, "mood": mood, "moods": moods, "hook": hook}));
    }
    out.sort_by_key(|r| r["no"].as_i64().unwrap_or(0));
    out
}

/// 旧版 `_novel_storyboard_parse_table`：节文本里的 7 列 markdown 表 → rows。
pub fn _novel_storyboard_parse_table(sec: &str) -> Vec<Value> {
    let mut rows: Vec<Value> = Vec::new();
    let who_re = Regex::new(r"[、,，]").unwrap();
    for ln in sec.split('\n') {
        let t = ln.trim();
        if !t.starts_with('|') || t.chars().all(|c| "|-: ".contains(c)) {
            continue;
        }
        let cells: Vec<&str> = t.trim_matches('|').split('|').map(|x| x.trim()).collect();
        if cells.len() != 7 || cells[0].is_empty() || !cells[0].chars().all(|c| c.is_ascii_digit())
        {
            continue;
        }
        let attr = cells[4].trim();
        let (emotions, owner, how) = if attr.contains('：')
            || attr.contains(':')
            || attr.contains('；')
            || attr.contains(';')
        {
            let (o, h) = storyboard_first_emotion(attr);
            (storyboard_emotions_norm(attr), o, h)
        } else {
            let (o, _a, h) = partition(attr, "→");
            let o = o.trim().to_string();
            let h = h.trim().to_string();
            let emo = if o.is_empty() && h.is_empty() {
                String::new()
            } else {
                format!("{}：{}", o, h)
            };
            (storyboard_emotions_norm(&emo), o, h)
        };
        let who: Vec<String> = who_re
            .split(cells[3])
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        let digits: String = cells[6].chars().filter(|c| c.is_ascii_digit()).collect();
        let words: i64 = digits.parse().unwrap_or(0);
        rows.push(json!({
            "no": cells[0].parse::<i64>().unwrap_or(0),
            "time": if cells[1].is_empty() { "紧接着" } else { cells[1] },
            "place": if cells[2].is_empty() { "（没定）" } else { cells[2] },
            "who": who,
            "emotions": emotions,
            "mood_owner": if owner.trim().is_empty() { "看不出来" } else { owner.trim() },
            "mood_how": how.trim(),
            "transition": if cells[5].is_empty() { "直接接" } else { cells[5] },
            "words": words
        }));
    }
    rows
}

/// 旧版 `_novel_storyboard_table`：rows → 7 列表＋事件原话一行。
pub fn _novel_storyboard_table(rows: &[Value], events: &[String], hook: &str) -> String {
    let mut out: Vec<String> = vec![
        format!("| {} |", NOVEL_STORYBOARD_HEADER),
        format!("| {} |", vec!["---"; 7].join(" | ")),
    ];
    for r in rows {
        let who: Vec<String> = r
            .get("who")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let who_s = who.join("、");
        let emo0 = vstr(&r["emotions"]);
        let emo = if !emo0.trim().is_empty() {
            emo0
        } else {
            format!("{}→{}", vstr(&r["mood_owner"]), vstr(&r["mood_how"]))
        };
        out.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            vi(&r["no"]),
            vstr(&r["time"]),
            vstr(&r["place"]),
            if who_s.is_empty() {
                "（没写）"
            } else {
                &who_s
            },
            emo,
            vstr(&r["transition"]),
            vi(&r["words"])
        ));
    }
    out.push(String::new());
    if !events.is_empty() {
        let evs = events
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        out.push(format!("- 事件（原话）：{}", evs));
    }
    if !hook.is_empty() {
        out.push(format!("- 钩子（原话）：{}", hook));
    }
    out.join("\n")
}

/// 旧版 `_novel_storyboard_save`：第 no 章那张表写进它自己的关联文件。
pub fn _novel_storyboard_save(
    name: &str,
    no: i64,
    fp: &str,
    table_txt: &str,
    kind: &str,
    pfp: &str,
) {
    _novel_storyboard_ensure(name);
    let p = _novel_storyboard_dir(name).join(format!(
        "第{:03}章·{}.md",
        no,
        _novel_storyboard_title(name, no)
    ));
    if let Some(old) = _novel_storyboard_find(name, no) {
        if old != p {
            let _ = std::fs::remove_file(&old);
        }
    }
    let head = if kind == "task" {
        "任务单指纹"
    } else {
        "原文指纹"
    };
    let extra = if kind == "task" && !pfp.is_empty() {
        format!("｜前情指纹 {}", pfp)
    } else {
        String::new()
    };
    let _ = _write(
        &p,
        &format!(
            "# 第 {} 章｜{} {}{}\n\n{}\n",
            no,
            head,
            fp,
            extra,
            table_txt.trim_end()
        ),
    );
}

/// 场景分镜 JSON 数组容错解析：模型常把中文引号/英文引号写进 JSON 字符串里忘了转义，
/// 先标准解析，失败再把字符串内部不成结构的双引号补成 \" 后重试。
pub(super) fn storyboard_json_array(text: &str) -> Option<Vec<Value>> {
    let t0 = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(text, "");
    let t = t0.trim();
    let i = t.find('[')?;
    let j = t.rfind(']')?;
    if j < i {
        return None;
    }
    let raw = &t[i..=j];
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if let Some(a) = v.as_array() {
            return Some(a.clone());
        }
    }
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len() + 32);
    let mut in_str = false;
    let mut esc = false;
    for idx in 0..chars.len() {
        let c = chars[idx];
        if in_str {
            if esc {
                out.push(c);
                esc = false;
                continue;
            }
            if c == '\\' {
                out.push(c);
                esc = true;
                continue;
            }
            if c == '"' {
                let mut k = idx + 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                let next = if k < chars.len() { chars[k] } else { '\0' };
                if matches!(next, ',' | ':' | '}' | ']' | '\0') {
                    in_str = false;
                    out.push('"');
                } else {
                    out.push_str("\\\"");
                }
                continue;
            }
            if c == '\n' {
                out.push_str("\\n");
                continue;
            }
            if c == '\r' {
                continue;
            }
            out.push(c);
        } else {
            if c == '"' {
                in_str = true;
            }
            out.push(c);
        }
    }
    serde_json::from_str::<Value>(&out)
        .ok()
        .and_then(|v| v.as_array().cloned())
}

/// 旧版 `_novel_storyboard_parse`：模型的回复 → (原始对象列表, 哪里不对)。
pub fn _novel_storyboard_parse(
    text: &str,
    events: Option<&[String]>,
) -> (Option<Vec<Value>>, String) {
    let Some(mut arr) = storyboard_json_array(text) else {
        return (None, "回复里没找到可解析的 JSON 数组".to_string());
    };
    if arr.is_empty() || !arr.iter().all(|d| d.is_object()) {
        return (None, "不是「每场一个对象」的数组".to_string());
    }
    let mut arr = arr;
    if let Some(evs) = events {
        if arr.len() != evs.len() {
            return (
                None,
                format!("场数是 {}，任务单里是 {} 场", arr.len(), evs.len()),
            );
        }
    } else if arr.len() > 8 {
        arr.truncate(8);
    }
    (Some(arr), String::new())
}

/// 旧版 `_novel_storyboard_fit_words`：words 合计归一到 target。
pub fn _novel_storyboard_fit_words(mut rows: Vec<Value>, target: i64) -> Vec<Value> {
    let total: i64 = rows.iter().map(|r| vi(&r["words"])).sum();
    if total <= 0 {
        let per = std::cmp::max(1, target / std::cmp::max(1, rows.len() as i64));
        for r in rows.iter_mut() {
            r["words"] = json!(per);
        }
    } else if ((total - target).abs() as f64) > (target as f64) * 0.05 {
        let k = target as f64 / total as f64;
        for r in rows.iter_mut() {
            let w = vi(&r["words"]) as f64 * k;
            r["words"] = json!(std::cmp::max(1, py_round(w)));
        }
    }
    let sum2: i64 = rows.iter().map(|r| vi(&r["words"])).sum();
    let drift = target - sum2;
    if drift != 0 && !rows.is_empty() {
        let mut big = 0usize;
        for i in 1..rows.len() {
            if vi(&rows[i]["words"]) > vi(&rows[big]["words"]) {
                big = i;
            }
        }
        let w = std::cmp::max(1, vi(&rows[big]["words"]) + drift);
        rows[big]["words"] = json!(w);
    }
    rows
}

/// 旧版 `_novel_storyboard_check`：程序回校，不信模型。
pub fn _novel_storyboard_check(
    rows: Vec<Value>,
    task: &Value,
    names: &[String],
    target: i64,
) -> Vec<Value> {
    let mut rows = rows;
    let events: Vec<Value> = task
        .get("events")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let moods: Vec<String> = task
        .get("moods")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let arc = task
        .get("mood")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let ws_re = Regex::new(r"[、,，\s/／]+").unwrap();
    for i in 0..rows.len() {
        let who_vec: Vec<String> = match rows[i].get("who") {
            Some(Value::Array(a)) => a
                .iter()
                .map(|x| x.as_str().unwrap_or("").trim().to_string())
                .filter(|w| !w.is_empty())
                .collect(),
            Some(Value::String(s)) => ws_re
                .split(s)
                .map(|w| w.trim().to_string())
                .filter(|w| !w.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        let event = events
            .get(i)
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let mood_word = if i < moods.len() {
            moods[i].clone()
        } else {
            arc.clone()
        };
        let emo_in = storyboard_emotions_from_row(&rows[i]);
        let (emo_who, emo_rest) = storyboard_first_emotion(&emo_in);
        let mo = if !emo_who.is_empty() {
            emo_who.clone()
        } else {
            rows[i]
                .get("mood_owner")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let mo_ok = {
            let mut pool: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            pool.extend(who_vec.iter().map(|s| s.as_str()));
            !mo.is_empty() && pool.iter().any(|n| !n.is_empty() && mo.contains(n))
        };
        let mut t = rows[i]
            .get("time")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if t.is_empty() {
            t = "紧接着".to_string();
        }
        if !t.contains("依据") && !t.contains("紧接着") {
            t = "紧接着".to_string();
        }
        let place = {
            let p = rows[i]
                .get("place")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if p.is_empty() {
                "（没定）".to_string()
            } else {
                p
            }
        };
        let mood_how = {
            let mh = rows[i]
                .get("mood_how")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !mh.is_empty() {
                mh
            } else if !emo_rest.is_empty() {
                emo_rest.clone()
            } else if !mood_word.is_empty() {
                mood_word.clone()
            } else {
                "（没写）".to_string()
            }
        };
        let transition = {
            let tr = rows[i]
                .get("transition")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if tr.is_empty() {
                "直接接".to_string()
            } else {
                tr
            }
        };
        let words_raw = rows[i].get("words").cloned().unwrap_or(json!(0));
        let words_s = match &words_raw {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Null => "0".to_string(),
            Value::Bool(b) => {
                if *b {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            _ => "0".to_string(),
        };
        let digits: String = words_s.chars().filter(|c| c.is_ascii_digit()).collect();
        let words = std::cmp::max(0, digits.parse::<i64>().unwrap_or(0));
        let r = &mut rows[i];
        let mo_out = if mo_ok {
            mo.clone()
        } else {
            "看不出来".to_string()
        };
        let emo_out = if !emo_in.is_empty() {
            emo_in.clone()
        } else if mood_how != "（没写）" {
            format!("{}：{}", mo_out, mood_how)
        } else {
            String::new()
        };
        r["no"] = json!((i as i64) + 1);
        r["event"] = json!(event);
        r["mood_word"] = json!(mood_word);
        r["who"] = json!(who_vec);
        r["emotions"] = json!(emo_out);
        r["mood_owner"] = json!(mo_out);
        r["time"] = json!(t);
        r["place"] = json!(place);
        r["mood_how"] = json!(mood_how);
        r["transition"] = json!(transition);
        r["words"] = json!(words);
    }
    _novel_storyboard_fit_words(rows, target)
}

/// 旧版 `_novel_storyboard_check_text`：按正文拆的那一路的回校。
pub fn _novel_storyboard_check_text(rows: Vec<Value>, names: &[String], target: i64) -> Vec<Value> {
    let mut rows = rows;
    let ws_re = Regex::new(r"[、,，\s/／]+").unwrap();
    for i in 0..rows.len() {
        let who_vec: Vec<String> = match rows[i].get("who") {
            Some(Value::Array(a)) => a
                .iter()
                .map(|x| x.as_str().unwrap_or("").trim().to_string())
                .filter(|w| !w.is_empty())
                .collect(),
            Some(Value::String(s)) => ws_re
                .split(s)
                .map(|w| w.trim().to_string())
                .filter(|w| !w.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        let emo_in = storyboard_emotions_from_row(&rows[i]);
        let (emo_who, emo_rest) = storyboard_first_emotion(&emo_in);
        let mo = if !emo_who.is_empty() {
            emo_who.clone()
        } else {
            rows[i]
                .get("mood_owner")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let mo_ok = {
            let mut pool: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            pool.extend(who_vec.iter().map(|s| s.as_str()));
            !mo.is_empty() && pool.iter().any(|n| !n.is_empty() && mo.contains(n))
        };
        let mut t = rows[i]
            .get("time")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if !t.contains("依据") && !t.contains("看不出来") {
            t = "看不出来".to_string();
        }
        let place = {
            let p = rows[i]
                .get("place")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if p.is_empty() {
                "（没定）".to_string()
            } else {
                p
            }
        };
        let mood_how = {
            let mh = rows[i]
                .get("mood_how")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !mh.is_empty() {
                mh
            } else if !emo_rest.is_empty() {
                emo_rest.clone()
            } else {
                "（没写）".to_string()
            }
        };
        let transition = {
            let tr = rows[i]
                .get("transition")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if tr.is_empty() {
                "直接接".to_string()
            } else {
                tr
            }
        };
        let words_raw = rows[i].get("words").cloned().unwrap_or(json!(0));
        let words_s = match &words_raw {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Null => "0".to_string(),
            Value::Bool(b) => {
                if *b {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            _ => "0".to_string(),
        };
        let digits: String = words_s.chars().filter(|c| c.is_ascii_digit()).collect();
        let words = std::cmp::max(0, digits.parse::<i64>().unwrap_or(0));
        let r = &mut rows[i];
        r["no"] = json!((i as i64) + 1);
        if let Some(o) = r.as_object_mut() {
            o.remove("event");
            o.remove("mood_word");
        }
        let mo_out = if mo_ok {
            mo.clone()
        } else {
            "看不出来".to_string()
        };
        let emo_out = if !emo_in.is_empty() {
            emo_in.clone()
        } else if mood_how != "（没写）" {
            format!("{}：{}", mo_out, mood_how)
        } else {
            String::new()
        };
        r["who"] = json!(who_vec);
        r["emotions"] = json!(emo_out);
        r["mood_owner"] = json!(mo_out);
        r["time"] = json!(t);
        r["place"] = json!(place);
        r["mood_how"] = json!(mood_how);
        r["transition"] = json!(transition);
        r["words"] = json!(words);
    }
    _novel_storyboard_fit_words(rows, target)
}

/// 旧版 `novel_storyboard`：动笔前的分镜表。→ {"rows","src","hash","note"}。
pub fn novel_storyboard(name: &str, no: i64, target_chars: i64, force: bool, note: &str) -> Value {
    let target_chars = if target_chars == 0 {
        2000
    } else {
        target_chars
    };
    let row = _novel_storyboard_row_text(name, no, None);
    let task = if !row.is_empty() {
        novel_task_parse(&row)
    } else {
        None
    };
    let task = match task {
        Some(t)
            if t.get("events")
                .and_then(|v| v.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false) =>
        {
            Some(t)
        }
        _ => None,
    };
    let Some(task) = task else {
        return json!({
            "rows": [],
            "src": "none",
            "hash": "",
            "note": format!("第 {} 章没排任务单（没有「事件：」段），分镜没得推，照旧用场景账", no)
        });
    };
    let events: Vec<String> = task["events"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let (prev_txt, _pn) = novel_prev_chapter_block(name, no, 8000);
    let fp = sha1_hex8(row.as_bytes());
    let pfp = if !prev_txt.is_empty() {
        sha1_hex8(tail_n(&prev_txt, 600).as_bytes())
    } else {
        String::new()
    };
    _novel_storyboard_ensure(name);
    let (old_sec, old_fp, old_kind) = _novel_storyboard_load(name, no);
    if old_kind == "task" && old_fp == fp && !force && _novel_storyboard_prev_fp(name, no) == pfp {
        let rows = _novel_storyboard_parse_table(&old_sec);
        if !rows.is_empty() {
            let sb_moods: Vec<String> = task
                .get("moods")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let task_mood = task
                .get("mood")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let mut rows = rows;
            for (i, r) in rows.iter_mut().enumerate() {
                let ev = if i < events.len() {
                    events[i].clone()
                } else {
                    r.get("event")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                };
                let mw = if i < sb_moods.len() {
                    sb_moods[i].clone()
                } else {
                    task_mood.clone()
                };
                r["event"] = json!(ev);
                r["mood_word"] = json!(mw);
            }
            let found = _novel_storyboard_find(name, no);
            let fname = found.as_ref().map(|p| basename(p)).unwrap_or_default();
            act_log(
                "小说工坊",
                &format!(
                    "分镜（第 {} 章）：沿用 {} 里那张表（指纹 {} 相同，含手改；要重算就删掉那个文件）",
                    no, fname, fp
                ),
            );
            let rel = found
                .as_ref()
                .map(|p| relpath(p, &_novel_dir(name)))
                .unwrap_or_default();
            let note_msg = if found.is_some() {
                format!(
                    "沿用 {} 里第 {} 章那张表（指纹 {} 没变，手改的字照用）",
                    rel, no, fp
                )
            } else {
                format!(
                    "沿用 里第 {} 章那张表（指纹 {} 没变，手改的字照用）",
                    no, fp
                )
            };
            return json!({
                "rows": rows,
                "src": "model",
                "hash": fp,
                "note": note_msg
            });
        }
    }
    let c = novel_context(name);
    let people = state_people(c.get("人物状态").and_then(|v| v.as_str()).unwrap_or(""));
    let names: Vec<String> = people
        .iter()
        .filter_map(|p| p.get("name").and_then(|v| v.as_str()))
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    let genre = novel_meta(name)
        .get("genre")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let mut prompt = format!(
        "{}下面要写《{}》第 {} 章。动笔前先把这一章拆成分镜：每一场在什么时间、什么地点、谁在场、谁的情绪怎么演、跟上一场怎么接、大约写多少字。\n\n\
【这一章的任务单——作者原话，一个字不许改】\n{}\n\n",
        NOVEL_STORYBOARD_TAG, name, no, row
    );
    if !note.trim().is_empty() {
        prompt.push_str(&format!(
            "【作者对这一章的要求】\n{}\n\n",
            first_n(note.trim(), 1500)
        ));
    }
    // QCK-285：分镜只拆任务单里已有的场次，本书写作要求在此只作参照，不得据此加场或改人设。
    prompt.push_str(&novel_requirements_ref_block(name));
    let state_s = c
        .get("人物状态")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("（没有）")
        .trim()
        .to_string();
    prompt.push_str(&format!("【人物当前状态】\n{}\n\n", state_s));
    let plot_in = first_n(
        c.get("故事线")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim(),
        1500,
    );
    let plot0 = plot_no_other(&plot_in);
    let plot1 = plot_no_leads(&plot0);
    let plot2 = plot_no_hook(&plot1);
    prompt.push_str(&format!(
        "【故事线】\n{}\n\n",
        if plot2.is_empty() {
            "（没有）"
        } else {
            &plot2
        }
    ));
    if !genre.is_empty() {
        prompt.push_str(&format!("【类型】{}\n\n", genre));
    }
    let prev_tail = if !prev_txt.is_empty() {
        tail_n(&prev_txt, 600)
    } else {
        "（第 1 章，没有上一章）".to_string()
    };
    let prev_end_scene: Option<(String, String)> = if no > 1 {
        let (psec, _pf, _pk) = _novel_storyboard_load(name, no - 1);
        let prs = _novel_storyboard_parse_table(&psec);
        prs.last().map(|r| {
            (
                vstr(r.get("time").unwrap_or(&Value::Null))
                    .trim()
                    .to_string(),
                vstr(r.get("place").unwrap_or(&Value::Null))
                    .trim()
                    .to_string(),
            )
        })
    } else {
        None
    };
    if let Some((pt, pp)) = &prev_end_scene {
        prompt.push_str(&format!("【上一章结尾场景】时间：{}｜地点：{}\n\n", pt, pp));
    }
    prompt.push_str(&format!("【上一章最后 600 字】\n{}\n\n", prev_tail));
    prompt.push_str(&novel_style_std_line(&prev_txt));
    let evlen = events.len() as i64;
    let per = std::cmp::max(1, target_chars / std::cmp::max(1, evlen));
    prompt.push_str(&format!(
        "【这一章目标字数】约 {} 字\n\n只输出一个 JSON 数组，不要输出别的字。\
一共 {} 场，每一场一个对象，按这个格式：\n\
{{\"no\":1,\"time\":\"傍晚（依据：上一章结尾天黑）\",\"place\":\"面馆\",\"who\":[\"小满\",\"孟茹\"],\
\"emotions\":\"小满：局促→摊牌；孟茹：试探→心疼\",\"transition\":\"直接接\",\"words\":{}}}\n\
规矩（程序会逐条回校，做不到的字段会被改掉）：\n\
- 场数跟任务单「事件」的条数一样多、顺序一样；一场都不许加、不许少。\n\
- time 只许从上一章结尾、任务单、故事线里找依据，并在括号里写明「依据：…」；找不到依据就只写「紧接着」。\n\
- emotions 写**这一场里每个人物的情绪变化**：格式「人物：起始情绪→结束情绪」，多个人物用「；」隔开，必须用→写出从什么过渡到什么（例：周伯：平静→严肃；小陈：轻松→紧张）；人物和方向照着任务单这一场的情绪栏，也可按这一场场景调整；不要只写一个固定心情；推不出情绪就写「看不出来」。\n\
- transition 只写一句：同一地同一刻直接接，写「直接接」；换了地点或时间，写一句简短的时间跳转/过场句作接口（如「第二天傍晚」「半小时后到家」「回到卧室时」），不用长篇解释路上经过；如果本场在场人物跟上一场不同，transition/事件要交代谁离开、谁怎么到/加入，不能凭空换人。\n\
- who 只写本场真正在场的人物标准名；本场对白只在这些人物之间发生，换对话对象要有过渡。\n\
- **第 1 场衔接【上一章结尾场景】和【上一章最后 600 字】**：同一地点/相邻场景就直接接着上一章结尾写，transition 写「直接接」，不用硬加过场；如果换了时间或地点，就用一句简短的时间跳转或过场句作接口，transition 写清这个接口，不要长篇写路途，也绝不许毫无过渡直接切到新地点（time/place 与上一章结尾不同却写「直接接」）。\n\
- words 是这一场大约写多少字；{} 场加起来要约等于这一章目标 {} 字。\n",
        evlen, evlen, per, evlen, target_chars
    ));
    let mut user = prompt.clone();
    let mut why = String::new();
    let mut rows: Option<Vec<Value>> = None;
    for _try in 0..2 {
        let r = match chat_opt_auto(&user, SYS_PROMPT, 2048, 0.2, Some(false), None, None, None) {
            Ok(r) => r,
            Err(e) => {
                why = format!("问模型这一趟没成（{}）", first_n(&e, 80));
                break;
            }
        };
        let (rr, w) = _novel_storyboard_parse(&r.text, Some(&events));
        if rr.as_ref().map(|v| !v.is_empty()).unwrap_or(false) {
            why = w;
            rows = Some(_novel_storyboard_check(
                rr.unwrap_or_default(),
                &task,
                &names,
                target_chars,
            ));
            break;
        }
        why = w;
        user = format!(
            "{}\n\n你上一遍的输出没法用（{}）。重新只输出那个 JSON 数组：{} 个对象，不要别的字。",
            prompt, why, evlen
        );
    }
    let mut rows = match rows {
        Some(r) if !r.is_empty() => r,
        _ => {
            let why_s = if why.is_empty() {
                "原因没记下来"
            } else {
                &why
            };
            act_log(
                "小说工坊",
                &format!(
                    "分镜（第 {} 章）：没算出来（{}），这一章退回场景账",
                    no, why_s
                ),
            );
            return json!({
                "rows": [],
                "src": "ledger",
                "hash": "",
                "note": format!("分镜没算出来（{}），这一章照旧用场景账", why_s)
            });
        }
    };
    // 跨章第一场转场兜底：上一章结尾与第 1 场时间/地点不同却写了“直接接”，改成明确的过场要求。
    if let Some((pt, pp)) = &prev_end_scene {
        if let Some(first) = rows.first_mut() {
            let t1 = first
                .get("time")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let p1 = first
                .get("place")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let clean = |x: &str| {
                x.split('（')
                    .next()
                    .unwrap_or("")
                    .split('(')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            };
            let tr = first
                .get("transition")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let changed = clean(&t1) != clean(pt) || (!p1.is_empty() && p1 != *pp);
            if changed && (tr.is_empty() || tr == "直接接") {
                first["transition"] = json!(format!(
                    "从上一章结尾（{}／{}）到本场（{}／{}）：用一句简短时间跳转或过场句作接口（如「第二天傍晚」「半小时后…」），不用长篇写路途，但不能直接硬切",
                    pt, pp, t1, p1
                ));
            }
        }
    }
    let hook = task
        .get("hook")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let table = _novel_storyboard_table(&rows, &events, &hook);
    _novel_storyboard_save(name, no, &fp, &table, "task", &pfp);
    let found = _novel_storyboard_find(name, no);
    let sb_rel = relpath(
        &found.unwrap_or_else(|| {
            _novel_storyboard_dir(name).join(format!("第{:03}章·<标题>.md", no))
        }),
        &_novel_dir(name),
    );
    act_log(
        "小说工坊",
        &format!(
            "分镜（第 {} 章）：{} 场｜指纹 {}｜存进 {}",
            no,
            rows.len(),
            fp,
            sb_rel
        ),
    );
    json!({
        "rows": rows,
        "src": "model",
        "hash": fp,
        "note": format!("按第 {} 章任务单刚推的表（指纹 {}），存进了 {}", no, fp, sb_rel)
    })
}

/// 旧版 `novel_storyboard_from_text`：已写好的第 no 章正文 → 拆成场景表。
pub fn novel_storyboard_from_text(name: &str, no: i64, text: &str) -> (bool, String) {
    let body = text.trim().to_string();
    let nws_n = nws(&body);
    if nws_n < 50 {
        return (
            false,
            format!("第 {} 章正文太短（{} 字），不值得拆", no, nws_n),
        );
    }
    let c = novel_context(name);
    let people = state_people(c.get("人物状态").and_then(|v| v.as_str()).unwrap_or(""));
    let names: Vec<String> = people
        .iter()
        .filter_map(|p| p.get("name").and_then(|v| v.as_str()))
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    let state_s = py_truthy_str(c.get("人物状态"));
    let state_s = if state_s.is_empty() {
        "（没有）".to_string()
    } else {
        state_s
    };
    let body6k = first_n(&body, 6000);
    let per_words = std::cmp::max(1, (nws_n / 3) as i64);
    let prompt = format!(
        "{}{}下面是《{}》第 {} 章的正文，把它拆成场景表：每一场在什么时间、什么地点、谁在场、哪个人物的情绪从什么变到什么、跟上一场怎么接、约占多少字。\n\n\
【第 {} 章正文】\n{}\n\n\
【人物当前状态】\n{}\n\n\
只输出一个 JSON 数组，不要输出别的字。一共拆成几场由你按正文里的场景变化定（至少 1 场，最多 8 场），每一场一个对象，按这个格式：\n\
{{\"time\":\"第二天 傍晚（依据：文中「次日天黑」）\",\"place\":\"面馆\",\"who\":[\"小满\",\"孟茹\"],\
\"emotions\":\"小满：局促→摊牌；孟茹：试探→心疼\",\"transition\":\"直接接\",\"words\":{}}}\n\
规矩（程序会逐条回校，做不到的字段会被改掉）：\n\
- time 先写相对上一章过了多久（同一天／第二天／三天后／一周后…，依据文中线索），再写时段，并在括号里写明「依据：…」；找不到线索就写「看不出来」。\n\
- emotions 写**这一场里每个人物的情绪变化**：格式「人物：起始情绪→结束情绪」，多个人物用「；」隔开，必须用→写出从什么过渡到什么；人物从这一场在场的人里认，不要只写一个固定心情；看不出情绪变化就写「看不出来」。\n\
- transition 跳了时间或换了地方就一句话写清楚；同一地同一刻直接接，写「直接接」。\n\
- words 是这一场约占多少字；各场合计约等于全章 {} 字。\n",
        // QCK-285 v0.3 REQ-006：粘贴文本拆镜只拆已有正文里的场次，本书写作要求在此只作参照，
        // 不得据此补写正文里没发生的戏。
        novel_requirements_ref_block(name),
        NOVEL_STORYBOARD_TEXT_TAG,
        name,
        no,
        no,
        body6k,
        state_s.trim(),
        per_words,
        nws_n
    );
    let body_chars = body.chars().count() as i64;
    let mut mt: i64 = std::cmp::max(1600, std::cmp::min(MAX_OUT as i64, 400 + body_chars / 8));
    let mut user = prompt.clone();
    let mut why = String::new();
    let mut rows: Option<Vec<Value>> = None;
    let mut cut = false;
    for _try in 0..2 {
        let r = match chat_opt_auto(
            &user,
            SYS_PROMPT,
            mt as u64,
            0.2,
            Some(false),
            None,
            None,
            None,
        ) {
            Ok(r) => r,
            Err(e) => {
                return (
                    false,
                    format!("第 {} 章拆场景没成（问模型失败：{}）", no, first_n(&e, 80)),
                );
            }
        };
        let (rr, w) = _novel_storyboard_parse(&r.text, None);
        if rr.as_ref().map(|v| !v.is_empty()).unwrap_or(false) {
            why = w;
            rows = Some(_novel_storyboard_check_text(
                rr.unwrap_or_default(),
                &names,
                nws_n as i64,
            ));
            break;
        }
        why = w;
        if r.finish == "length" {
            cut = true;
        }
        mt *= 2;
        user = format!(
            "{}\n\n场数不超过 6，每格不超过 20 字。\n\n你上一遍的输出没法用（{}）。重新只输出那个 JSON 数组：每场一个对象，不要别的字。",
            prompt, why
        );
    }
    let rows = match rows {
        Some(r) if !r.is_empty() => r,
        _ => {
            let why_s = if why.is_empty() {
                "原因没记下来"
            } else {
                &why
            };
            return (
                false,
                format!(
                    "第 {} 章拆场景没成（{}{}），记成未拆",
                    no,
                    why_s,
                    if cut {
                        "；输出在额度顶上被截断"
                    } else {
                        ""
                    }
                ),
            );
        }
    };
    let fp = _novel_storyboard_text_fp(name, &body);
    let table = _novel_storyboard_table(&rows, &[], "");
    _novel_storyboard_save(name, no, &fp, &table, "text", "");
    (
        true,
        format!("第 {} 章拆了 {} 场（原文指纹 {}）", no, rows.len(), fp),
    )
}

/// 旧版 `novel_storyboard_decompose_book`：把已写章节拆成场景表。
/// QCK-298：`skip_existing=true` 为导入内补漏遍——已有分镜（kind=="text"/"task"）的章一律跳过、
/// 不看指纹，只拆从没拆过的章（两参同 true 时 skip_existing 优先）；false 时 only_stale 指纹语义逐字不变。
pub fn novel_storyboard_decompose_book(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    only_stale: bool,
    skip_existing: bool,
    chapters: Option<&[i64]>,
) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节，没什么可拆的", name));
    }
    let want: Option<HashSet<i64>> = chapters.map(|c| c.iter().copied().collect());
    let mut todo: Vec<(i64, PathBuf)> = Vec::new();
    for p in &chs {
        let Some(cn) = novel_chapter_no(p) else {
            continue;
        };
        if cn == 0 {
            continue;
        }
        if let Some(w) = &want {
            if !w.contains(&cn) {
                continue;
            }
        }
        if want.is_none() && (only_stale || skip_existing) {
            let (_body, fp, kind) = _novel_storyboard_load(name, cn);
            if skip_existing {
                // QCK-298 补漏遍：拆过的（text/task）一律跳过，不看指纹；skip_existing 优先于 only_stale。
                if kind == "task" || kind == "text" {
                    continue;
                }
            } else if kind == "task" {
                continue;
            } else if kind == "text" && fp == _novel_storyboard_text_fp(name, &_read(p)) {
                continue;
            }
        }
        todo.push((cn, p.clone()));
    }
    let n = todo.len();
    if n == 0 {
        if let Some(w) = &want {
            let mut ws: Vec<i64> = w.iter().copied().collect();
            ws.sort();
            return (
                false,
                format!(
                    "《{}》没有第 {} 章的已写正文，重拆没得做",
                    name,
                    ws.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                ),
            );
        }
        return (
            true,
            if skip_existing {
                format!(
                    "没有没拆过的章：{} 章都有场景表，补漏一章都不用拆",
                    chs.len()
                )
            } else {
                format!(
                    "场景表都是新的：{} 章核对过，缺的没有、旧的没变，一章都不用拆",
                    chs.len()
                )
            },
        );
    }
    let mut done: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let mut stopped = false;
    for (i, (cn, p)) in todo.iter().enumerate() {
        let i = i + 1;
        if stop() {
            stopped = true;
            break;
        }
        progress(
            &format!(
                "{} {}/{} 章…",
                if skip_existing {
                    "补拆未拆章"
                } else {
                    "拆解场景"
                },
                i,
                n
            ),
            (i - 1) as f64 / n as f64,
        );
        let (ok, why) = novel_storyboard_from_text(name, *cn, &_read(p));
        if ok {
            done.push(why);
        } else {
            failed.push(why);
        }
    }
    let mut parts: Vec<String> = vec![format!(
        "{} {} 章",
        if skip_existing {
            "补拆未拆章"
        } else {
            "场景表拆了"
        },
        done.len()
    )];
    if !failed.is_empty() {
        let head = failed
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("；");
        parts.push(format!(
            "{} 章没拆成：{}{}",
            failed.len(),
            head,
            if failed.len() > 5 { "…" } else { "" }
        ));
    }
    if stopped {
        parts.push("中途停了，已拆的保留，没拆的下回接着拆".to_string());
    }
    (failed.is_empty() && !stopped, parts.join("；"))
}

/// 旧版 `novel_timeline_block`：前情时间线（章号 < no 的最近 k 个有分镜的章）。
pub fn novel_timeline_block(name: &str, no: i64, k: usize) -> String {
    let tl_line = |cn: i64, rs: &[Value]| -> String {
        let first = &rs[0];
        let mut ws: Vec<String> = Vec::new();
        for r in rs {
            if let Some(a) = r.get("who").and_then(|v| v.as_array()) {
                for w in a {
                    if let Some(s) = w.as_str() {
                        if !s.is_empty() && !ws.contains(&s.to_string()) {
                            ws.push(s.to_string());
                        }
                    }
                }
            }
        }
        let who_s = ws.join("、");
        format!(
            "第{}章｜{}｜{}｜{}",
            cn,
            vstr(&first["time"]),
            vstr(&first["place"]),
            if who_s.is_empty() {
                "（没写）"
            } else {
                &who_s
            }
        )
    };
    let mut picked: Vec<String> = Vec::new();
    let no_thr = no;
    let chs = novel_chapters(name);
    for p in chs.iter().rev() {
        let Some(cn) = novel_chapter_no(p) else {
            continue;
        };
        if cn == 0 || cn >= no_thr {
            continue;
        }
        let (body, _fp, _kind) = _novel_storyboard_load(name, cn);
        let rs = _novel_storyboard_parse_table(&body);
        if !rs.is_empty() {
            picked.push(tl_line(cn, &rs));
        }
        if picked.len() >= k {
            break;
        }
    }
    if picked.is_empty() {
        return String::new();
    }
    picked.reverse();
    format!(
        "【前情时间线——最近 {} 章（时间怎么走的，照这个接）】\n{}\n\n",
        picked.len(),
        picked.join("\n")
    )
}

/// 旧版 `novel_storyboard_block`：分镜表 → 注进写章提示词的块。
pub fn novel_storyboard_block(
    sb: &Value,
    events: &[String],
    moods: &[String],
    hook: &str,
) -> (String, Value) {
    let rows: Vec<Value> = sb
        .get("rows")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let info = json!({
        "scenes": rows.len(),
        "src": sb.get("src").and_then(|v| v.as_str()).unwrap_or(""),
        "hash": sb.get("hash").and_then(|v| v.as_str()).unwrap_or("")
    });
    if rows.is_empty() {
        return (String::new(), info);
    }
    let mut lines: Vec<String> = Vec::new();
    for (idx, r) in rows.iter().enumerate() {
        let i = idx + 1;
        let who: Vec<String> = r
            .get("who")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let who_s = who.join("、");
        let mood = if i <= moods.len() {
            moods[i - 1].as_str()
        } else {
            ""
        };
        let mood_s = if mood.is_empty() { "没排" } else { mood };
        let event = if i <= events.len() {
            events[i - 1].as_str()
        } else {
            r.get("event").and_then(|v| v.as_str()).unwrap_or("")
        };
        let emo_raw = vstr(&r["emotions"]);
        let flow = if !emo_raw.trim().is_empty() {
            format!("人物情绪变化：{}", emo_raw.trim())
        } else {
            format!(
                "{}→{}（情绪词：{}）",
                vstr(&r["mood_owner"]),
                vstr(&r["mood_how"]),
                mood_s
            )
        };
        lines.push(format!(
            "第{}场｜时间：{}｜地点：{}｜在场：{}｜{}｜转场：{}｜约{}字｜事件：{}",
            vi(&r["no"]),
            vstr(&r["time"]),
            vstr(&r["place"]),
            if who_s.is_empty() {
                "（没写）"
            } else {
                &who_s
            },
            flow,
            vstr(&r["transition"]),
            vi(&r["words"]),
            event
        ));
    }
    let mut blk = format!(
        "【分镜——每一场按这个顺序、这个时间演】\n{}\n",
        lines.join("\n")
    );
    if !hook.trim().is_empty() {
        blk.push_str(&format!(
            "本章钩子：{} ——整章里要写到这件事（哪一场都行，不必最后一句）。\n",
            hook
        ));
    }
    blk.push_str(
        "每场的转场那一笔必须写出来（过了几天、几点、怎么到的那里）；\
一场都不许少、不许重、不许调序；钩子写到自然的地方就带出来，别为它硬加结尾。\n\
【每一场开头都要先收尾】上一场还悬着的人、话、事——本章第一场接的就是上一章\
末尾那一场——挑还悬着的那样，在这一场开头交代完（人怎么样了、话说完没有、\
事办完没有），交代完了再进这一场的事件；上一场已经收干净的就不许重复交代。\n\
【切换要接得住】场与场之间在时间、地点、因果上要接得上：跳了时间，就在开头\
那一笔里交代跳了多久、人是怎么到那儿的；上一场结尾人在哪、还有谁在场，\
要跟这一场开头对得上，不许凭空换时间、换地方、换人。\n\
【表是给你看的，不是正文】表里的备注字眼——「紧接着」「直接接」「看不出来」\
「依据：」「约N字」「情绪词：」「人物情绪变化」——一个都不许出现在正文里。\
每场的「人物：起始→结束」要按人物把变化演出来，不要只写固定一个心情。\
转场写「直接接」＝这一场开头不写过场话、直接进事件，\
但上一场的收尾照写（收尾是上一场那件事的着落，过场话是怎么过去的过程，\
两样是两回事）；写「紧接着」＝不跳时间。\n",
    );
    (format!("{}\n", blk), info)
}

/// 旧版 `novel_storyboard_report`：写章报告里那一行 ≤120 字的摘要。
pub fn novel_storyboard_report(sb: &Value) -> String {
    let rows: Vec<Value> = sb
        .get("rows")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if rows.is_empty() {
        return String::new();
    }
    let mut owners: Vec<String> = Vec::new();
    for r in &rows {
        let o = vstr(&r["mood_owner"]);
        if !owners.contains(&o) {
            owners.push(o);
        }
    }
    let first = &rows[0];
    let last = &rows[rows.len() - 1];
    first_n(
        &format!(
            "分镜：{} 场｜时间：第1场 {} → 第{}场 {}｜情绪归属：{}",
            rows.len(),
            vstr(&first["time"]),
            vi(&last["no"]),
            vstr(&last["time"]),
            owners.join("、")
        ),
        120,
    )
}

#[cfg(test)]
mod book_req_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    const REQ_TEXT: &str = "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓";

    /// 记录型假 llama-server：收下每个请求原文，回一段解析不出场次的正文（只关心发出去什么）。
    fn recording_server(content: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
        let rec: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let payload =
            json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let sink = rec.clone();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                        let need: usize = head
                            .lines()
                            .find_map(|x| x.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        if buf.len() >= p + 4 + need {
                            break;
                        }
                    }
                }
                sink.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).to_string());
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        (port, rec)
    }

    /// 跑一趟粘贴文本拆镜：返回模型实际收到的请求体（剥掉请求头再比对）。
    fn storyboard_run(tag: &str, mode: &str) -> Vec<String> {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285d-{}-{}-{:?}",
            tag,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("小说").join(name);
        std::fs::create_dir_all(&book).unwrap();
        if mode == "req" {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), REQ_TEXT).unwrap();
        } else if mode == "blank" {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), "  \n\t\n").unwrap();
        }
        let (port, rec) = recording_server("这不是 JSON");
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let body = format!(
            "人物甲走进测试城，在门口撞上了人物乙。{}人物甲说了一句就走了。",
            "事件A的经过写在这里，足够长以满足拆镜的字数门槛。".repeat(4)
        );
        let _ = novel_storyboard_from_text(name, 1, &body);
        let bodies: Vec<String> = rec
            .lock()
            .unwrap()
            .iter()
            .map(|b| b.splitn(2, "\r\n\r\n").nth(1).unwrap_or(b).to_string())
            .collect();
        let _ = std::fs::remove_dir_all(&root);
        bodies
    }

    /// QCK-285 v0.3 REQ-006：粘贴文本拆镜只拆已有正文里的场次，
    /// 本书写作要求以参照形态进提示词，不得据它加戏或改写正文事实。
    #[test]
    fn book_requirements_ref_block_in_storyboard_from_text_prompt() {
        let bodies = storyboard_run("sb", "req");
        assert!(!bodies.is_empty(), "粘贴拆镜应向模型发请求（假服务没收到）");
        let joined = bodies.join("\n");
        assert!(
            joined.contains("人物甲之后不得黑化") && joined.contains("事件A的真相只能由人物乙揭晓"),
            "拆镜提示词应含要求原文：{}",
            first_n(&joined, 160)
        );
        assert!(joined.contains("仅供参照"), "拆镜提示词应以参照形态注入");
        assert!(
            joined.contains("不得据此改写"),
            "参照块必须写明不得据此改写已有内容"
        );
        assert!(
            joined.contains("《测试书甲》第 1 章的正文，把它拆成场景表"),
            "书名占位必须仍是书名（插入参照块后实参顺序不能错位）"
        );
        assert!(
            !joined.contains("【本书必须遵守的硬性要求"),
            "拆镜是提取趟，不得吃硬约束块"
        );
    }

    /// v0.3 兼容性：没有要求文件时拆镜请求体逐字不变。
    #[test]
    fn book_requirements_empty_file_keeps_storyboard_prompt_unchanged() {
        let none = storyboard_run("e1", "none");
        let blank = storyboard_run("e2", "blank");
        assert!(!none.is_empty() && !blank.is_empty());
        assert_eq!(
            none, blank,
            "空要求时拆镜请求体必须完全一致（空块等同没注入）"
        );
        assert!(
            !none.join("\n").contains("本书写作要求"),
            "空要求时不该出现任何要求块字样"
        );
    }

    /// QCK-295：分镜正文指纹必须并入人物表与人物状态.md 的内容哈希——
    /// 分段导入暂停期间用户改表/改卡 → 指纹变 → only_stale 重拆按新内容重出场景表。
    #[test]
    fn 分镜正文指纹含人物表与状态卡哈希() {
        let root = std::env::temp_dir().join(format!(
            "sb-sbfp-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let nr = root.join("小说");
        let sr = root.join("文笔库");
        std::fs::create_dir_all(&nr).unwrap();
        std::fs::create_dir_all(&sr).unwrap();
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: nr.clone(),
            style_root: sr.clone(),
            logs_dir: nr.join("日志"),
            port: 0,
            model: "无服务".to_string(),
            ctx: 8192,
        });
        let d = nr.join("指纹书");
        std::fs::create_dir_all(&d).unwrap();
        let body = "第一章正文测试。".repeat(4);
        let fp0 = _novel_storyboard_text_fp("指纹书", &body);
        assert_eq!(
            fp0,
            _novel_storyboard_text_fp("指纹书", &body),
            "同输入必须稳定"
        );
        std::fs::write(d.join("人物状态.md"), "# 人物状态\n\n人物甲：20岁\n").unwrap();
        let fp1 = _novel_storyboard_text_fp("指纹书", &body);
        assert_ne!(fp0, fp1, "状态卡落盘要变指纹");
        let (store, anchor) = novel_cast_store_local("指纹书").unwrap();
        crate::cast::save(
            &store,
            &anchor,
            &json!({"people": [{"name": "人物甲", "sex": "女"}], "edges": []}),
        )
        .unwrap();
        let fp2 = _novel_storyboard_text_fp("指纹书", &body);
        assert_ne!(fp1, fp2, "人物表出现要变指纹");
        crate::cast::save(
            &store,
            &anchor,
            &json!({"people": [{"name": "人物乙", "sex": "男"}], "edges": []}),
        )
        .unwrap();
        let fp3 = _novel_storyboard_text_fp("指纹书", &body);
        assert_ne!(fp2, fp3, "手改人物表必须变指纹（续跑重拆分镜的依据）");
        assert_ne!(
            _novel_storyboard_text_fp("指纹书", "换了段正文"),
            fp3,
            "正文不同指纹仍要不同"
        );
    }

    /// QCK-298：导入内补漏遍（skip_existing=true）不重拆已拆章——
    /// 已有 text 分镜的章即使人物状态改了、指纹过期也一律跳过，只拆从没拆过的章；
    /// 对照：skip_existing=false（手动态）同盘状态下指纹过期照旧重拆，手动语义不变。
    #[test]
    fn 导入补漏遍不重拆已拆章() {
        let root = std::env::temp_dir().join(format!(
            "sb-qck298-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let nr = root.join("小说");
        let sr = root.join("文笔库");
        std::fs::create_dir_all(&nr).unwrap();
        std::fs::create_dir_all(&sr).unwrap();
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: nr.clone(),
            style_root: sr.clone(),
            logs_dir: nr.join("日志"),
            port: 0,
            model: "无服务".to_string(),
            ctx: 8192,
        });
        let name = "补漏书";
        let d = nr.join(name);
        let chd = d.join("章节");
        std::fs::create_dir_all(&chd).unwrap();
        let body = "人物甲在测试镇口转了一圈，又走回来。".repeat(3);
        std::fs::write(chd.join("第001章·假题一.md"), &body).unwrap();
        std::fs::write(chd.join("第002章·假题二.md"), &body).unwrap();
        _novel_storyboard_save(
            name,
            1,
            "12345678",
            "1场｜测试地点｜人物甲｜假事件",
            "text",
            "",
        );
        let sbp = _novel_storyboard_find(name, 1).expect("预置分镜文件应在位");
        let saved = _read(&sbp);
        // 改人物状态卡 → 第 1 章现算指纹与盘上不同（QCK-295 语义下手动态会重拆）
        std::fs::write(d.join("人物状态.md"), "# 人物状态\n\n人物甲：30岁\n").unwrap();
        let stop = || false;
        // 补漏遍：第 1 章拆过即跳过（不看指纹），第 2 章没拆过进入待拆（port=0 被尝试即失败）
        let (ok1, m1) =
            novel_storyboard_decompose_book(name, &mut |_s, _f| {}, &stop, true, true, None);
        assert!(!ok1, "port=0 下第 2 章应拆失败：{m1}");
        assert!(!m1.contains("第 1 章"), "补漏遍不该尝试已拆章：{m1}");
        assert!(m1.contains("第 2 章"), "补漏遍应只拆没拆过的章：{m1}");
        assert!(m1.contains("补拆未拆章"), "补漏遍结果必须用补拆口径：{m1}");
        assert_eq!(_read(&sbp), saved, "已拆章盘上分镜必须一字不动");
        // 手动态对照：同盘状态 skip_existing=false，第 1 章指纹过期被重尝试
        let (_ok2, m2) =
            novel_storyboard_decompose_book(name, &mut |_s, _f| {}, &stop, true, false, None);
        assert!(m2.contains("第 1 章"), "手动态指纹过期应照旧重拆：{m2}");
        assert!(m2.contains("场景表拆了"), "手动态结果口径不变：{m2}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod chg020_tests {
    use super::*;

    fn chg020_env_at(root: &std::path::Path) {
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

    fn chg020_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sb-chg020-{}", tag));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// CHG-020 行为测试：逐章分镜摘要——事件按场拆且去编号、情绪编号拼接、钩子原话；按章号升序。
    #[test]
    fn chg020_分镜摘要拆场与排序() {
        let tag = format!("{:?}", std::thread::current().id())
            .replace('(', "-")
            .replace(')', "-");
        let root = chg020_root(&tag);
        chg020_env_at(&root);
        let sb = root.join("小说/测试书甲/分镜");
        std::fs::create_dir_all(&sb).unwrap();
        std::fs::write(
            sb.join("第002章·第二章.md"),
            "# 第 2 章｜原文指纹 abc12345\n\n\
| 场 | 时间 | 地点 | 人物 | 情绪 | 转场 | 字数 |\n\
|---|---|---|---|---|---|---|\n\
| 1 | 夜 | 屋内 | 人物甲 | 人物甲：平静→紧张 | 直接接 | 500 |\n\
| 2 | 紧接着 | 屋外 | 人物乙 | 人物乙：愤怒→释然 | 切 | 400 |\n\n\
- 事件（原话）：1.乙做乙事 2.甲做甲事\n\
- 钩子（原话）：人物乙留下了纸条\n",
        )
        .unwrap();
        std::fs::write(
            sb.join("第001章·第一章.md"),
            "# 第 1 章｜任务单指纹 def67890\n\n\
| 场 | 时间 | 地点 | 人物 | 情绪 | 转场 | 字数 |\n\
|---|---|---|---|---|---|---|\n\
| 1 | 晨 | 渡口 | 人物甲 | 人物甲：迟疑→果断 | 直接接 | 600 |\n\n\
- 事件（原话）：1.甲在渡口等船\n\
- 钩子（原话）：船迟迟不来\n",
        )
        .unwrap();
        let rows = novel_storyboard_summaries("测试书甲");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["no"], 1);
        assert_eq!(rows[1]["no"], 2);
        let r2 = &rows[1];
        assert_eq!(
            r2["events"].as_array().unwrap(),
            &vec![
                Value::String("乙做乙事".into()),
                Value::String("甲做甲事".into())
            ]
        );
        assert_eq!(r2["mood"], "1.人物甲：平静→紧张 2.人物乙：愤怒→释然");
        assert_eq!(r2["hook"], "人物乙留下了纸条");
        assert_eq!(r2["moods"].as_array().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// CHG-020 行为测试：无分镜目录返回空；只有 7 列表（无事件/钩子行）的章仍出 moods。
    #[test]
    fn chg020_摘要空目录与纯表章() {
        let tag = format!("{:?}", std::thread::current().id())
            .replace('(', "-")
            .replace(')', "-");
        let root = chg020_root(&tag);
        chg020_env_at(&root);
        std::fs::create_dir_all(root.join("小说/测试书甲")).unwrap();
        assert!(novel_storyboard_summaries("测试书甲").is_empty());
        let sb = root.join("小说/测试书甲/分镜");
        std::fs::create_dir_all(&sb).unwrap();
        std::fs::write(
            sb.join("第001章·第一章.md"),
            "# 第 1 章｜原文指纹 abc00000\n\n\
| 场 | 时间 | 地点 | 人物 | 情绪 | 转场 | 字数 |\n\
|---|---|---|---|---|---|---|\n\
| 1 | 暮 | 山头 | 人物甲 | 人物甲：警惕→松弛 | 直接接 | 300 |\n",
        )
        .unwrap();
        std::fs::write(
            sb.join("第002章·全空.md"),
            "# 第 2 章｜原文指纹 abc11111\n\n（没有表也没有事件钩子行）\n",
        )
        .unwrap();
        let rows = novel_storyboard_summaries("测试书甲");
        assert_eq!(rows.len(), 1, "全空章应跳过");
        assert_eq!(rows[0]["no"], 1);
        assert_eq!(rows[0]["events"].as_array().unwrap().len(), 0);
        assert_eq!(rows[0]["hook"], "");
        assert_eq!(rows[0]["mood"], "1.人物甲：警惕→松弛");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// CHG-020 审查修复（QCK-306）：事件拆场支持多位数编号；数字后无 '.'（如 2024年）不切。
    #[test]
    fn chg020_事件多位数编号拆场() {
        let tag = format!("{:?}", std::thread::current().id())
            .replace('(', "-")
            .replace(')', "-");
        let root = chg020_root(&tag);
        chg020_env_at(&root);
        let sb = root.join("小说/测试书甲/分镜");
        std::fs::create_dir_all(&sb).unwrap();
        std::fs::write(
            sb.join("第001章·第一章.md"),
            "# 第 1 章｜原文指纹 abc22222\n\n\
- 事件（原话）：1.事一 2024年 2.事二 3.事三 4.事四 5.事五 6.事六 7.事七 8.事八 9.事九 10.事十 11.事十一\n\
- 钩子（原话）：钩子甲\n",
        )
        .unwrap();
        let rows = novel_storyboard_summaries("测试书甲");
        assert_eq!(rows.len(), 1);
        let events = rows[0]["events"].as_array().unwrap();
        assert_eq!(events.len(), 11, "多位数编号 10. 11. 应各自切场");
        assert_eq!(events[0], Value::String("事一 2024年".into()));
        assert_eq!(events[9], Value::String("事十".into()));
        assert_eq!(events[10], Value::String("事十一".into()));
        assert_eq!(rows[0]["hook"], "钩子甲");
        let _ = std::fs::remove_dir_all(&root);
    }
}
