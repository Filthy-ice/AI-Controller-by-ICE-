//! n06::plan_audit
//! 章节计划分批续排后的模型连续性复核：审查重复确认/状态倒退/同批重复事件。
use super::*;

/// 让模型对照前文计划和已发生事实审查本批章节行，只改写有问题的行。
/// 返回改写行数；模型无问题返回 0。模型输出不合格时返回 Err，调用方保留原批。
pub fn audit_plan_continuity(
    name: &str,
    prior_context: &str,
    batch_lines: &mut Vec<String>,
) -> Result<usize, String> {
    if batch_lines.is_empty() {
        return Ok(0);
    }
    let prior = tail_chars(prior_context.trim(), 16000);
    let batch = batch_lines.join("\n");
    let base = format!(
        "你是《{}》的章节计划连续性校对员。请只审查下面【本批章节计划】是否与【前文计划/已发生事实】冲突或重复，并只改写有问题的章节行。\n\
规则：\n\
1. 前文已经确认、完成或发生的事实与人物状态是既定状态：本批后面的章节一律不能再把它们写成“尚未发生/未确认/初次确认/再次确认/还在怀疑/还不知道”；已经确认的状态只能写后续推进，不能再重复确认。\n\
2. 人物关系、身份、地点、时间、认知和状态不能倒退；同批内部前面章节已经发生的事件，后续章节也不能重复当作首次发生。\n\
3. 每章必须有新推进，不能把同一件事拆成多章重复确认；如果有疑点必须明确是疑点，不能推翻已经确认的事实。\n\
4. 不能改章号，不能改本批之外的章节。只输出需要改写的完整行，格式照原：第N章 章名｜事件：…｜情绪：…｜钩子：…；没有问题只输出「无」。不要解释、不要正文。\n\n\
【前文计划/已发生事实】\n{}\n\n【本批章节计划】\n{}",
        name,
        if prior.is_empty() {
            "（没有前文计划）"
        } else {
            &prior
        },
        batch
    );
    let known: HashMap<u64, String> = batch_lines
        .iter()
        .filter_map(|l| lead_num(l.trim()).map(|n| (n, l.trim().to_string())))
        .collect();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出需要改写的章节行，或输出「无」。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "审查输出被截断（finish=length）".to_string();
            continue;
        }
        let txt = r.text.trim();
        if txt == "无" || txt.starts_with("无\n") || txt.starts_with("无。") {
            return Ok(0);
        }
        let mut fixes: HashMap<u64, String> = HashMap::new();
        for raw in txt.lines() {
            let ln = raw.trim().trim_start_matches(['-', '*', '·', '、', ' ']);
            let Some(no) = lead_num(ln) else { continue };
            if known.contains_key(&no)
                && (ln.contains('｜') || ln.contains('|'))
                && ln.contains('章')
            {
                fixes.insert(no, ln.to_string());
            }
        }
        if fixes.is_empty() {
            last_err = "没有返回可解析的章节计划修正行".to_string();
            continue;
        }
        let mut changed = 0usize;
        for line in batch_lines.iter_mut() {
            if let Some(no) = lead_num(line.trim()) {
                if let Some(fix) = fixes.get(&no) {
                    if line.trim() != fix.trim() {
                        *line = fix.clone();
                        changed += 1;
                    }
                }
            }
        }
        return Ok(changed);
    }
    Err(format!(
        "章节计划连续性审查失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}

/// 让模型按现实常识和人物档案审查本批章节行：年龄/性别/身份/亲属关系/生命周期阶段
/// 必须与事件相容；只改写不合常识或状态阶段错位的行。
pub fn audit_plan_plausibility(
    name: &str,
    facts: &str,
    batch_lines: &mut Vec<String>,
) -> Result<usize, String> {
    if batch_lines.is_empty() || facts.trim().is_empty() {
        return Ok(0);
    }
    let batch = batch_lines.join("\n");
    let base = format!(
        "你是《{}》的章节计划现实常识与人物阶段校对员。请对照【人物与关系事实】【人物状态/前情】审查【本批章节计划】，只改写不符合现实常识、人物年龄/性别/身份/关系或生命阶段的行。\n\
规则：\n\
1. 每个人的年龄、性别、身份、亲属关系、身体/生命阶段必须与事实表一致；年龄和阶段只能随时间向前，不能倒退，不能把成年人写成未成年人或把已有事实改写回早期阶段；\n\
2. 事件、行为、身体/生理过程、疾病、能力、物品、社会关系必须符合现实世界常识（或设定中明确的规则）；人物不能做出与其年龄、性别、身份、关系或已知经历不相容的事；\n\
3. 不得把甲的身份/年龄/经历写到乙名下，不得把两个角色合并；不得用与事实表冲突的人物属性推动剧情；\n\
4. 保留作者蓝图/必须遵守要求和章节号、原格式；只改写有问题的完整章节行；没有问题只输出「无」。不要解释、不要正文。\n\n\
【人物与关系事实】\n{}\n\n【本批章节计划】\n{}",
        name,
        tail_chars(facts.trim(), 18000),
        batch
    );
    let known: HashMap<u64, String> = batch_lines
        .iter()
        .filter_map(|l| lead_num(l.trim()).map(|n| (n, l.trim().to_string())))
        .collect();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出需要改写的章节行，或输出「无」。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "审查输出被截断（finish=length）".to_string();
            continue;
        }
        let txt = r.text.trim();
        if txt == "无" || txt.starts_with("无\n") || txt.starts_with("无。") {
            return Ok(0);
        }
        let mut fixes: HashMap<u64, String> = HashMap::new();
        for raw in txt.lines() {
            let ln = raw.trim().trim_start_matches(['-', '*', '·', '、', ' ']);
            let Some(no) = lead_num(ln) else { continue };
            if known.contains_key(&no)
                && (ln.contains('｜') || ln.contains('|'))
                && ln.contains('章')
            {
                fixes.insert(no, ln.to_string());
            }
        }
        if fixes.is_empty() {
            last_err = "没有返回可解析的章节计划修正行".to_string();
            continue;
        }
        let mut changed = 0usize;
        for line in batch_lines.iter_mut() {
            if let Some(no) = lead_num(line.trim()) {
                if let Some(fix) = fixes.get(&no) {
                    if line.trim() != fix.trim() {
                        *line = fix.clone();
                        changed += 1;
                    }
                }
            }
        }
        return Ok(changed);
    }
    Err(format!(
        "章节计划现实常识审查失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}
