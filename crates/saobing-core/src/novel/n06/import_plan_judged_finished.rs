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
/// QCK-297：`cards_only=true` 写完四张卡即返回，蓝图/计划原文随返回上交调用方（分段导入停卡核对）；
/// `cards_only=false` 写卡后直接续跑 `novel_memory_plan_tail`，行为与旧版一致。
/// 返回 (ok, msg, bp_raw, plan_raw)。
pub fn _novel_import_memory(
    name: &str,
    parts: &[(String, String)],
    progress: &mut dyn FnMut(&str, f64),
    material: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    cards_only: bool,
) -> (bool, String, String, String) {
    let prompt = _novel_memory_prompt(name, parts, material, cont, author_idea);
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.4) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("模型调用失败，没生成记忆（finish=出错：{}）", e),
                String::new(),
                String::new(),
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
            String::new(),
            String::new(),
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
            String::new(),
            String::new(),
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
    if cards_only {
        // QCK-297 缺陷B：卡落盘即停——蓝图/计划原文交调用方存断点，▶ 续跑再补 tail。
        return (true, got.join("；"), blueprint_raw, plan_txt);
    }
    let (tok, tmsgs) = novel_memory_plan_tail(
        name,
        parts.len(),
        &blueprint_raw,
        &plan_txt,
        cont,
        author_idea,
        blueprint_cb,
        progress,
    );
    if !tok {
        return (false, tmsgs.join("；"), blueprint_raw, plan_txt);
    }
    got.extend(tmsgs);
    (true, got.join("；"), blueprint_raw, plan_txt)
}

/// 盘上记忆卡正文现读（去掉 `# 标题` 头）；文件不在返回空串。
fn novel_card_body_from_disk(name: &str, key: &str) -> String {
    let raw = _read(&_novel_dir(name).join(format!("{}.md", key)));
    match raw.strip_prefix(&format!("# {}\n\n", key)) {
        Some(b) => b.to_string(),
        None => raw,
    }
}

/// QCK-336：记忆段尾巴拆两截——本函数＝前半「蓝图确认」（两道校对＋作者确认弹层＋落盘）。
/// 校对/确认逻辑与拆分前逐字一致：已有蓝图优先保留分支（无回调时）只按人物事实兜底相容性；
/// 否则先对照作者规划修事件归属再兜底人物事实。取消＝返回 (false, ["已取消：续写蓝图没确认"])，
/// 调用方断点原样保留下次 ▶ 重试。蓝图判定已完结/不续写/空蓝图时本截无事可做直接 (true, [])，
/// 排计划截由 `novel_memory_plan_build` 处理。返回 (ok, 报告消息行)。
pub fn novel_memory_blueprint_confirm(
    name: &str,
    bp_raw: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, Vec<String>) {
    let blueprint_raw = bp_raw.trim().to_string();
    let mut got: Vec<String> = Vec::new();
    if cont && !blueprint_raw.is_empty() && !_import_plan_judged_finished(&blueprint_raw) {
        // 重读任务没有确认回调时，已有蓝图优先保留；首次导入/新书走作者确认。
        let existing = novel_blueprint_read(name);
        // QCK-297：人物状态以盘上卡现读（暂停期改卡即生效），不再依赖本次模型输出。
        let state_txt = novel_card_body_from_disk(name, "人物状态");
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
            return (false, vec!["已取消：续写蓝图没确认".to_string()]);
        };
        let (_, bmsg) = novel_blueprint_save(name, &final_bp);
        got.push(bmsg);
    }
    (true, got)
}

/// QCK-336：记忆段尾巴后半「排计划」——按已确认蓝图生成章节计划（失败自动分批续排兜底）→
/// 旧版【续写计划】兼容→不续写大纲模板。蓝图确认产物以盘上 续写蓝图.md 为凭
/// （`novel_memory_blueprint_confirm` 落盘即确认）；盘上没有时兜底用断点原文 bp_raw。
/// 返回 (ok, 报告消息行)。
pub fn novel_memory_plan_build(
    name: &str,
    parts_len: usize,
    bp_raw: &str,
    plan_raw: &str,
    cont: bool,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, Vec<String>) {
    let blueprint_raw = bp_raw.trim().to_string();
    let plan_txt = plan_raw.trim().to_string();
    let mut got: Vec<String> = Vec::new();
    if cont && !blueprint_raw.is_empty() {
        if _import_plan_judged_finished(&blueprint_raw) {
            let tmpl = "总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，没有规划后续。若要接着写，请按上面格式手动补全书计划，再去「章节计划」子标签补章节计划。）";
            novel_outline_set(name, Some(tmpl), None);
            got.push("AI 判断原书已完结，未规划后续".to_string());
        } else {
            // QCK-336：确认段已把定稿落盘——盘上现读为准（暂停期手改蓝图同样生效），盘上没有兜底断点原文。
            let disk_bp = novel_blueprint_read(name);
            let final_bp = if disk_bp.trim().is_empty() {
                blueprint_raw.clone()
            } else {
                disk_bp
            };
            match generate_plan_from_blueprint(name, &final_bp, parts_len as u64, None, progress) {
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
            let mut cl = novel_plan_clean(&pm_str, &cm_str, parts_len as u64);
            if cl["total"].is_null() {
                let t = parts_len as u64 + 30;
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
        let tmpl = "总章数：\n结局：\n分卷：\n\n（导入时没勾续写开关：这趟只整理了已有章节，没生成续写蓝图和全书计划，之后要续写随时能补，不影响续写能力。\n自己排：按上面格式把全书计划补全，再到「章节计划」子标签点「写计划全文…」或「插一行」补章节计划，之后可用「按原话拆」「补任务单」让模型整理。\n想让模型来排：点「续写蓝图…」生成蓝图并确认，或点「全书计划…」「细化章节计划…」。）";
        novel_outline_set(name, Some(tmpl), None);
        got.push("不续写：大纲模板已写入（总章数/结局/分卷待补）".to_string());
    }
    (true, got)
}

/// QCK-336：拆分后原尾巴保留为薄壳——按序调蓝图确认与排计划两入口，行为与拆分前一致
/// （正常路径仍由 `_novel_import_memory` cards_only=false 写卡后直接调用）。
/// 取消语义保持：确认取消 → (false, 消息)，排计划不跑。
pub fn novel_memory_plan_tail(
    name: &str,
    parts_len: usize,
    bp_raw: &str,
    plan_raw: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, Vec<String>) {
    let (ok, mut got) =
        novel_memory_blueprint_confirm(name, bp_raw, cont, author_idea, blueprint_cb, progress);
    if !ok {
        return (false, got);
    }
    let (ok2, msgs2) = novel_memory_plan_build(name, parts_len, bp_raw, plan_raw, cont, progress);
    got.extend(msgs2);
    (ok2, got)
}

#[cfg(test)]
mod cont_switch_tests {
    use super::*;
    use std::io::{Read, Write};

    fn tmp_root(tag: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!(
            "sb-qck284-{}-{:?}-{}",
            std::process::id(),
            std::thread::current().id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(r.join("小说")).unwrap();
        std::fs::create_dir_all(r.join("文笔库")).unwrap();
        r
    }

    fn env_at(root: &Path, port: u16) {
        crate::novel::set_env(crate::novel::Env {
            home: root.to_path_buf(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
    }

    /// 只回同一段话的假 llama-server：既答 /v1/chat/completions 也答服务信息查询。
    fn fake_server(reply: String) -> u16 {
        let payload =
            json!({"choices": [{"message": {"content": reply}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                        let need: usize = head
                            .lines()
                            .find_map(|x| x.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        if buf.len() >= p + 4 + need {
                            break;
                        }
                    }
                }
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        port
    }

    /// 四张卡齐、末尾带「已完结：是」蓝图段的模型回复（全脱敏占位内容）。
    fn cards_reply() -> String {
        "【设定卡】\n地点：测试城\n规则：事件A\n\n【人物状态】\n## 人物甲\n- 性别：女\n- 年龄：约20岁\n- 身份：测试员\n- 目标：查清事件A\n\n【前情摘要】\n人物甲在测试城遇上人物乙，发生了事件A。\n\n【故事线】\n1. 起：事件A\n2. 收：事件A 收尾\n\n【续写蓝图】\n已完结：是\n"
            .to_string()
    }

    fn parts_one() -> Vec<(String, String)> {
        vec![(
            "第1章·事件A".to_string(),
            "人物甲在测试城遇上人物乙，发生了事件A。".to_string(),
        )]
    }

    #[test]
    fn cont_switch_off_prompt_has_four_sections_without_blueprint() {
        let parts = parts_one();
        let off = _novel_memory_prompt("测试书甲", &parts, "", false, "");
        assert!(
            off.contains("严格按下面 4 个小标题输出"),
            "不勾时应当只要四个小标题"
        );
        assert!(!off.contains("【续写蓝图】"), "不勾时不注入蓝图格式段");
        assert!(!off.contains("【原书现状】"), "不勾时不注入续写现状段");
        assert!(off.contains("只反推已有长期记忆"), "不勾时开头句改成只反推");
        let on = _novel_memory_prompt("测试书甲", &parts, "", true, "");
        assert!(
            on.contains("严格按下面 5 个小标题输出"),
            "勾上时要五个小标题"
        );
        assert!(on.contains("【续写蓝图】"), "勾上时注入蓝图格式段");
        assert!(on.contains("【原书现状】"), "勾上时注入续写现状段");
    }

    #[test]
    fn cont_switch_off_import_memory_keeps_cards_and_writes_pending_outline() {
        let root = tmp_root("mem-off");
        let port = fake_server(cards_reply());
        env_at(&root, port);
        let name = "测试书甲";
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        let mut prog = |_: &str, _: f64| {};
        let (ok, msg, _, _) = _novel_import_memory(
            name,
            &parts_one(),
            &mut prog,
            "",
            false,
            "人物甲之后去外地",
            None,
            false,
        );
        assert!(ok, "{msg}");
        assert!(msg.contains("不续写：大纲模板已写入"), "{msg}");
        let d = root.join("小说").join(name);
        for f in ["设定卡.md", "人物状态.md", "前情摘要.md", "故事线.md"] {
            let t = std::fs::read_to_string(d.join(f)).unwrap_or_default();
            assert!(t.contains("#"), "{f} 应当照常落盘：{t}");
        }
        let outline = std::fs::read_to_string(d.join("大纲.md")).unwrap_or_default();
        assert!(
            outline.contains("没勾续写开关"),
            "大纲应是待补模板：{outline}"
        );
        assert!(
            outline.contains("总章数：\n结局：\n分卷："),
            "三行结构要保留：{outline}"
        );
        for btn in ["续写蓝图…", "全书计划…", "细化章节计划…"] {
            assert!(outline.contains(btn), "引导要指向真实按钮 {btn}：{outline}");
        }
        assert!(
            novel_blueprint_read(name).trim().is_empty(),
            "不勾续写开关不许落蓝图"
        );
        let meta = std::fs::read_to_string(d.join("novel.json")).unwrap_or_default();
        assert!(!meta.contains("cont"), "不得写入书级续写标志位：{meta}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn cont_switch_on_import_memory_runs_blueprint_branch() {
        let root = tmp_root("mem-on");
        let port = fake_server(cards_reply());
        env_at(&root, port);
        let name = "测试书乙";
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        let mut prog = |_: &str, _: f64| {};
        let (ok, msg, _, _) =
            _novel_import_memory(name, &parts_one(), &mut prog, "", true, "", None, false);
        assert!(ok, "{msg}");
        assert!(msg.contains("AI 判断原书已完结"), "{msg}");
        let outline = std::fs::read_to_string(root.join("小说").join(name).join("大纲.md"))
            .unwrap_or_default();
        assert!(
            outline.contains("AI 判断原书已经完结"),
            "勾上时应走蓝图判定分支：{outline}"
        );
        assert!(!outline.contains("没勾续写开关"), "勾上时不该写待补模板");
        std::fs::remove_dir_all(&root).ok();
    }

    /// QCK-297：cards_only=true 写完四卡即停——蓝图/计划原文上交，尾巴（大纲/蓝图）一步不跑。
    #[test]
    fn cards_only_writes_cards_and_hands_blueprint_back_untouched() {
        let root = tmp_root("mem-cards-only");
        let port = fake_server(cards_reply());
        env_at(&root, port);
        let name = "测试书丙";
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        let mut prog = |_: &str, _: f64| {};
        let (ok, msg, bp, plan) =
            _novel_import_memory(name, &parts_one(), &mut prog, "", true, "", None, true);
        assert!(ok, "{msg}");
        assert!(bp.contains("已完结：是"), "蓝图原文应上交调用方：{bp}");
        assert!(plan.is_empty(), "本回复没有续写计划段：{plan}");
        let d = root.join("小说").join(name);
        for f in ["设定卡.md", "人物状态.md", "前情摘要.md", "故事线.md"] {
            let t = std::fs::read_to_string(d.join(f)).unwrap_or_default();
            assert!(t.contains("#"), "{f} 应当照常落盘：{t}");
        }
        assert!(
            !d.join("大纲.md").exists(),
            "停卡轮不许跑尾巴写大纲：{}",
            std::fs::read_to_string(d.join("大纲.md")).unwrap_or_default()
        );
        assert!(
            std::fs::read_to_string(d.join("续写蓝图.md"))
                .unwrap_or_default()
                .is_empty(),
            "停卡轮不许落蓝图"
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
