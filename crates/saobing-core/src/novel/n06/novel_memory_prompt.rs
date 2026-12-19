//! n06::novel_memory_prompt
use super::*;

// ---------------------------------------------------------------- 7030

/// 旧版 `_novel_memory_prompt`：导入的书反推长期记忆的提示词。
pub fn _novel_memory_prompt(
    name: &str,
    parts: &[(String, String)],
    material: &str,
    cont: bool,
    author_idea: &str,
) -> String {
    let material: String = if material.is_empty() {
        String::new()
    } else {
        _novel_feed_material(material)
    };
    let mut titles = parts
        .iter()
        .enumerate()
        .map(|(i, (t, _b))| format!("第{}章：{}", i + 1, t))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = &mut titles;
    let head = parts
        .get(0)
        .map(|p| first_n(&p.1, 4000))
        .unwrap_or_default();
    let tail_keep = if !material.is_empty() {
        8000usize
    } else {
        6000usize
    };
    let tail_take = parts.len().saturating_sub(3);
    let tail_joined = parts[tail_take..]
        .iter()
        .map(|(_t, b)| last_n(b, tail_keep))
        .collect::<Vec<_>>()
        .join("\n\n");
    let tail = last_n(&tail_joined, 18000);
    let mut out = String::new();
    out.push_str(&novel_genre_line(Some(name), None));
    out.push_str(&format!(
        "《{}》是一本已经写完/写断的小说，现在要接着它往下续写。\n
下面是它的原文摘录，请反推出这本书的长期记忆，供续写时使用。\n\n",
        name
    ));
    out.push_str(&novel_requirements_block(name));
    let cast_blk = novel_cast_block(name, "", &material, "", "", "").0;
    if !cast_blk.trim().is_empty() {
        out.push_str(&format!(
            "【原书人物表与关系表（已先从原书拆出；续写蓝图与记忆卡的人名/性别/身份/关系以它为准）】\n{}\n\n\
【人物事实硬规则（必须遵守）】\n\
- 续写蓝图和所有卡里只用人物表/人物状态里的标准姓名；不得把两个角色合并、改名或互换，不得把甲的经历、关系、子女、结果写到乙名下；\n\
- 人物的性别、年龄、身份、亲属/关系必须与人物表、人物状态一致；任何事件、结果、生理或身份变化只能写给具备相应性别、年龄、身份和关系条件的角色，不能安到不相容的角色身上；不新增人物表之外的主要角色；\n\
- 关键阶段的「涉及人物」和「发生什么/结果」必须按人名归属，谁做的事、谁的结果就写谁。\n\n",
            cast_blk.trim()
        ));
    }
    if !material.is_empty() {
        out.push_str(&format!(
            "【逐章素材（多线程一本一本问回来的，没整理过，重复和矛盾都在里面）】\n{}\n\n",
            material
        ));
    }
    if cont {
        let nparts = parts.len();
        out.push_str(&format!(
            "【原书现状】原书共 {} 章，这 {} 章已经是写完的正文，不要重写；续写从第 {} 章开始。续写蓝图只规划第 {} 章之后的内容；建议总章数写全书总章数（含原书已写的 {} 章）。\n\n",
            nparts, nparts, nparts + 1, nparts + 1, nparts
        ));
        let idea_s = if author_idea.trim().is_empty() {
            "（作者没写，由你按原书和人物走向合理规划）"
        } else {
            author_idea.trim()
        };
        out.push_str(&format!(
            "【作者对续写的大概想法（可能很简略；明确写到的必须落实，没写到的地方由你结合原书和类型补全）】\n{}\n\n{}\n\n",
            idea_s, NOVEL_CONSTRAINT_RULE
        ));
    }
    let n_sections = if cont { 5 } else { 4 };
    out.push_str(&format!(
        "【开头（世界观与主要人物出场）】\n{}\n\n\
【全部章节目录】\n{}\n\n\
【结尾原文（续写要接住这里）】\n{}\n\n\
【续写蓝图里的「重要人物成长」与「关键阶段」归属规则（必须遵守）】\n\
- 重要人物成长必须一人一条，以「- 姓名：」开头；姓名照【逐章素材】或原文里的标准姓名，绝不把两个人合并、改名或把一个角色的经历/关系/婚姻/子女/师承/遭遇/最终结果写到另一个角色名下。\n\
- **写重要人物成长时，优先以【逐章素材】里每个人物的「人物线：- 姓名：…」为依据**：人物线写的是谁的遭遇/变化就只能写到谁名下；「内容」只是整章概括，多人概括里如果和人物线冲突，以人物线为准，不能从概括里把其他人的动作拆给这个角色；人物线没有提到的经历不要补到某个人身上。\n\
- 每一条成长/转折都必须能在【逐章素材】或原文中找到明确出现这个人名的依据；能写出处就写「（第N章）」；素材只说「他/她/对方/那人」或称谓分不清是谁时，不要猜给某个角色，宁可不写或标「待定」，也不能串人。\n\
- 关键阶段的「涉及人物」和「遇到谁/发生什么」也按同样归属：谁做的事、谁的结果就写谁，不要把甲的事件写成乙的事件。\n\n\
【所有记忆卡和蓝图的人物归属硬规则（必须遵守）】\n\
- 人物状态：每人一块只写这个人的状态/经历/关系/目标，不能把别人的经历、关系、子女、师承、后果写进这一块；\n\
- 前情摘要/故事线：写事件必须用原文/逐章素材里明确的标准姓名，写清谁做了什么；不能因为多人在同一段里就把甲做的事写成乙做的；\n\
- 逐章素材里用「他/她/对方/那人」或称谓分不清是谁时，不要猜测归属；宁可不写或写待定，也不能串人；\n\
- 续写蓝图的关键阶段和重要人物成长同样按人名归属，优先采用逐章素材的「人物线」；\n\
严格按下面 {} 个小标题输出，标题各占一行，不要输出别的内容：\n
【设定卡】\n世界观、时代、地点、力量/社会规则、主要势力、这本书的写法和腔调，\
每条一行，只写原文里真的出现过的，不要编。\n
【人物状态】\n每人一块，格式：\n## 姓名\n- 性别：…（原文没直说时按称呼/代词/身份/关系上下文推断「男」或「女」；完全无依据写「不详」）\n- 年龄：…（结尾时的年龄或出生年；原文没明说时按身份/辈分/亲属/学校/工作/时间线推断约数或范围，如「约30岁」「16-18岁」；完全无依据写「不详」）\n- 身份：…\n- 位置：…\n
- 状态：[进行中] 具体事实（第N章）\n- 状态：[未开始] 计划/约定（第N章）\n
- 状态：[已终结] 或 [不可逆] 具体事实（第N章）\n
- 目标：…\n- 关系：…\n
只写结尾时的最新状态；死了或退场的用 [已终结]/[不可逆] 标清；\
事实尽量带章号（第N章），拿不准就不要编章号。\
**人物状态里的性别和年龄不要因为原文没明说就整项留空：必须根据上下文合理推断补全（性别写男/女，年龄写约数或范围，不要编造精确事实），只有完全没有任何线索才写「不详」；设定卡仍只写原文出现过的，不要编设定。**\n
【前情摘要】\n按时间顺序讲清楚到结尾为止发生过什么，保留所有没揭晓的伏笔、\
约定、悬念和人物动机，不超过 1500 个汉字。\n
{}\n
{}",
        head, titles, tail, n_sections, NOVEL_PLOT_FMT,
        if cont { NOVEL_BLUEPRINT_IMPORT_FMT } else { "" }
    ));
    if !cont {
        out = out.replace(
            "现在要接着它往下续写。",
            "现在只反推已有长期记忆（不规划后续续写）。",
        );
    }
    out
}
