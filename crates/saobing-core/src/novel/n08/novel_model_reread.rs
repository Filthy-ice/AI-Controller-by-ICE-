//! n08::novel_model_reread
use super::*;

// ---------------------------------------------------------------- 8392

/// 旧版 `novel_model_reread`：让模型把能做的都做了：逐章提料 → 混总落盘 → 拆成最终记忆卡。
/// QCK-297：`cards_only=true` 时记忆卡写盘即停（蓝图/计划尾巴留给分段导入 ▶ 续跑），
/// 返回 (ok, msg, bp_raw, plan_raw)。
pub fn novel_model_reread(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    parts: Option<&[(String, String)]>,
    titles: Option<&[String]>,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    cards_only: bool,
) -> (bool, String, String, String) {
    let _lock = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(_) => return (false, novel_lock_msg(name), String::new(), String::new()),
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
        cards_only,
    )
}
