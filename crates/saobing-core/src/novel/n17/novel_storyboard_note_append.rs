//! n17::novel_storyboard_note_append
use super::*;

// ---------------------------------------------------------------- 14636 _novel_storyboard_note_append

/// 旧版 `_novel_storyboard_note_append`：往这一章的分镜关联文件末尾追加一行标记（物表本身一个字不动）。
/// 文件不在（分镜没算出来过）就没什么可标，跳过。
pub fn _novel_storyboard_note_append(name: &str, no: i64, line_txt: &str) {
    let Some(p) = _novel_storyboard_find(name, no) else {
        return;
    };
    let txt = _read(&p).trim_end().to_string();
    if !txt.contains(line_txt.trim()) {
        let _ = _write(&p, &format!("{}\n{}\n", txt, line_txt.trim_end()));
    }
}
