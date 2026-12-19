//! n06::novel_rollback_chapter
use super::*;

// ---------------------------------------------------------------- 7399

/// 旧版 `novel_rollback_chapter`：删章回退 ＋ 回退完再对一遍账。
pub fn novel_rollback_chapter(name: &str, path: &Path) -> (bool, String) {
    let (ok, msg) = _novel_rollback_chapter_raw(name, path);
    let mut msg = msg;
    let nxt: Option<u64> = novel_context(name)["next_no"].as_u64();
    let rm = novel_audit_residue(name, nxt);
    if !rm.is_empty() {
        msg = if msg.is_empty() {
            rm
        } else {
            format!("{}；{}", msg, rm)
        };
    }
    (ok, msg)
}

/// 删一章：只允许删最新一章；先把正文挪进 回收站/（hard=false）或彻底删掉，
/// 再回退记忆卡/人物表/伏笔/分镜等（旧界面删章口径）。
pub fn novel_delete_chapter(name: &str, path: &Path, hard: bool) -> (bool, String) {
    let Some(this) = novel_chapter_no(path) else {
        return (
            false,
            "文件名里没有章号（得是 第008章·xxx.md 这种），程序不知道要回退第几章的记忆"
                .to_string(),
        );
    };
    let chs = novel_chapters(name);
    let Some(max_no) = chs.iter().filter_map(|p| novel_chapter_no(p)).max() else {
        return (false, format!("《{}》还没有章节", name));
    };
    if this != max_no {
        return (
            false,
            format!(
                "只能删最新一章（这本书现在最新是第 {} 章），第 {} 章后面还有正文。\n
要删它就先把它后面的章一章一章删掉——中间抽掉一章会留下编号空缺，\
记忆卡也回不到写它之前的状态。",
                max_no, this
            ),
        );
    }
    if !path.is_file() {
        return (false, format!("找不到这一章的正文文件：{}", path.display()));
    }
    let d = _novel_dir(name);
    let base = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = base.strip_suffix(".md").unwrap_or(&base).to_string();
    let move_msg = if hard {
        if let Err(e) = std::fs::remove_file(path) {
            return (false, format!("删正文文件失败：{e}"));
        }
        format!("{} 已彻底删除（没进回收站）", stem)
    } else {
        let trash = d.join(TRASH);
        if let Err(e) = std::fs::create_dir_all(&trash) {
            return (false, format!("建回收站目录失败：{e}"));
        }
        let mut dst = trash.join(&base);
        let mut k = 2usize;
        while dst.exists() {
            dst = trash.join(format!("{}.{}.md", stem, k));
            k += 1;
        }
        if let Err(e) = std::fs::rename(path, &dst) {
            return (false, format!("{} 挪进回收站失败：{e}", stem));
        }
        format!("{} 已挪到 回收站/", stem)
    };
    let (ok, msg) = novel_rollback_chapter(name, path);
    let joined = if msg.is_empty() {
        move_msg
    } else {
        format!("{}\n{}", move_msg, msg)
    };
    (ok, joined)
}

#[cfg(test)]
mod import_state_tests {
    use super::*;

    #[test]
    fn import_prompt_requests_new_state_card_format() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let p = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(p.contains("## 姓名"));
        assert!(p.contains("- 状态：[进行中]"));
        assert!(p.contains("每人一块"));
        assert!(!p.contains("每个人物一行"));
    }

    #[test]
    fn import_prompt_without_continuation_omits_plan() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let off = _novel_memory_prompt("测试书", &parts, "", false, "");
        assert!(!off.contains("【续写蓝图】"));
        assert!(!off.contains("总章数："));
        assert!(off.contains("不规划后续续写"));
        let on = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(on.contains("【续写蓝图】"));
        assert!(on.contains("总章数："));
    }

    #[test]
    fn import_prompt_embeds_author_idea_and_blueprint() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let p = _novel_memory_prompt("测试书", &parts, "", true, "阿明接家业；小满最后考上大学");
        assert!(p.contains("阿明接家业；小满最后考上大学"));
        assert!(p.contains("【续写蓝图】"));
        assert!(p.contains("时间跨度"));
        assert!(p.contains("【原书现状】原书共 1 章"));
        assert!(p.contains("重要人物成长"));
        assert!(p.contains("关键阶段"));
        assert!(p.contains("作者想法里明确写到的人物"));
    }

    #[test]
    fn import_plan_judged_finished_parses() {
        assert!(_import_plan_judged_finished("已完结：是\n"));
        assert!(!_import_plan_judged_finished("已完结：否\n总章数：50\n"));
        assert!(!_import_plan_judged_finished(""));
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let on = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(on.contains("已完结：是"));
        assert!(on.contains("已完结：否"));
    }

    #[test]
    fn import_state_card_falls_back_to_new_block_format() {
        let old = "张三｜男｜学生｜学校｜正常｜想毕业｜父子｜无";
        let fmt = novel_state_fmt(old);
        assert!(fmt.contains("## 张三"));
        assert!(fmt.contains("- 状态：正常"));
    }
}
