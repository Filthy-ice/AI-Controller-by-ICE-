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

fn strip_card_heading(raw: &str, key: &str) -> String {
    let mut txt = raw.trim().to_string();
    let headers = [
        format!("【{}】", key),
        format!("# {}", key),
        format!("## {}", key),
    ];
    for h in headers {
        if let Some(rest) = txt.strip_prefix(&h) {
            txt = rest
                .trim_start_matches([':', '：', '\n', '\r', ' ', '\t'])
                .trim()
                .to_string();
            break;
        }
    }
    txt
}

fn update_one_card(
    name: &str,
    key: &str,
    current: &str,
    rule: &str,
    batch: &str,
) -> Result<String, String> {
    let base = format!(
        "你是《{}》的章节计划临时记忆卡维护员。下面【当前临时{}】是上一批计划推进后的副本（只供排计划使用，不是正式卡），【本批新排章节计划】是刚确定的 10 章计划。\\n\\
请把本批计划里已经确定发生的事实更新进【{}】，输出更新后的完整{}正文（只输出正文，不要输出标题、解释、代码块）。\\n\\
规则：\\n\\
1. 只根据本批计划更新，不编造计划没写的事；旧卡与本批计划冲突时以本批计划为最新状态，但已经发生/已经确认的事实不能倒退或删除，同一事实不要重复堆叠；临时状态（如怀孕/受伤/在逃/昏迷/未确认）在本批终结后必须更新为终结后的最新状态，不得把已终结的临时状态继续保留为当前状态，已发生事实保留但状态字段要前进；\\n\\
2. {}；\\n\\
3. 保留所有已有条目里的关键既定事实和未终结内容，只做必要的更新/追加；输出不要截断。\\n\\n\\
【当前临时{}】\\n{}\\n\\n【本批新排章节计划】\\n{}",
        name, key, key, key, rule, key, current, batch
    );
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\\n\\n【上一次输出不合格：{}】请重新输出完整的{}正文，不要截断、不要漏内容。",
                base, last_err, key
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
        let body = strip_card_heading(&r.text, key);
        if body.is_empty() {
            last_err = format!("{}输出为空", key);
            continue;
        }
        return Ok(body);
    }
    Err(format!(
        "更新{}失败：{}",
        key,
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}

/// 用模型把一批已生成的章节计划滚进临时记忆卡副本；按卡分别更新，失败返回 Err（旧副本保持不动）。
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

    let new_state = update_one_card(
        name,
        "人物状态",
        &cards.state,
        "人物状态：保留所有已有的人物块、旧状态里的关键既定事实和未终结状态，把本批发生的变化更新成当前状态/位置/关系/目标；已终结的临时状态要前进到终结后的状态，不得继续当作当前状态",
        &batch,
    )?;
    let new_summary = update_one_card(
        name,
        "前情摘要",
        &cards.summary,
        "前情摘要：按时间顺序累计已排剧情，保留关键既定事实、未解决线索和人物变化，不要丢掉旧摘要里的关键事实",
        &batch,
    )?;
    let new_plot = update_one_card(
        name,
        "故事线",
        &cards.plot,
        "故事线：更新主线进度/已发生/在跑的线索/下一章接点，保留未回收线索",
        &batch,
    )?;
    let new_other = if cards.other.trim().is_empty() {
        cards.other.clone()
    } else {
        update_one_card(
            name,
            "其他",
            &cards.other,
            "其他：保留有用信息并补充本批新增；没有就保持（暂无）",
            &batch,
        )
        .unwrap_or_else(|_| cards.other.clone())
    };

    cards.state = new_state;
    cards.summary = new_summary;
    cards.plot = new_plot;
    cards.other = new_other;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn 临时状态终结措辞守卫() {
        let src = include_str!("plan_state.rs");
        assert!(
            src.contains("已终结的临时状态"),
            "记忆卡更新规则缺「已终结的临时状态」措辞"
        );
        assert!(
            src.contains("状态字段要前进"),
            "规则1缺临时状态终结后的状态前进短句"
        );
        assert!(
            src.contains("要前进到终结后的状态，不得继续当作当前状态"),
            "人物状态 rule 缺终结状态前进同义短句"
        );
    }
}
