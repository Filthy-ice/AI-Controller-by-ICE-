//! n05::volume
use super::*;

/// 旧版 `novel_detail_volume`：把一卷的说明细化成该卷每一章的计划行：先拆 8～14 个节拍，再一章分 1～2 拍；
/// 已写章节绝不动；overwrite=False 时只补还没排的章。thicken=True 时同时补厚卷说明。
/// beats：用户确认过的节拍文本；给了就不再重新拆，直接照它排章节。
/// → (ok, data, msg)；data={"vol_idx","vol_old","vol_new","beats","rows":[{no,line}],"skipped"}

pub fn novel_detail_volume(
    name: &str,
    vol_idx: i64,
    overwrite: bool,
    thicken: bool,
    progress: &mut dyn FnMut(&str, f64),
    beats: Option<&str>,
) -> (bool, Option<Value>, String) {
    let d = _novel_dir(name);
    let _plan = novel_plan(name);
    let txt = novel_outline_read(name);
    let vols = _plan_volume_lines(&txt);
    if vols.is_empty() {
        return (false, None, "大纲里没有卷行（要写成「第16-25章：…」或「续写第一卷（第16-25章）：…」）；没有分卷时请改用「细化章节计划…」".to_string());
    }
    if vol_idx < 0 || vol_idx as usize >= vols.len() {
        return (false, None, "卷编号不对".to_string());
    }
    let vi = vol_idx as usize;
    let Some((a, b_raw)) = _vol_range(&vols[vi]) else {
        return (false, None, "这一卷没写章号范围，没法细化".to_string());
    };
    let total_cap = _plan["total"].as_u64().unwrap_or(0) as i64;
    let b = if total_cap > 0 {
        b_raw.min(total_cap)
    } else {
        b_raw
    };
    if a > b {
        return (
            false,
            None,
            format!(
                "这一卷从第 {} 章开始，超过全书总章数 {}，没有可细化的章节",
                a, total_cap
            ),
        );
    }
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    let rows = novel_plan_rows(name);
    let by_no: HashMap<i64, Value> = rows.iter().map(|r| (v_i64(&r["no"]), r.clone())).collect();
    let targets: Vec<i64> = (a..=b).filter(|no| *no > have).collect();
    if targets.is_empty() {
        return (
            false,
            None,
            "这一卷的章都已经写完了，没什么可细化的".to_string(),
        );
    }
    let existing: BTreeMap<i64, Value> = if overwrite {
        BTreeMap::new()
    } else {
        targets
            .iter()
            .filter(|no| by_no.contains_key(no))
            .map(|no| (*no, by_no[no].clone()))
            .collect()
    };
    let free: Vec<i64> = targets
        .iter()
        .filter(|no| !existing.contains_key(no))
        .copied()
        .collect();
    let todo: Vec<i64> = targets.clone();
    if todo.is_empty() {
        return (false, None, "这一卷还没有可细化的章".to_string());
    }
    if !overwrite && existing.is_empty() && free.is_empty() {
        return (false, None, "这一卷还没写的章都已有计划行".to_string());
    }
    let fixed: Vec<Value> = rows
        .iter()
        .filter(|r| {
            let n = v_i64(&r["no"]);
            a - 2 <= n && n <= b + 1 && n <= have
        })
        .cloned()
        .collect();
    let fixed_txt = {
        let j = fixed
            .iter()
            .map(|r| v_str(&r["line"]).to_string())
            .collect::<Vec<_>>()
            .join("\n");
        if j.is_empty() {
            "（这一卷前后还没有别的计划行）".to_string()
        } else {
            j
        }
    };
    let skel_txt = {
        let j = existing
            .iter()
            .map(|(_no, r)| v_str(&r["line"]).to_string())
            .collect::<Vec<_>>()
            .join("\n");
        if j.is_empty() {
            "（这一卷还没有计划行）".to_string()
        } else {
            j
        }
    };
    let free_txt = if free.is_empty() {
        "（没有空着的章号）".to_string()
    } else {
        join_nos(&free)
    };
    let (head, old_tail) = _plan_volume_split(&vols[vi]);
    let _ = &head;
    let k_all = b - a + 1;
    let written_in_vol = if have >= a {
        (b.min(have) - a + 1).max(0)
    } else {
        0
    };
    let _state = _read(&d.join("人物状态.md"));
    let _cast_blk: String = novel_cast_block(
        name,
        "",
        &format!("{}\n{}", vols[vi], skel_txt),
        &_state,
        "",
        "",
    )
    .0;
    let mut _last_tail = String::new();
    let _adjacent = have == a - 1;
    if _adjacent {
        let _chs = novel_chapters(name);
        if let Some(last) = _chs.last() {
            let s = _read(last);
            _last_tail = tail_chars(s.trim(), 1200);
        }
    }
    let _prev_row: Option<String> = if !_adjacent {
        by_no.get(&(a - 1)).map(|r| v_str(&r["line"]).to_string())
    } else {
        None
    };
    let todo_txt = join_nos(&todo);
    {
        let msg = format!(
            "正在把第 {} 卷拆成节拍（要细化的章：{}）…",
            vol_idx + 1,
            todo_txt
        );
        progress(&msg, 0.3);
    }
    let has_beats = beats.map(|s| !s.is_empty()).unwrap_or(false);
    let qianqing = _read(&d.join("前情摘要.md"));
    let plot_card = _novel_plot_card(&d, 4000);
    // QCK-241：细化本卷只喂「本卷章号命中的关键阶段原文」＋蓝图全局约束（切不出才回退整篇）。
    let bp_full = novel_blueprint_read(name);
    let _rx = ensure_blueprint_regex(name, &bp_full, progress);
    let bp_slice = blueprint_stage_slice_detail_named(name, &bp_full, a, b);
    blueprint_growth_stats_log(name, &bp_slice, a, b);
    let bp_blk = if bp_slice.is_empty() || !bp_slice.has_hard() {
        if !bp_full.trim().is_empty() {
            act_log(
                "小说工坊",
                &format!(
                    "《{}》细化第 {} 卷（第{}-{}章）{}：{}",
                    name,
                    vol_idx + 1,
                    a,
                    b,
                    if bp_slice.is_empty() {
                        "没切出蓝图阶段原文，回退整篇蓝图注入"
                    } else {
                        "本批蓝图阶段无章号锚点，回退整篇蓝图注入"
                    },
                    first_n(&bp_slice.reason, 80)
                ),
            );
        }
        novel_blueprint_block(name)
    } else {
        bp_slice.text.clone()
    };
    let arch_blk = novel_archive_block(name, 9);
    let full_plan = _outline_cut(&txt, "全书计划");
    let last_tail_blk = if !_last_tail.is_empty() {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n",
            have, _last_tail
        )
    } else {
        String::new()
    };
    let prev_plan_blk = match &_prev_row {
        Some(pr) => format!("【本卷前一章的计划行·必须接上】\n{}\n\n", pr),
        None => String::new(),
    };
    let cast_blk = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let thicken_block = if thicken {
        "【卷说明】\n（把这一卷的说明补厚：保留原来的卷名/主线方向，写成 1～2 句剧情点清单，不要写成正文）\n".to_string()
    } else {
        String::new()
    };
    let q = if !has_beats {
        let cont_source = if !_last_tail.is_empty() {
            "上一章正文结尾"
        } else {
            "上一章的落点"
        };
        crate::prompts::render(
            &crate::novel::novel_root(),
            "detail_volume",
            &[
                ("name", name.to_string()),
                ("vol_idx", (vol_idx + 1).to_string()),
                ("full_plan", full_plan.clone()),
                ("vol_desc", vols[vi].clone()),
                ("last_tail", last_tail_blk),
                ("prev_plan", prev_plan_blk),
                ("state", _state.clone()),
                ("cast", cast_blk),
                ("summary", qianqing.clone()),
                ("plot", plot_card.clone()),
                ("blueprint", bp_blk.clone()),
                ("archive", arch_blk.clone()),
                ("fixed_rows", fixed_txt.clone()),
                ("existing_rows", skel_txt.clone()),
                ("free_rows", free_txt.clone()),
                ("range_a", a.to_string()),
                ("range_b", b.to_string()),
                ("todo_rows", todo_txt.clone()),
                ("vol_total", k_all.to_string()),
                ("written_in_vol", written_in_vol.to_string()),
                ("todo_count", todo.len().to_string()),
                ("vol_beats_max", (k_all * 2).to_string()),
                ("cont_source", cont_source.to_string()),
                ("thicken_block", thicken_block),
                // QCK-276：细化本卷的连续性口径占位符（章节计划版）。
                ("continuity_plan", CONTINUITY_RULES_PLAN.to_string()),
            ],
        )
    } else {
        let beats_txt = beats.unwrap_or("").to_string();
        crate::prompts::render(
            &crate::novel::novel_root(),
            "detail_volume_confirmed",
            &[
                ("name", name.to_string()),
                ("vol_idx", (vol_idx + 1).to_string()),
                ("full_plan", full_plan.clone()),
                ("vol_desc", vols[vi].clone()),
                ("last_tail", last_tail_blk),
                ("prev_plan", prev_plan_blk),
                ("state", _state.clone()),
                ("cast", cast_blk),
                ("summary", qianqing.clone()),
                ("plot", plot_card.clone()),
                ("blueprint", bp_blk.clone()),
                ("archive", arch_blk.clone()),
                ("fixed_rows", fixed_txt.clone()),
                ("existing_rows", skel_txt.clone()),
                ("free_rows", free_txt.clone()),
                ("beats", beats_txt),
                ("range_a", a.to_string()),
                ("range_b", b.to_string()),
                ("todo_rows", todo_txt.clone()),
                ("thicken_block", thicken_block),
                // QCK-276：细化本卷的连续性口径占位符（章节计划版）。
                ("continuity_plan", CONTINUITY_RULES_PLAN.to_string()),
            ],
        )
    };
    let q = format!(
        "{}{}{}{}\n{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        "蓝图阶段映射与区间硬规则见注入的蓝图阶段块：事件只落本阶段区间，同批不得跨阶段复述前阶段事件。",
        q
    );
    let max_tokens = MAX_OUT;
    // QCK-285 REQ-005：细化本卷后面的每一趟（是否已过时的判定、整行重写、补问缺章、
    // 衔接/重复/节拍落实审计）都要照本书写作要求排，主入口注入不覆盖这些子趟。
    let req_blk = novel_requirements_block(name);
    let r = match chat_opt_auto(
        &q,
        SYS_PROMPT,
        max_tokens,
        0.6,
        Some(true),
        None,
        None,
        None,
    ) {
        Ok(r) => r,
        Err(e) => return (false, None, e),
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            None,
            format!("模型没吐出内容（finish={}），大纲没改", r.finish),
        );
    }
    let out = r.text.trim().to_string();
    if r.finish == "length" {
        return (
            false,
            None,
            "模型输出被截断了，大纲没改。再点一次试试".to_string(),
        );
    }
    let mut beats_out = if has_beats {
        beats.unwrap_or("").to_string()
    } else {
        match cut_block(
            &out,
            "【本卷节拍】",
            &[
                "【加厚已有章】",
                "【新章计划】",
                "【章节计划】",
                "【卷说明】",
            ],
        ) {
            Some(s) => s.trim().to_string(),
            None => String::new(),
        }
    };
    let _ = &mut beats_out;

    let em = cut_block(
        &out,
        "【加厚已有章】",
        &[
            "【修正已有章】",
            "【新章计划】",
            "【章节计划】",
            "【卷说明】",
        ],
    );
    let mut enriched: Vec<Value> = if let (Some(em_txt), false) = (em.as_deref(), has_beats) {
        enrich_blocks(em_txt, &existing)
    } else {
        Vec::new()
    };

    let cm = cut_block(&out, "【新章计划】", &["【卷说明】"])
        .or_else(|| cut_block(&out, "【章节计划】", &["【卷说明】"]));
    let body = cm.unwrap_or_else(|| out.clone());
    let mut diag: Vec<String> = Vec::new();
    let mut mood_cand: Vec<Value> = Vec::new();
    let fm = cut_block(
        &out,
        "【修正已有章】",
        &["【新章计划】", "【章节计划】", "【卷说明】"],
    );
    let fixed_rows: Vec<Value> =
        if let (Some(fm_txt), false, false) = (fm.as_deref(), existing.is_empty(), has_beats) {
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let allow: HashSet<i64> = existing.keys().copied().collect();
            rows_of(fm_txt, &allow, &existing, false, &mut dg0, &mut cd0)
        } else {
            Vec::new()
        };
    if !fixed_rows.is_empty() {
        let fixed_nos: HashSet<i64> = fixed_rows.iter().map(|x| v_i64(&x["no"])).collect();
        enriched.retain(|x| !fixed_nos.contains(&v_i64(&x["no"])));
    }
    let allowed_main: HashSet<i64> = if !existing.is_empty() {
        free.iter().copied().collect()
    } else {
        todo.iter().copied().collect()
    };
    let mut made: Vec<Value> = Vec::new();
    made.extend(fixed_rows.clone());
    made.extend(rows_of(
        &body,
        &allowed_main,
        &existing,
        true,
        &mut diag,
        &mut mood_cand,
    ));
    made.extend(enriched.clone());
    let reason_txt = {
        let j = diag.iter().take(8).cloned().collect::<Vec<_>>().join("；");
        if j.is_empty() {
            "（没有解析出任何合格行）".to_string()
        } else {
            j
        }
    };
    let bad_txt = head_chars(&out, 800);
    made = dedupe_by_no(made);
    // 已有行即使被“加厚”也可能根本没接上事实（模型会照旧行写）。
    // 单独问一个是/否：这一行描述的事，在上一章结尾时是否已经结束或不可能再发生？
    let _anchor = if !_last_tail.is_empty() {
        tail_chars(&_last_tail, 600)
    } else {
        let f2: Vec<String> = fixed
            .iter()
            .rev()
            .take(2)
            .rev()
            .map(|r| v_str(&r["line"]).to_string())
            .collect();
        f2.join(" ")
    };
    if !_anchor.is_empty() && !existing.is_empty() {
        let mut _fix_now: Vec<i64> = Vec::new();
        let made_now = made.clone();
        for x in &made_now {
            let no = v_i64(&x["no"]);
            if !existing.contains_key(&no) {
                continue;
            }
            let _oldl = existing_line(&existing, no);
            let qc = format!(
                "{}只回答一个字：是 或 否。\n【上一章结尾】\n{}\n\n【这一章已有计划】\n{}\n\n问题：这条计划描述的剧情，在上一章结尾那一刻是否已经结束、已经发生过了，或者按上一章结尾已经不可能再发生？",
                req_blk, _anchor, _oldl
            );
            let ac = match chat_auto(&qc, SYS_PROMPT, 8, 0.1) {
                Ok(rc) => rc.text.trim().to_string(),
                Err(_) => String::new(),
            };
            if ac.starts_with('是') {
                _fix_now.push(no);
            }
        }
        _fix_now.sort();
        _fix_now.dedup();
        for no in _fix_now {
            let qf = format!(
                "{}整行重写这一章的计划，让它接得上上一章结尾；只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章结尾】\n{}\n\n【人物状态】\n{}\n\n【要改掉的旧计划】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字）；不许再写上一章结尾之前已经结束的事。",
                req_blk,
                _anchor,
                _state,
                existing_line(&existing, no)
            );
            let tf = match chat_auto(&qf, SYS_PROMPT, 2048, 0.4) {
                Ok(rf) => {
                    if rf.think_only {
                        String::new()
                    } else {
                        rf.text.trim().to_string()
                    }
                }
                Err(_) => String::new(),
            };
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let allow: HashSet<i64> = [no].into_iter().collect();
            let _fr: Vec<Value> = rows_of(&tf, &allow, &existing, false, &mut dg0, &mut cd0)
                .into_iter()
                .filter(|y| v_i64(&y["no"]) == no)
                .collect();
            if !_fr.is_empty() {
                made.retain(|y| v_i64(&y["no"]) != no);
                made.extend(_fr);
                diag.push(format!("第{}章：旧行与事实冲突，已整行重写", no));
            }
        }
        made = sort_rows(made);
    }
    // 卷内每个未写章号都必须有计划行：缺口不是“可选衔接章”，不补满就不算完成
    let force: Vec<i64> = if !has_beats {
        todo.clone()
    } else {
        todo.iter()
            .copied()
            .filter(|no| !existing.contains_key(no))
            .collect()
    };
    let made_nos: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    let missing: Vec<i64> = force
        .iter()
        .copied()
        .filter(|no| !made_nos.contains(no))
        .collect();
    let mut still: Vec<i64> = missing.clone();
    if !missing.is_empty() {
        {
            let msg = format!("还缺第 {} 章，正在补问…", join_nos(&missing));
            progress(&msg, 0.75);
        }
        let got_txt = {
            let j = made
                .iter()
                .map(|x| v_str(&x["line"]).to_string())
                .collect::<Vec<_>>()
                .join("\n");
            if j.is_empty() {
                "（还没有）".to_string()
            } else {
                j
            }
        };
        let q2 = format!(
            "{}继续细化《{}》第 {} 卷（第{}-{}章）。下面是已经拆好的节拍和已经排好的章，现在只补还缺的这几章：{}。\n\n【本卷节拍】\n{}\n\n【已经排好的章】\n{}\n\n已有计划的行只交**新增的场**：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（别重复原事件，别写章名/钩子）；空着的章号交整行：第N章 章名｜事件：1.… 2.…｜情绪：1.人物甲：起始情绪→结束情绪；人物乙：起始情绪→结束情绪 2.…｜钩子：…（3～5 场，情绪条数与事件相同；每条写本场各人物「人物：起→终」，用→表示变化，多人用「；」隔开，不超过 100 字）。接着已排好的时间线，不许冲突。只输出这两类行，不要节拍、不要解释。\n\n上一轮不合格的原因：{}\n上一轮输出片段：\n{}\n请按格式逐条修正重写。",
            req_blk,
            name,
            vol_idx + 1,
            a,
            b,
            join_nos(&missing),
            if beats_out.is_empty() {
                "（没拆节拍）".to_string()
            } else {
                beats_out.clone()
            },
            got_txt,
            reason_txt,
            bad_txt
        );
        if let Ok(r2) = chat_auto(&q2, SYS_PROMPT, 8192, 0.5) {
            let tx2 = if r2.think_only {
                String::new()
            } else {
                r2.text.trim().to_string()
            };
            let missing_set: HashSet<i64> = missing.iter().copied().collect();
            let mut add = enrich_blocks(&tx2, &existing);
            add.extend(rows_of(
                &tx2,
                &missing_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
    }
    let made_nos2: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    still = force
        .iter()
        .copied()
        .filter(|no| !made_nos2.contains(no))
        .collect();
    if !still.is_empty() {
        // 最后一趟只给格式、不给节拍，温度调低；还是不合格才放弃
        {
            let msg = format!("格式再要一遍：第 {} 章…", join_nos(&still));
            progress(&msg, 0.9);
        }
        let q3 = format!(
            "{}只输出下面这些章的内容，不要节拍、不要解释、不要代码块。\n已有计划的行：第N章｜新增：1.新加的一场 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（只写新增，别重复原事件）。\n空着的章号：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：……\n这些章：{}。已经排好的前后章（不许冲突）：\n{}\n\n上一轮不合格的原因：{}\n上一轮输出片段：\n{}\n",
            req_blk,
            join_nos(&still),
            {
                let j = made
                    .iter()
                    .map(|x| v_str(&x["line"]).to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                if j.is_empty() {
                    "（没有）".to_string()
                } else {
                    j
                }
            },
            reason_txt,
            bad_txt
        );
        if let Ok(r3) = chat_auto(&q3, SYS_PROMPT, 12288, 0.3) {
            let tx3 = if r3.think_only {
                String::new()
            } else {
                r3.text.trim().to_string()
            };
            let still_set: HashSet<i64> = still.iter().copied().collect();
            let mut add = enrich_blocks(&tx3, &existing);
            add.extend(rows_of(
                &tx3,
                &still_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        // 最后一趟：把原因和它上一轮的原文原样回给模型，只求格式正确
        {
            let msg = format!("按失败原因再修一遍：第 {} 章…", join_nos(&still));
            progress(&msg, 0.95);
        }
        let q4 = format!(
            "{}你上一轮排这一卷时，这些章没有合格：{}。原因：{}\n你上一轮输出的片段：\n{}\n\n现在只输出这些章的计划行，严格照这个格式，一行一章，不要节拍/解释/代码块：\n第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n已有计划的行只交新增：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（别重复原事件）。\n每章 3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）；顺着上一行的时间/地点/人物状态，不许冲突。",
            req_blk,
            join_nos(&still),
            reason_txt,
            bad_txt
        );
        if let Ok(r4) = chat_auto(&q4, SYS_PROMPT, 12288, 0.3) {
            let tx4 = if r4.think_only {
                String::new()
            } else {
                r4.text.trim().to_string()
            };
            let still_set: HashSet<i64> = still.iter().copied().collect();
            let mut add = enrich_blocks(&tx4, &existing);
            add.extend(rows_of(
                &tx4,
                &still_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        // 批量总抖：剩下的章逐章单独问，一次只要一行；坏一章只重试这一章
        let mut _prev = if !_last_tail.is_empty() {
            tail_chars(&_last_tail, 600)
        } else {
            _prev_row.clone().unwrap_or_default()
        };
        let _one_diag: Vec<String> = Vec::new();
        let _ = &_one_diag;
        for no in still.clone() {
            let old_line = existing_line(&existing, no);
            let mut qq = String::new();
            qq.push_str(&req_blk);
            qq.push_str(&format!(
                "细化《{}》第 {} 卷·第 {} 章。\n\n",
                name,
                vol_idx + 1,
                no
            ));
            qq.push_str(&format!("【这一卷】\n{}\n\n", vols[vi]));
            if has_beats {
                qq.push_str(&format!(
                    "【用户确认过的节拍·这一章要落实其中还没被前后章覆盖的部分】\n{}\n\n",
                    beats.unwrap_or("")
                ));
            }
            if !_prev.is_empty() {
                qq.push_str(&format!("【上一章的落点·必须接上】\n{}\n\n", _prev));
            }
            qq.push_str(&format!("【人物状态】\n{}\n\n", _state));
            if !_cast_blk.is_empty() {
                qq.push_str(&format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk));
            }
            qq.push_str(&format!("【前情摘要】\n{}\n\n", head_chars(&qianqing, 800)));
            qq.push_str(&format!("【故事线】\n{}\n\n", head_chars(&plot_card, 1000)));
            if !bp_blk.is_empty() {
                qq.push_str(&bp_blk);
            }
            if !arch_blk.is_empty() {
                qq.push_str(&arch_blk);
            }
            qq.push_str("【时间规则】沿用续写蓝图的时间跨度，并按故事时间推进人物年龄（跨过年月就要加岁，本章没出场的人也要跟着长）；本章事件要写清距上一章过了多久，不能把大量章节挤在同一天。\n");
            qq.push_str(&format!(
                "【全书计划】\n{}\n\n",
                head_chars(&full_plan, 1200)
            ));
            if !old_line.is_empty() {
                qq.push_str(&format!("【这一章已有计划】\n{}\n\n", old_line));
            } else {
                qq.push_str("【这一章还没有计划】\n\n");
            }
            qq.push_str(&format!(
                "这一章已有计划时先对照【上一章的落点】和【人物状态】：对不上就整行修正；对得上就只给新增的场（别重复原事件）。\n只输出一行，两种格式之一：\n· 没有计划/需要整行修正：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n· 已有计划且不冲突：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）；这一章开头必须紧接着【上一章的落点】（时间、地点、人物状态），不许跳跃、不许倒退（按注入的连续性统一口径判）、不许超出这本书。\n{}",
                CONTINUITY_RULES_PLAN
            ));
            let mut row: Option<Value> = None;
            for _try in 0..2 {
                let txr = match chat_auto(&qq, SYS_PROMPT, 2048, 0.4) {
                    Ok(rr) => {
                        if rr.think_only {
                            String::new()
                        } else {
                            rr.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let _en: Vec<Value> = enrich_blocks(&txr, &existing)
                    .into_iter()
                    .filter(|x| v_i64(&x["no"]) == no)
                    .collect();
                if !_en.is_empty() {
                    row = Some(_en[0].clone());
                    break;
                }
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [no].into_iter().collect();
                let _fr: Vec<Value> = rows_of(&txr, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|x| v_i64(&x["no"]) == no)
                    .collect();
                if !_fr.is_empty() {
                    row = Some(_fr[0].clone());
                    break;
                }
                qq.push_str(
                    "\n上一轮不合格：没能给出符合格式的一行。请严格按上面两种格式之一重写。",
                );
            }
            if let Some(row) = row {
                _prev = v_str(&row["line"]).to_string();
                made.push(row);
            }
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        let still_set: HashSet<i64> = still.iter().copied().collect();
        let _need: Vec<Value> = mood_cand
            .iter()
            .filter(|c| still_set.contains(&v_i64(&c["no"])))
            .cloned()
            .collect();
        if !_need.is_empty() {
            {
                let msg = format!(
                    "只差每场心情，单独问一趟：第 {} 章…",
                    _need
                        .iter()
                        .map(|c| v_i64(&c["no"]).to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                );
                progress(&msg, 0.98);
            }
            let items: Vec<(i64, String, Vec<String>, String)> = _need
                .iter()
                .map(|c| {
                    (
                        v_i64(&c["no"]),
                        v_str(&c["title"]).to_string(),
                        arr_str(&c["events"]),
                        String::new(),
                    )
                })
                .collect();
            let (_mm, _secs) = novel_mood_ask(name, &items);
            for c in &_need {
                let md: Vec<String> = _mm.get(&v_i64(&c["no"])).cloned().unwrap_or_default();
                let evs = arr_str(&c["events"]);
                if md.len() != evs.len() {
                    continue;
                }
                let ev_s = evs
                    .iter()
                    .enumerate()
                    .map(|(i, e)| format!("{}.{}", i + 1, e))
                    .collect::<Vec<_>>()
                    .join(" ");
                let md_s = md
                    .iter()
                    .enumerate()
                    .map(|(i, m0)| format!("{}.{}", i + 1, m0))
                    .collect::<Vec<_>>()
                    .join(" ");
                made.push(json!({"no": v_i64(&c["no"]), "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", v_i64(&c["no"]), v_str(&c["title"]), ev_s, md_s, v_str(&c["hook"]))}));
            }
            made = dedupe_by_no(sort_rows(made));
            let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
            still = force
                .iter()
                .copied()
                .filter(|no| !mn.contains(no))
                .collect();
        }
    }
    let mut _linemap: HashMap<i64, String> = HashMap::new();
    // 相邻章衔接审计：只查本卷排出来的章，时间/地点/人物状态跳了的，按上一章重写那一章
    if made.len() >= 2 {
        let _seq = sort_rows(made.clone());
        let mut _pairs: Vec<String> = Vec::new();
        _linemap = _seq
            .iter()
            .map(|x| (v_i64(&x["no"]), v_str(&x["line"]).to_string()))
            .collect();
        for w in _seq.windows(2) {
            let pv = &w[0];
            let nx = &w[1];
            if v_i64(&nx["no"]) == v_i64(&pv["no"]) + 1 {
                _pairs.push(format!(
                    "第{}章结尾计划：{}\n第{}章开头计划：{}",
                    v_i64(&pv["no"]),
                    v_str(&pv["line"]),
                    v_i64(&nx["no"]),
                    v_str(&nx["line"])
                ));
            }
        }
        if !_pairs.is_empty() {
            let qa = format!(
                "{}下面每对是相邻两章的结尾/开头计划。判断后一章的起点是否接着前一章（时间、地点、人物状态）；不接的，把后一章的章号列出来。\n\n{}\n\n只输出 JSON：{{\"bad\":[章号,…]}}；都接得上就输出 {{\"bad\":[]}}。",
                req_blk,
                _pairs.join("\n\n")
            );
            let bads: Vec<i64> = match chat_auto(&qa, SYS_PROMPT, 1024, 0.1) {
                Ok(ra) => {
                    let ta = if ra.think_only {
                        String::new()
                    } else {
                        ra.text.trim().to_string()
                    };
                    let ma = Regex::new(r"(?s)\{.*\}")
                        .unwrap()
                        .find(&ta)
                        .map(|mm| mm.as_str().to_string());
                    match ma {
                        Some(j) => serde_json::from_str::<Value>(&j)
                            .ok()
                            .and_then(|v| v.get("bad").cloned())
                            .and_then(|b| b.as_array().cloned())
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| {
                                        if let Some(i) = x.as_i64() {
                                            Some(i)
                                        } else if let Some(f) = x.as_f64() {
                                            Some(f as i64)
                                        } else if let Some(s) = x.as_str() {
                                            s.trim().parse::<i64>().ok()
                                        } else {
                                            None
                                        }
                                    })
                                    .collect::<Vec<i64>>()
                            })
                            .unwrap_or_default(),
                        None => Vec::new(),
                    }
                }
                Err(_) => Vec::new(),
            };
            let mut _badn: Vec<i64> = Vec::new();
            for _bn in bads {
                if _linemap.contains_key(&_bn) {
                    _badn.push(_bn);
                }
            }
            for _bn in _badn {
                let _pvline = _linemap.get(&(_bn - 1)).cloned().unwrap_or_default();
                let qb = format!(
                    "{}重写第 {} 章的计划行，让它紧接着【上一章结尾计划】的时间、地点、人物状态；只输出一行：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章结尾计划】\n{}\n\n【人物状态】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字），不许跳跃。",
                    req_blk,
                    _bn,
                    if _pvline.is_empty() {
                        "（同上一章）".to_string()
                    } else {
                        _pvline.clone()
                    },
                    _state
                );
                let tb = match chat_auto(&qb, SYS_PROMPT, 2048, 0.4) {
                    Ok(rb) => {
                        if rb.think_only {
                            String::new()
                        } else {
                            rb.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [_bn].into_iter().collect();
                let _nb: Vec<Value> = rows_of(&tb, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|y| v_i64(&y["no"]) == _bn)
                    .collect();
                if !_nb.is_empty() {
                    made.retain(|y| v_i64(&y["no"]) != _bn);
                    _linemap.insert(_bn, v_str(&_nb[0]["line"]).to_string());
                    made.extend(_nb);
                    diag.push(format!("第{}章：与上一章衔接跳了，已按上一章重写", _bn));
                }
            }
            made = sort_rows(made);
        }
    }
    // 重复审计：相邻章的事件撞车（二字词 Jaccard ≥0.6）就让后一章重写一次；还撞就点名
    let mut dup_bad: Vec<i64> = Vec::new();
    if made.len() >= 2 {
        let _m = sort_rows(made.clone());
        for (_i, nx) in _m.iter().enumerate() {
            let tb = match novel_task_parse(v_str(&nx["line"])) {
                Some(t) => t,
                None => continue,
            };
            // 同一卷里任意更早的一章都算，不只相邻；撞了就拿最像的那一章做「不许重复」的参照
            let mut _cand: Vec<(f64, Value)> = Vec::new();
            for pv in &_m[.._i] {
                let ta = match novel_task_parse(v_str(&pv["line"])) {
                    Some(t) => t,
                    None => continue,
                };
                let _s = sim_rows(&arr_str(&ta["events"]), &arr_str(&tb["events"]));
                if _s >= 0.6 {
                    _cand.push((_s, pv.clone()));
                }
            }
            if _cand.is_empty() {
                continue;
            }
            _cand.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
            let pv = _cand[0].1.clone();
            let ta = novel_task_parse(v_str(&pv["line"])).unwrap_or_else(|| json!({}));
            let qd = format!(
                "{}第 {} 章和第 {} 章的计划事件太像了（换了个说法讲同一批事）。请只重写第 {} 章，换一批不同的事件/阻碍/信息；只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章（不许重复它）】\n{}\n\n【这一章旧计划】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）。",
                req_blk,
                v_i64(&pv["no"]),
                v_i64(&nx["no"]),
                v_i64(&nx["no"]),
                v_str(&pv["line"]),
                v_str(&nx["line"])
            );
            let td = match chat_auto(&qd, SYS_PROMPT, 2048, 0.5) {
                Ok(rd) => {
                    if rd.think_only {
                        String::new()
                    } else {
                        rd.text.trim().to_string()
                    }
                }
                Err(_) => String::new(),
            };
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let nxn = v_i64(&nx["no"]);
            let allow: HashSet<i64> = [nxn].into_iter().collect();
            let _nr: Vec<Value> = rows_of(&td, &allow, &existing, false, &mut dg0, &mut cd0)
                .into_iter()
                .filter(|y| v_i64(&y["no"]) == nxn)
                .collect();
            if !_nr.is_empty() {
                if let Some(nt) = novel_task_parse(v_str(&_nr[0]["line"])) {
                    if sim_rows(&arr_str(&ta["events"]), &arr_str(&nt["events"])) < 0.6 {
                        made.retain(|y| v_i64(&y["no"]) != nxn);
                        _linemap.insert(nxn, v_str(&_nr[0]["line"]).to_string());
                        made.extend(_nr);
                        continue;
                    }
                }
            }
            dup_bad.push(nxn);
        }
        made = sort_rows(made);
        for no in &dup_bad {
            diag.push(format!(
                "第{}章：和上一章事件重复，重写一次还是像，预览里请手动改",
                no
            ));
        }
    }
    // 节拍落实审计：按章标注的节拍，哪一章没落实就只重写那一章（避免节拍对、行错位）
    if has_beats {
        let beats_txt = beats.unwrap_or("");
        let mut _bmap: BTreeMap<i64, String> = BTreeMap::new();
        let mut _cur: Option<i64> = None;
        let re_ch = Regex::new(r"^\s*第\s*(\d+)\s*章\s*[：:]\s*(.+)$").unwrap();
        for _ln in beats_txt.split('\n') {
            let _s = _ln.trim();
            if let Some(c) = re_ch.captures(_s) {
                let no: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
                _cur = Some(no);
                _bmap.insert(
                    no,
                    c.get(2)
                        .map(|x| x.as_str().trim().to_string())
                        .unwrap_or_default(),
                );
            } else if let Some(c) = _cur {
                if !_s.is_empty() {
                    if let Some(v) = _bmap.get_mut(&c) {
                        v.push(' ');
                        v.push_str(_s);
                    }
                }
            }
        }
        let mut _bad_beat: Vec<i64> = Vec::new();
        let made_now = made.clone();
        for x in &made_now {
            let no = v_i64(&x["no"]);
            if existing.contains_key(&no) || !_bmap.contains_key(&no) {
                continue;
            }
            let tk = match novel_task_parse(v_str(&x["line"])) {
                Some(t) => t,
                None => continue,
            };
            let gb = bgrams(&_bmap[&no]);
            let ge = bgrams(&arr_str(&tk["events"]).join(""));
            let hit = gb.intersection(&ge).count() as f64;
            if hit / (gb.len().max(1) as f64) < 0.22 {
                _bad_beat.push(no);
            }
        }
        for no in _bad_beat {
            {
                let msg = format!("第 {} 章没落实它那一章的节拍，单独重写…", no);
                progress(&msg, 0.97);
            }
            let _lm: HashMap<i64, String> = made
                .iter()
                .map(|y| (v_i64(&y["no"]), v_str(&y["line"]).to_string()))
                .collect();
            let mut qg = format!(
                "{}只重写第 {} 章的计划行。这一章的节拍已经定死，必须逐条落实，不许另起一件事、不许挪到别的章。只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【这一卷的说明】\n{}\n\n【这一章必须落实的节拍】\n第{}章：{}\n\n【上一章的计划（开头要接上）】\n{}\n\n【下一章的计划（结尾要接得上）】\n{}\n\n【人物状态】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字）。章名 2～6 个字，不许把节拍整句当章名；结尾必须有「钩子：…」。",
                req_blk,
                no,
                vols[vi],
                no,
                _bmap[&no],
                _lm.get(&(no - 1))
                    .cloned()
                    .unwrap_or_else(|| "（本章是这一卷第一张新计划）".to_string()),
                _lm.get(&(no + 1))
                    .cloned()
                    .unwrap_or_else(|| "（后面还没有计划行）".to_string()),
                _state
            );
            let mut _rr: Vec<Value> = Vec::new();
            for _try in 0..2 {
                let tg = match chat_auto(&qg, SYS_PROMPT, 2048, 0.4) {
                    Ok(rg) => {
                        if rg.think_only {
                            String::new()
                        } else {
                            rg.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [no].into_iter().collect();
                _rr = rows_of(&tg, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|y| v_i64(&y["no"]) == no)
                    .collect();
                let mut _good = false;
                if !_rr.is_empty() {
                    if let Some(_tk) = novel_task_parse(v_str(&_rr[0]["line"])) {
                        let tlen = v_str(&_tk["title"]).chars().count();
                        _good = (2..=10).contains(&tlen) && !v_str(&_tk["title"]).contains('·');
                    }
                }
                if _good {
                    break;
                }
                _rr = Vec::new();
                qg.push_str("\n上一轮不合格：没有按章名+事件+情绪+钩子给出一行，或章名太长/照抄了节拍。请严格重写一行。");
            }
            if !_rr.is_empty() {
                made.retain(|y| v_i64(&y["no"]) != no);
                made.extend(_rr);
                diag.push(format!("第{}章：没落实节拍，已按这一章的节拍重写", no));
            }
        }
        made = sort_rows(made);
    }
    if made.is_empty() {
        return (
            false,
            None,
            format!(
                "模型没按「第N章 章名｜事件…」的格式给出这一卷的计划，大纲没改。原因：{}",
                reason_txt
            ),
        );
    }
    // QCK-241：细化本卷补一次蓝图对照审计（原先只有时间线审计），只回写章号一致且可解析的行。
    {
        let mut lines: Vec<String> = made.iter().map(|x| v_str(&x["line"]).to_string()).collect();
        // QCK-257：细化本卷的蓝图对照改喂整篇蓝图，本卷章号只作窗口提示。
        match audit_plan_against_blueprint(name, bp_full.trim(), a, b, &mut lines) {
            Ok(n_bp) => {
                act_log(
                    "小说工坊",
                    &format!("《{}》第{}-{}章 对照蓝图核查 改写{}行", name, a, b, n_bp),
                );
                let mut n_fix = 0usize;
                let mut dropped: Vec<String> = Vec::new();
                for (row, ln) in made.iter_mut().zip(lines.iter()) {
                    let old_ln = v_str(&row["line"]);
                    if old_ln.trim() == ln.trim() {
                        continue;
                    }
                    let no_ok = chap_no(ln.trim()) == Some(v_i64(&row["no"]));
                    if no_ok && novel_task_parse(ln).is_some() {
                        row["line"] = json!(ln.clone());
                        n_fix += 1;
                    } else {
                        dropped.push(format!("第{}章", v_i64(&row["no"])));
                    }
                }
                if n_fix > 0 {
                    diag.push(format!("本卷蓝图对照自查：改写 {n_fix} 章"));
                    progress(&format!("本卷蓝图对照自查：改写 {n_fix} 章"), 0.95);
                }
                if !dropped.is_empty() {
                    let note = format!(
                        "本卷蓝图对照修正未采纳：{}（已回退原行）",
                        dropped.join("、")
                    );
                    diag.push(note.clone());
                    act_log("小说工坊", &format!("《{}》{}", name, note));
                }
            }
            Err(e) => {
                diag.push(format!("本卷蓝图对照自查未生效：{}", head_chars(&e, 80)));
            }
        }
        // 章级绑定覆盖率守卫：只警告，不改行。
        if !bp_slice.is_empty() {
            let fin: Vec<String> = made.iter().map(|x| v_str(&x["line"]).to_string()).collect();
            for w in blueprint_binding_guard(name, &bp_slice.text, &fin) {
                diag.push(format!("蓝图绑定复核：{}", w));
                act_log(
                    "小说工坊",
                    &format!("《{}》细化章节计划蓝图绑定复核：{}", name, w),
                );
            }
        }
    }
    // 细化本卷收口：与全书计划同一口径，时间跳跃必须同步推进人物年龄。
    {
        let mut lines: Vec<String> = made.iter().map(|x| v_str(&x["line"]).to_string()).collect();
        let facts = format!(
            "【人物与关系事实（年龄已按故事时间推算）】\n{}\n\n【时间线】\n{}\n\n{}",
            novel_cast_block(name, "", &lines.join("\n"), &_state, "", "")
                .0
                .trim(),
            head_chars(&timeline_block(name, 0), 2500),
            head_chars(&bp_blk, 3000)
        );
        let before = lines.clone();
        match audit_plan_chronology(name, &facts, &mut lines) {
            Ok(ch) if ch > 0 && lines.len() == before.len() => {
                act_log(
                    "小说工坊",
                    &format!("《{}》第{}-{}章 时间线年龄核查 改写{}行", name, a, b, ch),
                );
                let mut n_fix = 0usize;
                for (row, ln) in made.iter_mut().zip(lines.iter()) {
                    if row["line"].as_str().map(|x0| x0.trim()) == Some(ln.trim()) {
                        continue;
                    }
                    row["line"] = json!(ln);
                    n_fix += 1;
                }
                if n_fix > 0 {
                    diag.push(format!("本卷时间线/年龄自查：改写 {n_fix} 章"));
                    progress(&format!("本卷时间线/年龄自查：改写 {n_fix} 章"), 0.96);
                }
            }
            Err(e) => {
                diag.push(format!("本卷时间线/年龄自查未生效：{}", head_chars(&e, 80)));
            }
            _ => {}
        }
    }
    let mut vol_new: Option<String> = None;
    if thicken {
        if let Some(pos) = out.find("【卷说明】") {
            let rest = &out[pos + "【卷说明】".len()..];
            let trimmed = rest.trim_start();
            if !trimmed.is_empty() {
                let end = trimmed
                    .char_indices()
                    .skip(1)
                    .find(|(_, c)| *c == '【')
                    .map(|(i, _)| i)
                    .unwrap_or(trimmed.len());
                let raw = &trimmed[..end];
                let cand = {
                    let c = Regex::new(r"\s+")
                        .unwrap()
                        .replace_all(raw, " ")
                        .into_owned();
                    head_chars(c.trim(), 300)
                };
                let oldlen = old_tail.chars().count() as f64;
                if !cand.is_empty()
                    && cand != old_tail
                    && chap_no(&cand).is_none()
                    && !(!old_tail.is_empty() && cand.starts_with(&old_tail))
                    && cand.chars().count() <= 200usize.max((oldlen * 2.2) as usize)
                {
                    vol_new = Some(cand);
                }
            }
        }
    }
    made = sort_rows(made);
    let _fixed_nos2: HashSet<i64> = fixed_rows.iter().map(|x| v_i64(&x["no"])).collect();
    let n_fix = _fixed_nos2.len();
    let n_en = made
        .iter()
        .filter(|x| {
            let n = v_i64(&x["no"]);
            existing.contains_key(&n) && !_fixed_nos2.contains(&n)
        })
        .count();
    let n_new = made.len() - n_en - n_fix;
    let made_nos_final: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    let free_left: Vec<i64> = free
        .iter()
        .copied()
        .filter(|no| !made_nos_final.contains(no))
        .collect();
    let msg = format!(
        "细化第 {} 卷（第{}-{}章）：加厚 {} 章、修正 {} 章、新排 {} 章{}{}{}",
        vol_idx + 1,
        a,
        b,
        n_en,
        n_fix,
        n_new,
        if !free_left.is_empty() {
            format!("；空着的章号没补 {} 个（剧情不需要衔接）", free_left.len())
        } else {
            String::new()
        },
        if vol_new.is_some() {
            "，并补厚卷说明".to_string()
        } else {
            String::new()
        },
        if !still.is_empty() {
            format!("；这些章没能加厚成功，保持原样：{}", join_nos(&still))
        } else {
            String::new()
        }
    );
    (
        true,
        Some(json!({
            "vol_idx": vol_idx,
            "vol_old": vols[vi],
            "vol_new": vol_new,
            "beats": beats_out,
            "rows": made,
            "skipped": [],
            "missing": still
        })),
        msg,
    )
}
