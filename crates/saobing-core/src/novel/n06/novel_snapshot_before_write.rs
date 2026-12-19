//! n06::novel_snapshot_before_write
use super::*;

// ---------------------------------------------------------------- 7294

/// 旧版 `novel_snapshot_before_write`：动笔前把会随这一章变的卡整张存一份。
pub fn novel_snapshot_before_write(name: &str, n: u64) -> bool {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return false;
    }
    let dst = _prewrite_dir(name, n);
    let _ = std::fs::create_dir_all(&dst);
    let mut files: Vec<String> = SNAP_CARDS.iter().map(|s| s.to_string()).collect();
    files.push("novel.json".to_string());
    files.push(CKPT_FILE.to_string());
    for fn_ in files {
        let p = d.join(&fn_);
        if p.is_file() {
            copy2(&p, &dst.join(&fn_));
        }
    }
    if let Some(a0) = novel_cast_anchor(name) {
        let cp = style_cast_file(&a0);
        if cp.is_file() {
            copy2(&cp, &dst.join("_人物表.json"));
        }
    }
    true
}
