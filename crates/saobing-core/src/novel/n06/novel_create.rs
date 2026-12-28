//! n06::novel_create
use super::*;

// ---------------------------------------------------------------- 6836

/// 旧版 `novel_create`：新建一本书（设定卡／人物状态／大纲／故事线／其他）。
pub fn novel_create(
    name: &str,
    genre: &str,
    idea: &str,
    plan_total: Option<u64>,
    requirements: &str,
    progress: &mut dyn FnMut(&str, f64),
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let name = name.trim().replace('/', "／");
    if name.is_empty() {
        return (false, "书名不能为空".to_string());
    }
    let d = _novel_dir(&name);
    if d.exists() {
        return (
            false,
            format!("《{}》已经存在，换个书名，或直接续写它", name),
        );
    }
    let _ = std::fs::create_dir_all(d.join("章节"));
    if !requirements.trim().is_empty() {
        let _ = novel_requirements_save(&name, requirements);
    }
    let _ = _novel_save_meta(
        &name,
        &json!({
            "name": name,
            "genre": genre,
            "idea": idea,
            "model": cur_model(),
            "port": cur_port(),
            "created": now_ts(),
            "history": []
        }),
    );
    progress("正在生成设定卡 / 人物 / 大纲…", 0.1);
    let names_blk = names_block(None, 2, 1500, None, None);
    let genre_show = if genre.is_empty() { "不限" } else { genre };
    let idea_show = if idea.is_empty() {
        "由你自由发挥"
    } else {
        idea
    };
    let mut prompt = String::new();
    prompt.push_str("为一部新的中文网络小说做开书准备。\n");
    prompt.push_str(&format!(
        "书名：《{}》\n类型：{}\n作者的一句话构想（可能很简略；明确写到的必须落实，没写到的由你结合类型补全）：{}\n\n",
        name, genre_show, idea_show
    ));
    if let Some(t) = plan_total {
        let big = t > 0 && t as usize > NOVEL_BIG_BOOK_CHAPS;
        prompt.push_str(&format!(
            "作者计划总章数：{} 章（第 {} 章完结）。续写蓝图里的建议总章数必须写 {}，结局必须落在第 {} 章；{}。\n\n",
            t, t, t, t,
            if big {
                "这是大书：关键阶段/分卷按每卷约 50～100 章拆分，并标清每卷起止章与阶段/预计章序"
            } else {
                "这是小书：关键阶段按总章数紧凑安排，标清阶段/预计章序"
            }
        ));
    }
    prompt.push_str(&novel_requirements_block(&name));
    prompt.push_str(&names_blk);
    prompt.push_str(
        "严格按下面五个小标题输出，标题各占一行，不要输出别的内容：\n
【设定卡】\n世界观、时代背景、力量/社会规则、主要场景、叙事视角与文风、\
三条主线伏笔、绝对不能写崩的硬性设定（各 1～3 行，总共不超过 800 字）\n
【人物状态】\n每人一块，格式：\n## 姓名\n- 性别：…\n- 年龄：…（初始年龄，写清是第1章时）\n- 身份：…\n- 位置：…\n
- 状态：[进行中] 初始设定事实（初始设定）\n- 目标：…\n- 关系：…\n
给 4～6 个人物。姓名只能从上面【人名池】里挑，或者照它的用字风格自己再变一个，\
不许用林凡、苏晴、张伟这类顺手名；有血缘关系的必须同姓，夫妻不同姓。\
每个角色的性别和年龄必须写清楚；作者构想没写时由你按类型、辈分和人物关系合理设定（年龄可写约数或范围），不要留空。\n
【故事线】\n只写下面两节，标题各占一行：\n
主线：一句话讲清楚这本书到底在追什么。\n
已发生：还没写正文，这一节就写「（暂无）」。\n
【其他】\n只写下一章接点一节：\n
下一章接点：第一章怎么开头——什么场景、什么时间、谁先出场、第一个动作是什么。\
这一节要具体，别写「引入主角」这种空话。\n
设定卡里的三条主线伏笔留在设定卡；打算在前 10 章埋的钩子写进章节计划对应章的「钩子」栏，不要单列线索。\n",
    );
    prompt.push_str(NOVEL_BLUEPRINT_NEW_FMT);
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.8) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&d);
            return (false, format!("模型调用失败：{}", e));
        }
    };
    if r.think_only {
        let _ = std::fs::remove_dir_all(&d);
        return (
            false,
            "模型把输出预算全用在思考上，没写出正文。请把构想写短一点或重试".to_string(),
        );
    }
    if r.text.is_empty() {
        let _ = std::fs::remove_dir_all(&d);
        return (false, format!("模型返回空内容（finish={}）", r.finish));
    }
    if r.finish == "length" {
        let _ = std::fs::remove_dir_all(&d);
        return (
            false,
            format!(
                "生成到 {} token 被截断了（finish=length），半成品已删掉。重试一次，或把「一句话构想」写短一点",
                r.tokens
            ),
        );
    }
    let sec = sections(
        &r.text,
        &["设定卡", "人物状态", "故事线", "其他", "续写蓝图"],
    );
    let get = |k: &str| -> String { sec.get(k).cloned().unwrap_or_default() };
    let state_raw = get("人物状态");
    let state_src = if state_raw.is_empty() {
        "（待补充）".to_string()
    } else {
        state_raw
    };
    let _status = novel_state_fmt(&state_src);
    let mut _story = get("故事线");
    let mut _other = get("其他");
    let _hook = plot_section(&_other, "下一章接点");
    let main_part = plot_section(&_story, "主线");
    let main_show = if main_part.is_empty() {
        "（还没定）".to_string()
    } else {
        main_part
    };
    let hap_part = plot_section(&_story, "已发生");
    let hap_show = if hap_part.is_empty() {
        "（暂无）".to_string()
    } else {
        hap_part
    };
    _story = format!("主线：{}\n已发生：\n{}\n", main_show, hap_show);
    let hook_show = if _hook.is_empty() {
        "（还没写）".to_string()
    } else {
        _hook
    };
    let other_part = plot_section(&_other, "其他");
    let other_show = if other_part.is_empty() {
        "（没有）".to_string()
    } else {
        other_part
    };
    _other = format!("下一章接点：{}\n其他：\n{}", hook_show, other_show);
    let set_card = get("设定卡");
    let cards: [(&str, &str, &str); 4] = [
        ("设定卡", "设定卡.md", set_card.as_str()),
        ("人物状态", "人物状态.md", _status.as_str()),
        ("故事线", "故事线.md", _story.as_str()),
        ("其他", "其他.md", _other.as_str()),
    ];
    for (key, fn_, val) in cards {
        let v = if val.is_empty() {
            "（待补充）"
        } else {
            val
        };
        let _ = _write(&d.join(fn_), &format!("# {}\n\n{}\n", key, v));
    }
    let _ = _write(
        &d.join("前情摘要.md"),
        "# 前情摘要\n\n（还没开始写正文。写完第一章后这里会自动出现剧情摘要。）\n",
    );
    let bp_raw = get("续写蓝图");
    let bp_draft = if bp_raw.trim().is_empty() {
        format!(
            "时间跨度：按作者构想和类型由模型规划（写清从开书到结局经过多久）。\n结局走向：按作者构想和类型由模型规划。\n重要人物成长：\n- 主要人物：起点→成长/关键转折（婚姻/子女/师承/关键遭遇）→最终结果（按类型补全）。\n关键阶段：\n1. 按类型和构想规划关键阶段、地点、人物、遭遇与结果。\n建议总章数：由你按类型和构想定。\n说明：作者构想：{}",
            idea
        )
    } else {
        bp_raw
    };
    // 先对照作者规划修事件归属与漏写错配，最后用人物事实表兜底性别/年龄/身份/生理相容性。
    progress("正在对照作者规划检查续写蓝图…", 0.42);
    let bp_draft = audit_blueprint_against_plan(&name, &bp_draft, idea);
    let roster = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n【故事线】\n{}",
        set_card, _status, _story
    );
    progress("正在按人物事实校对续写蓝图…", 0.435);
    let bp_draft = audit_blueprint_characters(&name, &bp_draft, &roster);
    progress("正在确认续写蓝图…", 0.45);
    let Some(final_bp0) = blueprint_after_confirm(&bp_draft, idea, blueprint_cb) else {
        let _ = std::fs::remove_dir_all(&d);
        return (false, "已取消：续写蓝图没确认".to_string());
    };
    let final_bp = match plan_total {
        Some(t) if t > 0 => blueprint_with_total(&final_bp0, t),
        _ => final_bp0,
    };
    let (_, bmsg) = novel_blueprint_save(&name, &final_bp);
    let plan_msg = match generate_plan_from_blueprint(&name, &final_bp, 0, plan_total, progress) {
        Ok(s) => s,
        Err(e) => {
            let _ = novel_outline_write(
                &name,
                "# 大纲\n\n【全书计划】\n总章数：\n结局：\n分卷：\n\n（续写计划没排出来，稍后点「细化章节计划…」重试）\n",
            );
            format!("⚠ 续写计划没排出来：{}", e)
        }
    };
    let miss: Vec<&str> = ["设定卡", "人物状态", "故事线"]
        .iter()
        .copied()
        .filter(|k| sec.get(*k).map(|v| v.trim().is_empty()).unwrap_or(true))
        .collect();
    if !miss.is_empty() {
        let _ = _write(
            &d.join("开书备注.md"),
            &format!(
                "# 开书备注\n\n这几张卡没生成出来：{}\n点「只更新记忆」或重开一次书可以补上。\n",
                miss.join("、")
            ),
        );
    }
    let _ = _novel_save_meta(
        &name,
        &json!({
            "name": name,
            "genre": genre,
            "idea": idea,
            "model": cur_model(),
            "port": cur_port(),
            "created": now_ts(),
            "history": []
        }),
    );
    // QCK-331 修正单：开书收尾——探测工坊人物表是否已落盘（现状开书不建表＝常态静默跳过，
    // 探测只做一次文件存在性判断，不为新书建表）。表已存在（老书名重开等）才 guarded 容错跑
    // 一轮叙事角色推理（材料自然走正文/蓝图退化路径），失败只进活动日志、不阻断开书。
    if cur_port() != 0 {
        if let Some((cstore, canchor)) = novel_cast_store_local(&name) {
            if crate::cast::cast_file(&cstore, &canchor).is_file() {
                let mut cprog = |_: &str, _: f64| {};
                let (_ok, cmsg) = guarded_cast_step("推理叙事角色（开书）", || {
                    crate::cast::novel_cast_infer_roles(
                        &novel_root(),
                        &cstore,
                        &name,
                        cur_port(),
                        &cur_model(),
                        crate::cast::RoleInferMode::Both,
                        &mut cprog,
                    )
                });
                if !cmsg.is_empty() {
                    act_log("小说工坊", &format!("《{name}》开书：叙事角色推理——{cmsg}"));
                }
            }
        }
    }
    progress(&format!("《{}》开书完成", name), 1.0);
    let miss_part = if miss.is_empty() {
        String::new()
    } else {
        format!("；缺 {}，见目录里的 开书备注.md", miss.join("、"))
    };
    (
        true,
        format!(
            "《{}》已建好：设定卡 / 人物状态 / 续写蓝图 / 大纲 / 故事线 都在 {}（用了 {} token，{:.0} 秒）{}；{}；{}",
            name,
            d.display(),
            r.tokens,
            r.secs,
            miss_part,
            bmsg,
            plan_msg
        ),
    )
}
