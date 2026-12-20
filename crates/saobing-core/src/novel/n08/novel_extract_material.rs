//! n08::novel_extract_material
use super::*;

// ---------------------------------------------------------------- 8101

/// 旧版 `novel_extract_material`：多线程逐章提料
/// → (batches, raws, short, secs, groups)。groups 是 章号 → 那一章自己那组素材原话。
/// 旧版线程只负责问模型；这一版按同一顺序串行问（结果按批号归位，语义等价）。
pub fn novel_extract_material(
    name: &str,
    parts: &[(String, String)],
    titles: &[String],
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    paths: usize,
) -> (
    Vec<(usize, Vec<(usize, String, String)>)>,
    Vec<String>,
    Vec<String>,
    f64,
    HashMap<usize, String>,
) {
    let batches = novel_sum_batches(
        parts,
        titles,
        NOVEL_SUM_BATCH_CHARS,
        NOVEL_EXTRACT_CHAP_CHARS,
        0,
        Some(NOVEL_EXTRACT_MAX_CHAPS),
    );
    if batches.is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["一章都没喂进去（书是空的？）".to_string()],
            0.0,
            HashMap::new(),
        );
    }
    struct AskRes {
        text: String,
        finish: String,
        tokens: u64,
    }
    // 每章四行≈150 字，按 200 字留：novel_budget 底下有 1024 token 的地板，
    // 直接传 60 字/章会让一批 20 章只拿到地板额度，砍在半句话上。
    let cache_src = novel_meta(name)["src"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    let ask = |items: &[(usize, String, String)]| -> AskRes {
        let prompt = _novel_extract_prompt(name, items);
        let ckey = material_cache_key(&prompt);
        if let Some(raw) = load_material_cache(&ckey) {
            // 命中也登记归属：历史无归属的提料缓存被这本书用到一次就挂到书名上。
            note_cache_owner("material", &ckey, name, &cache_src);
            return AskRes {
                text: raw,
                finish: "stop".to_string(),
                tokens: 0,
            };
        }
        let max_tokens = MAX_OUT.min(budget(400 * items.len() as u64)).max(2048);
        match chat_semantic_auto(&prompt, SYS_PROMPT, max_tokens, 0.3) {
            Ok(r) => {
                if r.finish == "stop"
                    && !r.text.trim().is_empty()
                    && _novel_groups(&r.text, items).is_some()
                    && save_material_cache(&ckey, &r.text)
                {
                    note_cache_owner("material", &ckey, name, &cache_src);
                }
                AskRes {
                    text: r.text,
                    finish: r.finish,
                    tokens: r.tokens,
                }
            }
            Err(e) => AskRes {
                text: String::new(),
                finish: format!("出错：{}", e),
                tokens: 0,
            },
        }
    };

    let t0 = Instant::now();
    let mut slot: Vec<Option<AskRes>> = (0..batches.len()).map(|_| None).collect();
    let npath = paths.max(1).min(batches.len().max(1));
    for k in 0..batches.len() {
        if stop() {
            break;
        }
        let r = ask(&batches[k].1);
        slot[k] = Some(r);
        let dn = slot.iter().filter(|x| x.is_some()).count();
        progress(
            &format!(
                "逐章提料：{} / {} 批…（{} 路一起问）",
                dn,
                slot.len(),
                npath
            ),
            0.01 + 0.06 * dn as f64 / slot.len().max(1) as f64,
        );
    }
    let mut groups: HashMap<usize, String> = HashMap::new();
    let mut redo: Vec<(usize, String, String)> = Vec::new();
    let mut short: Vec<String> = Vec::new();
    for (k, (_first, items)) in batches.iter().enumerate() {
        let r = slot[k].as_ref();
        let raw = r.map(|x| x.text.trim().to_string()).unwrap_or_default();
        let finish = r
            .map(|x| x.finish.clone())
            .unwrap_or_else(|| "被中断".to_string());
        let tokens = r.map(|x| x.tokens).unwrap_or(0);
        match _novel_groups(&raw, items) {
            None => {
                redo.extend(items.iter().cloned());
                let rng = format!(
                    "第 {}～{} 章",
                    items.first().map(|x| x.0).unwrap_or(0),
                    items.last().map(|x| x.0).unwrap_or(0)
                );
                if raw.is_empty() {
                    short.push(format!("{}那批没问回来（finish={}）", rng, finish));
                } else {
                    let n_toc = Regex::new(r"(?m)^章名[:：]")
                        .unwrap()
                        .find_iter(&raw)
                        .count();
                    short.push(format!(
                        "{}那批交回 {} 组，该有 {} 章 → 拆成一章一问",
                        rng,
                        n_toc,
                        items.len()
                    ));
                    if finish == "length" {
                        short.push(format!("{}那批写到 {} token 被截断", rng, tokens));
                    }
                }
            }
            Some(gs) => {
                for (it, g) in items.iter().zip(gs.into_iter()) {
                    groups.insert(it.0, g);
                }
            }
        }
    }
    let mut tries = 0;
    while !redo.is_empty() && !stop() && tries < 2 {
        // 偶发空回/500 再试一轮就够
        tries += 1;
        if redo.len() > NOVEL_EXTRACT_REPAIR_MAX {
            short.push(format!(
                "缺素材的章有 {} 章，太多不硬追，只补前面 {} 章",
                redo.len(),
                NOVEL_EXTRACT_REPAIR_MAX
            ));
            redo.truncate(NOVEL_EXTRACT_REPAIR_MAX);
        }
        progress(
            &format!(
                "补问漏掉的 {} 章（一章一次问，第 {} 轮）…",
                redo.len(),
                tries
            ),
            0.06,
        );
        let mut left: Vec<(usize, String, String)> = Vec::new();
        for it in redo.iter() {
            if stop() {
                left.push(it.clone());
                continue;
            }
            let one = std::slice::from_ref(it);
            let r = ask(one);
            let raw = r.text.trim().to_string();
            match _novel_groups(&raw, one) {
                Some(gs) if !gs.is_empty() => {
                    groups.insert(it.0, gs[0].clone());
                }
                _ => left.push(it.clone()),
            }
        }
        redo = left;
    }
    let miss: Vec<usize> = (1..=parts.len())
        .filter(|no| !groups.contains_key(no))
        .collect();
    if !miss.is_empty() {
        let head: Vec<String> = miss.iter().take(20).map(|x| x.to_string()).collect();
        short.push(format!(
            "第 {} 章始终没问到素材：这几章不进目录、不改章名（沿用原标题）{}",
            head.join("、"),
            if miss.len() > 20 { "…" } else { "" }
        ));
    }
    // batches/raws 重建成"每章都有据"的样子：素材文件里的批次标题从此跟内容对齐
    let by_no: HashMap<usize, (usize, String, String)> = batches
        .iter()
        .flat_map(|(_, items)| items.iter().map(|it| (it.0, it.clone())))
        .collect();
    let mut sorted_nos: Vec<usize> = groups.keys().copied().collect();
    sorted_nos.sort();
    let mut runs: Vec<Vec<(usize, String, String)>> = Vec::new();
    let mut cur: Vec<(usize, String, String)> = Vec::new();
    for no in sorted_nos {
        let last_no = cur.last().map(|x| x.0).unwrap_or(0);
        if !cur.is_empty() && (no != last_no + 1 || cur.len() >= NOVEL_EXTRACT_MAX_CHAPS) {
            runs.push(std::mem::take(&mut cur));
        }
        if let Some(it) = by_no.get(&no) {
            cur.push(it.clone());
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    let batches2: Vec<(usize, Vec<(usize, String, String)>)> = runs
        .iter()
        .map(|items| (items[0].0, items.clone()))
        .collect();
    let raws: Vec<String> = runs
        .iter()
        .map(|items| {
            items
                .iter()
                .map(|it| groups.get(&it.0).cloned().unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .collect();
    (batches2, raws, short, t0.elapsed().as_secs_f64(), groups)
}
