//! n17::novel_append_chapter
use super::*;

// ---------------------------------------------------------------- 14358 novel_append_chapter

/// 旧版 `novel_append_chapter`：第二步：只让模型写新段落，接在 base 后面由程序拼。
/// 返回 (成功?, 新段落, 报告)。
#[allow(clippy::too_many_arguments)]
pub fn novel_append_chapter(
    name: &str,
    path: &Path,
    note: &str,
    words: u64,
    base: &str,
    progress: &mut dyn FnMut(&str, f64),
    hint: &str,
) -> (bool, String, String) {
    let tail_all = ch_len(base) <= 9000;
    let ctx_blk: String = if tail_all {
        base.to_string()
    } else {
        tail_chars(base, 3000)
    };
    let c = novel_context(name);
    let chap_no = chapter_no_of(path);
    // 这一章的计划也递给模型。以前只有验收环节读它，模型自己不知道要写什么，
    // 结果"照着要求写→被计划判没做到→重问一遍"，白跑一趟（2026-10-29 他发现的方向）。
    let phint = novel_plan_hint(name, chap_no, None);
    // 续写共用同一张分镜表（他 12-04 批的四处共用）。续写这条路本来就不注场景账，
    // 所以这里只在有表时加块——没有分镜时一个字都不多注，行为跟从前一样。
    let sb_no = chap_no;
    let sb = novel_storyboard(name, sb_no, words as i64, false, "");
    let sb_task = novel_plan_task_of(name, sb_no, None);
    let sb_events: Vec<String> = sb_task
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let sb_moods: Vec<String> = sb_task
        .as_ref()
        .and_then(|t| t.get("moods"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let sb_hook: String = sb_task
        .as_ref()
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (sb_blk, _sb_info) = novel_storyboard_block(&sb, &sb_events, &sb_moods, &sb_hook);
    // 前情时间线（他 12-04 批的）。续写这条路没有【上一章全文】块（它续的就是这一章自己），
    // 时间线放在【这一章已有的正文】前面——讲的是这一章之前的章时间怎么走的。
    let tl_blk = novel_timeline_block(name, sb_no, 10);
    let (skill_blk, _skill_info) = novel_skill_block(name, true);
    let mut prompt = String::new();
    prompt.push_str(&skill_blk);
    prompt.push_str(&format!(
        "下面是《{}》第 {} 章已有的正文。作者的要求写在后面，\
你要**只写新增的部分**：程序会把你交回来的这段接在原文后面，\
原文一个字都不经过你的手。\n\n",
        name, chap_no
    ));
    prompt.push_str(&format!("【作者的要求】\n{}\n\n", note.trim()));
    prompt.push_str(&novel_requirements_block(name));
    prompt.push_str(&phint);
    prompt.push_str(&sb_blk);
    prompt.push_str(&format!(
        "【人物当前状态】\n{}\n\n",
        c["人物状态"].as_str().unwrap_or("")
    ));
    let plot_clean = plot_no_hook(&plot_no_leads(&plot_no_other(
        c["故事线"].as_str().unwrap_or(""),
    )));
    prompt.push_str(&format!(
        "【故事线】\n{}\n\n",
        if plot_clean.is_empty() {
            "（没有）"
        } else {
            plot_clean.as_str()
        }
    ));
    prompt.push_str(&tl_blk);
    prompt.push_str(&format!(
        "【这一章已有的正文】{}\n{}\n\n",
        if tail_all {
            format!("（全文，{} 字）", nws(base))
        } else {
            "（末尾 3000 字）".to_string()
        },
        ctx_blk
    ));
    prompt.push_str("写作规则：\n");
    prompt.push_str(
        "1. 直接从新的一段落开始写：不要重复上面已经写过的句子，不要写「第N章」标题，\
不要写任何说明、字数统计或道歉。\n",
    );
    prompt.push_str(
        "2. 前文可能断在半句上或没收尾：第一句要接住它（那半句就顺着补完），\
时间、地点、人物动作全部连得上。\n",
    );
    prompt.push_str("3. 只准顺着已有情节往下写，不许改掉已经发生的事，不许另起新支线。\n");
    prompt.push_str(&format!(
        "4. 写 {} 个汉字左右，封顶 {} 字（含标点），到顶就收尾\
（这是硬指标，少于 {} 字算没完成）。\n",
        words,
        (words as f64 * WORDS_SLACK) as u64,
        (words as f64 * 0.7) as u64
    ));
    prompt.push_str("5. 结尾留一个钩子，最后一句要能接下一章。\n");
    prompt.push_str(
        "6. 人物姓名、称呼、性格跟【人物当前状态】一致；不要用「一个字一个省略号」那种写法。\n",
    );
    prompt.push_str("只用简体中文。");
    prompt.push_str(hint);
    let mut budget_tok = (budget(words) + 256)
        .min(MAX_OUT)
        .min(token_cap(words, false));
    let mut r = match chat_prose_auto(&prompt, SYS_PROMPT, budget_tok, 0.85, None) {
        Ok(c) => c,
        Err(e) => return (false, String::new(), e),
    };
    if r.finish == "length" && budget_tok + 1024 <= MAX_OUT {
        progress(
            &format!("续写到 {} token 撞了上限，加大预算重试一次…", budget_tok),
            0.55,
        );
        let b2 = (budget_tok + 1024).min(token_cap(words, false));
        let r2 = match chat_prose_auto(&prompt, SYS_PROMPT, b2, 0.85, None) {
            Ok(c) => c,
            Err(e) => return (false, String::new(), e),
        };
        if !r2.text.trim().is_empty() && !r2.think_only {
            let keep_secs = r.secs;
            r = r2;
            r.secs = keep_secs;
            budget_tok += 1024;
        }
    }
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            String::new(),
            format!(
                "模型在续写这一步没交出正文（finish={}，{}），原文一个字没动。",
                r.finish,
                if r.think_only {
                    "预算全花在思考上"
                } else {
                    "正文空"
                }
            ),
        );
    }
    let mut cont = fix_title(r.text.trim());
    let re_chap = Regex::new(r"^第\s*\d+\s*章[^\n]*\n+").unwrap();
    cont = re_chap.replacen(&cont, 1, "").trim().to_string();
    let trunc = r.finish == "length";
    if trunc {
        let re_end = Regex::new(r"[。！？\n]").unwrap();
        if let Some(m) = re_end.find_iter(&cont).last() {
            let end = m.end();
            cont = cont[..end].trim_end().to_string();
        } else {
            cont = String::new();
        }
    }
    let (cont2, cutn) = cut_loop(&cont, SELF_GRAM);
    cont = cont2;
    let (cont3, dropped) = novel_dedupe_against(&cont, base);
    cont = cont3;
    let got = nws(&cont) as u64;
    let rep = format!(
        "新写 {} 字{}{}{}，用时 {:.0} 秒",
        got,
        if trunc {
            "（补写那一轮撞了 token 上限，断句退到最近的句末）"
        } else {
            ""
        },
        if cutn > 0 {
            format!("，砍掉原地复读 {} 字", cutn)
        } else {
            String::new()
        },
        if dropped > 0 {
            format!("，丢掉 {} 字是抄前文的", dropped)
        } else {
            String::new()
        },
        r.secs
    );
    if got < (words as f64 * 0.5) as u64 {
        return (
            false,
            String::new(),
            format!(
                "模型只新写了 {} 字，离你要的 {} 字差太多（{}）。\
原文一个字没动，把要求里要补的场面点名写出来再试一次。",
                got, words, rep
            ),
        );
    }
    (true, cont, rep)
}
