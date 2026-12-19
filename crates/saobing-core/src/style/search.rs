//! style::search
use super::*;

// ---------------------------------------------------------------- 检索与参考块

#[derive(Debug, Clone, serde::Serialize)]
pub struct Hit {
    pub row: Row,
    pub score: f64,
    pub cos: Option<f64>,
}

/// 旧版 `style_search` 的标签这一路（向量那一路在下一片再搬）。
/// 规则：只有**第一条标签**能决定一条文笔进不进候选；对不上就返回空，宁可不注参考。
/// 手法词、why、正文只在已入选的条目之间排名次。
pub fn search(root: &Path, query: &str, limit: usize) -> (Vec<Hit>, String) {
    search_rows(root, index(root), query, limit)
}

pub(super) fn search_rows(
    root: &Path,
    rows: Vec<Row>,
    query: &str,
    limit: usize,
) -> (Vec<Hit>, String) {
    let q = query.trim();
    if rows.is_empty() || q.is_empty() {
        return (Vec::new(), "没有查：库是空的或查询是空的".into());
    }
    let qb = bigrams(q);
    let n = rows.len().max(1) as f64;
    let mut df: HashMap<String, u64> = HashMap::new();
    for r in &rows {
        for t in r.tags.iter().collect::<HashSet<_>>() {
            *df.entry(t.clone()).or_insert(0) += 1;
        }
    }
    let mut scored: Vec<(f64, Row)> = Vec::new();
    for r in &rows {
        let Some(lead) = r.tags.first() else { continue };
        let lead_len = lead.chars().count();
        let mut ls = if lead_len >= 3 && (q.contains(lead.as_str()) || lead.contains(q)) {
            5.0
        } else {
            jac(&qb, &bigrams(lead))
        };
        if ls <= 0.0 {
            // 内容类型一个字都不沾：这条不是本章要的题材
            continue;
        }
        ls *= 1.0 / (1.0 + 4.0 * (*df.get(lead).unwrap_or(&0) as f64) / n);
        let s = 6.0 * ls
            + 1.5 * jac(&qb, &bigrams(&r.tags[1..].join(" ")))
            + 1.0 * jac(&qb, &bigrams(&r.why))
            + 0.5 * jac(&qb, &bigrams(&entry_text(root, r)));
        if s > 0.05 {
            scored.push((s, r.clone()));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let out: Vec<Hit> = scored
        .iter()
        .take(limit)
        .map(|(s, r)| Hit {
            score: (s * 1000.0).round() / 1000.0,
            cos: None,
            row: r.clone(),
        })
        .collect();
    let mut all_scored: Vec<(f64, Row)> = scored;
    all_scored.truncate(all_scored.len());

    // 向量那一路：目录空＝这一路还没有数据；编码器没起来＝这一路这次用不上。两种都要说出来。
    let mats = vec_matrix(root);
    if mats.is_empty() {
        return (out, "只有标签（向量目录还是空的）".into());
    }
    let Some(qv) = embed(q) else {
        return (out, "只有标签（编码服务没起来或超时）".into());
    };
    let byid: HashMap<String, Row> = rows.iter().map(|r| (r.id.clone(), r.clone())).collect();
    let mut vec_hits: Vec<(f64, Row)> = Vec::new();
    let mut best = 0.0f64;
    for (id, v) in &mats {
        let Some(r) = byid.get(id) else { continue }; // 向量目录里有、索引里没有（条目被删过）
        let d = cosine(&qv, v);
        if d > best {
            best = d;
        }
        if d >= COS_MIN {
            vec_hits.push((d, r.clone()));
        }
    }
    vec_hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mode = if !vec_hits.is_empty() {
        "向量＋标签".to_string()
    } else if best >= COS_MIN - 0.06 {
        format!("向量算过了，最高只有 {best:.2}，没过地板 {COS_MIN:.2}")
    } else {
        format!("向量算过了，最高只有 {best:.2}")
    };
    if all_scored.is_empty() && !vec_hits.is_empty() {
        // 2026-10-31 补的闸门：标签这一路一条都没入选时，不许向量单独出结果。
        // 向量只负责"换个说法也捞得到"，不负责判断"是不是这类题材"。
        return (
            Vec::new(),
            format!(
                "标签路 0 条：库里没有这类素材（向量那 {} 条、最高 {:.3} 按口径没用上）",
                vec_hits.len(),
                vec_hits[0].0
            ),
        );
    }
    if vec_hits.is_empty() {
        return (out, mode);
    }
    // 两路分数量纲不可比（0.31 是字面重合度、0.62 是余弦），所以按名次合（RRF）。
    let mut rank: HashMap<String, (f64, Option<f64>, Option<f64>, Row)> = HashMap::new();
    for (k, (s, r)) in all_scored.iter().enumerate() {
        let e = rank
            .entry(r.id.clone())
            .or_insert((0.0, None, None, r.clone()));
        e.0 += 1.0 / (RRF_K as f64 + k as f64 + 1.0);
        e.1 = Some((s * 1000.0).round() / 1000.0);
    }
    for (k, (d, r)) in vec_hits.iter().enumerate() {
        let e = rank
            .entry(r.id.clone())
            .or_insert((0.0, None, None, r.clone()));
        e.0 += 1.0 / (RRF_K as f64 + k as f64 + 1.0);
        e.2 = Some((d * 1000.0).round() / 1000.0);
    }
    let mut merged: Vec<(f64, Option<f64>, Option<f64>, Row)> = rank.into_values().collect();
    merged.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let hits = merged
        .into_iter()
        .take(limit)
        .map(|(_, ts, cs, row)| Hit {
            score: ts.unwrap_or(0.0),
            cos: cs,
            row,
        })
        .collect();
    (hits, mode)
}

/// 旧版 `style_prompt_block`：把检索到的段落拼成注进写作提示词的参考块。
/// 措辞是关键——要它学手法、禁它抄内容，不然库越大写出来越像。
pub fn prompt_block(
    root: &Path,
    query: &str,
    limit: usize,
    max_chars: usize,
) -> (String, Vec<Row>, String) {
    let (hits, mode) = search(root, query, limit);
    let mut parts = Vec::new();
    let mut used = 0usize;
    let mut kept = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let t = entry_text(root, &h.row);
        let room = max_chars.saturating_sub(used);
        if room < 120 {
            break;
        }
        let t: String = t.chars().take(room).collect();
        used += t.chars().count();
        kept.push(h.row.clone());
        parts.push(format!(
            "参考{}（标签：{}；好在哪：{}）：\n「{}」",
            i + 1,
            h.row.tags.join(" / "),
            if h.row.why.is_empty() {
                "未记录"
            } else {
                &h.row.why
            },
            t
        ));
    }
    if parts.is_empty() {
        return (String::new(), kept, mode);
    }
    let head = "【文笔参考】只学手法，严禁照抄\n\
下面是文笔库里存过的、用户明确认可过的同类描写。你要学的是它们的**写法**：\
视角贴着谁、感官按什么顺序出现、句子长短怎么交替、情绪怎么用动作和环境带出来。\n\
严禁复用它们的意象、比喻、场景、人物动作、专有名词，以及任何连续 6 个字以上的原句。\n\
严禁照搬它们的**剧情**：这一段里发生了什么事件、谁和谁冲突、怎么解决、\
推到什么关系进展，一律不许搬进本章；本章只按上面【大纲里这一章的计划】和\
【作者的要求】走。\n\
严禁照搬它们的**人物性格**：参考段落里那个人的脾气、说话腔调、主动或被动、\
身份与立场，属于那本书里的那个人，跟本书人物没关系。本章人物只按\
【人物状态】【设定卡】里写的性格来演，不许因为参考段落里那个人泼辣／害羞／\
强势，就把本书这个角色写成那样。\n\
你写的这一段必须发生在本章自己的场景里，用本书自己的人物和道具。\n\n";
    (format!("{head}{}\n\n", parts.join("\n\n")), kept, mode)
}

/// 查重（旧版 `style_cli.cmd_check`）：返回（新文字字数, 重复率, 雷同片段, 是否超阈值）。
pub fn check(new: &str, olds: &[String]) -> (usize, f64, Vec<String>, bool) {
    let (ov, frags) = overlap(new, olds);
    let chars = new.chars().count();
    let over = ov > MAX_OVERLAP;
    (chars, ov, frags, over)
}

/// 把 `~/小说/<书名>` 的章节正文读出来（查重口径 `--book`）。
pub fn book_texts(novel_root: &Path, book: &str) -> Vec<String> {
    novel::chapters(novel_root, book)
        .into_iter()
        .map(|p| novel::read(&p))
        .collect()
}

/// 整库正文（查重口径 `--lib`）。
pub fn lib_texts(root: &Path) -> Vec<String> {
    index(root).iter().map(|r| entry_text(root, r)).collect()
}
