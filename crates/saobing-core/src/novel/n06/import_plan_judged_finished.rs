//! n06::import_plan_judged_finished
use super::*;

// ---------------------------------------------------------------- 7077

/// 导入时模型对原书是否已完结的判断（续写计划文本里第一行「已完结：是」）。
pub fn _import_plan_judged_finished(plan_txt: &str) -> bool {
    Regex::new(r"(?m)^\s*(?:已)?完结[:：]\s*是")
        .unwrap()
        .is_match(plan_txt)
}

/// 旧版 `_novel_import_memory`：导入的书让模型反推四张卡；续写时先生成可编辑的续写蓝图，
/// 作者确认后按蓝图生成全书计划+章节计划。
pub fn _novel_import_memory(
    name: &str,
    parts: &[(String, String)],
    progress: &mut dyn FnMut(&str, f64),
    material: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let prompt = _novel_memory_prompt(name, parts, material, cont, author_idea);
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.4) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("模型调用失败，没生成记忆（finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "{}，没生成记忆（finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let sec = sections(
        &r.text,
        &[
            "设定卡",
            "人物状态",
            "前情摘要",
            "故事线",
            "续写蓝图",
            "续写计划",
        ],
    );
    let mut got: Vec<String> = Vec::new();
    for (key, fn_) in [
        ("设定卡", "设定卡.md"),
        ("人物状态", "人物状态.md"),
        ("前情摘要", "前情摘要.md"),
        ("故事线", "故事线.md"),
    ] {
        if let Some(val) = sec.get(key) {
            if !val.is_empty() {
                let body = if key == "人物状态" {
                    novel_state_fmt(val)
                } else {
                    val.clone()
                };
                let _ = _write(
                    &_novel_dir(name).join(fn_),
                    &format!("# {}\n\n{}\n", key, body),
                );
                got.push(format!("{} {} 字", key, ch_len(&body)));
            }
        }
    }
    if got.is_empty() {
        return (
            false,
            format!(
                "模型没按小标题输出，一张卡都没解析出来（finish={}）",
                r.finish
            ),
        );
    }
    let blueprint_raw = sec
        .get("续写蓝图")
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    let plan_txt = sec
        .get("续写计划")
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    if cont && !blueprint_raw.is_empty() {
        if _import_plan_judged_finished(&blueprint_raw) {
            let tmpl = "总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，没有规划后续。若要接着写，请按上面格式手动补全书计划，再去「章节计划」子标签补章节计划。）";
            novel_outline_set(name, Some(tmpl), None);
            got.push("AI 判断原书已完结，未规划后续".to_string());
        } else {
            // 重读任务没有确认回调时，已有蓝图优先保留；首次导入/新书走作者确认。
            let existing = novel_blueprint_read(name);
            let state_txt = sec.get("人物状态").cloned().unwrap_or_default();
            let draft = if blueprint_cb.is_none() && !existing.is_empty() {
                // 保留分支：已有蓝图按作者已确认的安排处理，只按人物事实做最后一道相容性校对，不再对照作者规划改写。
                let cast_blk = novel_cast_block(name, "", &existing, "", "", "").0;
                let roster = format!(
                    "{}\n\n【人物状态卡】\n{}",
                    cast_blk.trim(),
                    state_txt.trim()
                );
                audit_blueprint_characters(name, &existing, &roster)
            } else {
                // 先对照作者规划修事件归属与漏写错配，最后用人物事实表兜底性别/年龄/身份/生理相容性。
                progress("正在对照作者规划检查续写蓝图…", 0.22);
                let bp0 = audit_blueprint_against_plan(name, &blueprint_raw, author_idea);
                let cast_blk = novel_cast_block(name, "", &blueprint_raw, "", "", "").0;
                let roster = format!(
                    "{}\n\n【人物状态卡】\n{}",
                    cast_blk.trim(),
                    state_txt.trim()
                );
                audit_blueprint_characters(name, &bp0, &roster)
            };
            progress("正在等待作者确认续写蓝图…", 0.25);
            let Some(final_bp) = blueprint_after_confirm(&draft, author_idea, blueprint_cb) else {
                return (false, "已取消：续写蓝图没确认".to_string());
            };
            let (_, bmsg) = novel_blueprint_save(name, &final_bp);
            got.push(bmsg);
            match generate_plan_from_blueprint(name, &final_bp, parts.len() as u64, None, progress)
            {
                Ok(s) => got.push(s),
                Err(e) => {
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》续写计划首次按蓝图生成失败，自动改用分批续排重试：{}",
                            name, e
                        ),
                    );
                    progress("首次按蓝图排计划失败，正在自动改用分批续排补齐…", 0.42);
                    let (ok2, msg2) = novel_extend_outline_stop(name, progress, &|| false);
                    if ok2 {
                        act_log(
                            "小说工坊",
                            &format!("《{}》续写计划分批续排补齐成功：{}", name, msg2),
                        );
                        got.push(format!(
                            "续写计划首次生成未成功（{}），已自动改用分批续排补齐：{}",
                            e, msg2
                        ));
                    } else {
                        act_log(
                            "小说工坊",
                            &format!("《{}》续写计划自动续排未完成：{}；重试：{}", name, e, msg2),
                        );
                        got.push(format!(
                            "续写计划没排出来：{}（分批续排重试也失败：{}）",
                            e, msg2
                        ));
                    }
                }
            }
        }
    } else if cont && !plan_txt.is_empty() {
        // 兼容旧模型只交【续写计划】的输出：走旧解析，不丢计划。
        if _import_plan_judged_finished(&plan_txt) {
            let tmpl = "总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，没有规划后续。若要接着写，请按上面格式手动补全书计划，再去「章节计划」子标签补章节计划。）";
            novel_outline_set(name, Some(tmpl), None);
            got.push("AI 判断原书已完结，未规划后续".to_string());
        } else {
            let pm_str: String = match plan_txt
                .find("总章数：")
                .or_else(|| plan_txt.find("总章数:"))
            {
                Some(i) => {
                    let rest = &plan_txt[i..];
                    let tail_re = Regex::new(r"\ns*【章节计划】").unwrap();
                    match tail_re.find(rest) {
                        Some(m) => rest[..m.start()].to_string(),
                        None => rest.to_string(),
                    }
                }
                None => String::new(),
            };
            let cm_str: String = match plan_txt.find("【章节计划】") {
                Some(i) => {
                    let rest = &plan_txt[i + "【章节计划】".len()..];
                    rest.trim_start().to_string()
                }
                None => String::new(),
            };
            let mut cl = novel_plan_clean(&pm_str, &cm_str, parts.len() as u64);
            if cl["total"].is_null() {
                let t = parts.len() as u64 + 30;
                cl["total"] = json!(t);
                let blk_old = cl["block"].as_str().unwrap_or("").to_string();
                cl["block"] = json!(format!("总章数：{}\n{}", t, blk_old));
            }
            let cl_lines: Vec<String> = cl["lines"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|v| v.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let cl_block = cl["block"].as_str().unwrap_or("").to_string();
            if !cl_lines.is_empty() || !cl_block.is_empty() {
                let extra = cl_lines.join("\n");
                let pb = if cl_block.is_empty() {
                    None
                } else {
                    Some(cl_block.as_str())
                };
                let ec = if extra.is_empty() {
                    None
                } else {
                    Some(extra.as_str())
                };
                novel_outline_set(name, pb, ec);
                let new = novel_plan(name);
                got.push(format!(
                    "续写计划（总章数 {}，排到第 {} 章）",
                    new["total"].as_u64().unwrap_or(0),
                    new["planned_max"].as_u64().unwrap_or(0)
                ));
            }
        }
    }
    if !cont {
        let tmpl = "总章数：\n结局：\n分卷：\n\n（导入时选了不续写：想要续写就按上面格式把全书计划补全；再到「章节计划」子标签点「写计划全文…」或「插一行」补章节计划，之后可用「按原话拆」「补任务单」让模型整理。）";
        novel_outline_set(name, Some(tmpl), None);
        got.push("不续写：大纲模板已写入（总章数/结局/分卷待补）".to_string());
    }
    (true, got.join("；"))
}
