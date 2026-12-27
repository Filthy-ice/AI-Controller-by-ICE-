//! n06::plan_audit
//! 章节计划分批续排后的模型连续性复核：审查重复确认/状态倒退/同批重复事件。
use super::*;

/// QCK-271：核查改写不得改丢时间定位的共享规则（测试按字面断言）。
pub const PLAN_TIME_PRESERVE: &str = "改写时保留原行事件里的时间定位（跨天/跨年或同时段承接如「同日下午」「接着上一场」），不得把原有时间信息改丢；原行没有时间交代且需要时间定位的，按时间线补上，跨度由你按剧情判定。";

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
        "{}你是《{}》的章节计划连续性校对员。请只审查下面【本批章节计划】是否与【前文计划/已发生事实】冲突或重复，并只改写有问题的章节行。\n\
规则：\n\
1. 前文已经确认、完成或发生的事实与人物状态是既定状态：本批后面的章节一律不能再把它们写成“尚未发生/未确认/初次确认/再次确认/还在怀疑/还不知道”；已经确认的状态只能写后续推进，不能再重复确认。\n\
2. 人物关系、身份、地点、时间、认知和状态不能倒退（按注入的连续性统一口径判：持续/恒定事实没有改变交代就按原状态延续，计划没提到某个持续事实不等于它改变或丢失；具体时刻的佩戴/持有等可变属性按场景常理自然变化不算倒退）；同批内部前面章节已经发生的事件，后续章节也不能重复当作首次发生。\n\
3. 每章必须有新推进，不能把同一件事拆成多章重复确认；如果有疑点必须明确是疑点，不能推翻已经确认的事实。\n\
4. 不能改章号，不能改本批之外的章节。只输出需要改写的完整行，格式照原：第N章 原标题｜事件：…｜情绪：…｜钩子：…（原标题照抄输入行，不要写字面「章名」或「原标题」）；没有问题只输出「无」。不要解释、不要正文。\n\n\
【前文计划/已发生事实】\n{}\n\n【本批章节计划】\n{}",
        // QCK-285 REQ-005：六道计划核查都按硬约束形态注入本书写作要求。
        novel_requirements_block(name),
        name,
        if prior.is_empty() {
            "（没有前文计划）"
        } else {
            &prior
        },
        batch
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    // QCK-276：六道计划核查统一注入章节计划版连续性口径。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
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
        let r = match chat_semantic_auto(&q, PLAN_CONTINUITY_SYS, MAX_OUT, 0.1) {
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
        let fixes = extract_fix_lines(txt, &known);
        if fixes.is_empty() {
            last_err = "没有返回可解析的章节计划修正行".to_string();
            continue;
        }
        let mut changed = 0usize;
        for line in batch_lines.iter_mut() {
            if let Some(no) = lead_num(line.trim()) {
                if let Some(fix) = fixes.get(&no) {
                    let merged = ensure_plan_title(line, fix);
                    if line.trim() != merged.trim() {
                        *line = merged;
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

/// 给计划生成、续排和校准提示词共用的人物现实常识规则。
pub const PLAN_PLAUSIBILITY_RULE: &str = "人物年龄、身份、亲属关系与生命阶段必须符合人物表/人物状态且随故事时间向前推进：同一人物年龄只增不减；不同人物的年龄、身份、阶段不得互换、串写或共用；亲属之间的年龄差和代际关系必须始终成立，长辈年龄必须大于晚辈并随故事时间同步增长；不能把某个人物的早期生命阶段写回已过该阶段的同一人，也不能写到其他人物身上；事件、行为和生理过程必须与角色当时的年龄、性别、身份、关系相容。";

/// 给计划生成、计划常识核查与写前常识核对共用的状态与活动物理常识相容规则（QCK-328）。
pub const PLAN_STATE_COMPAT_RULE: &str = "状态与活动的物理常识相容（以下四类判定同出一个道理，示意只是举例、不是穷举清单）：①物品使用状态与活动相容：人物处于某物品的使用/佩戴/持有状态时，若同一时段进行的活动按生活常理需要先移除、放下或停用该物品才能完成（如饮食、洗漱、更衣、睡眠等，不限于所列），不得把该物品写成在活动中仍处于使用状态；应当写出状态的自然过渡（先移除或停用，再进行活动，活动后按需恢复），或在活动段落不声称该物品在用；活动涉及与他人或外物接触某个身体部位，而该部位被在用物品覆盖、包裹或占用，使接触动作难以直接完成或不合情理（如握手等接触礼节，不限于所列）时，同样应当先写出移除该物品，或写明接触隔着该物品发生且这在情理或设定上成立；多人互动逐人核对各人的物品占用状态；②身体姿态/体位与活动相容：活动需要接触或暴露某个身体部位，而当前姿态/体位使该部位不可触及（如被支撑面、家具压住贴合，被衣物、器具或他人遮挡等，不限于所列）时，不得把该活动直接写成发生在该部位；应当先写出姿态改变（翻身、起身、变换体位等，不限于所列）再进行活动，或改为与当前姿态相容的活动；③同一时段同一身体部位互斥按「是否被独占占用」判定：人物的每个身体部位只有一份，无论部位类别；互斥不是指部位同一时刻只能被一个动作涉及，而是看动作/状态是否需要独占使用该部位——需要独占使用某部位（该部位无法同时服务于另一冲突动作）时，不得把该部位写成同时参与两个及以上此类互斥的动作/状态，必须改为有先后次序的动作（写明次序与过渡）或不同部位的并行动作；多个动作作用于同一部位、按物理常识可以共存且不需要独占（如多人同时捧扶同一肢体等，不限于所列）时，不构成互斥冲突，不得误判；多人互动的场景逐人判断各人部位的占用情况。④设定槽位互斥：作品设定规定了某类装备或资源位置同一时段只能容纳限定数量时——无论该位置对应具体身体部位、装备栏位，还是抽象的容量、铭刻类位置（不限于所列）——向该位置装入新者与保留旧者互斥，必须先写出移除旧者或写明替换关系，不得超出设定所写容量；判定互斥前，先依据设定与人物/物品状态列出该槽位的容量与当前占用清单，再逐条对照；槽位容量与互斥语义一律以设定原文为准，设定明写例外（个别人物因特殊际遇适用不同规则）照设定；设定未明写时按以下默认处理：书中正文或状态已有同槽位多件共存的既成记录，视为允许，照既成事实的容量办；无任何既成记录时按容量一保守处理，不写超占内容，也不得臆造设定里没有的互斥去拦正常情节；从未在书中提及的槽位为「未知」状态，不得当成「空位」，也不得臆造为已占用或空闲；不得为人物写入与其性别、身份、生理不相容的槽位装备或持有（按人物表事实与生活常识判定，设定明写例外照设定）；判定一律按物理常识与设定原文（物件性质、人体结构、姿态体位、独占占用、设定槽位、时间先后）进行，未列举的情形同样处理，不得以情形未列举为由放过冲突；相容与否由模型判断，只处理确实按常理冲突的内容，不得泛化误伤。";

const PLAN_PLAUSIBILITY_SYS: &str = "你是小说章节计划的现实常识与人物事实校对员。只逐条审查并改写有问题的章节计划行，保持章节号、原格式和作者既定剧情方向；不写解释、不写正文，判断只依据给出的人物表、人物状态、关系、蓝图中的人物事实与现实常识。";

const PLAN_AGE_SYS: &str = "你是小说人物年龄、身份与生命阶段连续性校对员。只逐章核对并改写年龄、生日、人生阶段、代际关系或身份归属写错的章节行，保持章节号、原格式和既定剧情方向；不写解释、不写正文。";

pub(crate) const PLAN_BLUEPRINT_SYS: &str = "你是小说章节计划对照续写蓝图的审查校对员。只逐条核对并改写有问题的章节行，保持章节号、原标题和既定剧情方向；不写正文、不写解释，只依据给出的蓝图、硬性要求、人物状态和现实常识判断。";

const PLAN_CONTINUITY_SYS: &str = "你是小说章节计划的连续性与事实校对员。只逐条核对并改写与前文计划/已发生事实重复、倒退或冲突的章节行，保持章节号、原标题和原格式；不写解释、不写正文。";

fn clip_facts(s: &str, max: usize) -> String {
    let cs: Vec<char> = s.chars().collect();
    if cs.len() <= max {
        return s.to_string();
    }
    let head = max * 3 / 5;
    let tail = max.saturating_sub(head);
    let a: String = cs[..head].iter().collect();
    let b: String = cs[cs.len() - tail..].iter().collect();
    format!("{a}\n…（中间省略）…\n{b}")
}

pub(crate) fn normalize_plan_line(raw: &str) -> String {
    let mut ln = raw
        .replace("**", "")
        .replace('`', "")
        .trim()
        .trim_start_matches(['-', '·', '、', ' '])
        .trim()
        .to_string();
    let re_q = Regex::new(r#"^(第\s*\d+\s*章)\s*章名\s*["“]([^"”]+)["”]\s*(.*)$"#).unwrap();
    if let Some(c) = re_q.captures(&ln) {
        let rest = c.get(3).map(|m| m.as_str()).unwrap_or("");
        ln = format!("{} {}{}", &c[1], &c[2], rest);
    } else {
        let re_p = Regex::new(r"^(第\s*\d+\s*章)\s*章名\s*").unwrap();
        if let Some(c) = re_p.captures(&ln) {
            ln = ln.replacen(c.get(0).unwrap().as_str(), &format!("{} ", &c[1]), 1);
        }
    }
    ln.trim().to_string()
}

pub(crate) fn extract_fix_lines(txt: &str, known: &HashMap<u64, String>) -> HashMap<u64, String> {
    let mut fixes: HashMap<u64, String> = HashMap::new();
    for raw in txt.lines() {
        let ln = normalize_plan_line(raw);
        let Some(no) = lead_num(&ln) else { continue };
        if known.contains_key(&no) && is_plan_fix_line(&ln) {
            fixes.insert(no, ln);
        }
    }
    fixes
}

pub(crate) fn plan_line_title(ln: &str) -> String {
    let Some(no) = lead_num(ln.trim()) else {
        return String::new();
    };
    let head = ln.trim().split(['｜', '|']).next().unwrap_or("").trim();
    head.trim_start_matches(&format!("第{}章", no))
        .trim()
        .trim_matches(['"', '“', '”', '「', '」'])
        .trim()
        .to_string()
}

fn ensure_plan_title(old: &str, new: &str) -> String {
    let new_t = new.trim();
    if !plan_line_title(new_t).is_empty() {
        return new_t.to_string();
    }
    let old_t = plan_line_title(old);
    if old_t.is_empty() {
        return new_t.to_string();
    }
    let Some(no) = lead_num(new_t) else {
        return new_t.to_string();
    };
    let prefix = format!("第{}章", no);
    let rest = new_t
        .strip_prefix(&prefix)
        .unwrap_or("")
        .trim()
        .trim_start_matches(['｜', '|'])
        .trim();
    if rest.is_empty() {
        format!("{} {}", prefix, old_t)
    } else {
        format!("{} {}｜{}", prefix, old_t, rest)
    }
}

fn is_plan_fix_line(ln: &str) -> bool {
    let Some(no) = lead_num(ln) else {
        return false;
    };
    let title = plan_line_title(ln);
    if title.is_empty() || title == "章名" || title == "原标题" {
        return false;
    }
    let body = ln.replacen(&format!("第{no}章"), "", 1);
    let has_event = body.contains("｜事件：")
        || body.contains("｜ 事件：")
        || body.contains("|事件:")
        || body.contains("| 事件:")
        || body.contains("|事件：")
        || body.contains("｜事件:");
    let has_hook = body.contains("｜钩子：")
        || body.contains("|钩子:")
        || body.contains("|钩子：")
        || body.contains("｜钩子:");
    has_event && has_hook && !ln.contains("有问题") && !ln.contains("问题：")
}

fn parse_fix_verdicts(
    txt: &str,
    known: &HashMap<u64, String>,
) -> (HashMap<u64, String>, Vec<String>) {
    let mut fixes: HashMap<u64, String> = HashMap::new();
    let mut covered: HashSet<u64> = HashSet::new();
    let mut flagged: HashSet<u64> = HashSet::new();
    for raw in txt.lines() {
        let ln = normalize_plan_line(raw);
        let Some(no) = lead_num(&ln) else { continue };
        if !known.contains_key(&no) {
            continue;
        }
        if ln.contains("无问题")
            || ln.eq_ignore_ascii_case("OK")
            || ln.eq_ignore_ascii_case(&format!("{}章｜ok", no))
        {
            covered.insert(no);
            continue;
        }
        if ln.contains("有问题") || ln.contains("问题：") {
            covered.insert(no);
            flagged.insert(no);
            continue;
        }
        if is_plan_fix_line(&ln) {
            fixes.insert(no, ln);
            covered.insert(no);
        }
    }
    let missing: Vec<String> = known
        .keys()
        .filter(|n| !covered.contains(n) || (flagged.contains(n) && !fixes.contains_key(n)))
        .map(|n| n.to_string())
        .collect();
    (fixes, missing)
}

fn run_fix_audit(base: &str, system: &str, batch_lines: &mut Vec<String>) -> Result<usize, String> {
    let known: HashMap<u64, String> = batch_lines
        .iter()
        .filter_map(|l| lead_num(l.trim()).map(|n| (n, l.trim().to_string())))
        .collect();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.to_string()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新逐章列出本批每一章，或只输出需要改写的完整章节行。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, system, MAX_OUT, 0.1) {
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
        let (fixes, missing) = parse_fix_verdicts(txt, &known);
        if !missing.is_empty() && attempt == 0 {
            last_err = format!("逐章检查漏了第{}章，请逐章列出每一章", missing.join("、"));
            continue;
        }
        if fixes.is_empty() {
            if !missing.is_empty() {
                last_err = format!("逐章检查漏了第{}章且没有给出修正行", missing.join("、"));
                continue;
            }
            return Ok(0);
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
    Err(if last_err.is_empty() {
        "模型没有返回可用结果".to_string()
    } else {
        last_err
    })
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
    let fact_txt = clip_facts(facts.trim(), 26000);
    let batch = batch_lines.join("\n");
    let base = format!(
        "{}你是《{}》的章节计划现实常识与人物阶段校对员。请对照【人物与关系事实】【人物状态/前情】审查【本批章节计划】，只改写不符合现实常识、人物年龄/性别/身份/关系或生命阶段的行。\n\
规则：\n\
1. 每个人的年龄、性别、身份、亲属关系、身体/生命阶段必须与事实表一致；年龄和阶段只能随时间向前，不能倒退，不能把成年人写成未成年人或把已有事实改写回早期阶段；事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄；本批及更晚章节的年龄只能等于或大于它，随故事时间向前，不得改回出场年龄或更早的值；\n\
2. 同一人物的年龄、生命阶段随故事时间只能增加，不能倒退；晚辈成长时长辈的年龄也同步增加，长辈不能写成晚辈的年龄阶段；不同人物的年龄/身份/阶段不能互换或共用；\n\
3. 必须逐章逐条核对其中的每个人名是否回到事实表核对年龄、性别、身份、关系，不能因为前文出现过就沿用错误；不得把甲的身份/年龄/经历写到乙名下，不得把两个角色合并；不得用与事实表冲突的人物属性推动剧情；\n\
4. 事件、行为、身体/生理过程、疾病、能力、物品、社会关系必须符合现实世界常识（或设定中明确的规则）；人物不能做出与其当时的年龄、性别、身份、关系或已知经历不相容的事；\n\
5. 必须逐章列出本批每一章，不能省略：没有问题的写「第N章｜无问题」；有问题的直接写出改写后的完整行「第N章 原标题｜事件：…｜情绪：…｜钩子：…」（原标题照抄输入行，不要写字面「章名」或「原标题」），保留作者蓝图/必须遵守要求和章节号、原格式；不要解释、不要正文。\n\n\
【人物与关系事实】\n{}\n\n【本批章节计划】\n{}",
        novel_requirements_block(name),
        name,
        fact_txt,
        batch
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    // QCK-276：六道计划核查统一注入章节计划版连续性口径。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
    // QCK-328：计划现实常识核查第一道注入状态与活动物理常识规则（年龄专项第二道不注入）。
    let base = format!("{}\n", PLAN_STATE_COMPAT_RULE);
    let mut changed = run_fix_audit(&base, PLAN_PLAUSIBILITY_SYS, batch_lines)?;
    let batch2 = batch_lines.join("\n");
    let age_base = format!(
        "{}你是《{}》的人物年龄、身份与生命阶段连续性校对员。只看【人物与关系事实】中的人物表年龄/身份、人物状态、蓝图时间跨度与人物成长，专注核对【本批章节计划】里每个角色被写到的年龄、生日、生命阶段、身体发育阶段、身份和代际关系。\n\
规则：\n\
1. 先按事实确定每个角色在本批各章对应的年龄和阶段：同一角色随故事时间只能增长不能倒退；亲属长辈的年龄必须大于晚辈并随故事同步增长；不同角色年龄/身份/阶段不能互换、共用或串写；事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄；本批及更晚章节的年龄只能等于或大于它，随故事时间向前，不得改回出场年龄或更早的值；\n\
2. 对话、钩子、旁白和事件里出现的年龄/生日/生命阶段说法，也必须属于同一个人并符合该角色当时的年龄和阶段；不得把某人的年龄/阶段安到另一人身上或复制回已过该阶段的人；\n\
3. 只审查年龄、身份、生命阶段、代际关系这些事实，不要改动其他正常剧情；\n\
4. 必须逐章列出本批每一章，不能省略：没有问题的写「第N章｜无问题」；有问题的直接写出改写后的完整行「第N章 原标题｜事件：…｜情绪：…｜钩子：…」（原标题照抄输入行，不要写字面「章名」或「原标题」），保留作者既定剧情方向、章节号、原格式；不要解释、不要正文。\n\n\
【人物与关系事实】\n{}\n\n【本批章节计划】\n{}",
        novel_requirements_block(name),
        name,
        fact_txt,
        batch2
    );
    let age_base = format!("{}\n{}", age_base, PLAN_TIME_PRESERVE);
    // QCK-276：年龄/阶段核查同样注入连续性口径。
    let age_base = format!("{}\n{}", age_base, CONTINUITY_RULES_PLAN);
    changed += run_fix_audit(&age_base, PLAN_AGE_SYS, batch_lines)?;
    Ok(changed)
}

const PLAN_VOLUME_SYS: &str = "你是小说章节计划的分卷范围校对员。只逐章检查并改写错放到本卷、提前写到后续卷/结局或遗漏本卷内容的章节行；保持章节号、原标题和格式；不写解释、不写正文。";

/// 按作者本卷要求/蓝图对应阶段校准一批（或一卷）章节行：本卷只写本卷内容，后续卷/结局事件不得提前。
pub fn audit_plan_volume_scope(
    name: &str,
    volume_desc: &str,
    lines: &mut Vec<String>,
) -> Result<usize, String> {
    if lines.is_empty() || volume_desc.trim().is_empty() {
        return Ok(0);
    }
    let batch = lines.join("\n");
    let base = format!(
        "{}你是《{}》的章节计划分卷范围校对员。请对照【本卷范围与作者要求】检查【本卷章节计划】，只改写错放/提前/错配的章节行。\n\
规则：\n\
1. 作者全卷划分中每一卷的内容清单只属于该卷：本卷章节只能写本卷范围、作者本卷要求和蓝图对应本卷阶段中的事件与时间跨度；作者全卷划分里其他卷清单的事件不得提前、错放或预告到本卷，本卷内容不得被前面/后面卷的事件替换；本卷清单里的事件必须在本卷落实；\n\
2. 非最后一卷不得写出后续卷事件或全书结局；最后一卷必须落实本卷结局；\n\
3. 阶段顺序、人物与事件的对应必须与作者本卷要求和蓝图阶段一致，不得把一个阶段或一个人物的关键事件挪到其他卷或换给其他人物；\n\
4. 逐章检查本卷每一章，必须逐章列出不能省略：没有问题的写「第N章｜无问题」；有问题的直接写出改写后的完整行「第N章 原标题｜事件：…｜情绪：…｜钩子：…」（原标题照抄输入行，不要写字面「章名」或「原标题」），保留章节号、原标题和原格式；不要解释、不要正文。\n\n\
【本卷范围与作者要求】\n{}\n\n【本卷章节计划】\n{}",
        // QCK-285 REQ-005：分卷范围核查同样按硬约束形态注入本书写作要求。
        novel_requirements_block(name),
        name,
        volume_desc.trim(),
        batch
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    // QCK-276：六道计划核查统一注入章节计划版连续性口径。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
    let base = format!("{}\n{}", base, BLUEPRINT_WINDOW_DONE_RULE);
    run_fix_audit(&base, PLAN_VOLUME_SYS, lines)
}

const PLAN_CHRONO_SYS: &str = "你是小说章节计划的时间线、人物年龄与事件去重校对员。只逐章核对并改写有矛盾、重复或提前的章节行；保持章节号、原标题和格式；不写解释、不写正文。";

/// 全计划时间线/年龄/里程碑去重校对：时间跳跃必须同步推进年龄，同一里程碑只能在一个卷/章实际发生，不得提前或重复。
pub fn audit_plan_chronology(
    name: &str,
    facts: &str,
    lines: &mut Vec<String>,
) -> Result<usize, String> {
    if lines.is_empty() {
        return Ok(0);
    }
    let batch = lines.join("\n");
    let mut titles: HashMap<String, Vec<u64>> = HashMap::new();
    for l in lines.iter() {
        let t = l.trim();
        let Some(no) = lead_num(t) else { continue };
        let head = t.split(['｜', '|']).next().unwrap_or("").trim();
        let title = head
            .trim_start_matches(&format!("第{}章", no))
            .trim()
            .trim_matches(['"', '“', '”', '「', '」'])
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        titles.entry(title).or_default().push(no);
    }
    let mut dup_notes: Vec<String> = Vec::new();
    for (title, nos) in &titles {
        if nos.len() > 1 {
            let nums: Vec<String> = nos.iter().map(|x| x.to_string()).collect();
            dup_notes.push(format!(
                "第{}章标题完全相同（{}）",
                nums.join("、第"),
                title
            ));
        }
    }
    let mut dup_hint = if dup_notes.is_empty() {
        String::new()
    } else {
        format!(
            "【程序标记的重复章名（只是线索，请核对是否重复事件）】\n{}\n以下重复章名中，如属同一事件/里程碑重复出现，保留最符合分卷时间线的一次，把后面重复的章节行改成本卷应有的其他新推进，不能只换说法仍写同一事件。\n\n",
            dup_notes.join("\n")
        )
    };
    let mut missing_titles: Vec<u64> = Vec::new();
    for l in lines.iter() {
        let t = l.trim();
        let Some(no) = lead_num(t) else { continue };
        if plan_line_title(t).is_empty() {
            missing_titles.push(no);
        }
    }
    missing_titles.sort();
    missing_titles.dedup();
    if !missing_titles.is_empty() {
        let nos: Vec<String> = missing_titles
            .iter()
            .map(|x| format!("第{}章", x))
            .collect();
        dup_hint.push_str(&format!(
            "【程序标记的缺少章名章节（必须补标题）】\n{}\n这些章节行第N章后没有章名，必须根据该章事件/情绪/钩子补一个简短章名（不超过20字），输出完整改写行。\n\n",
            nos.join("、")
        ));
    }
    let base = format!(
        "{}你是《{}》的章节计划时间线、人物年龄与事件去重校对员。请对照【作者分卷/续写蓝图时间与人物成长】【人物状态/前情】逐章检查【章节计划】，只改写有矛盾的章节行。\n\
规则：\n\
1. 逐章核对时间标记和人物年龄：同一人物年龄随故事时间只增不减；任何时间跳跃（小时/天/月/年后）都必须同步推进所有相关人物的年龄；不得出现时间跳跃后人物年龄不变或倒退；年龄与成长节点必须符合作者分卷/蓝图规定的阶段范围；事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄；本批及更晚章节的年龄只能等于或大于它，随故事时间向前，不得改回出场年龄或更早的值；\n\
2. 同一事件、生日、仪式、初次经历等里程碑在全计划中只能作为实际发生章出现一次：不能在前面章节提前写成已发生，也不能在后面章节重复作为首次发生；同一章名/同一事件重复出现在两章时，后出现的重复章节必须改写为本卷其他应有内容；后续卷的里程碑及其倒计时/预告不得出现在前面卷；发现重复/错位时，以最符合作者分卷与蓝图时间线的那一章为锚，改写违规章节行；\n\
3. 按作者分卷划分，各卷章节只写本卷内容；改写违规行时换成该卷应写的事件/进展，不要编造违反分卷或时间线的新事件；\n\
4. 保留章节号、原标题和原格式；每章第N章后必须有非空章名，缺少章名的必须按本章内容补简短章名（不超过20字）；被改写章节应换一个能概括新事件的新标题（不要保留与别章重复的旧标题）；逐章列出所有章节，必须完整不能省略：没有问题的写「第N章｜无问题」；有问题的直接写出改写后的完整行「第N章 新标题｜事件：…｜情绪：…｜钩子：…」（标题照新内容写，不要写字面「章名」或「原标题」）；不要解释、不要正文。\n\n\
{}【作者分卷/续写蓝图时间与人物成长】\n{}\n\n【章节计划】\n{}",
        // QCK-285 REQ-005：时间线/年龄/去重核查同样注入本书硬性要求。
        novel_requirements_block(name),
        name,
        dup_hint,
        clip_facts(facts.trim(), 24000),
        batch
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    // QCK-276：六道计划核查统一注入章节计划版连续性口径。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
    let base = format!("{}\n{}", base, BLUEPRINT_WINDOW_DONE_RULE);
    run_fix_audit(&base, PLAN_CHRONO_SYS, lines)
}

pub fn duplicate_title_groups(lines: &[String]) -> Vec<Vec<u64>> {
    let mut groups: HashMap<String, Vec<u64>> = HashMap::new();
    for l in lines {
        let t = l.trim();
        let Some(no) = lead_num(t) else { continue };
        let head = t.split(['｜', '|']).next().unwrap_or("").trim();
        let title = head
            .trim_start_matches(&format!("第{}章", no))
            .trim()
            .trim_matches(['"', '“', '”', '「', '」'])
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        groups.entry(title).or_default().push(no);
    }
    let mut out: Vec<Vec<u64>> = groups.into_values().filter(|v| v.len() > 1).collect();
    out.sort();
    out
}

const PLAN_DUP_SYS: &str = "你是小说章节计划的重复事件校对员。只改写重复章节里的后续行，使每章有独立新推进且标题不重复；保持章节号与原格式；不写解释、不写正文。";

/// 专门修复同名/重复章节：结合作者分卷与蓝图，把重复的后续章节改为本卷其他应有内容。
pub fn repair_plan_duplicate_lines(
    name: &str,
    facts: &str,
    lines: &mut Vec<String>,
) -> Result<usize, String> {
    let groups = duplicate_title_groups(lines);
    if groups.is_empty() {
        return Ok(0);
    }
    let group_txt = groups
        .iter()
        .map(|g| {
            g.iter()
                .map(|x| format!("第{}章", x))
                .collect::<Vec<_>>()
                .join(" 与 ")
        })
        .collect::<Vec<_>>()
        .join("；");
    let batch = lines.join("\n");
    let base = format!(
        "{}你是《{}》的章节计划重复事件校对员。程序发现以下章节标题完全相同（可能重复同一事件/里程碑）：{}。\n\
请对照【作者分卷/续写蓝图时间与人物成长】【章节计划】核对并改写重复的后续章节行：\n\
规则：\n\
1. 同一事件、生日、仪式、初次经历、结局等里程碑在全计划中只能作为实际发生章出现一次；同名/重复的后续章节必须改写成本卷应有的其他不同事件/进展，不能只换说法仍写同一件事；\n\
2. 按作者分卷划分，各卷章节只写本卷内容；如果某个重复章其实是别的卷事件错放，要改回本卷应有内容；\n\
3. 每章必须有独立新推进；改写后的标题必须能概括新事件且不能与任何章节标题重复；\n\
4. 保留章节号；只输出需要改写的完整章节行「第N章 新标题｜事件：…｜情绪：…｜钩子：…」，不要输出无问题行、不要解释、不要正文。\n\n\
【作者分卷/续写蓝图时间与人物成长】\n{}\n\n【章节计划】\n{}",
        // QCK-285 REQ-005：重复章名修复趟同样注入本书硬性要求。
        novel_requirements_block(name),
        name,
        group_txt,
        clip_facts(facts.trim(), 24000),
        batch
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    // QCK-276：六道计划核查统一注入章节计划版连续性口径。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
    let known: HashMap<u64, String> = lines
        .iter()
        .filter_map(|l| lead_num(l.trim()).map(|n| (n, l.trim().to_string())))
        .collect();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出需要改写的完整章节行。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, PLAN_DUP_SYS, MAX_OUT, 0.1) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{e}");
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
        let fixes = extract_fix_lines(r.text.trim(), &known);
        if fixes.is_empty() {
            last_err = "没有返回可解析的章节计划修正行".to_string();
            continue;
        }
        let mut changed = 0usize;
        for line in lines.iter_mut() {
            if let Some(no) = lead_num(line.trim()) {
                if let Some(fix) = fixes.get(&no) {
                    if line.trim() != fix.trim() {
                        *line = fix.clone();
                        changed += 1;
                    }
                }
            }
        }
        if changed > 0 {
            return Ok(changed);
        }
        last_err = "修正行与原文相同".to_string();
    }
    Err(format!(
        "重复章节修复失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}

/// QCK-241：把模型交回的修正行**逐行**合入本批——整批校验不过时从后往前逐行回退，
/// 保住其余合格修正，并返回丢弃原因；不再因为一行不合格就把整批修正静默丢掉。
/// `cand` 就地收敛成最终采纳的行集，返回（采纳行数, 丢弃原因）。
pub fn apply_audit_lines_checked(
    old: &[String],
    cand: &mut Vec<String>,
    start_no: u64,
    end_no: u64,
    floor_no: u64,
    total: Option<u64>,
) -> (usize, Vec<String>) {
    if old.len() != cand.len() {
        let note = format!(
            "修正结果 {} 行与本批 {} 行不一致，整批保留原行",
            cand.len(),
            old.len()
        );
        *cand = old.to_vec();
        return (0, vec![note]);
    }
    let mut kept: Vec<usize> = Vec::new();
    for i in 0..cand.len() {
        if cand[i].trim() != old[i].trim() {
            kept.push(i);
        }
    }
    let mut dropped: Vec<String> = Vec::new();
    loop {
        match validate_plan_chunk(cand, start_no, end_no, floor_no, total) {
            Ok(_) => break,
            Err(e) => {
                let Some(&i) = kept.last() else {
                    *cand = old.to_vec();
                    dropped.push(format!("整批校验不过（{}），全部保留原行", first_n(&e, 60)));
                    break;
                };
                let no = lead_num(old[i].trim()).unwrap_or(0);
                cand[i] = old[i].clone();
                dropped.push(format!(
                    "第{}章：修正后整批校验不过（{}），已回退原行",
                    no,
                    first_n(&e, 60)
                ));
                kept.pop();
            }
        }
    }
    (kept.len(), dropped)
}

/// 丢弃原因拼成一句可展示的警告（没有丢弃时返回空串）。
pub fn audit_drop_note(dropped: &[String]) -> String {
    if dropped.is_empty() {
        return String::new();
    }
    let show: Vec<String> = dropped.iter().take(4).cloned().collect();
    let more = if dropped.len() > show.len() {
        format!(" 等 {} 处", dropped.len())
    } else {
        String::new()
    };
    format!("⚠ 修正未采纳：{}{}", show.join("；"), more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 年龄推进值不倒退规则字面守卫() {
        let src = include_str!("plan_audit.rs");
        let sent = "事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄；本批及更晚章节的年龄只能等于或大于它，随故事时间向前，不得改回出场年龄或更早的值";
        assert!(
            src.matches(sent).count() >= 3,
            "该句在两遍 plausibility＋chronology 提示词里出现次数不足 3（实际 {}）",
            src.matches(sent).count()
        );
    }

    #[test]
    fn 审计修正逐行回退不整批丢弃() {
        let old = vec![
            "第1章 开局｜事件：1.小甲到场 2.小乙跟上｜情绪：1.小甲：平静→紧张｜钩子：小甲回头"
                .to_string(),
            "第2章 转折｜事件：1.小甲试探 2.小乙受阻｜情绪：1.小甲：紧张→缓和｜钩子：小乙回头"
                .to_string(),
        ];
        let mut cand = old.clone();
        cand[1] =
            "第9章 越界｜事件：1.小甲到场 2.小乙跟上｜情绪：1.小甲：平静→紧张｜钩子：小甲回头"
                .to_string();
        let (applied, dropped) = apply_audit_lines_checked(&old, &mut cand, 1, 2, 0, None);
        assert_eq!(applied, 0, "越界行使整批不合格：{dropped:?}");
        assert_eq!(cand[1], old[1], "只回退出问题的那一行");
        assert!(dropped[0].contains("已回退原行"));
        assert!(audit_drop_note(&dropped).contains("修正未采纳"));
        assert!(audit_drop_note(&[]).is_empty());
        // 一行越界时，另一行合格修正必须保住
        let mut cand2 = old.clone();
        cand2[0] = "第1章 开局改｜事件：1.小甲确认身世 2.小乙旁观｜情绪：1.小甲：平静→高兴｜钩子：小甲回头".to_string();
        cand2[1] =
            "第7章 越界｜事件：1.小甲到场｜情绪：1.小甲：平静→紧张｜钩子：小甲回头".to_string();
        let (applied2, dropped2) = apply_audit_lines_checked(&old, &mut cand2, 1, 2, 0, None);
        assert_eq!(applied2, 1, "合格修正不该被整批丢掉：{dropped2:?}");
        assert!(cand2[0].contains("确认身世"));
        assert_eq!(cand2[1], old[1]);
        // 行数不一致时整批保留原行
        let mut cand3 = old.clone();
        cand3.pop();
        let (applied3, dropped3) = apply_audit_lines_checked(&old, &mut cand3, 1, 2, 0, None);
        assert_eq!(applied3, 0);
        assert_eq!(cand3.len(), 2);
        assert!(dropped3[0].contains("不一致"));
    }

    #[test]
    fn duplicate_titles_are_grouped() {
        let lines = vec![
            "第1章 重逢｜事件：1.甲见乙 2.丙加入 3.丁离开｜情绪：1.甲：平静→紧张｜钩子：甲回头"
                .to_string(),
            "第2章 远行｜事件：1.甲出发 2.乙送行 3.丙回来｜情绪：1.甲：紧张→平静｜钩子：乙挥手"
                .to_string(),
            "第3章 重逢｜事件：1.甲回来 2.乙迎接 3.丙沉默｜情绪：1.甲：平静→高兴｜钩子：丙皱眉"
                .to_string(),
        ];
        let g = duplicate_title_groups(&lines);
        assert_eq!(g, vec![vec![1, 3]]);
        assert!(duplicate_title_groups(&lines[..2]).is_empty());
    }

    #[test]
    fn normalizes_literal_title_placeholder_and_markdown() {
        let raw =
            "**第42章 章名\"标题\"｜事件：1.甲 2.乙 3.丙｜情绪：1.甲：紧张→放松｜钩子：悬念**";
        let ln = normalize_plan_line(raw);
        assert!(ln.starts_with("第42章 标题｜事件："));
        assert!(!ln.contains("章名"));
    }

    #[test]
    fn verdict_parser_ignores_analysis_lines_and_accepts_clean_rewrite() {
        let known: HashMap<u64, String> = HashMap::from([(
            42,
            "第42章 标题｜事件：1.甲 2.乙 3.丙｜情绪：1.甲：紧张→放松｜钩子：悬念".to_string(),
        )]);
        let txt = "**第42章｜有问题**（年龄写错）\n**第42章 章名\"标题\"｜事件：1.甲 2.乙 3.丙｜情绪：1.甲：紧张→放松｜钩子：悬念**";
        let (fixes, missing) = parse_fix_verdicts(txt, &known);
        assert!(missing.is_empty());
        assert!(
            fixes
                .get(&42)
                .map(|s| s.contains("｜事件："))
                .unwrap_or(false)
        );
        let (fixes2, missing2) = parse_fix_verdicts("第42章｜无问题", &known);
        assert!(missing2.is_empty());
        assert!(fixes2.is_empty());
    }

    #[test]
    fn 续排与细化收口都挂时间线年龄审计() {
        let ext = include_str!("novel_extend_outline.rs");
        assert!(
            ext.contains("audit_plan_chronology(name, &facts"),
            "续排批次收口没挂时间线/年龄审计"
        );
        let vol = include_str!("../n05/volume.rs");
        assert!(
            vol.contains("audit_plan_chronology(name, &facts"),
            "细化本卷收口没挂时间线/年龄审计"
        );
        let arc = include_str!("novel_archive_path.rs");
        assert!(
            arc.contains("audit_plan_chronology(name, &facts"),
            "全书计划收口的时间线/年龄审计被摘掉了"
        );
    }

    #[test]
    fn 六道核查都接时间保留规则且卷与时间线接窗口外事实规则() {
        let src = include_str!("plan_audit.rs");
        assert!(src.contains("PLAN_TIME_PRESERVE"), "核查没接时间保留规则");
        assert!(
            src.contains("BLUEPRINT_WINDOW_DONE_RULE"),
            "分卷/时间线核查没接窗口外已完成事实规则"
        );
        assert!(PLAN_TIME_PRESERVE.contains("不得把原有时间信息改丢"));
        assert!(PLAN_TIME_PRESERVE.contains("同日下午"));
        // 时间保留规则应挂在六道核查的 base 之后（连续性/现实常识/年龄阶段/分卷/时间线/重复章名）
        assert_eq!(
            src.matches("format!(\"{}\\n{}\", base, PLAN_TIME_PRESERVE)")
                .count()
                + src
                    .matches("format!(\"{}\\n{}\", age_base, PLAN_TIME_PRESERVE)")
                    .count(),
            6
        );
    }

    #[test]
    fn 状态活动相容规则含四类判定关键句() {
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("需要先移除、放下或停用"),
            "①物品子条判定句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("不可触及"),
            "②体态子条判定句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("独占占用"),
            "③互斥未按独占占用判定"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("不构成互斥冲突，不得误判"),
            "③共享相容豁免句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("覆盖、包裹或占用"),
            "①接触互动扩展句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("设定槽位互斥"),
            "④设定槽位子条缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("列出该槽位的容量与当前占用清单"),
            "④判前列占用清单句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("不得当成「空位」"),
            "④未知槽位不得当空位句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("与其性别、身份、生理不相容"),
            "④性别身份生理拦截句缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("不限于所列"),
            "开放收尾缺失"
        );
        assert!(
            PLAN_STATE_COMPAT_RULE.contains("不得泛化误伤"),
            "泛化误伤豁免句缺失"
        );
    }

    #[test]
    fn 两处计划生成入口注入状态活动规则() {
        let arch = include_str!("novel_archive_path.rs");
        let ext = include_str!("novel_extend_outline.rs");
        assert!(
            arch.contains("状态与活动物理常识硬规则：{}"),
            "蓝图→计划生成入口没注入状态活动规则"
        );
        assert!(
            ext.contains("状态与活动物理常识硬规则：{}"),
            "续排/细化入口没注入状态活动规则"
        );
    }

    #[test]
    fn 计划常识核查第一道注入规则且年龄专项不注入() {
        let src = include_str!("plan_audit.rs");
        assert!(
            src.contains("format!(\"{}\\n\", PLAN_STATE_COMPAT_RULE)"),
            "核查第一道 base 组装没追加状态活动规则"
        );
        let a = src.find("let age_base =").expect("年龄专项组装缺失");
        let b = src
            .find("run_fix_audit(&age_base")
            .expect("年龄专项调用缺失");
        assert!(b > a);
        assert!(
            !src[a..b].contains("PLAN_STATE_COMPAT_RULE"),
            "年龄专项第二道不应注入状态活动规则"
        );
    }

    #[test]
    fn 写前常识核对清单新增状态活动四条() {
        let n15 = include_str!("../n15.rs");
        assert!(
            n15.contains("在用物品的使用状态与同时进行的活动不相容"),
            "写前闸缺物品不相容条目"
        );
        assert!(
            n15.contains("身体姿态/体位与活动不相容"),
            "写前闸缺体态不相容条目"
        );
        assert!(
            n15.contains("同一时段同一身体部位参与互斥的动作/状态"),
            "写前闸缺部位互斥条目"
        );
        assert!(
            n15.contains("设定规定的装备或资源位置出现占用冲突"),
            "写前闸缺设定槽位占用冲突条目"
        );
    }

    /// QCK-328 脱敏守卫：新规则文本只写通用表述，禁字拼接构造防测试自命中。
    #[test]
    fn 状态活动规则文本脱敏不举具体例子() {
        let banned = [
            ["戒", "指"].concat(),
            ["眼", "镜"].concat(),
            ["项", "链"].concat(),
            ["手", "表"].concat(),
            ["耳", "环"].concat(),
            ["玉", "佩"].concat(),
            ["口", "罩"].concat(),
            ["豆", "浆"].concat(),
            ["手", "臂"].concat(),
            ["胳", "膊"].concat(),
        ];
        let n15 = include_str!("../n15.rs");
        let b0 = n15
            .find("在用物品的使用状态与同时进行的活动不相容")
            .expect("写前物品条缺失");
        let key9 = "设定明写例外照设定）；";
        let b1 = n15.find(key9).expect("写前槽位条收尾缺失") + key9.len();
        assert!(b1 > b0);
        for target in [PLAN_STATE_COMPAT_RULE, &n15[b0..b1]] {
            for w in &banned {
                assert!(!target.contains(w.as_str()), "规则文本出现脱敏禁字 {w}");
            }
        }
        // 活动/姿态/共享类示意允许出现，但必须与开放收尾同文（防退化成穷举清单）
        for demo in [
            "饮食",
            "洗漱",
            "更衣",
            "睡眠",
            "翻身",
            "起身",
            "压住",
            "遮挡",
            "捧扶同一肢体",
            "握手",
            "装备栏位",
            "铭刻",
        ] {
            if PLAN_STATE_COMPAT_RULE.contains(demo) {
                assert!(
                    PLAN_STATE_COMPAT_RULE.contains("不限于所列"),
                    "示意词 {demo} 未与开放收尾同文"
                );
            }
        }
        assert!(
            PLAN_STATE_COMPAT_RULE.matches("不限于所列").count() >= 5,
            "常量四个子条应各带不限于所列开放收尾"
        );
        assert!(
            n15[b0..b1].matches("不限于所列").count() >= 3,
            "写前条目示意应带不限于所列开放收尾"
        );
    }
}
