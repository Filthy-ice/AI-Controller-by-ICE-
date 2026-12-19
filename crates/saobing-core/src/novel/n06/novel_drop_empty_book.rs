//! n06::novel_drop_empty_book
use super::*;

// ---------------------------------------------------------------- 7275

/// 新建作品失败/取消时，空壳直接彻底删除，不进回收站/未完成/。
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
    match std::fs::remove_dir_all(&d) {
        Ok(()) => "；没建完的空书已彻底删除（不进回收站）".to_string(),
        Err(_) => String::new(),
    }
}
