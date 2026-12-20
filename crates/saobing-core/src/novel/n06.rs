//! 旧版 llama-console.py 6674–8026 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---------------------------------------------------------------- 本片常量（旧版 6674–7423 段）

/// 旧版 `NOVEL_PREWRITE`：动笔前快照目录。
pub const NOVEL_PREWRITE: &str = ".写前";

/// 旧版 `NOVEL_CH_HEAD`：章回体章标题（`re.M | re.I`）。
pub const NOVEL_CH_HEAD: &str = r"(?im)^[ \t　]*(?:第\s*[0-9零一二三四五六七八九十百千两]+\s*[章节回卷篇]|序章|序言|楔子|引子|尾声|终章|后记|番外|Chapter\s+\d+)[^\n]{0,40}$";

/// 旧版 `NOVEL_HEAD_MIN`：命中少于 3 处不像章标题，当成巧合。
pub const NOVEL_HEAD_MIN: usize = 3;

/// 旧版 `NOVEL_SUM_BATCH_CHARS`：一批喂给模型的原文字数上限。
pub const NOVEL_SUM_BATCH_CHARS: usize = 45000;

/// 旧版 `NOVEL_SUM_CHAP_CHARS`：一章最多喂这么多字。
pub const NOVEL_SUM_CHAP_CHARS: usize = 6000;

/// 旧版 `NOVEL_SUM_MAX_CHAPS`：只给最近这么多章补摘要。
pub const NOVEL_SUM_MAX_CHAPS: usize = 40;

/// 旧版 `NOVEL_SUM_PATHS`：并行的线程数。
pub const NOVEL_SUM_PATHS: usize = 1;

/// 旧版 `NOVEL_SUM_NAME_CHARS`：章名最长多少字。
pub const NOVEL_SUM_NAME_CHARS: usize = 28;

/// 大书/小书分界：超过这个章数或逐章素材超过材料上限就走大书分段滚动。
pub const NOVEL_BIG_BOOK_CHAPS: usize = 300;

/// 大书分段滚动汇总每个窗口最多/最少多少章。
pub const NOVEL_BIG_WINDOW_CHAPS: usize = 80;

/// 大书分段滚动汇总每个窗口最多多少字素材。
pub const NOVEL_BIG_WINDOW_CHARS: usize = 25000;

/// 旧版 `NOVEL_ROLLBACK_CARDS`：删章回退要按章号抠的三张卡。
pub const NOVEL_ROLLBACK_CARDS: [&str; 3] = ["大纲", "故事线", "前情摘要"];

/// 旧版 `NOVEL_SNAP_CARDS`（15927 行那份口径）：动笔前快照要整张存的卡。
const SNAP_CARDS: [&str; 9] = [
    "设定卡.md",
    "人物状态.md",
    "大纲.md",
    "章节计划.md",
    "前情摘要.md",
    "故事线.md",
    "其他.md",
    "开书备注.md",
    "伏笔清单.md",
];

// ---------------------------------------------------------------- 文本小工具（按 chars 语义）

fn drop_last_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let end = c.len().saturating_sub(n);
    c[..end].iter().collect()
}

/// 旧版 `re.split(r"(?<=[…])", s)`：在每个分隔字之后断开、分隔字留在前一段。

/// `re.match(r"^第\s*(\d+)", ln)` 的章号。
fn lead_num(ln: &str) -> Option<u64> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)").unwrap());
    re.captures(ln)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

/// 从 `text` 里取 `start_tag` 之后、下一个 `end_tag` 之前的那段（没有 end_tag 就取到结尾）。
fn find_section_between(text: &str, start_tag: &str, end_tag: &str) -> Option<String> {
    let i = text.find(start_tag)?;
    let rest_start = i + start_tag.len();
    let rest = &text[rest_start..];
    match rest.find(end_tag) {
        Some(j) => Some(rest[..j].to_string()),
        None => Some(rest.to_string()),
    }
}

/// 目录搬移：先试 rename，跨设备就递归拷贝再删源。

fn copy2(src: &Path, dst: &Path) {
    if let Some(p) = dst.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::copy(src, dst);
}

mod blueprint_stage;
pub use blueprint_stage::*;
mod blueprint_regex;
pub use blueprint_regex::*;
mod ch_heads;
mod import_plan_judged_finished;
mod novel_archive_path;
mod novel_chapter_no;
mod novel_cleanup_partial;
mod novel_create;
mod novel_drop_empty_book;
mod novel_extend_outline;
mod novel_memory_prompt;
mod novel_plot_card;
mod novel_refresh_prewrite;
mod novel_restore_prewrite;
mod novel_rollback_chapter;
mod novel_snapshot_before_write;
mod novel_sum_batches;
mod plan_audit;
mod plan_chunk;
mod plan_state;
mod plan_volume;
mod plot_refresh_happened;
mod prune_stale_prewrite;
pub use ch_heads::*;
pub use import_plan_judged_finished::*;
pub use novel_archive_path::*;
pub use novel_chapter_no::*;
pub use novel_cleanup_partial::*;
pub use novel_create::*;
pub use novel_drop_empty_book::*;
pub use novel_extend_outline::*;
pub use novel_memory_prompt::*;
pub use novel_plot_card::*;
pub use novel_refresh_prewrite::*;
pub use novel_restore_prewrite::*;
pub use novel_rollback_chapter::*;
pub use novel_snapshot_before_write::*;
pub use novel_sum_batches::*;
pub use plan_audit::*;
pub use plan_chunk::*;
pub use plan_state::*;
pub use plan_volume::*;
pub use plot_refresh_happened::*;
pub use prune_stale_prewrite::*;
