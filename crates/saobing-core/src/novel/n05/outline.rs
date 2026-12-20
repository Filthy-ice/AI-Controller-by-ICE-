//! n05::outline
use super::*;

/// 旧版 `_CHAP_LINE`：只认阿拉伯数字开头、且整行以「第N章」起头的行。

pub(super) fn chap_line_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap())
}

/// 旧版 `_chap_lines`：从一段文字里挑出「第N章 …」的行，返回 [(章号, 洗过的原文行)]。
pub fn _chap_lines(block: &str) -> Vec<(i64, String)> {
    let mut out: Vec<(i64, String)> = Vec::new();
    for ln in block.split('\n') {
        if let Some(m) = chap_line_re().captures(ln) {
            let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            out.push((no, lstrip_chap(ln.trim()).trim().to_string()));
        }
    }
    out
}

/// 旧版 `_plan_dedupe`：【章节计划】按章号去重＋升序。同一个章号出现多次时留最后一次（最近排的更准）。
pub fn _plan_dedupe(body: &str) -> String {
    let rows = _chap_lines(body);
    if rows.is_empty() {
        return body.trim_matches('\n').to_string();
    }
    let notes: Vec<String> = body
        .split('\n')
        .filter(|ln| !ln.trim().is_empty() && !chap_line_re().is_match(ln))
        .map(|ln| ln.trim_end().to_string())
        .collect();
    let mut best: BTreeMap<i64, String> = BTreeMap::new();
    for (no, ln) in rows {
        best.insert(no, ln);
    }
    let mut all: Vec<String> = notes;
    for (_k, v) in best {
        all.push(v);
    }
    all.join("\n").trim_matches('\n').to_string()
}

/// 旧版 `_outline_cut`：把 大纲.md 里【key】这一段（含标题）抠出来；没有就返回空串。
pub fn _outline_cut(txt: &str, key: &str) -> String {
    let pat = format!(r"(?m)^【{}】\s*$", regex::escape(key));
    let re = Regex::new(&pat).unwrap();
    let Some(m) = re.find(txt) else {
        return String::new();
    };
    let rest = &txt[m.end()..];
    let cut = Regex::new(r"(?m)^【")
        .unwrap()
        .find(rest)
        .map(|x| x.start())
        .unwrap_or(rest.len());
    let body = &rest[..cut];
    format!("【{}】\n{}", key, body.trim_matches('\n'))
        .trim()
        .to_string()
}

/// 旧版 `novel_outline_set` / `outline_splice` 用的：把 `keys` 里那几段（含标题）从文字里整段删掉。
pub fn strip_sections(txt: &str, keys: &[&str]) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for line in txt.split('\n') {
        let starts_any = keys.iter().any(|k| line.starts_with(&format!("【{}】", k)));
        let starts_bracket = line.starts_with('【');
        if starts_any {
            skipping = true;
        } else if skipping && starts_bracket {
            skipping = false;
        }
        if !skipping {
            kept.push(line);
        }
    }
    kept.join("\n")
}

/// 旧版 `_outline_reorder`：大纲里的段落按固定顺序摆：说明 → 全书计划 → 章节计划 → 已写章节 → 已写计划 → 原书目录。
pub fn _outline_reorder(txt: &str) -> String {
    let mut segs: BTreeMap<&str, String> = BTreeMap::new();
    for k in OUTLINE_ORDER.iter() {
        let s = _outline_cut(txt, k);
        let v = if s.is_empty() {
            String::new()
        } else {
            let pat = format!(r"(?m)^【{}】\s*\n?", regex::escape(k));
            Regex::new(&pat)
                .unwrap()
                .replace(&s, "")
                .trim_matches('\n')
                .to_string()
        };
        segs.insert(k, v);
    }
    let moved = _chap_lines(segs.get("全书计划").map(|s| s.as_str()).unwrap_or(""));
    if !moved.is_empty() {
        let kept: Vec<String> = segs
            .get("全书计划")
            .map(|s| s.as_str())
            .unwrap_or("")
            .split('\n')
            .filter(|ln| !chap_line_re().is_match(ln))
            .map(|ln| ln.to_string())
            .collect();
        let new_full = kept.join("\n").trim_matches('\n').to_string();
        segs.insert("全书计划", new_full);
        let cur = segs.get("章节计划").cloned().unwrap_or_default();
        let prefix = if !cur.trim().is_empty() {
            format!("{}\n", cur)
        } else {
            String::new()
        };
        let joined = moved
            .iter()
            .map(|(_no, ln)| ln.clone())
            .collect::<Vec<_>>()
            .join("\n");
        segs.insert("章节计划", format!("{}{}", prefix, joined));
    }
    let ch_cur = segs.get("章节计划").cloned().unwrap_or_default();
    if !ch_cur.trim().is_empty() {
        let deduped = _plan_dedupe(&ch_cur);
        segs.insert("章节计划", deduped);
    }
    // QCK-238：【已写计划】里的计划行同样按章号去重＋升序摆（程序记账段）
    let wp_cur = segs.get("已写计划").cloned().unwrap_or_default();
    if !wp_cur.trim().is_empty() {
        let deduped = _plan_dedupe(&wp_cur);
        segs.insert("已写计划", deduped);
    }
    let rest0 = strip_sections(txt, &OUTLINE_ORDER);
    let rest = Regex::new(r"(?m)^# 大纲\s*")
        .unwrap()
        .replace(&rest0, "")
        .trim_matches('\n')
        .to_string();
    let mut blocks: Vec<String> = Vec::new();
    for k in OUTLINE_ORDER.iter() {
        let s = segs.get(k).cloned().unwrap_or_default();
        if !s.trim().is_empty() {
            blocks.push(format!("【{}】\n{}", k, s));
        }
    }
    let mut all: Vec<String> = Vec::new();
    if !rest.is_empty() && !rest.trim().is_empty() {
        all.push(rest);
    }
    for b in blocks {
        if !b.is_empty() && !b.trim().is_empty() {
            all.push(b);
        }
    }
    all.join("\n\n")
}

/// 旧版 `outline_free`：大纲里"给作者改"的那两段（含标题）。
pub fn outline_free(txt: &str) -> String {
    OUTLINE_FREE
        .iter()
        .map(|k| _outline_cut(txt, k))
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// 旧版 `outline_splice`：把模型交回来的那两段拼回原大纲：锁着的两段一律用原来的字节，
/// 模型要是多嘴把它们又写了一遍，先删掉再拼回去。
pub fn outline_splice(new_free: &str, old: &str) -> String {
    let mut txt = strip_sections(new_free.trim(), &OUTLINE_LOCKED)
        .trim_matches('\n')
        .to_string();
    for k in OUTLINE_LOCKED.iter() {
        let s = _outline_cut(old, k);
        if !s.trim().is_empty() {
            if !txt.trim().is_empty() {
                txt.push_str("\n\n");
            }
            txt.push_str(&s);
        }
    }
    let txt = _outline_reorder(&txt);
    // _outline_reorder 会把「# 大纲」这一行吃掉，这里补回来：这张卡的第一行一直是它
    if txt.starts_with("# 大纲") {
        txt
    } else {
        format!("# 大纲\n\n{}", txt)
    }
}

/// 旧版 `outline_total`：【全书计划】里那个总章数；没写就返回 0。写下一章要靠它算还剩几章。
pub fn outline_total(txt: &str) -> i64 {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"总章数[：:]\s*(\d{1,4})").unwrap());
    re.captures(txt)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0)
}

/// 旧版 `outline_check`：大纲只改【全书计划】【章节计划】这两段时的额外检查。返回原因串，空串＝通过。
pub fn outline_check(oldf: &str, new: &str, note: &str) -> String {
    if outline_total(oldf) != 0 && outline_total(new) == 0 {
        return "把【全书计划】里的「总章数：N」弄丢了（写下一章要靠它算还剩几章、什么时候收尾）"
            .to_string();
    }
    let body = |t: &str| -> String {
        Regex::new(r"(?m)^【章节计划】\s*")
            .unwrap()
            .replace(&_outline_cut(t, "章节计划"), "")
            .trim()
            .to_string()
    };
    let nil = |s: &str| -> bool {
        if s.is_empty() {
            return true;
        }
        matches!(
            s.trim_matches(|c| "（）() 　".contains(c)),
            "暂无" | "无" | "待定" | "待补"
        )
    };
    let was = body(oldf);
    let now = body(new);
    if nil(&now) && (Regex::new(r"章节计划").unwrap().is_match(note) || !nil(&was)) {
        return format!(
            "没给你排出【章节计划】——交回来的这一段还是「{}」",
            if now.is_empty() {
                "空的".to_string()
            } else {
                now.clone()
            }
        );
    }
    String::new()
}

// ---------------------------------------------------------------- 大纲 / 章节计划 分文件存储（CHG-005）

pub(super) fn _plan_body_text(t: &str) -> String {
    let mut seen_head = false;
    let mut out: Vec<&str> = Vec::new();
    for l in t.lines() {
        if !seen_head && l.trim_start().starts_with("# 章节计划") {
            seen_head = true;
            continue;
        }
        out.push(l);
    }
    out.join("\n").trim().to_string()
}

/// 把合并文本拆成（大纲正文, 计划四节）：章节计划/已写章节/已写计划/原书目录 进计划份，其余（含前言、全书计划）留大纲份。
pub fn novel_outline_split_txt(txt: &str) -> (String, String) {
    let re = Regex::new(r"(?m)^【[^】\n]+】").unwrap();
    let marks: Vec<usize> = re.find_iter(txt).map(|m| m.start()).collect();
    let mut outline = String::new();
    let mut plan: Vec<String> = Vec::new();
    let head_end = marks.first().copied().unwrap_or(txt.len());
    outline.push_str(txt[..head_end].trim_end());
    for i in 0..marks.len() {
        let a = marks[i];
        let b = if i + 1 < marks.len() {
            marks[i + 1]
        } else {
            txt.len()
        };
        let seg = txt[a..b].trim_end();
        let head = seg.lines().next().unwrap_or("");
        let is_plan = head.starts_with("【章节计划")
            || head.starts_with("【已写章节")
            || head.starts_with("【已写计划")
            || head.starts_with("【原书目录");
        if is_plan {
            plan.push(seg.to_string());
        } else {
            if !outline.trim().is_empty() {
                outline.push_str("\n\n");
            }
            outline.push_str(seg);
        }
    }
    (outline.trim_end().to_string(), plan.join("\n\n"))
}

pub fn novel_outline_join_txt(outline: &str, plan: &str) -> String {
    let o = outline.trim_end();
    let p = plan.trim();
    match (o.is_empty(), p.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("{}\n", p),
        (false, true) => format!("{}\n", o),
        (false, false) => format!("{}\n\n{}\n", o, p),
    }
}

/// 取某一节的正文（去掉「【节名】」标题行）；没有这一节给空串。
pub fn _sec_body(txt: &str, key: &str) -> String {
    let sec = _outline_cut(txt, key);
    if sec.trim().is_empty() {
        return String::new();
    }
    let pat = format!(r"(?m)^【{}】\s*\n?", regex::escape(key));
    Regex::new(&pat)
        .unwrap()
        .replace(&sec, "")
        .trim_matches('\n')
        .to_string()
}

/// QCK-238：把「第N章 …」计划行整行从 from_key 段搬进 to_key 段（机械搬移，按章号排序与
/// 去重由 `_outline_reorder` 兜底；非章节行留在源段不动）。→（合并文本, 搬移行数）；
/// 源段不存在或没有这一章的行 → 原文本和 0。
pub fn novel_plan_move_lines(txt: &str, n: i64, from_key: &str, to_key: &str) -> (String, usize) {
    if n <= 0 || from_key == to_key || txt.trim().is_empty() {
        return (txt.to_string(), 0);
    }
    let re_ln = Regex::new(&format!(r"(?m)^\s*[-*·、]?\s*第\s*{}\s*章[^\n]*$", n)).unwrap();
    let from_body = _sec_body(txt, from_key);
    if from_body.trim().is_empty() {
        return (txt.to_string(), 0);
    }
    let hits: Vec<String> = re_ln
        .find_iter(&from_body)
        .map(|m| m.as_str().trim().to_string())
        .collect();
    if hits.is_empty() {
        return (txt.to_string(), 0);
    }
    let kept: Vec<String> = from_body
        .split('\n')
        .filter(|ln| !ln.trim().is_empty() && !re_ln.is_match(ln))
        .map(|ln| ln.trim_end().to_string())
        .collect();
    let mut to_lines: Vec<String> = _sec_body(txt, to_key)
        .split('\n')
        .filter(|ln| !ln.trim().is_empty() && !re_ln.is_match(ln))
        .map(|ln| ln.trim_end().to_string())
        .collect();
    let nh = hits.len();
    to_lines.extend(hits);
    let rest = strip_sections(txt, &[from_key, to_key]);
    let mut parts: Vec<String> = Vec::new();
    if !rest.trim().is_empty() {
        parts.push(rest.trim_matches('\n').to_string());
    }
    if !kept.is_empty() {
        parts.push(format!("【{}】\n{}", from_key, kept.join("\n")));
    }
    parts.push(format!("【{}】\n{}", to_key, to_lines.join("\n")));
    let body = _outline_reorder(&parts.join("\n\n"));
    (format!("# 大纲\n\n{}\n", body), nh)
}

/// QCK-238：老书一次性幂等迁移——把【章节计划】里章号∈正文文件集合的行搬进【已写计划】。
/// 已有【已写计划】节、没有已写正文、或没有可搬的行 → 不动盘返回 None；
/// 有搬移则先留底 回收站/修改前/记忆卡/章节计划.拆分已写.<ts>.md 再落盘，返回新合并文本。
fn _plan_migrate_written_at(d: &std::path::Path, merged: &str) -> Option<String> {
    if merged.lines().any(|ln| ln.starts_with("【已写计划】")) {
        return None;
    }
    let name = d.file_name().map(|x| x.to_string_lossy().to_string())?;
    let root = d.parent()?;
    let written: HashSet<i64> = crate::novel::chapters(root, &name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .collect();
    if written.is_empty() {
        return None;
    }
    let plan_body = _sec_body(merged, "章节计划");
    if plan_body.trim().is_empty() {
        return None;
    }
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    let mut keep: Vec<String> = Vec::new();
    let mut moved: Vec<(i64, String)> = Vec::new();
    for ln in plan_body.split('\n') {
        let t = ln.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(c) = re.captures(t) {
            if let Ok(no) = c[1].parse::<i64>() {
                if written.contains(&no) {
                    moved.push((no, t.to_string()));
                    continue;
                }
            }
        }
        keep.push(t.to_string());
    }
    if moved.is_empty() {
        return None;
    }
    moved.sort_by_key(|(no, _)| *no);
    let rest = strip_sections(merged, &["章节计划"]);
    let mut parts: Vec<String> = Vec::new();
    if !rest.trim().is_empty() {
        parts.push(rest.trim_matches('\n').to_string());
    }
    if !keep.is_empty() {
        parts.push(format!("【章节计划】\n{}", keep.join("\n")));
    }
    let wp: Vec<String> = moved.into_iter().map(|(_no, ln)| ln).collect();
    parts.push(format!("【已写计划】\n{}", wp.join("\n")));
    let body = _outline_reorder(&parts.join("\n\n"));
    let new_txt = format!("# 大纲\n\n{}\n", body);
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("章节计划.拆分已写.{}.md", ts)),
        merged,
    );
    if novel_outline_write_at(d, &new_txt).is_err() {
        return None;
    }
    Some(new_txt)
}

/// 读合并后的虚拟大纲文本（大纲.md + 章节计划.md）；旧书只有一个 大纲.md（混着章节计划等段）时
/// 自动拆成两个文件，原文件先留底到 回收站/修改前/记忆卡/大纲.拆分前.<ts>.md。
/// QCK-238：读到【章节计划】里混着已写章的行且还没有【已写计划】节时，一次性幂等迁移
/// （留底 章节计划.拆分已写.<ts>.md 后落盘）。
pub fn novel_outline_read_at(d: &std::path::Path) -> String {
    let op = d.join("大纲.md");
    let pp = d.join("章节计划.md");
    let otxt = _read(&op);
    let ptxt = _read(&pp);
    let pbody = _plan_body_text(&ptxt);
    if !pbody.is_empty() {
        let merged = novel_outline_join_txt(&otxt, &pbody);
        return match _plan_migrate_written_at(d, &merged) {
            Some(t) => t,
            None => merged,
        };
    }
    if otxt.trim().is_empty() {
        return otxt;
    }
    let (o, p) = novel_outline_split_txt(&otxt);
    if !p.is_empty() {
        let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = _write(
            &bak_dir.join(format!("大纲.拆分前.{}.md", ts)),
            &format!("{}\n", otxt),
        );
        let merged = novel_outline_join_txt(&o, &p);
        if let Some(t) = _plan_migrate_written_at(d, &merged) {
            return t;
        }
        let _ = _write(&op, &format!("{}\n", o.trim_end()));
        let _ = _write(&pp, &format!("# 章节计划\n\n{}\n", p.trim()));
        return merged;
    }
    otxt
}

pub fn novel_outline_read(name: &str) -> String {
    novel_outline_read_at(&_novel_dir(name))
}

/// 把合并文本拆回两个文件：大纲.md（大纲正文）＋ 章节计划.md（`# 章节计划` + 计划四节）。
pub fn novel_outline_write_at(d: &std::path::Path, txt: &str) -> Result<(), String> {
    let (o, p) = novel_outline_split_txt(txt);
    _write(&d.join("大纲.md"), &format!("{}\n", o.trim_end()))?;
    let plan_txt = if p.trim().is_empty() {
        "# 章节计划\n".to_string()
    } else {
        format!("# 章节计划\n\n{}\n", p.trim())
    };
    _write(&d.join("章节计划.md"), &plan_txt)?;
    Ok(())
}

pub fn novel_outline_write(name: &str, txt: &str) -> Result<(), String> {
    novel_outline_write_at(&_novel_dir(name), txt)
}

/// 作者手动整段写/改【章节计划】。返回 (ok, msg)。
pub fn novel_plan_set_text_at(d: &std::path::Path, text: &str) -> (bool, String) {
    let txt = novel_outline_read_at(d);
    let body = text.trim_matches('\n').trim_end();
    let new_sec = if body.trim().is_empty() {
        "【章节计划】".to_string()
    } else {
        format!("【章节计划】\n{}", body)
    };
    let old = _outline_cut(&txt, "章节计划");
    let new_txt = if !old.is_empty() {
        txt.replacen(&old, &new_sec, 1)
    } else {
        let before = _outline_cut(&txt, "已写章节");
        if !before.is_empty() {
            txt.replacen(&before, &format!("{}\n\n{}", new_sec, before), 1)
        } else if txt.trim().is_empty() {
            format!("# 大纲\n\n{}\n", new_sec)
        } else {
            format!("{}\n\n{}\n", txt.trim_end(), new_sec)
        }
    };
    let ts = stamp_short();
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let _ = _write(&bak_dir.join(format!("章节计划.{}.md", ts)), &txt);
    match novel_outline_write_at(d, &new_txt) {
        Ok(_) => (true, "章节计划已保存".to_string()),
        Err(e) => (false, e),
    }
}

pub fn novel_plan_set_text(name: &str, text: &str) -> (bool, String) {
    novel_plan_set_text_at(&_novel_dir(name), text)
}

/// 表单保存【全书计划】：整段替换为 总章数/结局/分卷（卷行规范为「第N卷（第A-B章）：内容」）。写前留底。
pub fn novel_plan_full_save_at(
    d: &std::path::Path,
    total: u64,
    ending: &str,
    vols: &[(u64, u64, String)],
) -> (bool, String) {
    if total == 0 {
        return (false, "计划结束章节数（总章数）必须是正整数".to_string());
    }
    let mut plan = format!("总章数：{}\n", total);
    plan.push_str(&format!("结局：{}\n", ending.trim()));
    if !vols.is_empty() {
        plan.push_str("分卷：\n");
        for (i, (a, b, c)) in vols.iter().enumerate() {
            let content = c.trim();
            let content = if content.is_empty() {
                "（待补）"
            } else {
                content
            };
            plan.push_str(&format!("第{}卷（第{}-{}章）：{}\n", i + 1, a, b, content));
        }
    }
    let txt = novel_outline_read_at(d);
    let new_sec = format!("【全书计划】\n{}", plan.trim_end());
    let old = _outline_cut(&txt, "全书计划");
    let new_txt = if !old.is_empty() {
        txt.replacen(&old, &new_sec, 1)
    } else {
        let before = _outline_cut(&txt, "章节计划");
        if !before.is_empty() {
            txt.replacen(&before, &format!("{}\n\n{}", new_sec, before), 1)
        } else if txt.trim().is_empty() {
            format!("# 大纲\n\n{}\n", new_sec)
        } else {
            format!("{}\n\n{}\n", txt.trim_end(), new_sec)
        }
    };
    let ts = stamp_short();
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let _ = _write(&bak_dir.join(format!("大纲.{}.md", ts)), &txt);
    match novel_outline_write_at(d, &new_txt) {
        Ok(_) => (
            true,
            format!(
                "全书计划已保存（总章数 {}，{} 卷）；可点「细化章节计划…」让模型按它排后续章节计划",
                total,
                vols.len()
            ),
        ),
        Err(e) => (false, e),
    }
}

pub fn novel_plan_full_save(
    name: &str,
    total: u64,
    ending: &str,
    vols: &[(u64, u64, String)],
) -> (bool, String) {
    novel_plan_full_save_at(&_novel_dir(name), total, ending, vols)
}

/// 旧版 `novel_outline_set`：重写 大纲.md：全书计划整块替换，章节计划往后追加，已写章节原样留着。
/// 旧文件里没有的段落就新建，顺序固定成 全书计划 → 章节计划 → 已写章节 → 原书目录。
pub fn novel_outline_set(
    name: &str,
    plan_block: Option<&str>,
    extra_chapters: Option<&str>,
) -> PathBuf {
    let p = _novel_dir(name).join("大纲.md");
    let old = novel_outline_read(name);
    let mut txt = old.clone();
    let plan_block = plan_block.filter(|s| !s.is_empty());
    let extra_chapters = extra_chapters.filter(|s| !s.is_empty());
    if let Some(pb) = plan_block {
        let stripped = strip_sections(&txt, &["全书计划"]);
        let stripped = Regex::new(r"(?m)^# 大纲\s*")
            .unwrap()
            .replace(&stripped, "")
            .trim_matches('\n')
            .to_string();
        txt = format!("# 大纲\n\n【全书计划】\n{}\n\n{}", pb.trim(), stripped);
    }
    if let Some(ec) = extra_chapters {
        let cur = _outline_cut(&txt, "章节计划");
        let body = Regex::new(r"(?m)^【章节计划】\s*")
            .unwrap()
            .replace(&cur, "")
            .trim_matches('\n')
            .to_string();
        let merged = format!(
            "{}{}",
            if !body.is_empty() {
                format!("{}\n", body)
            } else {
                String::new()
            },
            ec.trim()
        );
        let stripped = strip_sections(&txt, &["章节计划"]);
        let stripped = stripped.trim_matches('\n').to_string();
        txt = format!("{}\n\n【章节计划】\n{}", stripped, merged);
    }
    let body = _outline_reorder(&txt);
    if (plan_block.is_some() || extra_chapters.is_some())
        && !old.is_empty()
        && body.trim() != old.trim()
    {
        // 排错了能拿 .bak 还原
        let _ = _write(&PathBuf::from(format!("{}.bak", p.display())), &old);
    }
    let _ = novel_outline_write(name, &format!("# 大纲\n\n{}\n", body));
    p
}

/// 去掉【章节计划】里超过全书总章数的超界行（返回清掉的条数）；防止细化章节计划写穿总章数出现第二个结局。
pub fn novel_plan_trim_after_total(name: &str, total: u64) -> usize {
    let txt = novel_outline_read(name);
    let cur = _outline_cut(&txt, "章节计划");
    let body = Regex::new(r"(?m)^【章节计划】\s*")
        .unwrap()
        .replace(&cur, "")
        .trim_matches('\n')
        .to_string();
    let re_no = Regex::new(r"^\s*第\s*(\d+)\s*章").unwrap();
    let mut kept: Vec<String> = Vec::new();
    let mut removed = 0usize;
    for ln in body.lines() {
        let t = ln.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(c) = re_no.captures(t) {
            if let Ok(no) = c[1].parse::<u64>() {
                if no > total {
                    removed += 1;
                    continue;
                }
            }
        }
        kept.push(ln.to_string());
    }
    if removed == 0 {
        return 0;
    }
    let txt2 = strip_sections(&txt, &["章节计划"]);
    let final_txt = format!(
        "# 大纲\n\n{}\n",
        _outline_reorder(&format!("{}\n\n【章节计划】\n{}", txt2, kept.join("\n")))
    );
    let _ = novel_outline_write(name, &final_txt);
    removed
}

/// 旧版 `novel_outline_mark_written`：写完一章就往【已写章节】里追加一行：第N章 章名：一句话内容。
/// QCK-238：同一步把【章节计划】里 第N章 计划行整行搬进【已写计划】（找不到计划行则只加摘要，容错）。
pub fn novel_outline_mark_written(name: &str, n: i64, title: &str, oneline: &str) {
    let txt0 = novel_outline_read(name);
    // 先搬计划行（原子写走同一个 novel_outline_write），再记摘要
    let (txt, _moved) = novel_plan_move_lines(&txt0, n, "章节计划", "已写计划");
    let line0 = format!(
        "第{}章 {}：{}",
        n,
        title,
        oneline.trim().trim_end_matches('。')
    );
    let line = Regex::new(r"\s{2,}")
        .unwrap()
        .replace_all(&line0, " ")
        .trim()
        .to_string();
    let cur = _outline_cut(&txt, "已写章节");
    let body: String = if !cur.is_empty() {
        let mut body = Regex::new(r"(?m)^【已写章节】\s*")
            .unwrap()
            .replace(&cur, "")
            .trim_matches('\n')
            .to_string();
        let re_has = Regex::new(&format!(r"(?m)^第\s*{}\s*章", n)).unwrap();
        if re_has.is_match(&body) {
            // 重写过的章不追加第二行
            let re_ln = Regex::new(&format!(r"(?m)^第\s*{}\s*章.*$", n)).unwrap();
            body = re_ln.replace_all(&body, line.as_str()).into_owned();
        } else {
            body.push('\n');
            body.push_str(&line);
        }
        body
    } else {
        line.clone()
    };
    let txt2 = strip_sections(&txt, &["已写章节"]);
    let final_txt = format!(
        "# 大纲\n\n{}\n",
        _outline_reorder(&format!("{}\n\n【已写章节】\n{}", txt2, body))
    );
    let _ = novel_outline_write(name, &final_txt);
}

#[cfg(test)]
mod written_plan_tests {
    use super::*;

    fn tmp_book(tag: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("sb-written-plan-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const MIXED: &str = "# 大纲\n\n【全书计划】\n总章数：20\n结局：收束\n\n【章节计划】\n第1章 甲事｜事件：1.甲 2.乙｜情绪：1.起 2.落｜钩子：悬\n第2章 乙事｜事件：1.丙｜情绪：1.平｜钩子：无\n第3章 丙事｜事件：1.丁｜情绪：1.松｜钩子：急\n\n【已写章节】\n第1章 甲事：一句话。\n";

    #[test]
    fn move_lines_plan_to_written_and_back() {
        let (t1, k) = novel_plan_move_lines(MIXED, 1, "章节计划", "已写计划");
        assert_eq!(k, 1);
        assert!(t1.contains("【已写计划】\n第1章 甲事"));
        assert!(!_sec_body(&t1, "章节计划").contains("第1章 甲事"));
        assert!(t1.contains("第2章 乙事") && t1.contains("第3章 丙事"));
        assert!(t1.contains("【已写章节】\n第1章 甲事：一句话。"));
        // 段序：已写章节 → 已写计划 → 原书目录（原书目录不存在也不碍事）
        let i1 = t1.find("【已写章节】").unwrap();
        let i2 = t1.find("【已写计划】").unwrap();
        assert!(i1 < i2);
        let (t2, k2) = novel_plan_move_lines(&t1, 1, "已写计划", "章节计划");
        assert_eq!(k2, 1);
        assert!(t2.contains("【章节计划】\n第1章 甲事"));
        assert!(!_sec_body(&t2, "已写计划").contains("第1章 甲事"));
    }

    #[test]
    fn move_lines_sorts_and_dedupes_target() {
        let base = "# 大纲\n\n【章节计划】\n第3章 丙｜事件：1.丁｜情绪：1.平｜钩子：无\n第5章 戊\n\n【已写计划】\n第4章 旧丁\n第5章 旧戊\n";
        let (t, k) = novel_plan_move_lines(base, 5, "章节计划", "已写计划");
        assert_eq!(k, 1);
        let wp = _sec_body(&t, "已写计划");
        // 目标段同章号旧行被替换（去重留搬来的新行），且按章号升序
        assert_eq!(wp.matches("第5章").count(), 1);
        assert!(!wp.contains("第5章 旧戊"));
        let nos: Vec<i64> = _chap_lines(&wp).into_iter().map(|(n, _)| n).collect();
        assert_eq!(nos, vec![4, 5]);
        assert_eq!(_sec_body(&t, "章节计划").matches("第5章").count(), 0);
    }

    #[test]
    fn move_lines_noop_when_row_absent() {
        let (t, k) = novel_plan_move_lines(MIXED, 9, "章节计划", "已写计划");
        assert_eq!(k, 0);
        assert_eq!(t, MIXED);
        let (t2, k2) = novel_plan_move_lines(MIXED, 1, "已写计划", "章节计划");
        assert_eq!((k2, t2.as_str()), (0, MIXED));
    }

    #[test]
    fn split_puts_written_plan_in_plan_file() {
        let combined = "# 大纲\n\n【全书计划】\n总章数：5\n\n【章节计划】\n第2章 乙\n\n【已写章节】\n第1章 甲：摘要。\n\n【已写计划】\n第1章 甲｜事件：1.事｜情绪：1.平｜钩子：无\n\n【原书目录】\n第1章：甲\n";
        let (o, p) = novel_outline_split_txt(combined);
        assert!(!o.contains("【已写计划】"));
        assert!(p.contains("【已写计划】"));
        assert!(p.contains("【已写章节】"));
    }

    #[test]
    fn read_at_migrates_written_rows_once_and_backs_up() {
        let d = tmp_book("mig");
        let mixed = "# 大纲\n\n【全书计划】\n总章数：20\n结局：收束\n\n【章节计划】\n第1章 甲事｜事件：1.甲 2.乙｜情绪：1.起 2.落｜钩子：悬\n第2章 乙事｜事件：1.丙｜情绪：1.平｜钩子：无\n\n【已写章节】\n第1章 甲事：一句话。\n";
        std::fs::write(d.join("大纲.md"), mixed).unwrap();
        let ch_dir = d.join("章节");
        std::fs::create_dir_all(&ch_dir).unwrap();
        std::fs::write(ch_dir.join("第001章·甲事.md"), "正文").unwrap();
        let t1 = novel_outline_read_at(&d);
        assert!(t1.contains("【已写计划】\n第1章 甲事"), "got: {t1}");
        assert!(!t1.contains("【章节计划】\n第1章 甲事"));
        assert!(t1.contains("第2章 乙事"));
        let pfile = std::fs::read_to_string(d.join("章节计划.md")).unwrap();
        assert!(pfile.contains("【已写计划】") && pfile.starts_with("# 章节计划"));
        let baks: Vec<_> = std::fs::read_dir(d.join("回收站/修改前/记忆卡"))
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("章节计划.拆分已写.")
            })
            .collect();
        assert_eq!(baks.len(), 1);
        // 幂等：再读一次不再搬、不再留底
        let t2 = novel_outline_read_at(&d);
        assert_eq!(t1.trim(), t2.trim());
        let baks2: Vec<_> = std::fs::read_dir(d.join("回收站/修改前/记忆卡"))
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("章节计划.拆分已写.")
            })
            .collect();
        assert_eq!(baks2.len(), 1);
        // 无已写正文的书：不建空节
        let d2 = tmp_book("nomig");
        std::fs::write(d2.join("大纲.md"), mixed).unwrap();
        let t3 = novel_outline_read_at(&d2);
        assert!(!t3.contains("【已写计划】"));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn union_rows_read_both_sections_via_plan_all() {
        // 用纯文本模拟 novel_plan 的两段合并（plan_all 由 n02 组装，这里直接测 section 取行）
        let combined = "# 大纲\n\n【章节计划】\n第5章 戊\n\n【已写计划】\n第3章 丙\n第4章 丁\n";
        let mut s = _sec_body(combined, "章节计划");
        let wp = _sec_body(combined, "已写计划");
        if !wp.is_empty() {
            s.push('\n');
            s.push_str(&wp);
        }
        let rows = _chap_lines(&s);
        let nos: Vec<i64> = rows.iter().map(|(n, _)| *n).collect();
        assert_eq!(nos, vec![5, 3, 4]);
        assert_eq!(nos.iter().max().copied().unwrap_or(0), 5);
    }
}
