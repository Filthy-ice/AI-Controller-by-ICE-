//! n06::novel_plot_card
use super::*;

// ---------------------------------------------------------------- 6922

/// 旧版 `_novel_plot_card`：故事线卡掐头留尾（开头「主线」＋结尾「下一章接点」最有用）。
pub fn _novel_plot_card(d: &Path, max_chars: usize) -> String {
    let mut txt = _read(&d.join("故事线.md"));
    let other = _read(&d.join("其他.md")).trim().to_string();
    if !other.is_empty() {
        txt = format!("{}\n\n{}", txt.trim_end(), other);
    }
    let _ = max_chars;
    txt
}
