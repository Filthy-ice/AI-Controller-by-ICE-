//! n08::novel_bak
use super::*;

// ---------------------------------------------------------------- 8035

/// 旧版 `_novel_bak`：覆盖前把旧卡挪进 回收站/修改前/记忆卡/；同一秒跑两次也不互相盖掉。
pub fn _novel_bak(d: &Path, fn_: &str, ts: &str) {
    let old = d.join(fn_);
    if !old.exists() || _read(&old).trim().is_empty() {
        return;
    }
    let stem = match fn_.strip_suffix(".md") {
        Some(s) => s.to_string(),
        None => fn_.to_string(),
    };
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let mut bak = bak_dir.join(format!("{}.{}.md", stem, ts));
    let mut k = 2;
    while bak.exists() {
        bak = bak_dir.join(format!("{}.{}-{}.md", stem, ts, k));
        k += 1;
    }
    let _ = _write(&bak, &_read(&old));
}
