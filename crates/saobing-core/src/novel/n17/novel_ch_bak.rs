//! n17::novel_ch_bak
use super::*;

// ---------------------------------------------------------------- 14592 _novel_ch_bak

/// 旧版 `_novel_ch_bak`：改前的整章原版存在哪儿。同一秒连着跑两次也不盖掉上一份——
/// 这份留底是他"改坏了能还原"唯一的底，丢了就真没了。
pub fn _novel_ch_bak(bak_dir: &Path, fn_: &str) -> PathBuf {
    let stem = if fn_.ends_with(".md") {
        &fn_[..fn_.len() - 3]
    } else {
        fn_
    };
    let ts = stamp_short();
    let mut bak = bak_dir.join(format!("{}.{}.md", stem, ts));
    let mut k = 2;
    while bak.exists() {
        bak = bak_dir.join(format!("{}.{}-{}.md", stem, ts, k));
        k += 1;
    }
    bak
}
