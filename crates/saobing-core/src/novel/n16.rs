//! 旧版 llama-console.py 13442–14191 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版同名常量，本片自留一份）

/// 旧版 `NOVEL_REQ_DONE`（13463）：实现度低于这个数就带着缺陷清单让它自己重写一遍。
const NOVEL_REQ_DONE: f64 = 0.95;
/// 旧版 `NOVEL_MAX_OUT`：单次请求最多要这么多输出 token。
const NOVEL_MAX_OUT: u64 = super::MAX_OUT;
/// 旧版 `NOVEL_CARD_NAMES`：记忆卡的七张卡名（顺序照旧版）。
const NOVEL_CARD_NAMES: [&str; 7] = [
    "设定卡",
    "人物状态",
    "大纲",
    "前情摘要",
    "故事线",
    "其他",
    "开书备注",
];
/// 旧版 `NOVEL_REQ_MAX_ITEMS`：一次最多验这几条，多了模型开始串行答错行。
const NOVEL_REQ_MAX_ITEMS: usize = 8;
/// 旧版 `NOVEL_REQ_ITEM_CAP`：短条目（任务单那种一句一场）可以一次多核到这几条。
const NOVEL_REQ_ITEM_CAP: usize = 11;
/// 旧版 `NOVEL_REQ_ITEM_CHARS`：单条检查点最多几个字。
const NOVEL_REQ_ITEM_CHARS: usize = 60;

// ---------------------------------------------------------------- 小工具

/// 取前 n 个字符（Python `s[:n]`）。

/// 旧版 `nw = lambda s: len(re.sub(r"\s", "", s))`：不算空白之后几个字。
fn nw(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

/// Python 真值判断。

/// Python `str(v)` 的近似：拼进字符串时用的显示形态。
fn disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

mod novel_req_hard;
mod novel_revise_problems;
pub use novel_req_hard::*;
pub use novel_revise_problems::*;
