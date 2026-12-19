//! n08::novel_group_line
use super::*;

// ---------------------------------------------------------------- 8095

/// 旧版 `_novel_group_line`：从一组素材里机械摘一行（章名/内容）：只做定位，一个字不改。
pub fn _novel_group_line(raw: &str, key: &str) -> String {
    let re = Regex::new(&format!(r"(?m)^\s*{}[:：]\s*(.+)$", regex::escape(key))).unwrap();
    re.captures(raw)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}
