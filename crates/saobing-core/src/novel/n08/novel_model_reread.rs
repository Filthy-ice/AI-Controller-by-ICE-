//! n08::novel_model_reread
use super::*;

// ---------------------------------------------------------------- 8392

/// 旧版 `novel_model_reread`：让模型把能做的都做了：逐章提料 → 混总落盘 → 拆成最终记忆卡。
pub fn novel_model_reread(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    parts: Option<&[(String, String)]>,
    titles: Option<&[String]>,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let _lock = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(_) => return (false, novel_lock_msg(name)),
    };
    _novel_model_reread(
        name,
        progress,
        stop,
        parts,
        titles,
        cont,
        author_idea,
        blueprint_cb,
    )
}
