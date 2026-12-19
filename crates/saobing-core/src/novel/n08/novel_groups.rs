//! n08::novel_groups
use super::*;

// ---------------------------------------------------------------- 8073

/// 旧版 `_novel_groups`：把一批模型原话按「章名：」切回组，用批次边界对章号。
pub fn _novel_groups(raw: &str, items: &[(usize, String, String)]) -> Option<Vec<String>> {
    if raw.trim().is_empty() {
        return None;
    }
    let split_re = Regex::new(r"(?m)^\s*章名[:：]").unwrap();
    let parts: Vec<&str> = split_re.split(raw).collect();
    let gs: Vec<String> = parts
        .iter()
        .skip(1)
        .map(|c| format!("章名：{}", c.trim()))
        .collect();
    if items.len() == 1 {
        if gs.len() > 1 {
            return Some(vec![gs.join("\n\n")]);
        }
        if gs.is_empty()
            && Regex::new(r"(?m)^\s*(内容|人物|伏笔)[:：]")
                .unwrap()
                .is_match(raw)
        {
            return Some(vec![format!(
                "章名：（这一组模型没交章名，按内容自己起一个）\n{}",
                raw.trim()
            )]);
        }
    }
    if gs.len() == items.len() {
        Some(gs)
    } else {
        None
    }
}
