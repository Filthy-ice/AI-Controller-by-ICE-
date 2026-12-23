//! style::incremental
use super::*;

// ---------------------------------------------------------------- 当前版增量（scene / 复核 / 回填 / 选段 / harvest 增量）

pub const BLOCK_RULES: &str = "【文笔参考】只学手法，严禁照抄\n\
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

pub const REVIEW_SYS: &str = "你在核对小说段落里谁在场。只根据用户给的那一段原文和人物名单判断：\
不认识的、只靠代词猜的、名单外的人一律不写；每条依据都要逐字照抄原文。只输出 JSON 数组，不要解释。";

pub const HARVEST_SALVAGE_SPAN: usize = 600;

/// 旧版 `verbatim_find`（12-03 版）：带 meta（start/end/flag/note）与多段消歧/拼接标记。
pub fn verbatim_find_meta(piece: &str, cand: &str) -> (Option<String>, String, Option<Value>) {
    let pc: Vec<char> = piece.chars().collect();
    let (flat, idx) = flat_chars(piece);
    let (fc, _) = flat_chars(cand);
    if fc.is_empty() {
        return (None, "空段落".into(), None);
    }
    if let Some(p) = find_sub(&flat, &fc) {
        let s = idx[p];
        let e = idx[p + fc.len() - 1] + 1;
        return (
            Some(pc[s..e].iter().collect()),
            String::new(),
            Some(json!({"start": s, "end": e, "flag": "", "note": ""})),
        );
    }
    let edge_len = |front: bool| -> usize {
        let (mut lo, mut hi) = (0usize, fc.len());
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            let frag: Vec<char> = if front {
                fc[..mid].to_vec()
            } else {
                fc[fc.len() - mid..].to_vec()
            };
            if find_sub(&flat, &frag).is_some() {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    };
    let mut runs: Vec<Vec<char>> = Vec::new();
    for run in split_ellipsis(cand) {
        let (fr, _) = flat_chars(&run);
        let fs: String = fr.iter().collect();
        if !fr.is_empty()
            && norm_chars(&fs) >= 8
            && find_sub(&flat, &fr).is_some()
            && !runs.contains(&fr)
        {
            runs.push(fr);
        }
    }
    let mut from_edge: Vec<Vec<char>> = Vec::new();
    for front in [true, false] {
        let k = edge_len(front);
        if k == 0 {
            continue;
        }
        let frag: Vec<char> = if front {
            fc[..k].to_vec()
        } else {
            fc[fc.len() - k..].to_vec()
        };
        let fs: String = frag.iter().collect();
        if norm_chars(&fs) >= 8 && find_sub(&flat, &frag).is_some() && !runs.contains(&frag) {
            from_edge.push(frag.clone());
            runs.push(frag);
        }
    }
    if runs.is_empty() {
        return (
            None,
            format!(
                "不是原话（逐字最多对上 {}/{} 字）",
                edge_len(true).max(edge_len(false)),
                fc.len()
            ),
            None,
        );
    }
    let frag = runs.iter().max_by_key(|r| r.len()).cloned().unwrap();
    let mut poss: Vec<usize> = Vec::new();
    let mut q = 0usize;
    while q + frag.len() <= flat.len() {
        if let Some(rel) = find_sub(&flat[q..], &frag) {
            let p = q + rel;
            poss.push(p);
            q = p + 1;
        } else {
            break;
        }
    }
    let others: Vec<Vec<char>> = runs.iter().filter(|r| **r != frag).cloned().collect();
    let near = |pos: usize| -> Option<i64> {
        let mut best: Option<i64> = None;
        for r in &others {
            let mut qq = 0usize;
            while qq + r.len() <= flat.len() {
                if let Some(rel) = find_sub(&flat[qq..], r) {
                    let qq2 = qq + rel;
                    let d = ((qq2 as i64 - pos as i64).abs())
                        .min((qq2 as i64 + r.len() as i64 - 1 - pos as i64).abs());
                    if best.map(|b| d < b).unwrap_or(true) {
                        best = Some(d);
                    }
                    qq = qq2 + 1;
                } else {
                    break;
                }
            }
        }
        best
    };
    let score = |pos: usize| -> usize {
        let mut tot = 0usize;
        for r in &others {
            let mut qq = 0usize;
            while qq + r.len() <= flat.len() {
                if let Some(rel) = find_sub(&flat[qq..], r) {
                    let qq2 = qq + rel;
                    if (qq2 as i64 - pos as i64).abs() <= HARVEST_SALVAGE_SPAN as i64 {
                        let rs: String = r.iter().collect();
                        tot += norm_chars(&rs);
                        break;
                    }
                    qq = qq2 + 1;
                } else {
                    break;
                }
            }
        }
        tot
    };
    let scores: Vec<usize> = poss.iter().map(|p| score(*p)).collect();
    let mx = scores.iter().copied().max().unwrap_or(0);
    let sel_idx = scores.iter().position(|v| *v == mx).unwrap_or(0);
    let sel = poss[sel_idx];
    let mut flag = String::new();
    let mut note = String::new();
    if sel != poss[0] {
        flag = "multi".into();
        note = format!(
            "同一截在本块出现 {} 处，按候选其余部分定位到第 {} 处",
            poss.len(),
            sel_idx + 1
        );
    } else if !others.is_empty() {
        if let Some(d) = near(sel) {
            if d > HARVEST_SALVAGE_SPAN as i64 {
                flag = "stitch".into();
                note = format!("候选另一截在 {d} 字外（拼接/跳段），存的是逐字对得上的那一截");
            }
        }
    }
    let s = idx[sel];
    let e = idx[sel + frag.len() - 1] + 1;
    let keep: String = pc[s..e].iter().collect();
    if norm_chars(&keep) >= HARVEST_MIN_CHARS {
        let mut sal = format!(
            "跳段/改写，只存逐字对得上的那一段连续原文（{} 字）{}",
            keep.chars().count(),
            if from_edge.contains(&frag) {
                "（掐掉对不上的一半）"
            } else {
                ""
            }
        );
        if !flag.is_empty() {
            sal += &format!("；标记 {}：{}", flag, note);
        }
        return (
            Some(keep),
            sal,
            Some(json!({"start": s, "end": e, "flag": flag, "note": note})),
        );
    }
    (
        None,
        format!(
            "不是原话（逐字最多对上 {}/{} 字）",
            edge_len(true).max(edge_len(false)),
            fc.len()
        ),
        None,
    )
}

pub fn row_cast(
    root: &Path,
    row: &Row,
    cache: &mut HashMap<String, Option<Value>>,
) -> (Option<Value>, String) {
    let bk = row_book(row);
    if bk.is_empty() {
        return (None, String::new());
    }
    if let Some(c) = cache.get(&bk) {
        return (c.clone(), bk);
    }
    let cast = crate::cast::load(root, Path::new(&bk));
    cache.insert(bk.clone(), cast.clone());
    (cast, bk)
}

/// 旧版 `style_cast_words`：所有人物表里真出现过的身份词和关系词 → (kinds, rels)。
pub fn cast_words(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut kinds: Vec<String> = Vec::new();
    let mut rels: Vec<String> = Vec::new();
    let dir = crate::cast::cast_dir(root);
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return (kinds, rels);
    };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for p in files {
        let name = p
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !name.ends_with(".json") {
            continue;
        }
        let Some(cast) = crate::cast::load_file(&p) else {
            continue;
        };
        for pe in crate::cast::people(&cast) {
            let mut kk: Vec<String> = pe
                .get("kinds")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .map(|x| x.to_string())
                        .collect()
                })
                .unwrap_or_default();
            if kk.is_empty()
                && !pe
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .is_empty()
            {
                kk.push(
                    pe.get("kind")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                );
            }
            for w in kk {
                let w = crate::cast::cast_short(&w, 8);
                if w.chars().count() >= 2 && w != "不明" && !kinds.contains(&w) {
                    kinds.push(w);
                }
            }
        }
        for e in crate::cast::all_edges(&cast) {
            let w = crate::cast::cast_short(e.get("rel").and_then(Value::as_str).unwrap_or(""), 8);
            if w.chars().count() >= 2 && !rels.contains(&w) {
                rels.push(w);
            }
            for r in ["ar", "br"] {
                let w = crate::cast::cast_short(e.get(r).and_then(Value::as_str).unwrap_or(""), 8);
                if w.chars().count() >= 2 && w != "不明" && !kinds.contains(&w) {
                    kinds.push(w);
                }
            }
        }
    }
    (kinds, rels)
}

/// 旧版 `style_scene_from_query`：查询里照字面写了表里有的身份／关系词，就当筛选条件。
pub fn scene_from_query(root: &Path, query: &str) -> (Option<Vec<String>>, Option<String>) {
    let t = norm(query);
    if t.is_empty() {
        return (None, None);
    }
    let (ks, rs) = cast_words(root);
    let kinds: Vec<String> = ks.into_iter().filter(|k| t.contains(k.as_str())).collect();
    let rels: Vec<String> = rs.into_iter().filter(|r| t.contains(r.as_str())).collect();
    (
        if kinds.is_empty() { None } else { Some(kinds) },
        rels.into_iter().next(),
    )
}

/// 旧版 `style_scene_filter`：按人物表把候选分成四堆。
pub fn scene_filter(
    root: &Path,
    rows: &[Row],
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
) -> (Vec<Row>, Vec<Row>, Vec<Row>, Vec<Row>, String) {
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut keep: Vec<Row> = Vec::new();
    let mut drop: Vec<Row> = Vec::new();
    let mut unk: Vec<Row> = Vec::new();
    let mut notab: Vec<Row> = Vec::new();
    let mut rev = 0usize;
    let want_book = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let has_kr = kinds.map(|k| !k.is_empty()).unwrap_or(false)
        || rel.map(|r| !r.is_empty()).unwrap_or(false);
    for r in rows {
        let (cast, bk) = row_cast(root, r, &mut cache);
        if !want_book.is_empty() && bk != want_book {
            continue;
        }
        if !has_kr {
            if !bk.is_empty() {
                keep.push(r.clone());
            } else {
                notab.push(r.clone());
            }
            continue;
        }
        let Some(cast) = cast else {
            notab.push(r.clone());
            continue;
        };
        let txt = entry_text(root, r);
        let (who, hit) = crate::cast::who(&txt, &cast);
        let mut v = crate::cast::cast_scene(&who, &hit, &cast, kinds, rel);
        if v.0.is_none() {
            let who_rev = r
                .get("who_rev")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if !who_rev.is_empty() {
                let t = norm(&txt);
                let mut byname: HashMap<String, &Value> = HashMap::new();
                for p in crate::cast::people(&cast) {
                    let nm = p.get("name").and_then(Value::as_str).unwrap_or("");
                    if !nm.is_empty() {
                        byname.insert(nm.to_string(), p);
                    }
                }
                let hits: Vec<String> = r
                    .get("who_rev_hit")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str())
                            .map(|x| x.to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let mut rv: Vec<String> = Vec::new();
                let mut rh: Vec<String> = Vec::new();
                for (i, nv) in who_rev.iter().enumerate() {
                    let n = nv.as_str().unwrap_or("").to_string();
                    let a = hits.get(i).cloned().unwrap_or_default();
                    let Some(p) = byname.get(&n) else { continue };
                    if a.chars().count() < 2 || !t.contains(&a) {
                        continue;
                    }
                    let als = crate::cast::aliases(p);
                    let als = if als.is_empty() { vec![n.clone()] } else { als };
                    if !als
                        .iter()
                        .any(|x| a.contains(x.as_str()) || x.contains(a.as_str()))
                    {
                        continue;
                    }
                    rv.push(n);
                    rh.push(a);
                }
                if !rv.is_empty() && !rh.is_empty() {
                    let v2 = crate::cast::cast_scene(&rv, &rh, &cast, kinds, rel);
                    if v2.0.is_some() {
                        v = v2;
                        rev += 1;
                    }
                }
            }
        }
        match v.0 {
            Some(true) => keep.push(r.clone()),
            None => unk.push(r.clone()),
            Some(false) => drop.push(r.clone()),
        }
    }
    let mut note = String::new();
    if has_kr {
        let desc = if let Some(k) = kinds.filter(|k| !k.is_empty()) {
            format!("身份「{}」", k.join("、"))
        } else {
            format!("关系「{}」", rel.unwrap_or(""))
        };
        if keep.is_empty() && !notab.is_empty() && drop.is_empty() && unk.is_empty() {
            keep = rows.to_vec();
            notab.clear();
            note = format!(
                "想按{desc}筛，但这些段落在的书一本人物表都没建（{} 条）——这次没筛，照旧按标签给参考；建完表再查就生效",
                rows.len()
            );
        } else {
            note = format!(
                "按{desc}筛：{} 段留下、{} 段表里明确不是、{} 段认不出谁在场、{} 段所在的书还没建表",
                keep.len(),
                drop.len(),
                unk.len(),
                notab.len()
            );
            if rev > 0 {
                note += &format!("，其中 {rev} 段是靠复核判的");
            }
        }
    }
    (keep, drop, unk, notab, note)
}

#[allow(clippy::too_many_arguments)]
pub fn search_filtered(
    root: &Path,
    query: &str,
    limit: usize,
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
) -> (Vec<Hit>, String, Value) {
    let rows = index(root);
    if rows.is_empty() || query.trim().is_empty() {
        return (Vec::new(), String::new(), json!({}));
    }
    let has_kr = kinds.map(|k| !k.is_empty()).unwrap_or(false)
        || rel.map(|r| !r.is_empty()).unwrap_or(false)
        || book.map(|b| !b.is_empty()).unwrap_or(false);
    let (rows2, info) = if has_kr {
        let (keep, drop, unk, notab, note) = scene_filter(root, &rows, kinds, rel, book);
        (
            keep,
            json!({"scene": note, "scene_dropped": drop.len(), "scene_unknown": unk.len(), "scene_no_cast": notab.len()}),
        )
    } else {
        (
            rows,
            json!({"scene": "没要求按人物筛", "scene_dropped": 0, "scene_unknown": 0, "scene_no_cast": 0}),
        )
    };
    let (hits, mode) = search_rows(root, rows2, query, limit);
    (hits, mode, info)
}

pub fn ref_part(i: usize, row: &Row, text: &str) -> String {
    format!(
        "参考{i}（标签：{}；好在哪：{}）：\n「{text}」",
        row.tags.join(" / "),
        if row.why.is_empty() {
            "未记录"
        } else {
            &row.why
        }
    )
}

/// 旧版 `_style_snip`：参考段落截到 cap 字，在句末标点处收、至少保 60 字。
pub fn snip(text: &str, cap: usize) -> String {
    let t = text.trim();
    let cap = cap.max(60);
    if t.chars().count() <= cap {
        return t.to_string();
    }
    let w: String = t.chars().take(cap).collect();
    let mut k = 0usize;
    for p in ['。', '！', '？', '；', '…'] {
        if let Some(pos) = w.rfind(p) {
            // pos 是字节下标；含标点在内的字符数要按字符数算，直接切字节会落在多字节字中间
            let end = w[..pos].chars().count() + 1;
            if end > k {
                k = end;
            }
        }
    }
    if k >= 60 {
        w.chars().take(k).collect()
    } else {
        w
    }
}

/// 旧版 `style_prompt_block`（带 kinds/rel/book/scene="auto" 版）。
#[allow(clippy::too_many_arguments)]
pub fn prompt_block_filtered(
    root: &Path,
    query: &str,
    limit: usize,
    max_chars: usize,
    mut kinds: Option<Vec<String>>,
    mut rel: Option<String>,
    book: Option<&str>,
    scene: &str,
) -> (String, Vec<Row>) {
    if scene == "auto"
        && kinds.is_none()
        && rel.is_none()
        && book.map(|b| b.is_empty()).unwrap_or(true)
    {
        let (k, r) = scene_from_query(root, query);
        kinds = k;
        rel = r;
    }
    let (hits, _mode, _info) =
        search_filtered(root, query, limit, kinds.as_deref(), rel.as_deref(), book);
    let mut parts: Vec<String> = Vec::new();
    let mut used = 0usize;
    let mut kept: Vec<Row> = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let t = entry_text(root, &h.row);
        let room = max_chars.saturating_sub(used);
        if room < 120 {
            break;
        }
        let t: String = t.chars().take(room).collect();
        used += t.chars().count();
        kept.push(h.row.clone());
        parts.push(ref_part(i + 1, &h.row, &t));
    }
    if parts.is_empty() {
        return (String::new(), kept);
    }
    (format!("{BLOCK_RULES}{}\n\n", parts.join("\n\n")), kept)
}

/// 旧版 `_review_roster`
pub fn review_roster(cast: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in crate::cast::people(cast).into_iter().take(60) {
        let nm = p.get("name").and_then(Value::as_str).unwrap_or("");
        if nm.is_empty() {
            continue;
        }
        let mut kinds: Vec<String> = p
            .get("kinds")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .filter(|k| !k.is_empty() && *k != "不明")
                    .map(|x| x.to_string())
                    .collect()
            })
            .unwrap_or_default();
        if kinds.is_empty() {
            if let Some(k) = p.get("kind").and_then(Value::as_str) {
                if !k.is_empty() && k != "不明" {
                    kinds.push(k.to_string());
                }
            }
        }
        let als: Vec<String> = p
            .get("aliases")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .filter(|a| !a.is_empty() && *a != nm)
                    .map(|x| x.to_string())
                    .collect()
            })
            .unwrap_or_default();
        let mut line = format!("- {nm}");
        if !kinds.is_empty() {
            line += &format!("｜{}", kinds.join("、"));
        }
        if !als.is_empty() {
            line += &format!("｜别名：{}", als.join("、"));
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// 旧版 `_review_check`：模型说「这段里 X 在场」，逐条机械核。
pub fn review_check(
    proposals: &[Value],
    text: &str,
    cast: &Value,
) -> (Vec<(String, String, String)>, Vec<String>) {
    let people: Vec<&Value> = crate::cast::people(cast)
        .into_iter()
        .filter(|p| {
            !p.get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .is_empty()
        })
        .collect();
    let mut byname: HashMap<String, &Value> = HashMap::new();
    let mut alias_of: HashMap<String, Vec<String>> = HashMap::new();
    for p in &people {
        let nm = p
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        byname.insert(nm.clone(), *p);
        let mut als: Vec<String> = vec![nm.split_whitespace().collect::<Vec<_>>().join("")];
        if let Some(arr) = p.get("aliases").and_then(Value::as_array) {
            for a in arr {
                let a = a
                    .as_str()
                    .unwrap_or("")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join("");
                if !a.is_empty() {
                    als.push(a);
                }
            }
        }
        alias_of.insert(nm, als);
    }
    let mut ok: Vec<(String, String, String)> = Vec::new();
    let mut bad: Vec<String> = Vec::new();
    for it in proposals {
        if !it.is_object() {
            continue;
        }
        let nm: String = it
            .get("who")
            .and_then(Value::as_str)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("");
        let as_: String = it
            .get("as")
            .and_then(Value::as_str)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("");
        let cue: String = it
            .get("cue")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let Some(p) = byname.get(&nm) else {
            bad.push(format!(
                "「{}」不在表里",
                if nm.is_empty() { "（空）" } else { &nm }
            ));
            continue;
        };
        if as_.chars().count() < 2 || as_.chars().count() > 12 {
            bad.push(format!(
                "{nm}：称呼「{}」不像人名",
                if as_.is_empty() { "（空）" } else { &as_ }
            ));
            continue;
        }
        if cue.is_empty() {
            bad.push(format!("{nm}：没给依据句"));
            continue;
        }
        let (slice_opt, why, _meta) = verbatim_find_meta(text, &cue);
        let Some(slice_) = slice_opt else {
            bad.push(format!("{nm}：依据不是原话（{why}）"));
            continue;
        };
        if !norm(&slice_).contains(&as_) {
            bad.push(format!("{nm}：依据句里找不到「{as_}」"));
            continue;
        }
        if crate::cast::is_generic(&as_)
            && !p.get("generic").and_then(Value::as_bool).unwrap_or(false)
        {
            bad.push(format!("{nm}：「{as_}」是类目词，不能当名字"));
            continue;
        }
        let Some(als) = alias_of.get(&nm) else {
            continue;
        };
        if !als
            .iter()
            .any(|a| as_.contains(a.as_str()) || a.contains(&as_))
        {
            bad.push(format!("{nm}：表里没有「{as_}」这个叫法"));
            continue;
        }
        let other: Vec<String> = alias_of
            .iter()
            .filter(|(o, als2)| {
                **o != nm
                    && als2
                        .iter()
                        .any(|a| as_.contains(a.as_str()) || a.contains(&as_))
            })
            .map(|(o, _)| o.clone())
            .collect();
        if !other.is_empty() {
            bad.push(format!(
                "{nm}：「{as_}」也能对上 {}，分不清",
                other.iter().take(3).cloned().collect::<Vec<_>>().join("、")
            ));
            continue;
        }
        ok.push((nm, as_, slice_));
    }
    (ok, bad)
}

/// 旧版 `style_review_todo`：哪些条目一个称呼都没 grep 到、又有书有表。
pub fn review_todo(root: &Path, book: Option<&str>) -> Vec<Row> {
    let want = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut out: Vec<Row> = Vec::new();
    for r in index(root) {
        let bk = row_book(&r);
        if bk.is_empty() || (!want.is_empty() && bk != want) {
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else { continue };
        let txt = entry_text(root, &r);
        let (_who, hit) = crate::cast::who(&txt, &cast);
        if hit.is_empty() {
            out.push(r);
        }
    }
    out
}

/// 旧版 `style_review_who`：只把「认不出谁在场」的条目再问模型一轮。
#[allow(clippy::too_many_arguments)]
pub fn review_who(
    root: &Path,
    port: Option<u16>,
    model: &str,
    book: Option<&str>,
    limit: usize,
    dry: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (usize, String) {
    let title = match book.filter(|b| !b.is_empty()) {
        Some(b) => format!(
            "《{}》",
            Path::new(b)
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default()
        ),
        None => "全库".to_string(),
    };
    let want = match book.filter(|b| !b.is_empty()) {
        Some(b) => abspath(Path::new(b)).display().to_string(),
        None => String::new(),
    };
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut todo: Vec<Row> = Vec::new();
    let mut no_cast = 0usize;
    for r in index(root) {
        let bk = row_book(&r);
        if bk.is_empty() || (!want.is_empty() && bk != want) {
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else {
            no_cast += 1;
            continue;
        };
        let txt = entry_text(root, &r);
        let (_who, hit) = crate::cast::who(&txt, &cast);
        if hit.is_empty() {
            todo.push(r);
        }
    }
    if limit > 0 && todo.len() > limit {
        todo.truncate(limit);
    }
    let nc = if no_cast > 0 {
        format!("；另有 {no_cast} 段所在的书没建人物表，复核也认不了")
    } else {
        String::new()
    };
    if todo.is_empty() {
        return (
            0,
            format!("{title}没有需要复核的段落：能 grep 到称呼的都认出来了{nc}"),
        );
    }
    if dry {
        return (
            0,
            format!(
                "{title}有 {} 段一个称呼都没 grep 到，可以复核（这次没问模型、没写盘）{nc}",
                todo.len()
            ),
        );
    }
    let Some(pt) = port else {
        return (
            0,
            "复核要问模型：先在模型服务页起一个服务，再回来点这个（这次没动盘）".into(),
        );
    };
    let safe_base = book
        .filter(|b| !b.is_empty())
        .map(|b| {
            Path::new(b)
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut calls = 0usize;
    let mut chg = 0usize;
    let mut people_n = 0usize;
    let mut fails = 0usize;
    let mut errs = 0usize;
    let mut refused: Vec<String> = Vec::new();
    let mut done: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    let mut stopped = false;
    for (i, r) in todo.iter().enumerate() {
        if stop() {
            stopped = true;
            break;
        }
        let bk = row_book(r);
        let Some(cast) = cache.get(&bk).cloned().flatten() else {
            errs += 1;
            continue;
        };
        let text = entry_text(root, r);
        let roster = review_roster(&cast);
        if roster.is_empty() {
            refused.push(format!(
                "《{}》表里一个人名都没有",
                Path::new(&bk)
                    .file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ));
            continue;
        }
        let prompt = format!(
            "下面是从小说《{safe_base}》里摘出来的一段描写，和这本书的人物名单。\n\
任务：只根据这一段原文，指出这一段里确定在场的人。\n\
必须遵守：\n\
1. who 只能从名单里原样选，名单外的人不写。\n\
2. as 写这一段里实际用来称呼他的那个词（照抄原文，2～12 个字）。\n\
3. cue 逐字照抄这一段里的 8～40 个字，必须包含 as；一个字都不许改、不许用省略号跳字。\n\
4. 只靠「他／她」猜的、只是可能出现的，都不要写；一个都确定不了就输出 []。\n\
5. 只输出 JSON 数组，形如 [{{\"who\":\"名单里的名字\",\"as\":\"文中称呼\",\"cue\":\"逐字依据\"}}]。\n\n\
【名单】\n{roster}\n\n【这一段】\n{}",
            text.chars().take(4000).collect::<String>()
        );
        let row_id = r.id.clone();
        let rr = match novel::chat(pt, &prompt, REVIEW_SYS, 1024, 0.1, model) {
            Ok(x) => x,
            Err(e) => {
                fails += 1;
                errs += 1;
                if fails >= 3 {
                    refused.push(format!("连续 3 次问不通模型（{e}），这一轮先停"));
                    stopped = true;
                    break;
                }
                continue;
            }
        };
        fails = 0;
        calls += 1;
        let props = crate::cast::json_objs(&rr.text);
        let (ok, bad) = review_check(&props, &text, &cast);
        refused.extend(bad.iter().take(2).cloned());
        let mut names: Vec<String> = Vec::new();
        let mut hits: Vec<String> = Vec::new();
        for (nm, as_, _sl) in ok {
            if !names.contains(&nm) {
                names.push(nm);
                hits.push(as_);
            }
        }
        if !names.is_empty() {
            done.insert(row_id, (names.clone(), hits));
            chg += 1;
            people_n += names.len();
        }
        if i % 5 == 0 || i + 1 == todo.len() {
            progress(
                &format!(
                    "{title}复核：{}／{} 段（认出 {} 段、拒收 {} 条）",
                    i + 1,
                    todo.len(),
                    chg,
                    refused.len()
                ),
                0.02 + 0.96 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if !done.is_empty() {
        let ts = now_ts();
        let g = match gate(root) {
            Ok(g) => g,
            Err(e) => return (0, format!("复核结果写盘失败：{e}")),
        };
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            let id = fr.id.clone();
            if let Some((ns, hs)) = done.get(&id) {
                fr.rest.insert("who_rev".into(), json!(ns));
                fr.rest.insert("who_rev_hit".into(), json!(hs));
                fr.rest.insert("who_rev_by".into(), json!("复核"));
                fr.rest.insert("who_rev_ts".into(), json!(ts));
            }
        }
        if let Err(e) = save_index(root, &fresh) {
            return (0, format!("复核结果写盘失败：{e}"));
        }
        drop(g);
    }
    let mut msg = format!(
        "{title}复核完：问了 {calls} 次模型，认出 {chg} 段（共 {people_n} 个在场的人），{} 段模型也没把握",
        calls.saturating_sub(chg)
    );
    if !refused.is_empty() {
        msg += &format!(
            "；拒收 {} 条，点名的头几条：{}",
            refused.len(),
            refused
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    if no_cast > 0 {
        msg += &format!("；另有 {no_cast} 段所在的书没建人物表，这一轮管不着");
    }
    if errs > 0 {
        msg += &format!("；{errs} 次问模型/读写出错");
    }
    if stopped {
        msg += &format!("（中途停了，收下的 {chg} 段都已经写盘）");
    }
    (chg, msg)
}

/// 旧版 `style_backfill_calls`：给人物关系补「甲称呼乙」（只补空着的边，dry 不写盘）。
pub fn backfill_calls(
    root: &Path,
    fn_path: &Path,
    book: Option<&str>,
    port: Option<u16>,
    model: &str,
    dry: bool,
    limit: usize,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let Some(mut cast) = crate::cast::load_file(fn_path) else {
        return (false, "读不到这张人物表".into());
    };
    if cast.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return (false, "读不到这张人物表".into());
    }
    let book_s = match book.filter(|b| !b.is_empty()) {
        Some(b) => b.to_string(),
        None => cast
            .get("book")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    };
    if book_s.is_empty() || !Path::new(&book_s).is_file() {
        return (
            false,
            "这张表没记原书路径，或原书不在了，没法按原文补称呼".into(),
        );
    }
    let text = novel::read(Path::new(&book_s));
    if text.trim().is_empty() {
        return (false, "原书是空的，没法补称呼".into());
    }
    let people_v = json!({"people": cast.get("people").cloned().unwrap_or(json!([]))});
    let mut people: HashMap<String, Value> = HashMap::new();
    for p in crate::cast::people(&people_v) {
        people.insert(
            p.get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            p.clone(),
        );
    }
    let edges_now: Vec<Value> = cast
        .get("edges")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let todo: Vec<usize> = edges_now
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.get("aa")
                .and_then(Value::as_array)
                .map(|a| a.is_empty())
                .unwrap_or(true)
        })
        .map(|(i, _)| i)
        .collect();
    let _ = people;
    if todo.is_empty() {
        return (true, "没有需要补称呼的关系（最后那栏都已有内容）".into());
    }
    let limit = limit.max(1);
    let n_try = todo.len().min(limit);
    progress(
        &format!(
            "补称呼：要补 {} 条关系（一次最多试 {} 条）…",
            todo.len(),
            n_try
        ),
        0.02,
    );
    let mut sents: Vec<String> = Vec::new();
    for part in split_sentences_keep(&text) {
        let sn = part.trim().to_string();
        if !sn.is_empty() {
            sents.push(sn);
        }
    }
    let al_of = |nm: &str| -> Vec<String> {
        let p = people.get(nm).cloned().unwrap_or_else(|| json!({}));
        let mut out = vec![nm.to_string()];
        for a in p
            .get("aliases")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .filter(|a| !a.is_empty())
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
        {
            if !out.contains(&a) {
                out.push(a);
            }
        }
        out
    };
    let mut proposals: Vec<(usize, String, String, Vec<String>)> = Vec::new();
    let mut tried = 0usize;
    let mut skipped = 0usize;
    for (i, &ei) in todo.iter().take(n_try).enumerate() {
        if stop() {
            break;
        }
        let e = cast
            .get("edges")
            .and_then(Value::as_array)
            .and_then(|a| a.get(ei))
            .cloned()
            .unwrap_or_else(|| json!({}));
        let a = e.get("a").and_then(Value::as_str).unwrap_or("").to_string();
        let b = e.get("b").and_then(Value::as_str).unwrap_or("").to_string();
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let al_a = al_of(&a);
        let al_b = al_of(&b);
        let mut both: Vec<String> = Vec::new();
        let mut one: Vec<String> = Vec::new();
        for sn in &sents {
            if sn.chars().count() > 260 {
                continue;
            }
            let ha = al_a.iter().any(|x| sn.contains(x.as_str()));
            let hb = al_b.iter().any(|x| sn.contains(x.as_str()));
            if ha && hb {
                both.push(sn.clone());
            } else if ha || hb {
                one.push(sn.clone());
            }
        }
        let src = if !both.is_empty() { both } else { one };
        let joined: String = src
            .iter()
            .rev()
            .take(8)
            .rev()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        let ctx: String = joined
            .chars()
            .rev()
            .take(3200)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if ctx.is_empty() {
            skipped += 1;
            continue;
        }
        let rel = e.get("rel").and_then(Value::as_str).unwrap_or("不明");
        let q = format!(
            "下面是从小说原文里摘的片段。只回答一个问题：{a} 平时怎么称呼 {b}（两人关系：{rel}）。\n\
只输出称呼本身，多个用、隔开；必须是片段里**逐字出现过**的叫法；{}\
找不到就输出空。不要解释、不要写名字以外的东西。\n\n【片段】\n{ctx}",
            crate::cast::NARRATION_CALL_PROMPT_RULE
        );
        progress(
            &format!("补称呼：{}／{}（{a}→{b}）…", i + 1, n_try),
            0.05 + 0.85 * i as f64 / n_try.max(1) as f64,
        );
        let tx = match port {
            Some(pt) => novel::chat(pt, &q, novel::SYS_PROMPT, 48, 0.1, model)
                .map(|r| {
                    if r.think_only {
                        String::new()
                    } else {
                        r.text.trim().to_string()
                    }
                })
                .unwrap_or_default(),
            None => String::new(),
        };
        tried += 1;
        let mut terms: Vec<String> = Vec::new();
        for t in tx.split(|c: char| {
            matches!(c, '、' | '，' | ',' | '；' | ';' | '｜' | '/' | '／') || c.is_whitespace()
        }) {
            let t = t.trim().trim_matches(|c: char| "「」“”\"'。 ".contains(c));
            if (1..=8).contains(&t.chars().count())
                && ctx.contains(t)
                && !terms.contains(&t.to_string())
            {
                terms.push(t.to_string());
            }
        }
        terms.truncate(4);
        if !terms.is_empty() {
            proposals.push((ei, a, b, terms));
        }
    }
    let extra = todo.len().saturating_sub(n_try);
    let head = format!(
        "要补的关系 {} 条（这次试 {} 条{}）；试了 {} 条，{} 条没找到可用原文片段。\n",
        todo.len(),
        n_try,
        if extra > 0 {
            format!("，还有 {extra} 条下次再补")
        } else {
            String::new()
        },
        tried,
        skipped
    );
    if proposals.is_empty() {
        return (
            true,
            format!("{head}这次没有能从原文里逐字对上的称呼，表没动。"),
        );
    }
    let lines: Vec<String> = proposals
        .iter()
        .take(30)
        .map(|(_, a, b, terms)| format!("{a}→{b}：{}", terms.join("、")))
        .collect();
    let mut body = format!(
        "{head}能补 {} 条关系、{} 个称呼：\n{}{}",
        proposals.len(),
        proposals.iter().map(|p| p.3.len()).sum::<usize>(),
        lines.join("\n"),
        if proposals.len() > 30 {
            "\n……（只列前 30 条）"
        } else {
            ""
        }
    );
    if dry {
        return (true, body);
    }
    if let Some(edges) = cast.get_mut("edges").and_then(Value::as_array_mut) {
        for (ei, _, _, terms) in &proposals {
            if let Some(e) = edges.get_mut(*ei) {
                e["aa"] = json!(terms);
            }
        }
    }
    // QCK-296：风格回补入口守卫——新补与存量的无背书叙述身份词在写盘前摘掉，说明进报告
    let gnotes = crate::cast::guard_cast_role_calls(&mut cast);
    if !gnotes.is_empty() {
        body += &format!(
            "\n摘掉称呼栏叙述身份词 {} 个（{}）",
            gnotes.len(),
            gnotes
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    let mut ef = cast.get("edges").cloned().unwrap_or(json!([]));
    let edges_vec = ef.as_array_mut().cloned().unwrap_or_default();
    let mut edges_vec = edges_vec;
    let an = crate::cast::fix_aa_dir(
        &mut edges_vec,
        &json!({"people": cast.get("people").cloned().unwrap_or(json!([]))}),
    );
    cast["edges"] = json!(edges_vec);
    if let Err(e) = crate::cast::save_file(fn_path, &cast) {
        return (false, format!("写回人物表失败：{e}"));
    }
    if !an.is_empty() {
        body += &format!(
            "\n称呼方向摆正：{}",
            an.iter().take(3).cloned().collect::<Vec<_>>().join("；")
        );
    }
    (
        true,
        format!("{body}\n\n已写回人物表（只补空行，没覆盖已有称呼）。"),
    )
}

pub(super) fn split_sentences_keep(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        cur.push(ch);
        if matches!(ch, '。' | '！' | '？' | '!' | '?' | '…') {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 旧版 `style_backfill_who`：拿人物表重新 grep 一遍正文，给旧条目补 who/book。
pub fn backfill_who(
    root: &Path,
    limit: usize,
    dry: bool,
    book: Option<&str>,
    progress: &mut dyn FnMut(&str, f64),
) -> (usize, String) {
    let rows = index(root);
    if rows.is_empty() {
        return (0, "文笔库是空的，没有要补的条目".into());
    }
    let mut cache: HashMap<String, Option<Value>> = HashMap::new();
    let mut chg = 0usize;
    let mut no_cast: Vec<String> = Vec::new();
    let mut no_book: Vec<String> = Vec::new();
    let mut errs = 0usize;
    let mut done: HashMap<String, (Vec<String>, String)> = HashMap::new();
    let mut todo = if limit > 0 {
        rows.iter().take(limit).cloned().collect::<Vec<_>>()
    } else {
        rows.clone()
    };
    if let Some(b) = book.filter(|b| !b.is_empty()) {
        let want = abspath(Path::new(b)).display().to_string();
        todo.retain(|r| row_book(r) == want);
        if todo.is_empty() {
            return (
                0,
                format!(
                    "《{}》在库里一条段落都没有（这本书还没提取过，或者提取时没记下来源）",
                    Path::new(b)
                        .file_name()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_default()
                ),
            );
        }
    }
    for (i, r) in todo.iter().enumerate() {
        let bk = row_book(r);
        if bk.is_empty() {
            no_book.push(r.id.clone());
            continue;
        }
        let cast = if let Some(c) = cache.get(&bk) {
            c.clone()
        } else {
            let c = crate::cast::load(root, Path::new(&bk));
            cache.insert(bk.clone(), c.clone());
            c
        };
        let Some(cast) = cast else {
            no_cast.push(bk);
            continue;
        };
        let txt = entry_text(root, r);
        let (who, _hit) = crate::cast::who(&txt, &cast);
        let old_who: Vec<String> = r.who.clone();
        let bk_abs = abspath(Path::new(&bk)).display().to_string();
        if who == old_who && r.book == bk_abs {
            continue;
        }
        done.insert(r.id.clone(), (who.clone(), bk_abs));
        chg += 1;
        if !dry {
            let fit = r.get("fit").and_then(Value::as_f64);
            let fit_tag = r.get("fit_tag").and_then(Value::as_str).unwrap_or("");
            let fit_state = r.get("fit_state").and_then(Value::as_str).unwrap_or("");
            let fit_note = r.get("fit_note").and_then(Value::as_str).unwrap_or("");
            let fit_judge = r.get("fit_judge").and_then(Value::as_str);
            let fit_by = r.get("fit_by").and_then(Value::as_str).unwrap_or("");
            let md = style_md_full(
                &r.tags.join(" · "),
                &r.why,
                &r.source,
                &who,
                &fmt_stamp(r.ts),
                &txt,
                fit,
                fit_tag,
                fit_state,
                fit_note,
                fit_judge,
                fit_by,
            );
            if novel::write(&entries_dir(root).join(&r.file), &md).is_err() {
                errs += 1;
            }
        }
        if i % 50 == 0 {
            progress(
                &format!(
                    "回填在场人物：{}／{} 条（改了 {} 条）",
                    i + 1,
                    todo.len(),
                    chg
                ),
                0.05 + 0.9 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if chg > 0 && !dry {
        let g = match gate(root) {
            Ok(g) => g,
            Err(e) => return (0, format!("回填在场人物写盘失败：{e}")),
        };
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            if let Some((who, bk)) = done.get(&fr.id) {
                fr.who = who.clone();
                fr.book = bk.clone();
            }
        }
        if let Err(e) = save_index(root, &fresh) {
            return (0, format!("回填在场人物写盘失败：{e}"));
        }
        drop(g);
    }
    no_cast.sort();
    no_cast.dedup();
    let nb: Vec<String> = no_cast
        .iter()
        .map(|x| {
            Path::new(x)
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .collect();
    let mut msg = format!(
        "查了 {} 条：{}{}{}",
        todo.len(),
        if chg > 0 {
            format!("补上/改了 {chg} 条")
        } else {
            "一条都不用改（who 跟表里对得上）".to_string()
        },
        if !nb.is_empty() {
            format!(
                "，{} 条所在的书还没建人物表：{}",
                no_cast.len(),
                nb.iter().take(6).cloned().collect::<Vec<_>>().join("、")
            )
        } else {
            String::new()
        },
        if !no_book.is_empty() {
            format!(
                "，{} 条连来源那本书都找不到了（书被挪走或删了）",
                no_book.len()
            )
        } else {
            String::new()
        }
    );
    if dry {
        msg += "（这是只看不动的试跑，没写盘）";
    }
    if let Some(b) = book.filter(|b| !b.is_empty()) {
        msg = format!(
            "《{}》{msg}",
            Path::new(b)
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
    }
    if errs > 0 {
        msg += &format!("，{errs} 条读写报错");
    }
    (chg, msg)
}

/// 旧版 `style_backfill_fit`：给老条目回填符合度。
#[allow(clippy::too_many_arguments)]
pub fn backfill_fit(
    root: &Path,
    port: Option<u16>,
    model: &str,
    limit: usize,
    dry: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let t0 = std::time::Instant::now();
    let rows = index(root);
    let mut todo: Vec<Row> = rows
        .iter()
        .filter(|r| {
            !r.rest.contains_key("fit_state")
                || (r.rest.get("fit_state").and_then(Value::as_str) == Some("没量")
                    && r.rest
                        .get("fit_note")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .is_empty())
        })
        .cloned()
        .collect();
    if limit > 0 && todo.len() > limit {
        todo.truncate(limit);
    }
    if dry {
        let n_nc = todo
            .iter()
            .filter(|r| {
                r.tags
                    .first()
                    .map(|t| t.starts_with("没归类"))
                    .unwrap_or(false)
            })
            .count();
        let n_noq = todo
            .iter()
            .filter(|r| r.rest.get("fit_state").and_then(Value::as_str) == Some("没量"))
            .count();
        return (
            true,
            format!(
                "回填符合度试跑（没动库）：会回填 {} 条（老条目 {}、没量 {}、没归类 {}），跳过 {} 条（已有 ok／存疑，不动）",
                todo.len(),
                todo.len() - n_nc - n_noq,
                n_noq,
                n_nc,
                rows.len() - todo.len()
            ),
        );
    }
    let used = || {
        format!(
            "{}分{:02}秒",
            t0.elapsed().as_secs() / 60,
            t0.elapsed().as_secs() % 60
        )
    };
    if todo.is_empty() {
        return (
            true,
            format!(
                "回填符合度：{} 条里没有要补的（老条目和没量都补齐了），用时 {}",
                rows.len(),
                used()
            ),
        );
    }
    if !embed_alive() {
        return (
            false,
            "回填符合度没跑：编码器没在跑，一条都没改——老条目原样留着，编码器起来再跑一次会接着补"
                .into(),
        );
    }
    let cancel = root.join(".回填取消");
    let mut changed: HashMap<String, Value> = HashMap::new();
    let mut stopped = false;
    let mut saved = 0usize;
    let (mut n_ok, mut n_none, mut n_nc) = (0usize, 0usize, 0usize);
    let (mut n_no, mut n_part) = (0usize, 0usize);
    let flush = |changed: &HashMap<String, Value>| -> Result<(), String> {
        let _g = gate(root)?;
        let mut fresh = index(root);
        for fr in fresh.iter_mut() {
            if let Some(ff) = changed.get(&fr.id) {
                if let Some(obj) = ff.as_object() {
                    for (k, v) in obj {
                        fr.rest.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        save_index(root, &fresh)
    };
    for (i, r) in todo.iter().enumerate() {
        if cancel.exists() || stop() {
            stopped = true;
            break;
        }
        let text = entry_text(root, r);
        let tag0 = r.tags.first().cloned().unwrap_or_default();
        let mut f = serde_json::Map::new();
        f.insert("fit".into(), Value::Null);
        f.insert("fit_tag".into(), json!(""));
        f.insert("fit_state".into(), json!("没量"));
        f.insert("fit_note".into(), json!(""));
        f.insert("fit_judge".into(), Value::Null);
        f.insert("fit_by".into(), json!(""));
        if tag0.starts_with("没归类") {
            f.insert("fit_note".into(), json!("没归类"));
            n_nc += 1;
        } else {
            let cat = tag0.split('·').next().unwrap_or("").to_string();
            let fit = style_fit(&text, &cat);
            let judge = match port {
                Some(pt) => harvest_judge_fit(pt, &text, &cat, model),
                None => None,
            };
            let (st, by) = fit_state_reason(fit, judge.as_deref());
            f.insert("fit".into(), fit.map(|x| json!(x)).unwrap_or(Value::Null));
            f.insert("fit_tag".into(), json!(cat));
            f.insert("fit_state".into(), json!(st));
            f.insert("fit_by".into(), json!(by));
            f.insert(
                "fit_judge".into(),
                judge.as_ref().map(|x| json!(x)).unwrap_or(Value::Null),
            );
            if st == "ok" {
                n_ok += 1;
            } else if st == "存疑" {
                if judge.as_deref() == Some("否") {
                    n_no += 1;
                } else if judge.as_deref() == Some("部分") {
                    n_part += 1;
                }
            } else {
                n_none += 1;
            }
        }
        let fv = Value::Object(f.clone());
        changed.insert(r.id.clone(), fv.clone());
        // md 重写
        let md_path = entries_dir(root).join(&r.file);
        let old_md = std::fs::read_to_string(&md_path).unwrap_or_default();
        let mut ts_line = fmt_stamp(r.ts);
        if let Some(pos) = old_md.find("- 存入：") {
            let rest = &old_md[pos + "- 存入：".len()..];
            let line = rest.lines().next().unwrap_or("").trim().to_string();
            if !line.is_empty() {
                ts_line = line;
            }
        }
        let md = style_md_full(
            &r.tags.join(" · "),
            &r.why,
            &r.source,
            &r.who,
            &ts_line,
            &text,
            f.get("fit").and_then(Value::as_f64),
            f.get("fit_tag").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_state").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_note").and_then(Value::as_str).unwrap_or(""),
            f.get("fit_judge").and_then(Value::as_str),
            f.get("fit_by").and_then(Value::as_str).unwrap_or(""),
        );
        let _ = novel::write(&md_path, &md);
        if changed.len() % 50 == 0 {
            if let Err(e) = flush(&changed) {
                return (false, format!("回填符合度写盘失败：{e}"));
            }
            saved = changed.len();
            let d = t0.elapsed().as_secs();
            progress(
                &format!(
                    "回填符合度 {}：已改 {}／{}（存疑累计 {}）用时 {}分{:02}秒",
                    "",
                    changed.len(),
                    todo.len(),
                    n_no + n_part,
                    d / 60,
                    d % 60
                ),
                0.05 + 0.9 * (i + 1) as f64 / todo.len().max(1) as f64,
            );
        }
    }
    if changed.len() > saved {
        if let Err(e) = flush(&changed) {
            return (false, format!("回填符合度写盘失败：{e}"));
        }
    }
    let stats = format!(
        "改 {} 条（存疑 {}：判否 {}／判部分 {}；ok {}；没量 {}；没归类 {}），库里有 {} 条本来就有符合度、没动，用时 {}",
        changed.len(),
        n_no + n_part,
        n_no,
        n_part,
        n_ok,
        n_none,
        n_nc,
        rows.len() - todo.len(),
        used()
    );
    if stopped {
        let left = todo.len() - changed.len();
        let how = if cancel.exists() {
            "删掉 .回填取消 再跑一次会接着补"
        } else {
            "再跑一次会接着补"
        };
        return (true, format!("已停：{stats}；剩 {left} 条，{how}"));
    }
    (
        true,
        format!(
            "回填符合度：{stats}{}",
            if port.is_none() {
                "；没判定（没接文本模型，只算了余弦）"
            } else {
                ""
            }
        ),
    )
}

/// 旧版 `harvest_judge_fit`：拿文本模型当分类员问一句「这段属不属于这一类」→ 是／部分／否／None。
pub fn harvest_judge_fit(port: u16, text: &str, cat: &str, model: &str) -> Option<String> {
    let prompt = format!(
        "下面这段文字，属不属于「{cat}」这种描写？只答一个词：是／部分／否。\n\n【文字】\n{}",
        text.chars().take(600).collect::<String>()
    );
    let sys_j = "你是分类员。只答一个词，不解释，不加标点。";
    let model = if model.is_empty() { "local" } else { model };
    let han = Regex::new(r"[^\u{4e00}-\u{9fff}]").unwrap();
    let r = novel::chat(port, &prompt, sys_j, 48, 0.0, model).ok()?;
    let mut ans: String = han.replace_all(&r.text, "").into_owned();
    if ans.is_empty() && r.reasoning_len == 0 {
        return None;
    }
    if ans.is_empty() && r.reasoning_len > 0 {
        let r2 = novel::chat(port, &prompt, sys_j, 512, 0.0, model).ok()?;
        ans = han.replace_all(&r2.text, "").into_owned();
    }
    if ans.starts_with("部分") {
        return Some("部分".into());
    }
    if ans.starts_with("否") || ans.starts_with("不") {
        return Some("否".into());
    }
    if ans.starts_with("是") || ans.contains('是') {
        return Some("是".into());
    }
    None
}

pub fn harvest_out_tokens(ctx: u64, step: usize, n: usize) -> u64 {
    let want = 4096 * n.max(1) as u64;
    let step_use = if step > 0 { step } else { chunk_chars_py(ctx) };
    let room = (ctx as i64 - (step_use as f64 * 1.5) as i64 - 512).max(0) as u64;
    1024u64.max(want.min(room))
}

pub(super) fn chunk_chars_py(ctx: u64) -> usize {
    let v = ((ctx as f64) - 8000.0) / 1.5;
    (v as i64).clamp(1200, 12000) as usize
}

/// 旧版 `harvest_parallel_cap`：同时能跑几路提取。
pub fn harvest_parallel_cap(ctx: u64, slots: usize, chunk_chars: usize, aspects: usize) -> usize {
    let step = if chunk_chars > 0 {
        chunk_chars
    } else {
        chunk_chars_py(ctx)
    };
    let per = (step as f64 * 1.5) as i64 + harvest_out_tokens(ctx, step, aspects) as i64 + 512;
    let cap = ctx as i64 / per.max(1);
    slots.max(1).min(cap.max(1) as usize)
}

/// 旧版 `server_slots`：llama-server 的 /props total_slots。
pub fn server_slots(port: u16, default: usize) -> usize {
    match srv::http_get(port, "/props", 6000) {
        Ok((200, body)) => {
            if let Ok(v) = serde_json::from_str::<Value>(&body) {
                let n = v
                    .get("total_slots")
                    .and_then(Value::as_u64)
                    .unwrap_or(default as u64);
                return n.max(1) as usize;
            }
            default
        }
        _ => default,
    }
}

/// 旧版 `style_ckpt_info`：给界面看上次读到哪、指令是什么、文件变大变小、口径是否换代。
pub fn ckpt_info(root: &Path, path: &Path, ckpt_key_opt: Option<&str>) -> Value {
    let st = ckpt_load(root, path, ckpt_key_opt);
    let off = st.offset;
    let sysver = st.sysver.clone();
    let mut info = json!({
        "has": off > 0 || st.chunks > 0,
        "offset": off,
        "chunks": st.chunks,
        "aspect": st.aspect,
        "ids": st.ids,
        "chars": st.chars,
        "total": 0,
        "grew": false,
        "shrunk": false,
        "done": false,
        "sysver": sysver,
        "sys_stale": sysver != sys_ver(),
    });
    if !(off > 0 || st.chunks > 0) {
        return info;
    }
    let Ok((text, _enc, _tr)) = novel::read_text_file(path, 40_000_000) else {
        return info;
    };
    let total = text.chars().count() as u64;
    info["total"] = json!(total);
    info["shrunk"] = json!(off > total);
    info["done"] = json!(total > 0 && total <= off);
    info["grew"] = json!(total > st.chars && st.chars > 0);
    info
}
