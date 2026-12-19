//! n08::novel_rebuild_memory
use super::*;

// ---------------------------------------------------------------- 8681

/// 旧版 `novel_rebuild_memory`：从头重压长期记忆：把每一章重新喂一遍。
pub fn novel_rebuild_memory(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节", name));
    }
    let d = _novel_dir(name);
    let ts = stamp_short();
    let bak_dir = d
        .join("回收站")
        .join("修改前")
        .join(format!("重压记忆.{}", ts));
    let _ = std::fs::create_dir_all(&bak_dir);
    for fn_ in ["前情摘要.md", "人物状态.md", "故事线.md", "其他.md"] {
        let p = d.join(fn_);
        if p.is_file() {
            let _ = std::fs::copy(&p, bak_dir.join(fn_));
        }
    }
    for (fn_, key) in [
        ("前情摘要.md", "前情摘要"),
        ("人物状态.md", "人物状态"),
        ("故事线.md", "故事线"),
    ] {
        let _ = _write(&d.join(fn_), &format!("# {}\n\n（正在从头重压）\n", key));
    }
    let tl_old = d.join(TIMELINE_FILE);
    if tl_old.is_file() {
        let _ = std::fs::copy(&tl_old, bak_dir.join(TIMELINE_FILE));
    }
    let _ = timeline_clear(name);
    for (i, p) in chs.iter().enumerate() {
        let i = i + 1;
        if stop() {
            return (
                false,
                format!("已在第 {} 章取消：记忆只覆盖到第 {} 章", i, i - 1),
            );
        }
        progress(
            &format!("重压记忆：{} / {} 章《{}》…", i, chs.len(), file_name_of(p)),
            0.05 + 0.9 * (i as f64 - 1.0) / chs.len() as f64,
        );
        let (ok, msg) = novel_update_memory(name, p, progress);
        if !ok {
            return (false, format!("压到第 {} 章时出错：{}", i, msg));
        }
    }
    let (plan_ok, plan_msg) = novel_timeline_plan_sync(name);
    act_log(
        "小说工坊",
        &format!("《{}》重压记忆完成：{} 章全部重放", name, chs.len()),
    );
    (
        true,
        format!(
            "《{}》的长期记忆已从头重压：{} 章全部重放过{}{}",
            name,
            chs.len(),
            if plan_ok && !plan_msg.is_empty() {
                format!("；{}", plan_msg)
            } else {
                String::new()
            },
            if !plan_ok && !plan_msg.is_empty() {
                format!("；⚠ 计划时间线：{}", plan_msg)
            } else {
                String::new()
            }
        ),
    )
}
