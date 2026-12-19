//! n06::novel_extend_outline
use super::*;

// ---------------------------------------------------------------- 6674

/// 旧版 `novel_extend_outline`：续排大纲，往后再接 10 章计划。
pub fn novel_extend_outline(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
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
        .skip(rows.len().saturating_sub(3))
        .map(row_line)
        .collect::<Vec<_>>()
        .join("\n");
    let wrows_all: Vec<&Value> = rows
        .iter()
        .filter(|r| r["no"].as_u64().unwrap_or(0) <= have)
        .collect();
    let wrows: Vec<String> = wrows_all
        .iter()
        .skip(wrows_all.len().saturating_sub(10))
        .map(|r| row_line(r))
        .collect();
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
    let _state = _read(&d.join("人物状态.md"));
    let plan_str = plan["plan"].as_str().unwrap_or("").to_string();
    let cast_plan = format!("{}\n{}", plan_str, wlst);
    let _cast_blk = novel_cast_block(name, "", &cast_plan, &_state, &last_n(&last_tail, 200), "").0;
    let bp_blk = novel_blueprint_block(name);
    let recent_plan: Vec<String> = {
        let mut rs: Vec<(i64, String)> = rows
            .iter()
            .filter(|r| r["no"].as_i64().unwrap_or(0) < n as i64)
            .map(|r| (r["no"].as_i64().unwrap_or(0), row_line(r)))
            .collect();
        rs.sort_by_key(|x| x.0);
        let skip = rs.len().saturating_sub(30);
        rs.into_iter().skip(skip).map(|x| x.1).collect()
    };
    let recent_plan_txt = if recent_plan.is_empty() {
        "（空的）".to_string()
    } else {
        format!(
            "（只列最近 {} 行，之前的计划已归档；原有行不许改，新排的章接在最后一行后面）\n{}",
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
            have,
            last_tail,
            _read(&d.join("人物状态.md"))
        )
    };
    let state_cards = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n",
        _read(&d.join("设定卡.md")),
        _state
    );
    let cast_blk = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let tl_blk_plan = timeline_block(name, n as i64);
    let summary_blk = format!(
        "【前情摘要】\n{}\n\n【故事线】\n{}\n\n【时间线（唯一时间真源；新排章节必须接在它后面，不许倒退）】\n{}\n\n",
        _read(&d.join("前情摘要.md")),
        _novel_plot_card(&d, 4000),
        if tl_blk_plan.trim().is_empty() {
            "（暂无时间线；按上一章结尾与人物状态自然推进）"
        } else {
            tl_blk_plan.trim()
        }
    );
    let archive_blk = novel_archive_block(name, 8);
    let plan_sections = format!(
        "【全书计划】（总章数、结局、分卷，不许改）\n{}\n\n【章节计划】\n{}\n\n",
        full_plan, recent_plan_txt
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
    let total_opt = plan["total"].as_u64();
    let total_rule = if total_opt.is_none() {
        format!(
            "这本书还没有全书计划（没人定过写到第几章、怎么收尾），先补上：\n{}\n\n",
            NOVEL_PLAN_FMT.replace(
                "从下一章开始往下排 10 章",
                &format!("从第 {} 章开始往下排 10 章", n),
            )
        )
    } else {
        let total = total_opt.unwrap_or(0);
        let ending = plan["ending"].as_str().unwrap_or("");
        format!(
            "已有全书计划：总章数 {}，结局是「{}」。\n只输出【章节计划】这一个标题和它下面的内容：从第 {} 章开始往下排 10 章，\n每章一行任务单：\n「第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜\n钩子：结尾留什么悬念」（事件 3～5 场、每场不超过 20 字，只写谁做了什么；情绪按场编号、一场一条、编号跟事件一一对应，每条写本场各人物「人物：起始情绪→结束情绪」（用→表示变化，多人用「；」隔开，不超过 100 字）。离总章数不足 10 章就只排到第 {} 章，最后一章那行末尾加「（结局章）」，内容要正好收回上面那个结局。\n**按卷摊开，不许一章吞一卷**：分卷说明写的是一整卷（10 章甚至更多）的事，要先按这几章的章数拆阶段（每章 1～2 个，比如 10 章就拆 10～20 个：铺垫、试探、受阻、代价、反转、爆点、收束……），再把阶段按顺序分给这几章——一章只推进 1～2 个阶段/剧情点。\n**不许超出这本书**：只用现有设定卡/人物状态里的人、地点和规则；新人物只能当次要配角且不与设定冲突；不写这几章范围之外的时间/地点；不提前写下一卷的事，不提前把结局写掉。\n卷说明给的点不够这几章用，就补过渡、阻碍、代价、支线（只能在本卷主线内补），让每章都有具体的事发生；但不许跳到下一卷，也不许把整卷的核心冲突/结局塞进一章。\n每章 3～5 场，场场写具体的人、地点和动作，不许写成概括。\n剧情必须接着【章节计划】最后几行往后排：时间、地点、人物状态都要能接上，不许和已经排过的行冲突，也不许推翻已经发生过的事；【章节计划】还是空的才用【故事线】的「下一章接点」。\n已经写到第 {} 章：新排的第一章必须**直接接着【上一章正文结尾】**那一刻往下（时间、地点、人物处境、谁知道什么）；\n**已经发生过的事实和人物状态一律不许倒退**，新章不能表现得像它们还没发生。\n事实优先级：上一章正文结尾 ＞ 已写章的计划行/人物状态 ＞ 故事线 ＞ 分卷说明。\n分卷说明跟前面的事实冲突时，忽略它冲突的部分，不要照着旧卷把剧情拉回去。\n【分卷】说明只是写作方向；如果它跟已经写完的章/已经排过的行对不上，一律以事实为准，不要照着旧的分卷描述把剧情拉回去。\n",
            total, ending, n, total, have
        )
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
        ],
    );
    let prompt = format!(
        "{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        prompt
    );
    let r = match chat_opt_auto(
        &prompt,
        SYS_PROMPT,
        MAX_OUT.min(3072 + THINK_TOKENS),
        0.7,
        Some(true),
        None,
        None,
        None,
    ) {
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
    {
        let mut seen: HashSet<u64> = HashSet::new();
        if let Some(arr) = cl["lines"].as_array_mut() {
            arr.retain(|v| {
                let Some(no) = lead_num(v.as_str().unwrap_or("")) else {
                    return false;
                };
                if no < n {
                    return false;
                }
                if let Some(total) = total_opt {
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
    let want_end = total_opt.unwrap_or(n + 9);
    let want: Vec<u64> = (n..=want_end).take(10).collect();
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
            "继续排《{}》第 {} 章往后的大纲。已经排好的行：\n{}\n\n",
            name, n, last_gen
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
（3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开））；接着上一行的时间/地点/人物状态，不许倒退，\
不许和已排行冲突，不许超出这本书。只输出这几章的行，不要解释。",
            miss.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("、")
        ));
        if let Ok(r2) = chat_auto(&q2, SYS_PROMPT, 3072, 0.5) {
            let tx2 = if !r2.think_only {
                r2.text.trim().to_string()
            } else {
                String::new()
            };
            let cl2 = novel_plan_clean("", &tx2, n - 1);
            let mut add: Vec<String> = Vec::new();
            if let Some(arr) = cl2["lines"].as_array() {
                for ln in arr {
                    let s = ln.as_str().unwrap_or("");
                    if let Some(no) = lead_num(s) {
                        if miss.contains(&no) {
                            add.push(s.to_string());
                        }
                    }
                }
            }
            let mut all = cur_lines;
            all.extend(add);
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
            if seen.insert(no) {
                u5.push(s);
            }
        }
        cl["lines"] = json!(u5);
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
    let block_str = cl["block"].as_str().unwrap_or("").to_string();
    let extra_lines: Vec<String> = cl["lines"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let extra_str = extra_lines.join("\n");
    let plan_block = if block_str.is_empty() {
        None
    } else {
        Some(block_str.as_str())
    };
    let extra = if extra_str.is_empty() {
        None
    } else {
        Some(extra_str.as_str())
    };
    novel_outline_set(name, plan_block, extra);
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
