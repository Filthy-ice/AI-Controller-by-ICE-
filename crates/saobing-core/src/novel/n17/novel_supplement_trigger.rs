//! n17::novel_supplement_trigger
use super::*;

// ---------------------------------------------------------------- 14616 novel_supplement_trigger

/// 旧版 `novel_supplement_trigger`：（12-05 新口径）这一章该不该走「补写」？→ (该不该, 为什么)。
/// 他的原话："如果我是补写，那么必然是已有的章节，我要补写必然是章节描述修改了，
/// 场景什么的可能有增加……补写是必然要拆出来新增的场景和时间线，在原文后面用
/// 同样的文笔补写。" 所以只有两种扳机：
/// ① 他改了这一章的任务单——分镜文件里存的任务单指纹 ≠ 当前大纲里这一行的指纹；
/// ② 要求框里字面写了「补写／往下续／加场景」。
/// 纯粹"字数不够"不再是补写的理由（那是「写下一章」流程里整章润色的事）。
pub fn novel_supplement_trigger(name: &str, n: i64, note: &str) -> (bool, String) {
    let row = _novel_storyboard_row_text(name, n, None);
    let mut old_fp = String::new();
    let mut kind = String::new();
    if !row.is_empty() {
        let (_sec, fp, kd) = _novel_storyboard_load(name, n);
        old_fp = fp;
        kind = kd;
    }
    let fp_now = if !row.is_empty() {
        sha1_hex8(row.as_bytes())
    } else {
        String::new()
    };
    if !old_fp.is_empty() && kind == "task" && !fp_now.is_empty() && old_fp != fp_now {
        return (
            true,
            format!("任务单改了（分镜指纹 {} ≠ 现在 {}）", old_fp, fp_now),
        );
    }
    if Regex::new(r"补写|往下续|加场景").unwrap().is_match(note) {
        return (true, "要求里点名要补写".to_string());
    }
    (false, "任务单没变、要求里也没说要补写：没动".to_string())
}
