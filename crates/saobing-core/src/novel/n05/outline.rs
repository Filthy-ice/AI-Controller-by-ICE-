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
pub(super) fn strip_sections(txt: &str, keys: &[&str]) -> String {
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

/// 旧版 `_outline_reorder`：大纲里的段落按固定顺序摆：说明 → 全书计划 → 章节计划 → 已写章节 → 原书目录。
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

/// 把合并文本拆成（大纲正文, 计划三节）：章节计划/已写章节/原书目录 进计划份，其余（含前言、全书计划）留大纲份。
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

/// 读合并后的虚拟大纲文本（大纲.md + 章节计划.md）；旧书只有一个 大纲.md（混着章节计划等段）时
/// 自动拆成两个文件，原文件先留底到 回收站/修改前/记忆卡/大纲.拆分前.<ts>.md。
pub fn novel_outline_read_at(d: &std::path::Path) -> String {
    let op = d.join("大纲.md");
    let pp = d.join("章节计划.md");
    let otxt = _read(&op);
    let ptxt = _read(&pp);
    let pbody = _plan_body_text(&ptxt);
    if !pbody.is_empty() {
        return novel_outline_join_txt(&otxt, &pbody);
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
        let _ = _write(&op, &format!("{}\n", o.trim_end()));
        let _ = _write(&pp, &format!("# 章节计划\n\n{}\n", p.trim()));
        return novel_outline_join_txt(&o, &p);
    }
    otxt
}

pub fn novel_outline_read(name: &str) -> String {
    novel_outline_read_at(&_novel_dir(name))
}

/// 把合并文本拆回两个文件：大纲.md（大纲正文）＋ 章节计划.md（`# 章节计划` + 计划三节）。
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
pub fn novel_outline_mark_written(name: &str, n: i64, title: &str, oneline: &str) {
    let txt = novel_outline_read(name);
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
