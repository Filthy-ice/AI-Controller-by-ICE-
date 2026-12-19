//! n06::novel_restore_prewrite
use super::*;

// ---------------------------------------------------------------- 7339

/// 旧版 `_novel_restore_prewrite`：删章时动笔前留过快照就整张还原 → 还原了几样。
pub fn _novel_restore_prewrite(name: &str, n: u64) -> usize {
    let d = _novel_dir(name);
    let snap = _prewrite_dir(name, n);
    if !snap.is_dir() {
        return 0;
    }
    let mut got: Vec<String> = Vec::new();
    let mut files: Vec<String> = SNAP_CARDS.iter().map(|s| s.to_string()).collect();
    files.push("novel.json".to_string());
    files.push(CKPT_FILE.to_string());
    for fn_ in files {
        let p = snap.join(&fn_);
        if p.is_file() {
            copy2(&p, &d.join(&fn_));
            got.push(fn_);
        }
    }
    let cp = snap.join("_人物表.json");
    if cp.is_file() {
        if let Some(a0) = novel_cast_anchor(name) {
            copy2(&cp, &style_cast_file(&a0));
            got.push("人物表".to_string());
        }
    }
    if !got.is_empty() {
        act_log(
            "小说工坊",
            &format!(
                "《{}》删第 {} 章，记忆按动笔前快照整张还原：{}",
                name,
                n,
                got.join("、")
            ),
        );
    }
    got.len()
}
