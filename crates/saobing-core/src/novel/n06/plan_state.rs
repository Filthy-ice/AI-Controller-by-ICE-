//! n06::plan_state
//! 分批续排计划使用的临时记忆卡副本：只存在内存里，不写回正式记忆卡。
use super::*;

#[derive(Clone, Debug, Default)]
pub struct PlanTempCards {
    pub state: String,
    pub summary: String,
    pub plot: String,
    pub other: String,
}

impl PlanTempCards {
    pub fn from_book(name: &str) -> Self {
        let d = _novel_dir(name);
        PlanTempCards {
            state: _read(&d.join("人物状态.md")),
            summary: _read(&d.join("前情摘要.md")),
            plot: _read(&d.join("故事线.md")),
            other: _read(&d.join("其他.md")),
        }
    }
}

fn plan_cards_prompt(name: &str, cards: &PlanTempCards, batch: &str) -> String {
    format!(
        "你是《{name}》的章节计划临时记忆卡维护员。下面【当前临时记忆卡副本】来自已写章节 + 之前已排的章节计划，只用于排后续章节计划，不是正式记忆卡。\n\
请根据【本批新排章节计划】，把其中已经确定发生的事实、人物状态/关系/位置/认知变化、时间推进和新线索，更新进这四张临时卡副本，供下一批排计划继续使用。\n\
规则：\n\
1. 只根据本批计划更新，不编造计划没写的事；旧卡与本批计划冲突时，以本批计划为最新状态，但已经发生/已经确认的事实不能倒退或删除；\n\
2. 人物状态：保留所有已有的人物块、旧状态里的关键既定事实和未终结状态，把本批发生的变化更新成当前状态；同一事实不要重复堆叠；\n\
3. 前情摘要：按时间顺序累计已排剧情，保留关键既定事实、未解决线索和人物变化；不要丢掉旧摘要里的关键事实，不要重复堆叠；\n\
4. 故事线：更新主线进度/已发生/在跑的线索/下一章接点；保留未回收线索；\n\
5. 其他：保留有用信息并补充本批新增；没有就写（暂无）。\n\
只输出下面四个标题及对应内容，顺序固定，不要解释、不要正文、不要代码块：\n\
【人物状态】\n……\n【前情摘要】\n……\n【故事线】\n……\n【其他】\n……\n\n\
【当前临时人物状态】\n{}\n\n【当前临时前情摘要】\n{}\n\n【当前临时故事线】\n{}\n\n【当前临时其他】\n{}\n\n【本批新排章节计划】\n{}",
        cards.state, cards.summary, cards.plot, cards.other, batch
    )
}

/// 用模型把一批已生成的章节计划滚进临时记忆卡副本；失败返回 Err（旧副本保持不动）。
pub fn update_plan_temp_cards(
    name: &str,
    cards: &mut PlanTempCards,
    batch_lines: &[String],
) -> Result<(), String> {
    if batch_lines.is_empty() {
        return Ok(());
    }
    let batch = batch_lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let base = plan_cards_prompt(name, cards, &batch);
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新输出完整的四个标题及更新后的卡片内容，不要漏标题、不要截断。",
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
            last_err = "更新输出被截断（finish=length）".to_string();
            continue;
        }
        let sec = sections(&r.text, &["人物状态", "前情摘要", "故事线", "其他"]);
        let ns = sec.get("人物状态").map(|s| s.trim()).unwrap_or("");
        let nsu = sec.get("前情摘要").map(|s| s.trim()).unwrap_or("");
        let npl = sec.get("故事线").map(|s| s.trim()).unwrap_or("");
        if ns.is_empty() || nsu.is_empty() || npl.is_empty() {
            last_err = "没有输出完整的【人物状态】【前情摘要】【故事线】段".to_string();
            continue;
        }
        cards.state = ns.to_string();
        cards.summary = nsu.to_string();
        cards.plot = npl.to_string();
        if let Some(no) = sec.get("其他").map(|s| s.trim()).filter(|s| !s.is_empty()) {
            cards.other = no.to_string();
        }
        return Ok(());
    }
    Err(format!(
        "临时记忆卡副本更新失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}
