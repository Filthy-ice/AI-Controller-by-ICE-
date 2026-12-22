//! n08::novel_ledger_rows
use super::*;

// ---------------------------------------------------------------- 8285

/// 旧版 `novel_ledger_rows`：那两段"账本"也交给模型写：【原书目录】＋【已写章节】。
/// groups 传进来就是"有据模式"（2026-10-28 加的闸门）：只问有素材的章。
pub fn novel_ledger_rows(
    name: &str,
    titles: &[String],
    batches: &[(usize, Vec<(usize, String, String)>)],
    raws: &[String],
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    groups: Option<&HashMap<usize, String>>,
) -> (BTreeMap<usize, (String, String)>, Vec<String>) {
    let mut n = batches
        .iter()
        .filter_map(|(_, items)| items.last().map(|x| x.0))
        .max()
        .unwrap_or(0);
    if let Some(g) = groups {
        n = n.max(g.keys().copied().max().unwrap_or(0));
    }
    let mut rows: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut short: Vec<String> = Vec::new();
    let (mut lo, mut bogus, mut off) = (1usize, 0usize, 0usize);
    let strip_re = Regex::new(r"^第\s*\d+\s*章\s*[·:：]?\s*").unwrap();
    let head_re = Regex::new(r"(?m)^【已写章节】\s*$").unwrap();
    let ch_re = Regex::new(r"^\s*[\-*·、]?\s*第\s*\d+\s*章").unwrap();
    let num_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    while lo <= n {
        let hi = n.min(lo + NOVEL_LEDGER_CHUNK - 1);
        if stop() {
            let mut s = short.clone();
            s.push(format!("第 {} 章往后被中断了", lo));
            return (rows, s);
        }
        let mut nos: HashSet<usize> = (lo..=hi).collect();
        if let Some(g) = groups {
            nos.retain(|k| g.contains_key(k));
            if nos.is_empty() {
                lo = hi + 1;
                continue;
            }
        }
        let mut nos_sorted: Vec<usize> = nos.iter().copied().collect();
        nos_sorted.sort();
        let lst = nos_sorted
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、");
        let chunk = batches
            .iter()
            .zip(raws.iter())
            .filter(|((_f, items), _)| {
                let last = items.last().map(|x| x.0).unwrap_or(0);
                let first = items.first().map(|x| x.0).unwrap_or(0);
                last >= lo && first <= hi
            })
            .map(|((_f, items), raw)| {
                format!(
                    "【第{}～{}章】\n{}",
                    items.first().map(|x| x.0).unwrap_or(0),
                    items.last().map(|x| x.0).unwrap_or(0),
                    raw
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let upper = hi.min(titles.len());
        let toc = if lo <= upper {
            (lo..=upper)
                .map(|i| format!("第{}章：{}", i, titles[i - 1]))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            String::new()
        };
        let prompt = format!(
            "{}{}下面有《{}》的逐章素材。请只给下面这些章号各写一行目录、一行内容，\
严格按这两个标题分段，标题各占一行：\n\
【原书目录】\n每章一行：第N章：章名。章名照素材里那一组的「章名」写，\
章号只准用这些：{}；上面没列出的章号，一行都不许出现。\n\
【已写章节】\n每章一行：第N章 章名：一句话内容（不超过 40 字），\
内容照素材里那一组的「内容」写。\n\
不要输出解释、不要输出正文、不要输出这两段以外的标题。\n\n\
【这几章原来的标题（很多是被网站砍断的半截，只对着认，别照抄）】\n{}\n\n\
【这几章的素材】\n{}",
            genre_line_for(name),
            // QCK-285 v0.3 REQ-006：逐章台账只照素材记目录与内容，本书写作要求在此只作参照。
            novel_requirements_ref_block(name),
            name,
            lst,
            toc,
            chunk
        );
        match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.2) {
            Err(e) => {
                short.push(format!(
                    "第 {}～{} 章没问回来（模型调用失败，finish=出错：{}）",
                    lo, hi, e
                ));
            }
            Ok(r) => {
                if r.think_only || r.text.trim().is_empty() {
                    short.push(format!(
                        "第 {}～{} 章没问回来（{}）",
                        lo,
                        hi,
                        novel_blank_reason(&r)
                    ));
                } else {
                    let head: Vec<&str> = head_re.split(&r.text).collect();
                    let t_map = _novel_parse_toc(head[0], &nos);
                    let w_src = if head.len() > 1 {
                        head[1]
                    } else {
                        r.text.as_str()
                    };
                    let w_map = novel_sum_parse(w_src, &nos);
                    for ln in head[0].split('\n') {
                        if ch_re.is_match(ln) {
                            let k: Option<usize> = num_re
                                .captures(ln)
                                .and_then(|c| c.get(1))
                                .and_then(|m| m.as_str().parse().ok());
                            if let Some(k) = k {
                                if !nos.contains(&k) {
                                    bogus += 1;
                                }
                            }
                        }
                    }
                    for k in nos_sorted.iter().copied() {
                        let (wa, wb) = w_map
                            .get(&k)
                            .cloned()
                            .unwrap_or((String::new(), String::new()));
                        let mut nm = if !wa.is_empty() {
                            wa
                        } else {
                            t_map.get(&k).cloned().unwrap_or_default()
                        };
                        let mut sm = if !wb.is_empty() {
                            wb
                        } else {
                            t_map.get(&k).cloned().unwrap_or_default()
                        };
                        if let Some(g) = groups {
                            let gtxt = g.get(&k).cloned().unwrap_or_default();
                            let src = _novel_group_line(&gtxt, "章名").trim().to_string();
                            if !src.is_empty() {
                                // 目录名只认这一章自己素材里的那一行；模型另写的、
                                // 在这组素材里找不到的，一律当编的丢掉（同时记一笔）。
                                if !nm.is_empty() && !_style_norm(&nm).contains(&_style_norm(&src))
                                {
                                    off += 1;
                                }
                                nm = src;
                                let gsm = _novel_group_line(&gtxt, "内容").trim().to_string();
                                if !gsm.is_empty() && (sm.is_empty() || ch_len(&sm) < ch_len(&gsm))
                                {
                                    sm = gsm;
                                }
                            }
                        }
                        if !nm.is_empty() || !sm.is_empty() {
                            rows.insert(k, (novel_sum_name(&nm, NOVEL_LEDGER_NAME_CHARS), sm));
                        }
                    }
                    let miss: Vec<usize> = nos_sorted
                        .iter()
                        .copied()
                        .filter(|k| !rows.contains_key(k))
                        .collect();
                    if !miss.is_empty() {
                        short.push(format!(
                            "第 {}～{} 章缺了第 {} 章",
                            lo,
                            hi,
                            miss.iter()
                                .map(|x| x.to_string())
                                .collect::<Vec<_>>()
                                .join("、")
                        ));
                    }
                    if r.finish == "length" {
                        short.push(format!(
                            "第 {}～{} 章写到 {} token 被截断",
                            lo, hi, r.tokens
                        ));
                    }
                }
            }
        }
        if let Some(g) = groups {
            // 没素材的章：目录照旧列出来，名字沿用原标题，内容留空让人自己去翻原文。
            for k in lo..=hi {
                if !g.contains_key(&k) && !rows.contains_key(&k) {
                    let tt = titles.get(k - 1).cloned().unwrap_or_default();
                    let name_only =
                        novel_sum_name(&strip_re.replace(&tt, ""), NOVEL_LEDGER_NAME_CHARS);
                    rows.insert(k, (name_only, String::new()));
                }
            }
        }
        progress(
            &format!("账本（目录＋每章一行）排到第 {} 章…", hi),
            0.378 + 0.04 * hi as f64 / n.max(1) as f64,
        );
        lo = hi + 1;
    }
    if bogus > 0 {
        short.push(format!(
            "模型多写了 {} 行没给过素材的章号，程序直接丢了",
            bogus
        ));
    }
    if off > 0 {
        short.push(format!(
            "有 {} 章目录名在这章素材里找不到出处，改用素材里那一行",
            off
        ));
    }
    (rows, short)
}
