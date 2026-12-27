//! n06::novel_extend_outline
use super::*;

// ---------------------------------------------------------------- 6674

/// `novel_extend_outline`：按分卷范围自动续排章节计划，直到全书总章数（带临时记忆卡副本与断点）。
pub fn novel_extend_outline(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    novel_extend_outline_stop(name, progress, &|| false)
}

/// 可取消的自动续排入口：软件循环调用模型，每批经程序托管工具层校验/合并/落盘。
pub fn novel_extend_outline_stop(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    if stop() {
        return (false, "已取消：章节计划续排未开始".to_string());
    }
    let plan0 = novel_plan(name);
    let mut pmax0 = plan0["planned_max"].as_u64().unwrap_or(0);
    let total0 = plan0["total"].as_u64();
    if let Some(t) = total0 {
        if pmax0 > t {
            let dropped = novel_plan_trim_after_total(name, t);
            let now = novel_plan(name)["planned_max"].as_u64().unwrap_or(0);
            return (
                true,
                format!(
                    "《{}》章节计划原已超过全书总章数 {}（已清掉 {} 行超界计划），当前排到第 {} 章；没有可续排的章节，要写更多请先改总章数。",
                    name, t, dropped, now
                ),
            );
        }
        if pmax0 >= t {
            novel_plan_checkpoint_clear(name);
            return (
                true,
                format!(
                    "《{}》全书计划共 {} 章，章节计划已排到第 {} 章，已排满，不再往后排；要写更多请先改总章数。",
                    name, t, pmax0
                ),
            );
        }
    }
    let mut resumed_hint = String::new();
    if let Some(cp) = novel_plan_checkpoint_read(name) {
        let st = cp["status"].as_str().unwrap_or("");
        if st != "done" && st != "completed" {
            let planned = cp["planned_max"].as_u64().unwrap_or(0);
            resumed_hint = format!(
                "检测到上次续排断点（已排到第 {} 章），从第 {} 章继续。\n",
                planned,
                pmax0 + 1
            );
        }
    }
    let mut temp_cards = PlanTempCards::from_book(name);
    {
        let written_floor0 = novel_chapters(name)
            .iter()
            .filter_map(|p| novel_chapter_no(p).map(|x| x as u64))
            .max()
            .unwrap_or(0);
        let mut seed_lines: Vec<String> = novel_plan_rows(name)
            .iter()
            .filter(|r| {
                let no = r["no"].as_u64().unwrap_or(0);
                no > written_floor0 && no <= pmax0
            })
            .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
            .filter(|x| !x.is_empty())
            .collect();
        if seed_lines.is_empty() {
            // pmax 可能是 0 或旧行超过当前 pmax；按章号扫描全部未写计划行
            seed_lines = novel_plan_rows(name)
                .iter()
                .filter(|r| r["no"].as_u64().unwrap_or(0) > written_floor0)
                .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
                .filter(|x| !x.is_empty())
                .collect();
        }
        for chunk in seed_lines.chunks(NOVEL_PLAN_BATCH_SIZE as usize) {
            if stop() {
                return (
                    false,
                    "已取消：临时记忆卡副本还没建立完，未开始排新批".to_string(),
                );
            }
            let first_no = lead_num(&chunk[0]).unwrap_or(0);
            let last_no = lead_num(&chunk[chunk.len() - 1]).unwrap_or(0);
            progress(
                &format!(
                    "临时记忆卡：正在读取前文已排计划（第 {}～{} 章）…",
                    first_no, last_no
                ),
                0.03,
            );
            if let Err(e) = update_plan_temp_cards(name, &mut temp_cards, chunk) {
                return (
                    false,
                    format!(
                        "《{}》临时记忆卡副本建立失败，未继续往后排（正式记忆卡未改）：{}",
                        name, e
                    ),
                );
            }
            // QCK-274：断点续排重建时年龄副本随已排 chunk 逐批滚一遍；失败非致命，保留旧副本继续。
            if let Some(c) = temp_cards.cast.as_mut() {
                if let Err(e) = update_plan_temp_cast(name, c, chunk, last_no) {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》续排重建人物表年龄副本更新失败（截至第{}章），保留旧副本：{}",
                            name,
                            last_no,
                            first_n(&e, 120)
                        ),
                    );
                }
            }
        }
    }
    let mut batches = 0usize;
    let mut last_msg = String::new();
    let mut last_err = String::new();
    loop {
        if stop() {
            break;
        }
        if let Err(e) =
            ensure_plan_volumes_for_book(name, &novel_blueprint_read(name), progress, stop)
        {
            last_err = format!("分卷固化失败：{}", e);
            act_log(
                "小说工坊",
                &format!("《{}》章节计划续排中断：{}", name, last_err),
            );
            break;
        }
        let plan = novel_plan(name);
        pmax0 = plan["planned_max"].as_u64().unwrap_or(0);
        let total = plan["total"].as_u64();
        if let Some(t) = total {
            if pmax0 > t {
                let dropped = novel_plan_trim_after_total(name, t);
                if dropped > 0 {
                    last_msg = format!("已清掉 {} 行超过总章数 {} 的超界计划", dropped, t);
                }
                break;
            }
            if pmax0 >= t {
                break;
            }
        }
        let before_txt = novel_outline_read(name);
        let mut ok_batch = false;
        let mut fail_msg = String::new();
        for attempt in 0..3 {
            if stop() {
                break;
            }
            let base_pmax = pmax0;
            let total_est = total;
            let (ok, msg) = {
                let mut bprog = |st: &str, pc: f64| {
                    let frac = match total_est {
                        Some(t) if t > 0 => {
                            let est =
                                (base_pmax as f64 + pc * NOVEL_PLAN_BATCH_SIZE as f64) / t as f64;
                            (0.08 + 0.85 * est.clamp(0.0, 1.0)).clamp(0.0, 0.96)
                        }
                        _ => (0.1 + pc * 0.55).clamp(0.0, 0.8),
                    };
                    progress(st, frac);
                };
                extend_plan_one_batch(name, &mut bprog, stop, Some(&temp_cards))
            };
            if ok {
                ok_batch = true;
                last_msg = msg;
                break;
            }
            fail_msg = msg;
            if stop() {
                break;
            }
            if fail_msg.contains("已排满")
                || fail_msg.contains("没有可续排")
                || fail_msg.contains("超过全书总章数")
            {
                break;
            }
            progress(
                &format!(
                    "本批未成功，重试当前批（第 {} 次）：{}；重排时让每章都对应到一条可定位的蓝图阶段（第A-B章/时间/事件锚点，都没有就按阶段内容顺序分配）",
                    attempt + 1,
                    first_n(&fail_msg, 80)
                ),
                0.15,
            );
        }
        if !ok_batch {
            if !fail_msg.is_empty() {
                last_err = fail_msg;
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》章节计划第 {} 章起这一批续排失败：{}",
                        name,
                        pmax0 + 1,
                        first_n(&last_err, 200)
                    ),
                );
            }
            break;
        }
        batches += 1;
        let plan1 = novel_plan(name);
        let pmax1 = plan1["planned_max"].as_u64().unwrap_or(0);
        if pmax1 <= pmax0 && novel_outline_read(name).trim() == before_txt.trim() {
            last_err = "模型没有交出新的章节计划行，自动续排已停止".to_string();
            break;
        }
        let mut all_done = false;
        if let Some(t) = plan1["total"].as_u64() {
            if pmax1 >= t {
                all_done = true;
            }
        } else {
            all_done = true;
        }
        if !all_done {
            let batch_lines: Vec<String> = novel_plan_rows(name)
                .iter()
                .filter(|r| {
                    let no = r["no"].as_u64().unwrap_or(0);
                    no > pmax0 && no <= pmax1
                })
                .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
                .filter(|x| !x.is_empty())
                .collect();
            let frac = plan1["total"]
                .as_u64()
                .map(|t| (0.08 + 0.85 * (pmax1 as f64 / t as f64).clamp(0.0, 1.0)).clamp(0.0, 0.96))
                .unwrap_or(0.5);
            progress(
                &format!(
                    "正在用模型更新临时记忆卡副本（第 {}–{} 章）…",
                    pmax0 + 1,
                    pmax1
                ),
                frac,
            );
            if let Err(e) = update_plan_temp_cards(name, &mut temp_cards, &batch_lines) {
                last_err = format!(
                    "章节计划已排到第 {} 章，但临时记忆卡副本更新失败：{}",
                    pmax1, e
                );
                act_log("小说工坊", &format!("《{}》{}", name, last_err));
                break;
            }
            // QCK-274：每批收口把人物表临时副本的年龄往前滚；失败只记日志保留旧副本，不中断续排。
            if let Some(c) = temp_cards.cast.as_mut() {
                if let Err(e) = update_plan_temp_cast(name, c, &batch_lines, pmax1) {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》人物表年龄副本更新失败（截至第{}章），保留旧副本：{}",
                            name,
                            pmax1,
                            first_n(&e, 120)
                        ),
                    );
                }
            }
        }
        if all_done {
            break;
        }
    }
    let new = novel_plan(name);
    let pmax = new["planned_max"].as_u64().unwrap_or(0);
    let total = new["total"].as_u64();
    let complete = total.map(|t| pmax >= t).unwrap_or(false);
    if complete {
        novel_plan_temp_cleanup(name);
    } else {
        let written_floor = novel_chapters(name)
            .iter()
            .filter_map(|p| novel_chapter_no(p).map(|x| x as u64))
            .max()
            .unwrap_or(0);
        let status = if stop() { "stopped" } else { "paused" };
        novel_plan_checkpoint_write(
            name,
            written_floor,
            total,
            pmax + 1,
            pmax,
            status,
            if last_err.is_empty() {
                None
            } else {
                Some(last_err.as_str())
            },
        );
    }
    if complete {
        let batch_note = if batches > 1 {
            format!("（本次自动续排 {} 批）", batches)
        } else {
            String::new()
        };
        let msg = if last_msg.is_empty() {
            format!("《{}》章节计划已排满（第 {} 章）", name, pmax)
        } else {
            format!("{}{}{}", last_msg, batch_note, "")
        };
        return (true, format!("{}{}", resumed_hint, msg));
    }
    if stop() {
        if batches > 0 {
            return (
                true,
                format!(
                    "{}已取消：本次自动续排 {} 批，当前已排到第 {} 章；再点「细化章节计划…」会从断点继续。",
                    resumed_hint, batches, pmax
                ),
            );
        }
        return (false, "已取消：章节计划没有继续续排".to_string());
    }
    if !last_err.is_empty() {
        if batches > 0 {
            return (
                true,
                format!(
                    "{}⚠ 自动续排中断：本次已续排 {} 批，当前排到第 {} 章；原因：{}\n已排部分已保存，再点「细化章节计划…」会从断点继续。\n{}",
                    resumed_hint, batches, pmax, last_err, last_msg
                ),
            );
        }
        return (
            false,
            format!("{}章节计划续排失败：{}", resumed_hint, last_err),
        );
    }
    let total_part = total
        .map(|t| format!("，全书计划 {} 章", t))
        .unwrap_or_default();
    (
        true,
        format!(
            "{}《{}》章节计划当前排到第 {} 章{}；再点「细化章节计划…」可继续。",
            resumed_hint, name, pmax, total_part
        ),
    )
}

fn extend_plan_one_batch(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    temp: Option<&PlanTempCards>,
) -> (bool, String) {
    if stop() {
        return (false, "已取消".to_string());
    }
    let d = _novel_dir(name);
    let plan = novel_plan(name);
    let chs = novel_chapters(name);
    let written_nos: Vec<u64> = chs
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as u64))
        .collect();
    let have: u64 = written_nos.iter().copied().max().unwrap_or(0);
    let pmax: u64 = plan["planned_max"].as_u64().unwrap_or(0);
    let n: u64 = have.max(pmax) + 1;
    let cur_vol = plan_volumes_struct(name)
        .into_iter()
        .find(|v| v.start <= n && n <= v.end);
    let context_floor = cur_vol.as_ref().map(|v| v.start).unwrap_or(1);
    let chunk_end = cur_vol
        .as_ref()
        .map(|v| v.end.min(n + NOVEL_PLAN_BATCH_SIZE - 1))
        .unwrap_or(n + NOVEL_PLAN_BATCH_SIZE - 1);
    let want_end = plan["total"]
        .as_u64()
        .map(|t| chunk_end.min(t))
        .unwrap_or(chunk_end);
    let batch_len = want_end.saturating_sub(n) + 1;
    if let Some(total) = plan["total"].as_u64() {
        if pmax > total {
            let dropped = novel_plan_trim_after_total(name, total);
            let now_max = novel_plan(name)["planned_max"].as_u64().unwrap_or(0);
            return (
                true,
                format!(
                    "《{}》章节计划原已超过全书总章数 {}（已清掉 {} 行超界计划），当前排到第 {} 章；没有可续排的章节，要写更多请先改总章数。",
                    name, total, dropped, now_max
                ),
            );
        }
        if n > total {
            return (
                true,
                format!(
                    "《{}》全书计划共 {} 章，章节计划已排到第 {} 章，已排满，不再往后排；要写更多请先改总章数。",
                    name, total, pmax
                ),
            );
        }
    }
    let outline_p = d.join("大纲.md");
    if !outline_p.exists() {
        let _ = _write(&outline_p, "# 大纲\n");
    }
    progress(&format!("正在排第 {} 章往后的大纲…", n), 0.2);
    let rows = novel_plan_rows(name);
    let row_line = |r: &Value| -> String { r["line"].as_str().unwrap_or("").to_string() };
    let anchor: String = rows
        .iter()
        .filter(|r| r["no"].as_u64().unwrap_or(0) >= context_floor)
        .collect::<Vec<_>>()
        .iter()
        .rev()
        .take(3)
        .rev()
        .map(|r| row_line(r))
        .collect::<Vec<_>>()
        .join("\n");
    let wrows_all: Vec<&Value> = rows
        .iter()
        .filter(|r| r["no"].as_u64().unwrap_or(0) <= have)
        .collect();
    let wrows: Vec<String> = {
        // QCK-238：已写计划行只喂最近 10 章且总长 ≤1500 字，不整段灌
        let mut acc: Vec<String> = Vec::new();
        let mut chars = 0usize;
        for r in wrows_all.iter().rev().take(10) {
            let ln = row_line(r);
            let c = ln.chars().count();
            if chars + c > 1500 && !acc.is_empty() {
                break;
            }
            chars += c;
            acc.push(ln);
        }
        acc.reverse();
        acc
    };
    let wlst: String = if wrows.is_empty() {
        "（没有）".to_string()
    } else {
        wrows.join("\n")
    };
    let full_plan_raw = _outline_cut(&_read(&outline_p), "全书计划");
    let full_plan = if full_plan_raw.is_empty() {
        "（空的）".to_string()
    } else {
        full_plan_raw
    };
    let mut last_tail = String::new();
    if have == n - 1 {
        let ch_last = novel_chapters(name);
        if let Some(last) = ch_last.last() {
            let t = _read(last);
            last_tail = last_n(t.trim(), 1200);
        }
    }
    let state_txt = match temp {
        Some(t) => t.state.clone(),
        None => _read(&d.join("人物状态.md")),
    };
    let summary_txt = match temp {
        Some(t) => t.summary.clone(),
        None => _read(&d.join("前情摘要.md")),
    };
    let plot_txt = match temp {
        Some(t) => format!("{}\n\n{}", t.plot.trim_end(), t.other.trim()),
        None => _novel_plot_card(&d, 4000),
    };
    let _state = state_txt.clone();
    let plan_str = plan["plan"].as_str().unwrap_or("").to_string();
    let cast_plan = format!("{}\n{}", plan_str, wlst);
    // QCK-274：有临时副本时年龄以副本推进值渲染，不再按正式时钟回退到出场年龄。
    let (_cast_blk, cast_blk_temp) = match temp.and_then(|t| t.cast.as_ref()) {
        Some(c) => (
            novel_cast_block_temp(
                name,
                c,
                "",
                &cast_plan,
                &_state,
                &last_n(&last_tail, 200),
                "",
            )
            .0,
            true,
        ),
        None => (
            novel_cast_block(name, "", &cast_plan, &_state, &last_n(&last_tail, 200), "").0,
            false,
        ),
    };
    // QCK-241：有卷时不再清空蓝图，改喂「本批章号命中的关键阶段原文」（老蓝图切不出才回退现状）。
    let bp_full = novel_blueprint_read(name);
    // QCK-257：先确保模型章号正则缓存（sha 一致零模型调用），切片按缓存优先。
    let _rx = ensure_blueprint_regex(name, &bp_full, progress);
    let bp_slice = blueprint_stage_slice_detail_named(name, &bp_full, n as i64, want_end as i64);
    blueprint_growth_stats_log(name, &bp_slice, n as i64, want_end as i64);
    let bp_blk = if !bp_slice.is_empty() && bp_slice.has_hard() {
        bp_slice.text.clone()
    } else if cur_vol.is_none() {
        if !bp_full.trim().is_empty() {
            act_log(
                "小说工坊",
                &format!(
                    "《{}》本批蓝图阶段无章号锚点，回退整篇蓝图注入：{}",
                    name,
                    first_n(&bp_slice.reason, 80)
                ),
            );
        }
        novel_blueprint_block(name)
    } else {
        if !bp_full.trim().is_empty() {
            act_log(
                "小说工坊",
                &format!(
                    "《{}》第 {}-{} 章没能从续写蓝图切出关键阶段原文，本批回退按卷说明排（{}）；建议给蓝图阶段补上第A-B章/时间/事件锚点",
                    name,
                    n,
                    want_end,
                    first_n(&bp_slice.reason, 80)
                ),
            );
        }
        String::new()
    };
    let prior_all: Vec<String> = {
        let mut rs: Vec<(i64, String)> = rows
            .iter()
            .filter(|r| {
                let no = r["no"].as_i64().unwrap_or(0);
                no >= context_floor as i64 && no < n as i64
            })
            .map(|r| (r["no"].as_i64().unwrap_or(0), row_line(r)))
            .collect();
        rs.sort_by_key(|x| x.0);
        rs.into_iter().map(|x| x.1).collect()
    };
    let recent_plan: Vec<String> = prior_all.clone();
    let truncated_prior = false;
    let recent_plan_txt = if recent_plan.is_empty() {
        if n > 1 {
            "（上一卷的章节计划不再重复喂；更早的既定事实看临时记忆卡副本；新排的章接在本卷/上一章之后）".to_string()
        } else {
            "（空的）".to_string()
        }
    } else if truncated_prior {
        format!(
            "（前文计划共 {} 行，这里列出最近 {} 行；更早的同样是既定事实，不能重复/倒退，原有行不许改，新排的章接在最后一行后面）\n{}",
            prior_all.len(),
            recent_plan.len(),
            recent_plan.join("\n")
        )
    } else {
        format!(
            "（前文已排章节计划，共 {} 行，全部列出；这些是既定事实，不许改、不许重复/倒退，窗口外已完成事件不得重演/再次发生，新排的章接在最后一行后面）\n{}",
            recent_plan.len(),
            recent_plan.join("\n")
        )
    };
    let intro = if pmax != 0 {
        format!(
            "《{}》已经写到第 {} 章，【章节计划】已经排到第 {} 章，现在要从第 {} 章往后接着排。\n\n",
            name, have, pmax, n
        )
    } else {
        format!(
            "《{}》已经写到第 {} 章，现在要往后排后面几章的大纲。\n\n",
            name, have
        )
    };
    let last_state = if last_tail.is_empty() {
        String::new()
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n【当前状态·必须接上】\n{}\n\n",
            have, last_tail, state_txt
        )
    };
    let state_label = if temp.is_some() {
        "人物状态（临时副本·已含前文批次计划推进）"
    } else {
        "人物状态"
    };
    let state_cards = format!(
        "【设定卡】\n{}\n\n【{}】\n{}\n\n",
        _read(&d.join("设定卡.md")),
        state_label,
        _state
    );
    let cast_blk = if _cast_blk.is_empty() {
        String::new()
    } else if cast_blk_temp {
        format!("【人物关系（只列相关·临时副本）】\n{}\n\n", _cast_blk)
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let tl_blk_plan = timeline_block(name, n as i64);
    let temp_label = if temp.is_some() {
        "（临时副本·已含前文批次计划推进）"
    } else {
        ""
    };
    let summary_blk = format!(
        "【前情摘要{}】\n{}\n\n【故事线{}】\n{}\n\n【时间线（唯一时间真源；新排章节必须接在它后面，不许倒退）】\n{}\n\n",
        temp_label,
        summary_txt,
        temp_label,
        plot_txt,
        if tl_blk_plan.trim().is_empty() {
            "（暂无时间线；按上一章结尾与人物状态自然推进）"
        } else {
            tl_blk_plan.trim()
        }
    );
    let archive_blk = novel_archive_block(name, 8);
    let vol_rule = if let Some(v) = &cur_vol {
        let vol_len = v.end.saturating_sub(v.start) + 1;
        let in_vol_from = n.saturating_sub(v.start) + 1;
        let in_vol_to = want_end.saturating_sub(v.start) + 1;
        format!(
            "【本卷固定范围（按卷固化，必须严格遵守）】第{}-{}章（共 {} 章）：{}\n【本批范围】只排第 {}-{} 章（本卷第 {}–{} 章，共 {} 章）；本卷后续章节由下一批用更新后的临时记忆卡副本继续，本批不要跳过本批范围去写后面的章、不要提前写完整卷或下一卷。\n",
            v.start,
            v.end,
            vol_len,
            v.content.trim(),
            n,
            want_end,
            in_vol_from,
            in_vol_to,
            batch_len
        )
    } else {
        String::new()
    };
    let plan_sections = format!(
        "【全书计划】（总章数、结局、分卷，不许改）\n{}\n\n{}【章节计划】\n{}\n\n",
        full_plan, vol_rule, recent_plan_txt
    );
    let written_rows_blk = if wlst == "（没有）" {
        String::new()
    } else {
        format!(
            "【已经写完的章·计划行】（作者校正过，是事实；新章不许把时间线退回到这些事之前）\n{}\n\n",
            wlst
        )
    };
    let anchor_blk = if anchor.is_empty() {
        String::new()
    } else {
        format!(
            "【接着这几行往下】（最后 {} 行原文）：\n{}\n\n",
            anchor.lines().count(),
            anchor
        )
    };
    let first_day_rule = if have > 0 && n == have + 1 {
        if novel_plan_allow_same_day(name) {
            format!(
                "【第一计划章起始时间】第{n}章是衔接已写内容的第一个计划章；作者已允许它与已写内容同一天开始，由你按剧情决定同一天或更晚。\n"
            )
        } else {
            format!(
                "【第一计划章起始时间·硬规则】第{n}章是衔接已写内容的第一个计划章：必须从已写最后一章的次日或更晚开始，不能和已写内容同一天；第{n}章事件开头要明确体现时间已推进到次日或更晚。\n"
            )
        }
    } else {
        String::new()
    };
    let total_opt = plan["total"].as_u64();
    let total_rule = if total_opt.is_none() {
        format!(
            "这本书还没有全书计划（没人定过写到第几章、怎么收尾），先补上：\n{}\n\n",
            NOVEL_PLAN_FMT.replace(
                "从下一章开始排本卷的章节计划",
                &format!(
                    "从第 {} 章开始排第 {}–{} 章（共 {} 章）",
                    n, n, want_end, batch_len
                ),
            )
        )
    } else {
        let total = total_opt.unwrap_or(0);
        let ending = plan["ending"].as_str().unwrap_or("");
        format!(
            "已有全书计划：总章数 {total}，结局是「{ending}」。\n只输出【章节计划】这一个标题和它下面的内容：从第 {n} 章开始往下排 {batch_len} 章（第 {n}–{want_end} 章），\n每章一行任务单：\n「第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜\n钩子：结尾留什么悬念」（事件 3～5 场、每场约 12～20 字、最多不超过 25 字，只写谁做了什么；内容多就概括重点，程序不会替你截断；情绪按场编号、一场一条、编号跟事件一一对应，每条写本场各人物「人物：起始情绪→结束情绪」（用→表示变化，多人用「；」隔开，不超过 100 字）。本批固定第 {n}～{want_end} 章（共 {batch_len} 章），排到第 {want_end} 章就停，不要多排少排；如果 {want_end} 等于全书总章数 {total}，最后一章那行末尾加「（结局章）」，内容要正好收回上面那个结局。\n**按卷摊开，不许一章吞一卷**：分卷说明写的是一整卷的事，要先按这几章的章数拆阶段（每章 1～2 个阶段：铺垫、试探、受阻、代价、反转、爆点、收束……），再把阶段按顺序分给这几章——一章只推进 1～2 个阶段/剧情点。\n**章级人物与事件绑定**：每章的出场人物和事件必须取自上面命中的蓝图阶段原文（涉及人物按人物表标准名与别称对齐），阶段写明的人物一个都不能漏、不许换人，阶段的事件与结果不许安到其他人物名下、不许打乱阶段顺序提前或拖后；一个阶段跨多章就按顺序摊开，不许跳过阶段，也不许只借地点不写阶段的核心事件。\n**不许超出这本书**：只用现有设定卡/人物状态里的人、地点和规则；新人物只能当次要配角且不与设定冲突；不写这几章范围之外的时间/地点；不提前写下一卷的事，不提前把结局写掉。\n卷说明给的点不够这几章用，就补过渡、阻碍、代价、支线（只能在本卷主线内补），让每章都有具体的事发生；但不许跳到下一卷，也不许把整卷的核心冲突/结局塞进一章。\n每章 3～5 场，场场写具体的人、地点和动作，不许写成概括。\n剧情必须接着【章节计划】最后几行往后排：时间、地点、人物状态都要能接上，不许和已经排过的行冲突，也不许推翻已经发生过的事；【章节计划】还是空的才用【故事线】的「下一章接点」。\n已经写到第 {have} 章：新排的第一章必须**直接接着【上一章正文结尾】**那一刻往下（时间、地点、人物处境、谁知道什么）；\n**已经发生过的事实和人物状态一律不许倒退**（按注入的连续性统一口径判：持续/恒定事实没有改变交代就按原状态延续，计划没提到某个持续事实不等于它改变或丢失），新章不能表现得像它们还没发生。\n\
**时间定位硬规则**：时间定位由你按剧情判定：每章事件开头要写清相对上一章的时间——跨天/跨周/跨年就写明过了多久（如「三天后」「半年后」「次年」），若紧接上一章同一时段就写明承接（如「同日下午」「接着上一场」），不要大量章挤在同一天却无交代；人物年龄随故事时间增长，同一人物年龄只增不减，不同人物的年龄/身份/阶段不得互换或串写。\n**连续性硬规则**：先读完上面【章节计划】的全部前文行（不只是最后几行）和【已经写完的章·计划行】；前文已经确认/完成的事实与人物状态是既定状态，后面的章节不能再写成「尚未发生/未确认/初次确认/再次确认/还在怀疑」；**本批 {batch_len} 章内部也必须前后连续**，前面章节已经确认或发生的事，后面章节不能重复当作首次；每章必须有新的推进，不能把同一件事拆成多章重复确认。\n事实优先级：上一章正文结尾 ＞ 已写章的计划行/人物状态 ＞ 故事线 ＞ 续写蓝图命中阶段原文 ＞ 分卷说明。\n蓝图命中阶段原文是本批必须落实的剧情，跟卷说明不一致时按阶段原文排；阶段原文跟已发生事实冲突时以事实为准，冲突部分不写。\n蓝图阶段映射与区间硬规则见注入的蓝图阶段块：事件只落本阶段区间，同批不得跨阶段复述前阶段事件。\n分卷说明跟前面的事实冲突时，忽略它冲突的部分，不要照着旧卷把剧情拉回去。\n【分卷】说明只是写作方向；如果它跟已经写完的章/已经排过的行对不上，一律以事实为准，不要照着旧的分卷描述把剧情拉回去。\n",
        ) + "\n"
            + crate::novel::n06::blueprint_stage::BLUEPRINT_WINDOW_DONE_RULE
            + "\n"
    };
    // QCK-276：分批续排的总规则末尾注入章节计划版连续性口径（与 PLAN_PLAUSIBILITY 同一提示词，只注入一次）。
    let total_rule = format!(
        "{}{}\n{}\n",
        total_rule, first_day_rule, CONTINUITY_RULES_PLAN
    );
    // QCK-241：阶段切不出或覆盖不全时，把原因与定位要求注入（仍保留按内容顺序分配的口子）。
    let total_rule = if bp_slice.is_empty() || !bp_slice.covered {
        format!(
            "{}【阶段定位提示】{}；本批每章的事件都要能对应到一条蓝图阶段（阶段可标第A-B章/时间/事件锚点），都没标时按阶段内容顺序合理分配，不得跳过阶段、不得凭空换个走向。\n",
            total_rule,
            if bp_slice.reason.is_empty() {
                "蓝图关键阶段没标出可定位的章号区间".to_string()
            } else {
                bp_slice.reason.clone()
            }
        )
    } else {
        total_rule
    };
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "plan_extend",
        &[
            ("intro", intro),
            ("last_state", last_state),
            ("state_cards", state_cards),
            ("cast", cast_blk),
            ("summary", summary_blk),
            ("blueprint", bp_blk),
            ("archive", archive_blk),
            ("plan_sections", plan_sections),
            ("written_rows", written_rows_blk),
            ("anchor", anchor_blk),
            ("total_rule", total_rule),
            // CHG-024：实力变化规划产出要求（有已定义维度才注入，无→空）。
            ("power_plan", crate::novel::power_plan_rule(name)),
        ],
    );
    let prompt = format!(
        "{}{}{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        format!("人物现实常识硬规则：{}\n\n", PLAN_PLAUSIBILITY_RULE),
        // QCK-328：续排/细化入口注入状态与活动物理常识规则。
        format!("状态与活动物理常识硬规则：{}\n\n", PLAN_STATE_COMPAT_RULE),
        prompt
    );
    if stop() {
        return (false, "已取消".to_string());
    }
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.7) {
        Ok(r) => r,
        Err(e) => return (false, format!("模型调用失败：{}", e)),
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "模型没吐出正文（finish={}），大纲没排出来。再点一次试试",
                r.finish
            ),
        );
    }
    let out = r.text.trim().to_string();
    if r.finish == "length" {
        return (
            false,
            format!("排到 {} token 被截断了，大纲没改。稍后再试一次", r.tokens),
        );
    }
    let pm = find_section_between(&out, "【全书计划】", "【章节计划】");
    let cm = out
        .find("【章节计划】")
        .map(|i| out[i + "【章节计划】".len()..].to_string());
    let chapters: String = match cm {
        Some(c) => c.trim().to_string(),
        None => {
            // re.sub(r"^【全书计划】.*?(?=^第|\Z)", "", out, flags=re.S | re.M).strip()
            let lines: Vec<&str> = out.split('\n').collect();
            let mut kept: Vec<&str> = Vec::new();
            let mut i = 0usize;
            let mut found = false;
            while i < lines.len() {
                if !found && lines[i].starts_with("【全书计划】") {
                    found = true;
                    i += 1;
                    while i < lines.len() && !lines[i].starts_with('第') {
                        i += 1;
                    }
                    continue;
                }
                kept.push(lines[i]);
                i += 1;
            }
            kept.join("\n").trim().to_string()
        }
    };
    let mut cl = novel_plan_clean(pm.as_deref().unwrap_or(""), &chapters, n - 1);
    let total_hint = cl["total"].as_u64().or(plan["total"].as_u64());
    let base_end = cur_vol
        .as_ref()
        .map(|v| v.end.min(n + NOVEL_PLAN_BATCH_SIZE - 1))
        .unwrap_or(n + NOVEL_PLAN_BATCH_SIZE - 1);
    let want_end = total_hint.map(|t| base_end.min(t)).unwrap_or(base_end);
    let want: Vec<u64> = (n..=want_end).collect();
    let batch_len = want_end.saturating_sub(n) + 1;
    {
        let mut seen: HashSet<u64> = HashSet::new();
        if let Some(arr) = cl["lines"].as_array_mut() {
            arr.retain(|v| {
                let Some(no) = lead_num(v.as_str().unwrap_or("")) else {
                    return false;
                };
                if no < n || no > want_end {
                    return false;
                }
                if let Some(total) = total_hint {
                    if no > total {
                        return false;
                    }
                }
                seen.insert(no)
            });
        }
    }
    let lines_empty = cl["lines"].as_array().map(|a| a.is_empty()).unwrap_or(true);
    if lines_empty {
        return (
            false,
            format!(
                "模型没按「第N章 …」的格式排，大纲没改。返回的是：{}",
                first_n(&out, 120)
            ),
        );
    }
    let mut got_nos: HashSet<u64> = HashSet::new();
    for ln in cl["lines"].as_array().unwrap() {
        if let Some(no) = lead_num(ln.as_str().unwrap_or("")) {
            got_nos.insert(no);
        }
    }
    let miss: Vec<u64> = want
        .iter()
        .copied()
        .filter(|x| !got_nos.contains(x))
        .collect();
    if !miss.is_empty() {
        if stop() {
            return (false, "已取消".to_string());
        }
        progress(
            &format!(
                "还缺第 {} 章，正在补问…",
                miss.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            0.7,
        );
        let cur_lines: Vec<String> = cl["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        let last_gen = cur_lines[cur_lines.len().saturating_sub(3)..].join("\n");
        let mut q2 = format!(
            "{}继续排《{}》第 {} 章往后的大纲。已经排好的行：\n{}\n\n",
            // QCK-285 REQ-005：单章顶补是独立提示词组装点，注入本书硬性要求。
            novel_requirements_block(name),
            name,
            n,
            last_gen
        );
        if !last_tail.is_empty() {
            q2.push_str(&format!(
                "第 {} 章正文结尾（事实，必须接上）：\n{}\n\n",
                have,
                last_n(&last_tail, 800)
            ));
        }
        q2.push_str(&format!(
            "现在只补这些章：{}。每章一行任务单：\
「第N章 章名｜事件：1.谁做了什么 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…」\
（3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开））；接着上一行的时间/地点/人物状态，不许倒退（按注入的连续性统一口径判：持续/恒定事实无改变交代默认延续，\
计划没提到某个持续事实不等于它改变或丢失；具体时刻佩戴/持有等可变属性按场景常理自然变化），\
不许和已排行冲突，不许超出这本书。只输出这几章的行，不要解释。",
            miss.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("、")
        ));
        // QCK-276：单章补排是独立提示词，末尾补注入章节计划版连续性口径。
        q2.push_str(&format!("\n{CONTINUITY_RULES_PLAN}"));
        if let Ok(r2) = chat_semantic_auto(&q2, SYS_PROMPT, MAX_OUT, 0.5) {
            let tx2 = if !r2.think_only && r2.finish != "length" {
                r2.text.trim().to_string()
            } else {
                String::new()
            };
            let cl2 = novel_plan_clean("", &tx2, n - 1);
            let mut all = cur_lines;
            if let Some(arr) = cl2["lines"].as_array() {
                for ln in arr {
                    let s = ln.as_str().unwrap_or("");
                    if let Some(no) = lead_num(s) {
                        if miss.contains(&no) {
                            all.push(s.to_string());
                        }
                    }
                }
            }
            cl["lines"] = json!(all);
        }
        let mut arr: Vec<(u64, String)> = cl["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| {
                let s = v.as_str().unwrap_or("");
                lead_num(s).map(|no| (no, s.to_string()))
            })
            .collect();
        arr.sort_by_key(|x| x.0);
        let mut seen: HashSet<u64> = HashSet::new();
        let mut u5: Vec<String> = Vec::new();
        for (no, s) in arr {
            if no >= n && no <= want_end && seen.insert(no) {
                u5.push(s);
            }
        }
        cl["lines"] = json!(u5);
        let got2: HashSet<u64> = cl["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| lead_num(v.as_str().unwrap_or("")))
            .collect();
        let still_miss: Vec<u64> = want.iter().copied().filter(|x| !got2.contains(x)).collect();
        if !still_miss.is_empty() {
            return (
                false,
                format!(
                    "补问后仍缺第 {} 章的计划行，本批未写入",
                    still_miss
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                ),
            );
        }
    }
    if let Some(arr) = cl["lines"].as_array() {
        let mut batch_lines: Vec<String> = arr
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        let batch_old = batch_lines.clone();
        let prior_ctx = format!(
            "【临时人物状态】\n{}\n\n【临时前情摘要】\n{}\n\n【临时故事线】\n{}\n\n【前文计划】\n{}\n{}",
            state_txt,
            summary_txt,
            plot_txt,
            recent_plan.join("\n"),
            wlst
        );
        match audit_plan_continuity(name, &prior_ctx, &mut batch_lines) {
            Ok(changed) if changed > 0 => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 连续性核查 改写{}行",
                        name, n, want_end, changed
                    ),
                );
                let (applied, dropped) = apply_audit_lines_checked(
                    &batch_old,
                    &mut batch_lines,
                    n,
                    want_end,
                    have,
                    total_hint,
                );
                if applied > 0 {
                    cl["lines"] = json!(batch_lines);
                }
                let note = audit_drop_note(&dropped);
                if !note.is_empty() {
                    act_log(
                        "小说工坊",
                        &format!("《{}》章节计划连续性修正部分未采纳：{}", name, note),
                    );
                }
                progress(
                    &format!(
                        "本批计划连续性自查：采纳 {} 行改写{}",
                        applied,
                        if note.is_empty() {
                            String::new()
                        } else {
                            format!("，{}", note)
                        }
                    ),
                    0.78,
                );
            }
            Ok(changed) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 连续性核查 改写{}行",
                        name, n, want_end, changed
                    ),
                );
            }
            Err(e) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》章节计划连续性审查未生效，保留原批：{}",
                        name,
                        first_n(&e, 120)
                    ),
                );
            }
        }
    }
    let bp_txt = novel_blueprint_read(name);
    if !bp_txt.trim().is_empty() {
        if let Some(arr) = cl["lines"].as_array() {
            let mut bl: Vec<String> = arr
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect();
            let bl_old = bl.clone();
            // QCK-257：校验改喂整篇蓝图，本批章号只作窗口提示（原先用切片，核查会跟着生成一起瞎）。
            match audit_plan_against_blueprint(
                name,
                bp_full.trim(),
                n as i64,
                want_end as i64,
                &mut bl,
            ) {
                Ok(n_bp) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》第{}-{}章 对照蓝图核查 改写{}行",
                            name, n, want_end, n_bp
                        ),
                    );
                    let (applied, dropped) =
                        apply_audit_lines_checked(&bl_old, &mut bl, n, want_end, have, total_hint);
                    if applied > 0 {
                        cl["lines"] = json!(bl);
                        progress(
                            &format!("本批计划对照蓝图阶段自查：采纳 {} 行改写", applied),
                            0.79,
                        );
                    }
                    let note = audit_drop_note(&dropped);
                    if !note.is_empty() {
                        act_log(
                            "小说工坊",
                            &format!("《{}》章节计划对照蓝图的修正部分未采纳：{}", name, note),
                        );
                    }
                }
                Err(e) => {
                    return (
                        false,
                        format!("本批计划对照续写蓝图/必须遵守要求校验失败：{}", e),
                    );
                }
            }
        }
    }
    if let Some(v) = &cur_vol {
        if let Some(arr) = cl["lines"].as_array() {
            let mut vl: Vec<String> = arr
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect();
            let is_last = plan["total"].as_u64().map(|t| v.end >= t).unwrap_or(false);
            let all_vols_desc = plan_volumes_struct(name)
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    format!(
                        "第{}卷（第{}-{}章）：{}",
                        i + 1,
                        x.start,
                        x.end,
                        x.content.trim()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let vdesc = format!(
                "【作者全卷划分（硬约束：各卷事件只在对应卷出现）】\n{}\n【本卷：第{}-{}章】{}　本卷不是最后一卷：本卷不能提前写后续卷或全书结局\n【本卷蓝图分段内容/要求】\n{}",
                all_vols_desc,
                v.start,
                v.end,
                if is_last {
                    "本卷是最后一卷：最后一章必须收束全书结局"
                } else {
                    ""
                },
                v.content.trim()
            );
            let vl_old = vl.clone();
            match audit_plan_volume_scope(name, &vdesc, &mut vl) {
                Ok(0) => {
                    act_log(
                        "小说工坊",
                        &format!("《{}》第{}-{}章 分卷范围核查 改写0行", name, n, want_end),
                    );
                }
                Ok(fixed_n) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》第{}-{}章 分卷范围核查 改写{}行",
                            name, n, want_end, fixed_n
                        ),
                    );
                    let (applied, dropped) =
                        apply_audit_lines_checked(&vl_old, &mut vl, n, want_end, have, total_hint);
                    if applied > 0 {
                        cl["lines"] = json!(vl);
                    }
                    let note = audit_drop_note(&dropped);
                    if !note.is_empty() {
                        act_log(
                            "小说工坊",
                            &format!("《{}》本卷范围修正部分未采纳：{}", name, note),
                        );
                    }
                    progress(
                        &format!("本卷范围自查：采纳 {} 章错位/提前事件修正", applied),
                        0.80,
                    );
                    let _ = fixed_n;
                }
                Err(e) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》章节计划分卷范围审查未生效，保留原批：{}",
                            name,
                            first_n(&e, 120)
                        ),
                    );
                }
            }
        }
    }
    if let Some(arr) = cl["lines"].as_array() {
        let mut bl: Vec<String> = arr
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        // QCK-274：校对事实块同样优先吃人物表临时副本（年龄已推进值），两道校对共用这份 facts。
        let (cast_facts, cast_facts_label) = match temp.and_then(|t| t.cast.as_ref()) {
            Some(c) => {
                let label = match c.get("plan_as_of_no").and_then(Value::as_u64) {
                    Some(a) if a > 0 => {
                        format!("【人物与关系事实（临时副本·年龄已推进到第{a}章）】")
                    }
                    _ => "【人物与关系事实（临时副本·年龄已推进）】".to_string(),
                };
                (
                    novel_cast_block_temp(name, c, "", &bl.join("\n"), &state_txt, "", "").0,
                    label,
                )
            }
            None => (
                novel_cast_block(name, "", &bl.join("\n"), &state_txt, "", "").0,
                "【人物与关系事实】".to_string(),
            ),
        };
        let facts = format!(
            "{}\n{}\n\n【续写蓝图（时间跨度/人物成长与年龄事实）】\n{}\n\n【时间线】\n{}\n\n【人物状态（临时副本）】\n{}\n\n【前情摘要（临时副本）】\n{}",
            cast_facts_label,
            cast_facts.trim(),
            first_n(bp_txt.trim(), 6000),
            first_n(tl_blk_plan.trim(), 3000),
            state_txt.trim(),
            summary_txt.trim()
        );
        let bl_old = bl.clone();
        match audit_plan_plausibility(name, &facts, &mut bl) {
            Ok(changed) if changed > 0 => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 现实常识核查 改写{}行",
                        name, n, want_end, changed
                    ),
                );
                let (applied, dropped) =
                    apply_audit_lines_checked(&bl_old, &mut bl, n, want_end, have, total_hint);
                if applied > 0 {
                    cl["lines"] = json!(bl);
                }
                let note = audit_drop_note(&dropped);
                if !note.is_empty() {
                    act_log(
                        "小说工坊",
                        &format!("《{}》现实常识修正部分未采纳：{}", name, note),
                    );
                }
                let _ = changed;
                progress(
                    &format!("本批计划现实常识自查：采纳 {} 行改写", applied),
                    0.82,
                );
            }
            Ok(changed) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 现实常识核查 改写{}行",
                        name, n, want_end, changed
                    ),
                );
            }
            Err(e) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》章节计划现实常识审查未生效，保留原批：{}",
                        name,
                        first_n(&e, 120)
                    ),
                );
            }
        }
        // 时间跳跃必须同步推进年龄：续排批次收口也跑一遍时间线/年龄审计。
        let mut bl2: Vec<String> = cl["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|v| v.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default();
        if !bl2.is_empty() {
            let before2 = bl2.clone();
            match audit_plan_chronology(name, &facts, &mut bl2) {
                Ok(ch) if ch > 0 && bl2.len() == before2.len() => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》第{}-{}章 时间线年龄核查 改写{}行",
                            name, n, want_end, ch
                        ),
                    );
                    let (applied, dropped) = apply_audit_lines_checked(
                        &before2, &mut bl2, n, want_end, have, total_hint,
                    );
                    let _ = ch;
                    if applied > 0 {
                        cl["lines"] = json!(bl2);
                    }
                    let note = audit_drop_note(&dropped);
                    if !note.is_empty() {
                        act_log(
                            "小说工坊",
                            &format!("《{}》时间线/年龄修正部分未采纳：{}", name, note),
                        );
                    }
                    progress(
                        &format!("本批计划时间线/年龄自查：采纳 {} 章改写", applied),
                        0.84,
                    );
                }
                Err(e) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》章节计划时间线/年龄审查未生效，保留原批：{}",
                            name,
                            first_n(&e, 120)
                        ),
                    );
                }
                Ok(ch) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》第{}-{}章 时间线年龄核查 改写{}行",
                            name, n, want_end, ch
                        ),
                    );
                }
            }
        }
    }
    // QCK-241：章级绑定覆盖率守卫——只警告、只提示模型复核，不自动重写整批；置于所有审计之后。
    let mut bind_note = String::new();
    if !bp_slice.is_empty() {
        let guard_lines: Vec<String> = cl["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|v| v.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default();
        let warns = blueprint_binding_guard(name, &bp_slice.text, &guard_lines);
        for w in &warns {
            act_log(
                "小说工坊",
                &format!("《{}》章节计划蓝图绑定复核：{}", name, w),
            );
        }
        if !warns.is_empty() {
            bind_note = format!("\n⚠ {}", first_n(&warns.join("；"), 160));
            progress(
                &format!("蓝图阶段人物绑定偏低：{}", first_n(&warns.join("；"), 80)),
                0.86,
            );
        }
    }
    if stop() {
        return (false, "已取消".to_string());
    }
    let mut fb = String::new();
    if cl["total"].is_null() && plan["total"].is_null() {
        let t = n - 1 + 30;
        cl["total"] = json!(t);
        let blk_old = cl["block"].as_str().unwrap_or("").to_string();
        cl["block"] = json!(format!("总章数：{}\n{}", t, blk_old));
        fb = format!(
            "\n模型没给出总章数，先按 {} 章排；想改就编辑 大纲.md 里那一行",
            t
        );
    }
    fb.push_str(&bind_note);
    let effective_total = cl["total"].as_u64().or(total_opt);
    let block_str = cl["block"].as_str().unwrap_or("").to_string();
    let extra_lines: Vec<String> = cl["lines"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let plan_block = if block_str.trim().is_empty() {
        None
    } else {
        Some(block_str.as_str())
    };
    if let Err(e) = novel_plan_tool(
        name,
        &json!({
            "op": "append_plan_chunk",
            "plan_block": plan_block,
            "lines": extra_lines,
            "start_no": n,
            "end_no": want_end,
            "floor_no": have,
            "total": effective_total
        }),
    ) {
        return (false, e);
    }
    let new = novel_plan(name);
    act_log(
        "小说工坊",
        &format!(
            "《{}》续排大纲：接到第 {} 章（总章数 {}）",
            name,
            new["planned_max"].as_u64().unwrap_or(0),
            new["total"]
                .as_u64()
                .map(|x| x.to_string())
                .unwrap_or_else(|| "未定".to_string())
        ),
    );
    let new_plan_txt = new["plan"].as_str().unwrap_or("").to_string();
    let sus = novel_plan_audit(name, Some(new_plan_txt.as_str()));
    let planned_max = new["planned_max"].as_u64().unwrap_or(0);
    let total_part = new["total"]
        .as_u64()
        .map(|t| format!("，全书计划 {} 章", t))
        .unwrap_or_default();
    let ending = new["ending"].as_str().unwrap_or("");
    let ending_show = if ending.is_empty() {
        "（还没定，点「排大纲」补上）"
    } else {
        ending
    };
    let sus_part = if sus.is_empty() {
        String::new()
    } else {
        format!(
            "\n⚠ 这几行计划对应的章已经有正文了，可章名在这本书的正文/素材里找不到出处，多半是编的，别照它写：{}",
            sus.join("；")
        )
    };
    let msg = format!(
        "《{}》大纲已排到第 {} 章{}\n结局：{}{}{}{}",
        name,
        planned_max,
        total_part,
        ending_show,
        fb,
        sus_part,
        novel_plan_gap_warn(name, Some(new_plan_txt.as_str()))
    );
    (true, msg)
}

#[cfg(test)]
mod tests {
    #[test]
    fn 续排已有全书计划分支接时间定位与窗口外事实规则() {
        let src = include_str!("novel_extend_outline.rs");
        assert!(
            src.contains("时间定位由你按剧情判定"),
            "续排 total_rule 缺时间定位硬规则"
        );
        assert!(
            src.contains("crate::novel::n06::blueprint_stage::BLUEPRINT_WINDOW_DONE_RULE"),
            "续排 total_rule 没接窗口外已完成事实规则"
        );
        assert!(
            src.contains("窗口外已完成事件不得重演/再次发生"),
            "既定事实抬头缺窗口外不得重演注记"
        );
    }
}
