//! n08::novel_set_genre
use super::*;

// ---------------------------------------------------------------- 8497

/// 旧版 `novel_set_genre`：已导入的书补填／改类型（读改写整个 meta）。
pub fn novel_set_genre(name: &str, genre: &str) -> (bool, String) {
    let g = genre.trim();
    let mut meta = novel_meta(name);
    meta["genre"] = json!(g);
    let _ = _novel_save_meta(name, &meta);
    act_log(
        "小说工坊",
        &format!(
            "《{}》类型改为「{}」",
            name,
            if g.is_empty() { "（清空）" } else { g }
        ),
    );
    if g.is_empty() {
        (
            true,
            format!("《{}》的类型已清空，之后提示词不再带类型行", name),
        )
    } else {
        (
            true,
            format!(
                "《{}》类型已改为「{}」（之后反推、建人物表、写章的提示词都会带上）；\
留空的那本不受影响",
                name, g
            ),
        )
    }
}
