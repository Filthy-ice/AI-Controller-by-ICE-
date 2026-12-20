//! 旧版 llama-console.py 5550–6674 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 常量（旧版名）
const VOL_LINE_MAX: usize = 700; // NOVEL_VOL_LINE_MAX
const PLAN_TITLE_MAX: usize = 20; // NOVEL_PLAN_TITLE_MAX
const PLAN_ROWS_MAX: usize = 400; // NOVEL_PLAN_ROWS_MAX
const PLAN_AUDIT_MAX: usize = 60; // NOVEL_PLAN_AUDIT_MAX
const PLAN_AUDIT_COVER: f64 = 0.5; // NOVEL_PLAN_AUDIT_COVER

const OUTLINE_ORDER: [&str; 5] = ["全书计划", "章节计划", "已写章节", "已写计划", "原书目录"];
const OUTLINE_FREE: [&str; 2] = ["全书计划", "章节计划"];
const OUTLINE_LOCKED: [&str; 3] = ["已写章节", "已写计划", "原书目录"];

// ---------------------------------------------------------------- 小工具（旧版嵌套/行内写法的翻译）

mod outline;
mod plan_clean;
mod plan_rows;
mod tools;
mod volume;
mod volume_apply;
pub use outline::*;
pub use plan_clean::*;
pub use plan_rows::*;
pub use tools::*;
pub use volume::*;
pub use volume_apply::*;
