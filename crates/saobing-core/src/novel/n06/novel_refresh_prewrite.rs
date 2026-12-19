//! n06::novel_refresh_prewrite
use super::*;

// ---------------------------------------------------------------- 7314

/// 旧版 `novel_refresh_prewrite`：手动保存卡/大纲/人物表后，同步进最新一章的动笔前快照。
pub fn novel_refresh_prewrite(name: &str, files: &[&str], cast: bool) -> bool {
    let d = _novel_dir(name);
    let mut nos: Vec<u64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as u64))
        .collect();
    if nos.is_empty() {
        return false;
    }
    nos.sort();
    let snap = _prewrite_dir(name, *nos.last().unwrap());
    if !snap.is_dir() {
        return false;
    }
    let mut got: Vec<String> = Vec::new();
    for fn_ in files {
        let p = d.join(fn_);
        if p.is_file() {
            copy2(&p, &snap.join(fn_));
            got.push((*fn_).to_string());
        }
    }
    if cast {
        if let Some(a0) = novel_cast_anchor(name) {
            let cp = style_cast_file(&a0);
            if cp.is_file() {
                copy2(&cp, &snap.join("_人物表.json"));
                got.push("人物表".to_string());
            }
        }
    }
    !got.is_empty()
}
