//! n06::novel_drop_empty_book
use super::*;

// ---------------------------------------------------------------- 7275

/// 旧版 `novel_drop_empty_book`：新建作品失败/取消时，空壳移进 回收站/未完成/。
pub fn novel_drop_empty_book(name: &str) -> String {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return String::new();
    }
    if d.join("大纲.md").is_file()
        || d.join("章节计划.md").is_file()
        || !novel_chapters(name).is_empty()
    {
        return String::new();
    }
    let trash = novel_root().join(TRASH).join("未完成");
    let _ = std::fs::create_dir_all(&trash);
    let dst = trash.join(format!("{}.{}", name, stamp_short()));
    match fs_move(&d, &dst) {
        Ok(_) => "；没建完的空书已移到 回收站/未完成/".to_string(),
        Err(_) => String::new(),
    }
}
