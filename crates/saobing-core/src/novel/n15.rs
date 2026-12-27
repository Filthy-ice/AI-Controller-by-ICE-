//! 旧版 llama-console.py 12696–13441 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

// ---------------------------------------------------------------- 常量（旧版名）

/// 旧版 `NOVEL_CARD_NAMES`：书里那几张卡的名字。
pub const NOVEL_CARD_NAMES: [&str; 7] = [
    "设定卡",
    "人物状态",
    "大纲",
    "前情摘要",
    "故事线",
    "其他",
    "开书备注",
];

/// 旧版 `NOVEL_CARD_KEYS`：故事线卡里的段名（也是结构性行的开头）。
pub const NOVEL_CARD_KEYS: [&str; 7] = [
    "主线",
    "已发生",
    "在跑的线索",
    "下一章接点",
    "物品与资源",
    "时间线",
    "其他",
];

/// 旧版 `NOVEL_REQ_RANGE`：作者一句话里点名范围的「第16-20章」。
const NOVEL_REQ_RANGE: &str = r"(\d{1,4})\s*[-—~～至到]\s*(\d{1,4})\s*章";
/// 旧版 `NOVEL_REQ_ONE`：单点名的「16章」。
const NOVEL_REQ_ONE: &str = r"(\d{1,4})\s*章";
/// 旧版 `NOVEL_REQ_AFTER`：「16章之后」「从16章开始」。
const NOVEL_REQ_AFTER: &str =
    r"(\d{1,4})\s*章?\s*(?:之|以|往)?后|从\s*(\d{1,4})\s*章?\s*(?:开始|往下)";

/// 旧版 `NOVEL_REQ_MAX_ITEMS`：一次最多验这几条。
pub const NOVEL_REQ_MAX_ITEMS: usize = 8;
/// 旧版 `NOVEL_REQ_ITEM_CAP`：短条目（任务单那种一句一场）可以一次多核到这几条。
pub const NOVEL_REQ_ITEM_CAP: usize = 11;
/// 旧版 `NOVEL_REQ_ITEM_CHARS`：单条要求最多留这么多字。
pub const NOVEL_REQ_ITEM_CHARS: usize = 60;
/// 旧版 `NOVEL_AUDIT_TOKENS`：验收提示词的输出 token 基数。
pub const NOVEL_AUDIT_TOKENS: u64 = 3000;
/// 旧版 `NOVEL_REQ_COVER`：字面线索覆盖率低于这个数才算铁定没做到。
pub const NOVEL_REQ_COVER: f64 = 0.35;

/// 旧版 `NOVEL_REQ_STOP`：剥掉这些指令词再取字面线索。
const NOVEL_REQ_STOP: &str = r"(不要|不许|不能|不用|可以|应该|必须|一定|尽量|需要|记得|注意|麻烦|帮我|然后|接着|还有|以及|或者|如果|因为|所以|但是|就是|不是|这个|那个|一些|稍微|大约|左右|以内|改成|改为|写成|加到|加上|加进|补上|补充|去掉|删掉|删除|保留|保持|不变|原样|重写|改写|这一章|下一章|上一章|本章|开头|结尾|中间|字数|全文|正文|以下|如上|即可|就行)";

/// 旧版 `NOVEL_REQ_COMMON`：常见到哪儿都会命中的 2 字片段（拿它们当线索等于不验）。
pub const NOVEL_REQ_COMMON: [&str; 32] = [
    "一个", "我们", "什么", "这个", "那个", "但是", "然后", "自己", "没有", "已经", "现在", "时候",
    "知道", "地方", "东西", "他们", "你们", "心里", "声音", "有点", "一下", "一眼", "身上", "手里",
    "就是", "这么", "那么", "怎么", "一人", "时候", "两人", "说着",
];

/// 旧版 `AUDIT_SYS`：验收模型的系统提示词。
pub const AUDIT_SYS: &str = "你是中文网文审稿人，只按要求格式输出判定行，只用简体中文。";

/// 旧版 `NOVEL_REQ_EV_MATCH`：证据比对的宽松度（0.6）。
pub const NOVEL_REQ_EV_MATCH: f64 = 0.6;

/// 旧版 `NOVEL_MALE_WORDS`：男性用词表（源码用转义保存）。
pub const NOVEL_MALE_WORDS: [&str; 5] = [
    "\u{9e21}\u{5df4}",
    "\u{9634}\u{830e}",
    "\u{9633}\u{5177}",
    "\u{8089}\u{68d2}",
    "\u{9633}\u{7269}",
];
/// 旧版 `NOVEL_FEMALE_WORDS`：女性用词表（另有单字词，带负向 lookahead 排掉普通词）。
pub const NOVEL_FEMALE_WORDS: [&str; 4] = [
    "\u{9634}\u{5507}",
    "\u{9634}\u{6237}",
    "\u{5c0f}\u{7a74}",
    "\u{9634}\u{9053}",
];

// ---------------------------------------------------------------- 本片正则（lazy 编译）

static RE_REQ_RANGE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_REQ_ONE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_REQ_AFTER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_CHAP_LINE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_STOP: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_CJK_RUN: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_VERDICT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_QUOTE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_WHY: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_LATIN: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_BRACKET_HEAD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_HASH_HEAD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_STATE_NAME: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
static RE_STATE_SEX: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();

fn re_req_range() -> &'static Regex {
    RE_REQ_RANGE.get_or_init(|| Regex::new(NOVEL_REQ_RANGE).unwrap())
}
fn re_req_one() -> &'static Regex {
    RE_REQ_ONE.get_or_init(|| Regex::new(NOVEL_REQ_ONE).unwrap())
}
fn re_req_after() -> &'static Regex {
    RE_REQ_AFTER.get_or_init(|| Regex::new(NOVEL_REQ_AFTER).unwrap())
}
fn re_chap_line() -> &'static Regex {
    RE_CHAP_LINE.get_or_init(|| Regex::new(r"^\s*(?:-\s*)?第\s*(\d{1,4})\s*[章节回]").unwrap())
}
fn re_stop() -> &'static Regex {
    RE_STOP.get_or_init(|| Regex::new(NOVEL_REQ_STOP).unwrap())
}
fn re_cjk_run() -> &'static Regex {
    RE_CJK_RUN.get_or_init(|| Regex::new(r"[\x{4e00}-\x{9fff}]{2,}").unwrap())
}
fn re_verdict() -> &'static Regex {
    RE_VERDICT.get_or_init(|| {
        Regex::new(r"(写得不够|做得不够|没写|未写|做到了|没做到|部分做到|没违反|违反了)").unwrap()
    })
}
fn re_quote() -> &'static Regex {
    RE_QUOTE.get_or_init(|| Regex::new(r"原文[:：]\s*(.+)").unwrap())
}
fn re_why() -> &'static Regex {
    RE_WHY.get_or_init(|| Regex::new(r"差在哪[:：]\s*(.+)").unwrap())
}
fn re_latin() -> &'static Regex {
    RE_LATIN.get_or_init(|| Regex::new(r"[A-Za-z]{2,}").unwrap())
}
fn re_bracket_head() -> &'static Regex {
    RE_BRACKET_HEAD.get_or_init(|| Regex::new(r"^【[^】]{1,12}】\s*$").unwrap())
}
fn re_hash_head() -> &'static Regex {
    RE_HASH_HEAD.get_or_init(|| Regex::new(r"^#+\s*").unwrap())
}
fn re_state_name() -> &'static Regex {
    RE_STATE_NAME.get_or_init(|| Regex::new(r"^##\s*([^\s#]+)").unwrap())
}
fn re_state_sex() -> &'static Regex {
    RE_STATE_SEX.get_or_init(|| Regex::new(r"^[-*]\s*性别\s*[:：]\s*(男|女)").unwrap())
}

// ---------------------------------------------------------------- 小工具

fn n15_tchars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Python 真值判断（None／False／0／""／[]／{} 为假）。
fn n15_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Python `str.strip("｜|　 ")`：只剥这四种字符。
fn n15_strip_quote(s: &str) -> &str {
    s.trim_matches(|c: char| c == '｜' || c == '|' || c == '　' || c == ' ')
}

/// Python `re.sub(r"\s+", " ", s).strip()`：空白串压成一个空格。
fn n15_squeeze_ws(s: &str) -> String {
    let mut out = String::new();
    let mut in_ws = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(c);
            in_ws = false;
        }
    }
    out.trim().to_string()
}

/// 等价 Python `re.search(r"\{.*\}", t, re.S)` + `json.loads`：抠出最外层的 JSON 对象。
pub fn n15_json_obj(t: &str) -> Option<Value> {
    let start = t.find('{')?;
    let end = t.rfind('}')?;
    if end < start {
        return None;
    }
    serde_json::from_str::<Value>(&t[start..=end]).ok()
}

/// 等价 Python `str(v or "")`。
fn n15_py_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                String::new()
            }
        }
        Value::Number(n) => {
            if n.as_f64() == Some(0.0) {
                String::new()
            } else {
                n.to_string()
            }
        }
        other => other.to_string(),
    }
}

/// 等价 Python `int(v or 0)`（转换失败返回 None，调用方 continue）。
fn n15_int_opt(v: &Value) -> Option<i64> {
    match v {
        Value::Null => Some(0),
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Some(0)
            } else {
                t.parse::<i64>().ok()
            }
        }
        Value::Bool(b) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// Python `re.sub(r"\s", "", s)`：去掉所有空白。
fn n15_ws_free(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

// ---------------------------------------------------------------- 作者那句要求点名了哪几章

/// 旧版 `novel_req_chapters`：从作者那句要求里抽出他点名的章号 → (章号集合, 是不是"往后一直到结尾")。
/// 认不出章号就返回 (空集, false)：**猜不出来的要求不做命中校验**。
pub fn novel_req_chapters(note: &str) -> (HashSet<i64>, bool) {
    let t = note;
    let mut nums: HashSet<i64> = HashSet::new();
    let mut open_end = false;
    for m in re_req_range().captures_iter(t) {
        let mut a: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        let mut b: i64 = m.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        for x in a..=(b.min(9999)) {
            nums.insert(x);
        }
    }
    for m in re_req_after().captures_iter(t) {
        let g = m.get(1).or_else(|| m.get(2));
        if let Some(g) = g {
            if let Ok(v) = g.as_str().parse::<i64>() {
                nums.insert(v);
                open_end = true;
            }
        }
    }
    let rest = re_req_range().replace_all(t, "");
    for m in re_req_one().captures_iter(&rest) {
        if let Some(x) = m.get(1).and_then(|x| x.as_str().parse::<i64>().ok()) {
            nums.insert(x);
        }
    }
    (nums, open_end)
}

/// 旧版 `novel_chap_lines`：卡里属于这些章号的条目行（章号 → 那一行）。一行只算一次。
pub fn novel_chap_lines(txt: &str, nums: &HashSet<i64>, open_end: bool) -> BTreeMap<i64, String> {
    let mut out: BTreeMap<i64, String> = BTreeMap::new();
    let min_num = nums.iter().min().copied();
    for ln in txt.split('\n') {
        let Some(c) = re_chap_line().captures(ln) else {
            continue;
        };
        let n: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        let in_open = open_end && min_num.map(|m| n >= m).unwrap_or(false);
        if nums.contains(&n) || in_open {
            out.insert(n, n15_ws_free(ln));
        }
    }
    out
}

/// 旧版 `novel_card_added`：新长出来的章号有几个。
pub fn novel_card_added(old: &str, new: &str) -> Vec<String> {
    let mut olds: HashSet<i64> = HashSet::new();
    for ln in old.split('\n') {
        if let Some(c) = re_chap_line().captures(ln) {
            if let Some(v) = c.get(1).and_then(|x| x.as_str().parse::<i64>().ok()) {
                olds.insert(v);
            }
        }
    }
    let mut added: Vec<String> = Vec::new();
    for ln in new.split('\n') {
        if let Some(c) = re_chap_line().captures(ln) {
            let n: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            if !olds.contains(&n) {
                added.push(n15_ws_free(ln));
            }
        }
    }
    added
}

/// 旧版 `novel_card_hit`：作者点名要改的那几行，到底改了没有 → (点名行数, 真的变了几个)。
pub fn novel_card_hit(old: &str, new: &str, note: &str) -> (usize, usize) {
    let (nums, open_end) = novel_req_chapters(note);
    if nums.is_empty() {
        return (0, 0);
    }
    let a = novel_chap_lines(old, &nums, open_end);
    let b = novel_chap_lines(new, &nums, open_end);
    let mut hit = 0usize;
    let mut changed = 0usize;
    for (n, line) in a.iter() {
        hit += 1;
        match b.get(n) {
            Some(l) if l != line => changed += 1,
            _ => {}
        }
    }
    (hit, changed)
}

/// 旧版 `novel_card_leak`：模型把提示词本身的脚手架抄进卡里，照抄标记和别的卡名都算失败。
pub fn novel_card_leak(new: &str, card: &str) -> Vec<String> {
    let mut leaks: Vec<String> = Vec::new();
    for s in ["只读参考", "改完不能和它们打架", "作者的要求", "人名池"] {
        if new.contains(s) {
            leaks.push(s.to_string());
        }
    }
    let now_card = format!("现在的{}", card);
    if new.contains(&now_card) {
        leaks.push(now_card);
    }
    for s in ["== ", "【要改的卡", "没勾中的卡"] {
        if new.contains(s) {
            leaks.push(s.to_string());
        }
    }
    for c in NOVEL_CARD_NAMES {
        if c != card {
            let tag = format!("【{}】", c);
            if new.contains(&tag) {
                leaks.push(tag);
            }
        }
    }
    leaks
}

/// 旧版 `novel_card_lost`：改完一张卡，原来那些结构性行必须还在。
pub fn novel_card_lost(old: &str, new: &str) -> Vec<String> {
    let flat = n15_ws_free(new);
    let mut lost: Vec<String> = Vec::new();
    for ln in old.split('\n') {
        let s = ln.trim();
        let structural = s.starts_with('#')
            || NOVEL_CARD_KEYS.iter().any(|k| s.starts_with(k))
            || re_bracket_head().is_match(s);
        if !structural {
            continue;
        }
        let h0 = re_hash_head().replace(s, "");
        let h1 = h0.trim_matches(|c| c == '【' || c == '】');
        let head = h1
            .split('：')
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("")
            .trim();
        if !head.is_empty() && !flat.contains(&n15_ws_free(head)) {
            lost.push(head.to_string());
        }
    }
    lost
}

// ---------------------------------------------------------------- "严格按我的要求改"闸门

/// 旧版 `_req_norm`：比对用，只留汉字和字母数字。
pub fn _req_norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect()
}

/// 旧版 `novel_req_terms`：一条要求里的字面线索（剥掉指令词，再按 2 字片段取；太通用的丢掉）。
pub fn novel_req_terms(item: &str) -> HashSet<String> {
    let t = re_stop().replace_all(item, " ");
    let mut out: HashSet<String> = HashSet::new();
    for m in re_cjk_run().find_iter(&t) {
        let run: Vec<char> = m.as_str().chars().collect();
        if run.len() < 2 {
            continue;
        }
        for i in 0..run.len() - 1 {
            let g: String = [run[i], run[i + 1]].iter().collect();
            if !NOVEL_REQ_COMMON.contains(&g.as_str()) {
                out.insert(g);
            }
        }
    }
    out
}

/// 括号感知的条款切分：括号里（如「林晓梅（女，大家叫她林老师）」）的逗号顿号不切开，
/// 不然备注里的补充说明会被切成「大家叫她林老师）」这种碎句拿去当硬缺口。
pub fn split_req_clauses(src: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth: i32 = 0;
    for ch in src.chars() {
        match ch {
            '（' | '(' | '【' | '[' | '「' | '『' | '《' => {
                depth += 1;
                cur.push(ch);
            }
            '）' | ')' | '】' | ']' | '」' | '』' | '》' => {
                depth = (depth - 1).max(0);
                cur.push(ch);
            }
            '；' | ';' | '。' | '\n' | '，' | ',' | '、' | '！' | '!' | '？' | '?'
                if depth == 0 =>
            {
                if !cur.trim().is_empty() {
                    out.push(cur.clone());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// 作者要求里这种话是「约束」而不是「本章必须出现的事」：只核有没有违反。
pub fn req_is_constraint(txt: &str) -> bool {
    let t = n15_ws_free(txt);
    [
        "不许",
        "不能",
        "不要",
        "不得",
        "禁止",
        "只能",
        "保持",
        "别把",
        "别让",
        "别写",
        "按章节计划",
        "按大纲",
        "按计划",
        "照计划",
        "按原文",
        "自然写",
    ]
    .iter()
    .any(|k| t.contains(k))
}

/// 旧版 `novel_req_items`：作者那句话（＋大纲里这一章的计划这类隐含要求）拆成可核验的条目。
pub fn novel_req_items(note: &str, extra: &str) -> Vec<Value> {
    let parts: Vec<&str> = [note.trim(), extra.trim()]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
    let src = parts.join("\n");
    let mut items: Vec<Value> = Vec::new();
    let mut keys: Vec<(String, Vec<String>)> = Vec::new();
    for p in split_req_clauses(&src) {
        let p = n15_ws_free(&p);
        if p.chars().count() < 4 {
            continue;
        }
        let text = n15_tchars(&p, NOVEL_REQ_ITEM_CHARS);
        let mut terms: Vec<String> = novel_req_terms(&p).into_iter().collect();
        terms.sort();
        if keys.iter().any(|(t, ts)| *t == text && *ts == terms) {
            continue;
        }
        keys.push((text.clone(), terms.clone()));
        items.push(json!({"text": text, "terms": terms, "约束": req_is_constraint(&p)}));
    }
    items.truncate(NOVEL_REQ_MAX_ITEMS);
    items
}

/// 旧版 `_audit_prompt`：验收提示词（逐字照搬）。
pub fn _audit_prompt(items: &[Value], text: &str, kin: Option<&[(String, usize)]>) -> String {
    let lines = items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let is_c = it.get("约束").map(n15_truthy).unwrap_or(false);
            let old_hist = it.get("旧章历史").map(n15_truthy).unwrap_or(false);
            let mark = if old_hist {
                "【约束·旧章历史】"
            } else if is_c {
                "【约束】"
            } else {
                ""
            };
            format!(
                "（{}）{}{}",
                i + 1,
                mark,
                it.get("text").and_then(|v| v.as_str()).unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut kin_blk = String::new();
    if let Some(k) = kin {
        if !k.is_empty() {
            kin_blk.push_str(
                "\n== 稿子里出现的亲属合称（程序逐字数出来的，不是要求正文出现这些词）==\n",
            );
            kin_blk.push_str(
                &k.iter()
                    .map(|(w, n)| format!("{}×{}", w, n))
                    .collect::<Vec<_>>()
                    .join("、"),
            );
            kin_blk.push_str(
                "\n这些合称的性别判定写进「亲属称谓必须跟这个人的性别对得上」那一条：\
对不上就判「违反了」，在「差在哪」里说清是谁跟谁、并抄出原句；\
对得上就判「没违反」。\
注意合称本身不算错——复杂家庭关系里一个人可以有好几个辈分，\
只有跟人物状态里的性别直接矛盾才算违反。\n",
            );
        }
    }
    let mood_rule = if items
        .iter()
        .any(|it| it.get("情绪").map(n15_truthy).unwrap_or(false))
    {
        "\n6. 条目里括号标了「这一场要演X」的：那一场的事写了、\
但 X 那种心情没演出来——只有「她很X」「心里一沉」这类旁白交代，\
不算演出来，判「写得不够」；\
真用动作/对话/身体反应演出来的才判「做到了」，\
「原文：」要抄的就是那句演心情的。\n"
    } else {
        ""
    };
    let mut out = String::new();
    out.push_str("下面是作者点名的要求逐条验收。别夸，也别替写的人说话。\n\n");
    out.push_str(&format!(
        "== 作者的要求（共 {} 条）==\n{}\n\n",
        items.len(),
        lines
    ));
    out.push_str(&format!(
        "== 待验收的稿子 ==\n{}\n{}\n",
        n15_tchars(text, 12000),
        kin_blk
    ));
    out.push_str(
        "先看这一条是「要写出来的事」还是「约束」：\n\
· 前面标了【约束】的条目一律按约束判：只核正文有没有违反，正文没写到相关情节不算没写，判「没违反」。\n\
· 与本章无关的【约束】条目（说的是后面章节才该展开的情节或别处才用到的规定）一律判「没违反」，不得因后续章节才该发生的事没在本章出现而判违反。\n\
· 标了【约束·旧章历史】的条目是前面章节已经发生的时间线/物品记录，不是本章要重写的场景、也不是要求本章沿用旧章的时间地点：本章推进到新的时间、地点、场景一律不算违反；只有本章把时间倒回更早、把已经发生过的旧事重复写一遍、物品/事实凭空恢复或与旧事实矛盾才判「违反了」。不要因为条目里写的是旧章而本章是新章就判违反，也不要要求正文重写或照搬旧章场景；\
",
    );
    out.push_str(CONTINUITY_OLD_HISTORY_EXEMPT);
    out.push_str(
        "。\n\
· 约束＝「不许/不能/不要/不知道/对外遮掩/保持/已…不能再/标注为…」这类，\
它管的是别写错，**不是要求正文出现这句话**。\n  约束：正文没有违反它 → 判「没违反」；违反了 → 判「违反了」，\
在「差在哪」里说违反在哪、并抄出违反的原句。\
没写到相关情节不等于违反，不许因为「没提」就判没写。\n\
· 其余条目才按三种判法：做到了／写得不够／没写。\n\
每条只有这几种判法，按这个标准选：\n\
· 做到了＝稿子里有对应的具体文字（谁做了什么、说了哪句话）\n\
· 写得不够＝这件事写了，但作者要的程度没写够（铺得少、不具体、草草带过）\n\
· 没写＝整篇稿子里找不到这件事的影子\n\
输出规则：\n\
1. 每条一行，从「（1）」开始按顺序，一行都不许多、一行都不许少。\n\
2. 判「做到了」的写：（序号）做到了｜原文：稿子里照抄的一句\n   判「没违反」的只写：（序号）没违反\n   判「违反了」的写：（序号）违反了｜差在哪：一句话（原文：被违反的那句）\n   判另外两种的写：（序号）写得不够｜差在哪：一句话 \
或（序号）没写｜差在哪：一句话\n\
3.「原文：」后面必须一字不差地抄**稿子里**出现过的句子（含标点前的连续文字），\
不许改写、不许凭记忆概括；抄不出来就不许判做到了。\
能抄的只有「待验收的稿子」那一段——上面「作者的要求」里的字样、\
人物状态卡／计划／分镜表里的字都不算稿子。\
比如条目是「这几个人还是这几个人，名字和身份都不许换：林远（男；小夏父亲…）」，\
答「做到了｜原文：林远（男；小夏父亲、王姨丈夫…）」是错的：那串字是条目自带的，\
稿子里一个也没有，这一条等于没答。\
抄不到稿子里的句子时，按「没写」或「写得不够」判，别拿要求本身充数。\n\
4. 人物状态表/设定卡/故事线/伏笔清单里的「标注、规划中、未出生、状态」是写作资料和约束，\
不是正文内容：要求里出现这些词时，只核对故事事实有没有和卡矛盾，\
**不要求正文出现这些词、这张表或这类标注**；稿子里没有「人物状态表」四个字是正常的，\
不许因此判「没写」。\n\
5. 不要输出任何说明、标题、代码块标记。",
    );
    out.push_str(mood_rule);
    out
}

/// 旧版 `_req_evidence_ok`：验收模型说"做到了"时抄的那句证据，到底算不算数。
pub fn _req_evidence_ok(quote: &str, flat: &str) -> bool {
    let ev = _req_norm(quote);
    let evc: Vec<char> = ev.chars().collect();
    if evc.len() < 4 {
        return false;
    }
    if flat.contains(&ev) {
        return true;
    }
    let need = 4usize.max((evc.len() as f64 * NOVEL_REQ_EV_MATCH) as usize);
    let mut l = evc.len() - 1;
    while l >= need {
        let head: String = evc[..l].iter().collect();
        let tail: String = evc[evc.len() - l..].iter().collect();
        if flat.contains(&head) || flat.contains(&tail) {
            return true;
        }
        l -= 1;
    }
    false
}

/// 旧版 `_quote_is_material`：验收模型抄上来当证据的那句，是不是抄自**要求本身**。
pub fn _quote_is_material(quote: &str, items: &[Value]) -> bool {
    let ev = _req_norm(quote);
    let evc: Vec<char> = ev.chars().collect();
    if evc.len() < 8 {
        return false;
    }
    let mat_raw: String = items
        .iter()
        .map(|it| it.get("text").map(n15_py_str).unwrap_or_default())
        .collect();
    let mat = _req_norm(&mat_raw);
    let matc: Vec<char> = mat.chars().collect();
    if matc.len() < 8 {
        return false;
    }
    if mat.contains(&ev) {
        return true;
    }
    let n = evc.len() - 5;
    let mut hit = 0usize;
    for i in 0..n {
        let g: String = evc[i..i + 6].iter().collect();
        if mat.contains(&g) {
            hit += 1;
        }
    }
    hit as f64 >= (n as f64) * 0.8
}

/// 旧版 `_novel_audit_parse`：把验收模型那 N 行判定解析成 dict 列表。解析不了的（漏答）不拦人。
pub fn _novel_audit_parse(raw: &str, items: &[Value], flat: &str) -> Vec<Value> {
    let mut audit: Vec<Value> = Vec::new();
    for (idx, it) in items.iter().enumerate() {
        let i = idx + 1;
        let src_val: Value = match it.get("src") {
            Some(v) if n15_truthy(v) => v.clone(),
            _ => json!(""),
        };
        let yaoyan_val: Value = match it.get("要演") {
            Some(v) if n15_truthy(v) => v.clone(),
            _ => json!(""),
        };
        let is_constraint = it.get("约束").map(n15_truthy).unwrap_or(false);
        let mut d = json!({
            "text": it.get("text").cloned().unwrap_or(json!("")),
            "terms": it.get("terms").cloned().unwrap_or(json!([])),
            "约束": is_constraint,
            "verdict": "没答",
            "quote": "",
            "why": "验收模型没答这一条",
            "bad": false,
            "cover": 1.0,
            "hard": false,
            "src": src_val,
            "情绪": it.get("情绪").map(n15_truthy).unwrap_or(false),
            "场": it.get("场").cloned().unwrap_or(Value::Null),
            "要演": yaoyan_val,
        });
        let re_m = Regex::new(&format!(r"[（(]\s*{}\s*[)）]", i)).unwrap();
        for ln in raw.split('\n') {
            let Some(m) = re_m.find(ln) else { continue };
            let rest = &ln[m.end()..];
            let Some(v) = re_verdict().find(rest) else {
                continue;
            };
            let vg = v.as_str();
            if vg == "没违反" {
                d["verdict"] = json!("没违反");
                d["bad"] = json!(false);
                d["hard"] = json!(false);
                d["why"] = json!("");
                break;
            }
            if vg == "违反了" {
                let q = re_quote()
                    .captures(ln)
                    .map(|c| n15_strip_quote(&c[1]).to_string())
                    .unwrap_or_default();
                let w = re_why()
                    .captures(ln)
                    .map(|c| c[1].trim().to_string())
                    .unwrap_or_else(|| "正文违反了这条约束".to_string());
                d["verdict"] = json!("违反了");
                d["bad"] = json!(true);
                d["hard"] = json!(true);
                d["quote"] = json!(q);
                d["why"] = json!(w);
                break;
            }
            let verdict = match vg {
                "没做到" | "部分做到" | "做得不够" => "写得不够",
                other => other,
            };
            d["verdict"] = json!(verdict);
            let q = re_quote()
                .captures(ln)
                .map(|c| n15_strip_quote(&c[1]).to_string())
                .unwrap_or_default();
            d["quote"] = json!(q);
            let w = re_why().captures(ln).map(|c| c[1].trim().to_string());
            let why = match w {
                Some(w) => w,
                None => {
                    if verdict != "做到了" {
                        "它没写差在哪".to_string()
                    } else {
                        String::new()
                    }
                }
            };
            d["why"] = json!(why);
            break;
        }
        let verdict = d["verdict"].as_str().unwrap_or("").to_string();
        if is_constraint {
            if verdict == "违反了" {
                d["cover"] = json!(1.0);
                d["bad"] = json!(true);
                d["hard"] = json!(true);
            } else {
                d["verdict"] = json!("没违反");
                d["cover"] = json!(1.0);
                d["bad"] = json!(false);
                d["hard"] = json!(false);
                d["why"] = json!("");
            }
            audit.push(d);
            continue;
        }
        if verdict == "没违反" || verdict == "违反了" {
            d["cover"] = json!(1.0);
            audit.push(d);
            continue;
        }
        let terms: Vec<String> = d
            .get("terms")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let cover = if terms.is_empty() {
            1.0
        } else {
            terms.iter().filter(|g| flat.contains(g.as_str())).count() as f64 / terms.len() as f64
        };
        d["cover"] = json!(cover);
        let quote0 = d["quote"].as_str().unwrap_or("").to_string();
        let mut lie = verdict == "做到了" && !_req_evidence_ok(&quote0, flat);
        if lie && _quote_is_material(&quote0, items) {
            lie = false;
            d["verdict"] = json!("没答");
            d["why"] = json!("验收模型把要求／资料本身抄上来当证据了，这一条它没答");
        }
        let verdict2 = d["verdict"].as_str().unwrap_or("").to_string();
        d["bad"] = json!(if verdict2 == "没答" {
            false
        } else {
            lie || verdict2 != "做到了"
        });
        if lie {
            d["why"] = json!("说做到了，但它抄的那句在稿子里找不到");
        }
        d["hard"] = json!(((verdict2 == "没写") || lie) && cover < NOVEL_REQ_COVER);
        audit.push(d);
    }
    audit
}

/// 旧版 `novel_req_audit`：分批问，一批最多 NOVEL_REQ_MAX_ITEMS 条，装不下就多问几遍再并成一份。
pub fn novel_req_audit(items: &[Value], text: &str) -> (Vec<Value>, f64) {
    if items.is_empty() || text.trim().is_empty() {
        return (Vec::new(), 0.0);
    }
    let mut batch: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
    if items
        .iter()
        .any(|it| !matches!(it.get("批"), None | Some(Value::Null)))
    {
        for it in items {
            let k = it.get("批").and_then(n15_int_opt).unwrap_or(0);
            batch.entry(k).or_default().push(it.clone());
        }
    } else {
        // 旧版是 dict 推导式 `{i // NOVEL_REQ_MAX_ITEMS: items[i:i + NOVEL_REQ_MAX_ITEMS]
        // for i in range(len(items))}`：同一个键会被后面的 i 覆盖，留下的值是该键最后一次
        // 赋的切片（如 5 条时 batch[0] 只剩 items[4:]）。照搬它的实际行为，不去修。
        let n = items.len();
        for i in 0..n {
            let k = (i / NOVEL_REQ_MAX_ITEMS) as i64;
            batch.insert(k, items[i..(i + NOVEL_REQ_MAX_ITEMS).min(n)].to_vec());
        }
    }
    let mut audit: Vec<Value> = Vec::new();
    let mut secs = 0.0f64;
    for (_k, v) in batch.iter() {
        let (a, s) = _novel_req_audit_batch(v, text);
        audit.extend(a);
        secs += s;
    }
    (audit, secs)
}

/// 旧版 `_novel_req_audit_batch`：逐条问模型，作者点名的这几条，稿子里到底有没有真的写出来。
pub fn _novel_req_audit_batch(items: &[Value], text: &str) -> (Vec<Value>, f64) {
    if items.is_empty() || text.trim().is_empty() {
        return (Vec::new(), 0.0);
    }
    let flat = _req_norm(text);
    let mut audit: Vec<Value> = Vec::new();
    let mut secs = 0.0f64;
    for rnd in 1..=2 {
        let kin = cast_mod::novel_kin_candidates(text);
        let prompt = _audit_prompt(items, text, Some(kin.as_slice()));
        let max_tokens = (NOVEL_AUDIT_TOKENS + 150 * items.len() as u64).min(MAX_OUT);
        let temperature = if rnd == 1 { 0.15 } else { 0.4 };
        let r = match chat_auto(&prompt, AUDIT_SYS, max_tokens, temperature) {
            Ok(c) => c,
            Err(e) => {
                // 模型调用失败不能当成「没有缺口」：按这些条目全部没写处理，让上层拦下/重试
                audit = _novel_audit_parse("", items, &flat);
                for d in audit.iter_mut() {
                    d["verdict"] = json!("没写");
                    d["bad"] = json!(true);
                    d["hard"] = json!(true);
                    d["why"] = json!(format!("验收模型调用失败：{e}"));
                }
                return (audit, secs);
            }
        };
        secs += r.secs;
        audit = _novel_audit_parse(&r.text, items, &flat);
        let lies = audit.iter().any(|d| {
            d["hard"].as_bool().unwrap_or(false) && d["verdict"].as_str() == Some("做到了")
        });
        if !lies {
            break;
        }
        if rnd == 2 {
            break;
        }
    }
    (audit, secs)
}

// ---------------------------------------------------------------- 写前核对 / 写后复核

/// 旧版 `novel_plan_common_sense`：写前常识核对 → (有无毛病, 一句为什么)。
pub fn novel_plan_common_sense(
    plan_text: &str,
    state_text: &str,
    req_text: &str,
) -> (bool, String) {
    let null = Value::Null;

    if plan_text.trim().is_empty() || cur_port() == 0 {
        return (false, String::new());
    }
    let q = plan_common_sense_prompt(plan_text, state_text, req_text);
    let Ok(r) = chat_auto(&q, SYS_PROMPT, 2048, 0.1) else {
        return (false, String::new());
    };
    let t = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let Some(d) = n15_json_obj(&t) else {
        return (false, String::new());
    };
    if !d.is_object() || !d.get("bad").map(n15_truthy).unwrap_or(false) {
        return (false, String::new());
    }
    let why_raw = n15_py_str(d.get("why").unwrap_or(&null));
    let why = if why_raw.trim().is_empty() {
        "这一章的计划里有按现实常识站不住的地方".to_string()
    } else {
        why_raw.trim().to_string()
    };
    let quote_raw = n15_py_str(d.get("quote").unwrap_or(&null));
    let quote = quote_raw.trim().to_string();
    if quote.is_empty() {
        (true, why)
    } else {
        (true, format!("{}（计划：{}）", why, n15_tchars(&quote, 80)))
    }
}

/// QCK-285：写前常识核对提示词（纯函数，便于离线断言要求注入与空要求不变）。
pub fn plan_common_sense_prompt(plan_text: &str, state_text: &str, req_text: &str) -> String {
    let st = if state_text.is_empty() {
        "（没有）"
    } else {
        state_text
    };
    let mut q = String::new();
    q.push_str(
        "下面是这一章的计划/任务单和人物当前状态卡。只核**现实常识**，\
不核文笔、不核书内一致性（那两样另有专门的核对）。\n\
计划里写的事件，按现实世界的常识做得到吗？常见的几类毛病：\n\
- 时间词被自行升级或降级（把「同一天」当成「同一胎／同一时刻」，\
把「随后」拖成几个月，把一次当成反复多次）；\n\
- 身体的条件不允许（年龄、生产方式、伤、孕周、体力撑不住）；\n\
- 数量对不上（一个人变成两个人、两个变成三个）；\n\
- 需要器械／场所／手续的事被当成随手就能做；\n\
- 人物做了以他的身份、处境、知识做不出的事。\n\
- 在用物品的使用状态与同时进行的活动不相容（按生活常理需要先移除或停用该物品才能完成活动，却写成仍在用，或接触类互动发生在被在用物品覆盖、包裹、占用的部位而没有移除或隔着物品成立的交代；如饮食、洗漱、更衣、睡眠等，不限于所列）；\n\
- 身体姿态/体位与活动不相容（活动需要接触某个身体部位，而当前姿态使该部位不可触及——被压住贴合、被遮挡等，不限于所列——却直接写成发生在该部位，没有姿态改变过渡）；\n\
- 同一时段同一身体部位参与互斥的动作/状态（互斥按部位是否被独占占用判定：需要独占使用某部位的动作，该部位无法同时服务于另一冲突动作，却写成同时发生且无先后次序与过渡；多个动作作用于同一部位、物理上可共存且不需独占（如多人同时捧扶同一肢体等，不限于所列）的不构成冲突；多人互动场景逐人判断）；\n\
- 设定规定的装备或资源位置出现占用冲突（设定写明该位置只能容纳限定数量，却没卸下旧者或没写明替换、超出容量；设定未明写时按书中既成记录判定、无记录按容量一保守处理；从未提及的槽位是「未知」不得当成空位；人物出现与其性别、身份、生理不相容的装备或持有，设定明写例外照设定）；\n\
拿不准就按「成立」处理，不要为了凑数硬挑一条。\n\
只输出 JSON：{\"bad\":true/false,\"why\":\"一句话说清计划里哪句在现实里站不住、\
按常识应该怎么写\",\"quote\":\"计划里那句原文\"}；没有毛病就 bad=false，\
why/quote 留空。**第一个字符就得是 {**，不要写分析过程、也不要在 JSON 后面补充说明。\n\n\
【人物状态卡】\n",
    );
    q.push_str(st);
    q.push_str("\n\n【这一章计划/任务单】\n");
    q.push_str(plan_text);
    if !req_text.trim().is_empty() {
        q.push_str(
            "\n\n【本书写作要求（作者硬性规定；只用来判断这一章的计划是否与它冲突，\
与本章无关的要求不用管；计划直接抵触这些要求的按毛病报，why 里说清抵触的是哪条要求）】\n",
        );
        q.push_str(req_text.trim());
    }
    q
}

/// QCK-239：写前计划核对提示词（纯函数，便于离线断言规则片段）。
pub fn plan_fact_check_prompt(plan_text: &str, state_text: &str, req_text: &str) -> String {
    let mut q = String::new();
    q.push_str(
        "下面是这一章的计划/任务单和人物当前状态卡。只核对**事实一致性**：\n\
这一章计划里的事件，会不会让状态卡里已经写定的事实倒退、重复或重新发生；\
会不会把已结束/不可逆的事当成没发生；会不会写错数量/人数；称呼会不会安错人。\n\
**场景/位置/姿势/时间的变化是正常叙事推进，不算矛盾**：角色从一处到另一处、\
从一个姿势换到另一个姿势、时间往后走，都不能报冲突；\
只有状态卡明确标成不可逆/不可变的事实、写定的数量、已写定的身份/称呼关系被打破，才报。\n",
    );
    q.push_str(CONTINUITY_RULES);
    q.push_str(
        "计划里让人物的可变属性（如穿着、携带/持有物、位置、情绪、身体状况等）换个状态、\
或沿用没有改变交代的持续状态，都不算冲突；只有计划与状态卡的最新明确记录、\
与[不可逆]/[作者确认]口径打架才报。\n\
拿不准就按没有冲突处理。\n\
只输出 JSON：{\"bad\":true/false,\"why\":\"一句话\",\"plan_item\":\"冲突的计划原文\"}；\
没有冲突就 bad=false，why/plan_item 留空。不要评价文笔，不要输出别的字。\n\n\
【人物状态卡】\n",
    );
    q.push_str(state_text);
    q.push_str("\n\n【这一章计划/任务单】\n");
    q.push_str(plan_text);
    if !req_text.trim().is_empty() {
        q.push_str(
            "\n\n【本书写作要求（作者硬性规定；只用来判断这一章的计划是否与它冲突，\
与本章无关的要求不用管；计划直接抵触这些要求的按冲突报，why 里说清抵触的是哪条要求）】\n",
        );
        q.push_str(req_text.trim());
    }
    q.push('\n');
    q
}

/// 旧版 `novel_plan_fact_check`：写前事实核对（计划跟状态卡对不对得上）→ (有无冲突, 一句为什么)。
pub fn novel_plan_fact_check(plan_text: &str, state_text: &str, req_text: &str) -> (bool, String) {
    let null = Value::Null;

    if plan_text.trim().is_empty() || state_text.trim().is_empty() || cur_port() == 0 {
        return (false, String::new());
    }
    let q = plan_fact_check_prompt(plan_text, state_text, req_text);
    let Ok(r) = chat_auto(&q, SYS_PROMPT, 1024, 0.1) else {
        return (false, String::new());
    };
    let t = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let Some(d) = n15_json_obj(&t) else {
        return (false, String::new());
    };
    if !d.is_object() || !d.get("bad").map(n15_truthy).unwrap_or(false) {
        return (false, String::new());
    }
    let why_raw = n15_py_str(d.get("why").unwrap_or(&null));
    let why = if why_raw.trim().is_empty() {
        "本章计划与人物状态卡有事实冲突".to_string()
    } else {
        why_raw.trim().to_string()
    };
    let item_raw = n15_py_str(d.get("plan_item").unwrap_or(&null));
    let item = item_raw.trim().to_string();
    if item.is_empty() {
        (true, why)
    } else {
        (true, format!("{}（计划：{}）", why, n15_tchars(&item, 80)))
    }
}

/// 旧版 `novel_de_en`：正文里残留的拉丁字母段落挑出来让模型改成中文 → (新正文, 一句报给界面的话)。
pub fn novel_de_en(body: &str) -> (String, String) {
    let null = Value::Null;

    if body.trim().is_empty() || cur_port() == 0 {
        return (body.to_string(), String::new());
    }
    let mut paras: Vec<String> = body.split("\n\n").map(|p| p.to_string()).collect();
    let hit: Vec<usize> = paras
        .iter()
        .enumerate()
        .filter(|(_i, p)| re_latin().is_match(p))
        .map(|(i, _p)| i)
        .collect();
    if hit.is_empty() {
        return (body.to_string(), String::new());
    }
    let mut ask = String::new();
    ask.push_str(
        "下面每一段中文里都夹了英文单词或字母。把每一段改成纯中文：把英文换成中文说法，\
换不动的就直接描写它是什么、起什么作用，不要拿拼音顶替。\n\
**只改英文那几处，一段里其余的字一个字都不要动**，也不要增删情节、不要改写风格。\n\
只输出 JSON：{\"改\":[{\"号\":1,\"段\":\"改好的整段\"}]}，号就是下面的段号，\
改了几段就列几条。第一个字符就得是 {：不要写分析过程，也不要在 JSON 后面补充说明。\n\n",
    );
    ask.push_str(
        &hit.iter()
            .map(|&i| format!("【第{}段】\n{}", i + 1, n15_tchars(&paras[i], 900)))
            .collect::<Vec<_>>()
            .join("\n\n"),
    );
    let Ok(r) = chat_auto(&ask, SYS_PROMPT, 2048, 0.2) else {
        return (body.to_string(), String::new());
    };
    let t = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let Some(d) = n15_json_obj(&t) else {
        return (body.to_string(), String::new());
    };
    if !d.is_object() {
        return (body.to_string(), String::new());
    }
    let mut fixed: Vec<usize> = Vec::new();
    let mut left: Vec<usize> = Vec::new();
    if let Some(changes) = d.get("改").and_then(|v| v.as_array()) {
        for x in changes {
            if !x.is_object() {
                continue;
            }
            let Some(k0) = n15_int_opt(x.get("号").unwrap_or(&null)) else {
                continue;
            };
            let k = k0 - 1;
            if k < 0 || k as usize >= paras.len() || !hit.contains(&(k as usize)) {
                continue;
            }
            let k = k as usize;
            let new = n15_squeeze_ws(&n15_py_str(x.get("段").unwrap_or(&null)));
            if new.is_empty() || re_latin().is_match(&new) {
                left.push(k + 1);
                continue;
            }
            paras[k] = new;
            fixed.push(k + 1);
        }
    }
    if fixed.is_empty() {
        return (body.to_string(), String::new());
    }
    let out = paras.join("\n\n");
    let nums = |v: &[usize]| {
        v.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、")
    };
    let mut say = format!(
        "；正文里残留的英文改掉了 {} 段（第 {} 段）",
        fixed.len(),
        nums(&fixed)
    );
    if !left.is_empty() {
        say.push_str(&format!(
            "，还有 {} 段没改干净（第 {} 段）",
            left.len(),
            nums(&left)
        ));
    }
    (out, say)
}

// ---- 性别错位（正文里把男／女用词安到错的人身上）----

/// 旧版 `_novel_sex_of`：从人物状态卡抠「谁是谁性」→ 有序的 [(姓名, "男"/"女")]。
/// 抠不出来给空表，代词那一层照样跑（那一层不需要姓名）。
pub fn _novel_sex_of(name: &str) -> Vec<(String, String)> {
    let p = _novel_dir(name).join("人物状态.md");
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur = String::new();
    if !p.is_file() {
        return out;
    }
    let txt = _read(&p);
    for ln in txt.split('\n') {
        if let Some(c) = re_state_name().captures(ln) {
            cur = c[1].to_string();
            continue;
        }
        let s = ln.trim();
        if let Some(c) = re_state_sex().captures(s) {
            if !cur.is_empty() {
                let sex = c[1].to_string();
                if let Some(e) = out.iter_mut().find(|(k, _)| *k == cur) {
                    e.1 = sex;
                } else {
                    out.push((cur.clone(), sex));
                }
            }
        }
    }
    out
}

/// 在 rest 开头处匹配一个男性用词／女性用词（手写扫描替代 Python 的负向 lookahead）。
fn n15_sex_word_at(rest: &str, female: bool) -> Option<usize> {
    let words: &[&str] = if female {
        &NOVEL_FEMALE_WORDS
    } else {
        &NOVEL_MALE_WORDS
    };
    for w in words {
        if rest.starts_with(w) {
            return Some(w.len());
        }
    }
    if female && rest.starts_with('\u{903c}') {
        let mut it = rest['\u{903c}'.len_utf8()..].chars();
        match it.next() {
            Some(c) if c == '近' || c == '迫' || c == '真' => None,
            _ => Some('\u{903c}'.len_utf8()),
        }
    } else {
        None
    }
}

/// 旧版 `re.finditer(prefix + 的? + 词表, text)` 的手写等价实现（返回不重叠命中的整串）。
/// `de`：0＝不带「的」，1＝「的」可有可无，2＝必须带「的」。
fn n15_sex_scan(text: &str, prefix: &str, de: u8, female: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < text.len() {
        let rest = &text[i..];
        let mut matched: Option<usize> = None;
        if rest.starts_with(prefix) {
            let after = i + prefix.len();
            let try_word = |start: usize| -> Option<usize> {
                n15_sex_word_at(&text[start..], female).map(|w| start + w)
            };
            match de {
                0 => {
                    if let Some(e) = try_word(after) {
                        matched = Some(e);
                    }
                }
                1 => {
                    if text[after..].starts_with('的') {
                        if let Some(e) = try_word(after + '的'.len_utf8()) {
                            matched = Some(e);
                        }
                    }
                    if matched.is_none() {
                        if let Some(e) = try_word(after) {
                            matched = Some(e);
                        }
                    }
                }
                _ => {
                    if text[after..].starts_with('的') {
                        if let Some(e) = try_word(after + '的'.len_utf8()) {
                            matched = Some(e);
                        }
                    }
                }
            }
        }
        if let Some(end) = matched {
            out.push(text[i..end].to_string());
            i = end;
        } else {
            i += rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    out
}

/// 旧版 `novel_sex_slips`：扫一段文本里的性别错位 → [(命中片段, 一句为什么)]，按出现顺序。
pub fn novel_sex_slips(
    text: &str,
    sex_of: Option<&Vec<(String, String)>>,
) -> Vec<(String, String)> {
    let t = text;
    let mut hits: Vec<(String, String)> = Vec::new();
    for m in n15_sex_scan(t, "她", 1, false) {
        hits.push((m, "「她」后面跟了男性用词".to_string()));
    }
    for m in n15_sex_scan(t, "他", 2, true) {
        hits.push((m, "「他」后面跟了女性用词".to_string()));
    }
    if let Some(list) = sex_of {
        for (nm, sx) in list.iter() {
            let female = sx == "男";
            for m in n15_sex_scan(t, nm, 2, female) {
                let tail = if sx == "男" {
                    "女性用词"
                } else {
                    "男性用词"
                };
                hits.push((m, format!("{}（卡里是{}）后面跟了{}", nm, sx, tail)));
            }
        }
    }
    hits
}

/// 旧版 `_nws`：去掉所有空白后的字数。
pub fn _nws(s: &str) -> usize {
    n15_ws_free(s).chars().count()
}

/// 旧版 `novel_fix_sex_slip`：把性别错位的那几段交给模型改 → (改后的文本, 一句报给界面的话)。
pub fn novel_fix_sex_slip(text: &str, sex_of: Option<&Vec<(String, String)>>) -> (String, String) {
    let null = Value::Null;

    if text.trim().is_empty() || cur_port() == 0 {
        return (text.to_string(), String::new());
    }
    let mut paras: Vec<String> = text.split("\n\n").map(|p| p.to_string()).collect();
    let mut hit: BTreeMap<usize, Vec<(String, String)>> = BTreeMap::new();
    for (i, p) in paras.iter().enumerate() {
        let h = novel_sex_slips(p, sex_of);
        if !h.is_empty() {
            hit.insert(i, h);
        }
    }
    if hit.is_empty() {
        return (text.to_string(), String::new());
    }
    let mut ask = String::new();
    ask.push_str(
        "下面每一段里都有一处「性别对不上」：把男性用词安到了女性角色身上，\
或把女性用词安到了男性角色身上。\n\
每一段只改**那一处**：把代词或姓名换成对的人；换不动就改写成不点明\
谁的身体那种说法。\n\
**一段里其余的字一个字都不要动**，不要增删情节、不要改写风格，\
行数和行首的格式（## 姓名、- 字段：）照原样保留。\n\
只输出 JSON：{\"改\":[{\"号\":1,\"段\":\"改好的整段\"}]}，号就是下面的段号。\
第一个字符就得是 {：不要写分析过程，也不要在 JSON 后面补充说明。\n\n",
    );
    ask.push_str(
        &hit.iter()
            .map(|(i, hs)| {
                format!(
                    "【第{}段】\n错处：{}\n\n{}",
                    i + 1,
                    hs.iter()
                        .map(|x| x.0.as_str())
                        .collect::<Vec<_>>()
                        .join("、"),
                    n15_tchars(&paras[*i], 900)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
    );
    let Ok(r) = chat_auto(&ask, SYS_PROMPT, 2048, 0.2) else {
        return (text.to_string(), String::new());
    };
    let t = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let Some(d) = n15_json_obj(&t) else {
        return (text.to_string(), String::new());
    };
    if !d.is_object() {
        return (text.to_string(), String::new());
    }
    let nline = |s: &str| s.split('\n').filter(|x| !x.trim().is_empty()).count();
    let mut fixed: Vec<usize> = Vec::new();
    let mut left: Vec<usize> = Vec::new();
    if let Some(changes) = d.get("改").and_then(|v| v.as_array()) {
        for x in changes {
            if !x.is_object() {
                continue;
            }
            let Some(k0) = n15_int_opt(x.get("号").unwrap_or(&null)) else {
                continue;
            };
            let k = k0 - 1;
            if k < 0 || !hit.contains_key(&(k as usize)) {
                continue;
            }
            let k = k as usize;
            let new = n15_py_str(x.get("段").unwrap_or(&null)).trim().to_string();
            if new.is_empty()
                || _nws(&new) * 2 < _nws(&paras[k])
                || nline(&new) != nline(&paras[k])
                || !novel_sex_slips(&new, sex_of).is_empty()
            {
                left.push(k + 1);
                continue;
            }
            paras[k] = new;
            fixed.push(k + 1);
        }
    }
    let nums = |v: &[usize]| {
        v.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、")
    };
    // 一处都没改动也得上报：错了又没改掉，界面上一个字都看不见就等于放过去了
    if fixed.is_empty() {
        return (
            text.to_string(),
            format!("；性别错位没改干净（第 {} 段），原样留着", nums(&left)),
        );
    }
    let mut say = format!(
        "；性别错位改掉了 {} 段（第 {} 段）",
        fixed.len(),
        nums(&fixed)
    );
    if !left.is_empty() {
        say.push_str(&format!(
            "，还有 {} 段没改干净（第 {} 段）",
            left.len(),
            nums(&left)
        ));
    }
    (paras.join("\n\n"), say)
}

/// QCK-239：事实复核提示词（纯函数：规则片段可离线断言，也便于注入精简时间线）。
pub fn fact_audit_prompt(
    body: &str,
    state_text: &str,
    author_answers: &str,
    prev_text: &str,
    tl_text: &str,
) -> String {
    let mut q = String::new();
    q.push_str(
        "下面是本章正文和人物当前状态卡。只核对**事实一致性**：\n\
1. 状态卡里已经写定的事实，本章有没有倒退、重复或重新发生；\n\
2. 状态卡里标了已结束/不可逆的事，本章有没有当成没发生或重新发生；\n\
3. 状态卡里写明的数量/人数/个数、物品件数，本章有没有写错（单数写成多个、多出人来、件数对不上）；\
佩戴/携带/持有状态按下面的连续性统一口径判，不按「无交代改变」一律算错；\n\
4. 称呼有没有安到错误的人身上；\n\
5. 年龄和故事内时间推进有没有和状态卡矛盾（跨月/跨年后还按旧年龄写）；\n\
6. 本章内部有没有把同一件事/同一条信息写了两遍（换了说法又发生/又交代一次）。\
12-12 第30章真撞上：按场写时第2场把第3场的「把下一场要写的场面提前写了」提前写了，\
第3场又把起名从头写了一遍——同一章里「起名」这个场面出现两次，\
连护士问「名字想好了吗」都问了两回。这种同一场面／同一句话出现两遍的一律报出来；\n\
7. 本章正文**内部**的时间有没有自相矛盾——同一章里先后写出的钟点、\
「已经过了多久」、第几天要对得上。12-12 第30章真撞上：先写「凌晨两点多的时候」，\
接着写「现在是上午八点十七分」，再写「三点钟的时候——不，现在是上午八点四十分」；\
同一章里又写「被推进去已经快十个小时」、又写「早上六点送进急诊」，\
从六点算到八点只有两个多小时。这类自己打自己的时间一律报出来。\n\
8. 现实里的常理有没有被违反——身体条件允不允许、数量对不对得上、\
器械场所手续存不存在、这个人做不做得得到这件事。\
12-12 真撞上：两个不同的女人同一天各生一个孩子，正文却管这两个婴儿叫\
「双胞胎」——双胞胎是同一次生育，两个产妇就是两次生育，不能叫双胞胎。\
这类违反现实常理的一律报出来。\n\
9. 跨章连续性：上一章已经明确写出的数量/件数、人物处境等事实，本章写错才算矛盾；\
上一章写明的外观、佩戴/携带/持有状态、身体状态这类属于可变属性或持续状态，\
按下面的连续性统一口径判，不要按「没交代变化就算矛盾」一律报。\n",
    );
    q.push_str(CONTINUITY_RULES);
    q.push_str(
        "\n场景/位置/姿势/时间的变化是正常叙事推进，不算矛盾；\
角色从一处到另一处、换姿势、时间往后走都不能报冲突；\
可变属性跨章/跨天自然变化、以及持续状态没有改变交代时按原状态延续，都不能报冲突。\n\
不评价文笔、节奏和审美；拿不准按没有矛盾处理。\n\
**把问题分成两类**：同一件事/同一条信息/同一句对白在本章写了两遍（换了说法又发生/又交代一次），\
或状态卡已写定的事本章又重复发生——这类放「重复」；其余事实矛盾放「矛盾」。\n\
只输出 JSON：{\"矛盾\":[{\"type\":\"fact/quantity/address/scene/pose/sense\",\
\"why\":\"一句话\",\"quote\":\"正文里矛盾的那句\"}],\
\"重复\":[{\"why\":\"一句话\",\"quote\":\"正文里重复的那句\"}]}；\
哪一类没有就写空数组（如 {\"矛盾\":[],\"重复\":[]}）。\
**找到的每一处都要列进来，不要找到一处就停**——12-12 第30章实测：只让它报一处，\
它就报了个最显眼的，同一章里「十点五十一分」之后又写「上午十点四十七分」、\
同一个婴儿先写六斤二两后写三斤二两，另一处它一个字没提。\n\
**反过来，不是矛盾的不要列**：换位置、换姿势、时间往后走、场景换了一个，\
那都是正常叙事推进；可变属性按时间点换了新状态、没有改变交代的持续状态沿用下来，\
那也不是矛盾；「此处无重复问题」「不需要改」这类说明也不要占一条。\n\
第一个字符就得是 {：不要写分析过程，也不要在 JSON 后面补充说明。\n\n\
【人物状态卡】\n",
    );
    q.push_str(state_text);
    if !prev_text.trim().is_empty() {
        q.push_str("\n\n【上一章结尾（用于核对跨章连续性；已写明的数量/件数不能写错；外观/佩戴/持有/身体状态按上面的连续性统一口径判：可变属性跨章变化属正常，持续状态默认延续，有明确改变记录时以最新为准）】\n");
        q.push_str(prev_text.trim());
    }
    if !tl_text.trim().is_empty() {
        q.push_str("\n\n");
        q.push_str(tl_text.trim());
    }
    if !author_answers.trim().is_empty() {
        q.push_str("\n\n【作者已确认的口径（比状态卡/旧计划优先；正文与这些口径冲突才算矛盾，不能拿旧状态卡把它们反过来判错）】\n");
        q.push_str(author_answers.trim());
    }
    q.push_str("\n\n【本章正文】\n");
    q.push_str(body);
    q.push('\n');
    q
}

/// 旧版 `novel_fact_audit`：整章正文和整张人物状态卡一起交给模型查事实一致性 →
/// (非重复事实矛盾逐条, 重复问题逐条)，每条是 `{"why":…,"quote":…}`。
/// 模型报几处就返回几条，不再合并成一个字符串——问答弹窗要按条拆开。
/// 重复类问题由模型分类进「重复」数组，不进问答，交给整章重写自动消除。
/// QCK-239：`tl_text` 是精简时间线块（空则不注入）。
/// 失败／没跑（正文空、状态卡空、没起服务）返回两个空数组。
pub fn novel_fact_audit(
    body: &str,
    state_text: &str,
    author_answers: &str,
    prev_text: &str,
    tl_text: &str,
) -> (Vec<Value>, Vec<Value>) {
    if body.trim().is_empty() || state_text.trim().is_empty() || cur_port() == 0 {
        return (Vec::new(), Vec::new());
    }
    let q = fact_audit_prompt(body, state_text, author_answers, prev_text, tl_text);
    let Ok(r) = chat_auto(&q, SYS_PROMPT, 2048, 0.1) else {
        return (Vec::new(), Vec::new());
    };
    let t = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    let Some(d) = n15_json_obj(&t) else {
        return (Vec::new(), Vec::new());
    };
    if !d.is_object() {
        return (Vec::new(), Vec::new());
    }
    fact_audit_split(&d)
}

/// 一条事实问题的 `{"why","quote"}` 渲染成一行说明：有正文引用写「why（正文：quote）」，
/// 没有就只留 why；why 空时用兜底文案。quote 沿用 40 字截断。
pub fn fact_item_text(item: &Value) -> String {
    let null = Value::Null;
    let w = n15_py_str(item.get("why").unwrap_or(&null))
        .trim()
        .to_string();
    let w = if w.is_empty() {
        "本章与人物状态卡有矛盾".to_string()
    } else {
        w
    };
    let q = n15_py_str(item.get("quote").unwrap_or(&null))
        .trim()
        .to_string();
    if q.is_empty() {
        w
    } else {
        format!("{}（正文：{}）", w, n15_tchars(&q, 40))
    }
}

/// 把复核模型的 JSON 输出按条切结构化（非重复矛盾条目, 重复条目），
/// 每条 `{"why","quote"}`：why 去掉首尾空白，空白时用兜底文案；quote 截 40 字。
/// 分类由模型给出：「矛盾」里 type=="duplicate" 的旧输出项移入重复列表，代码不做重复语义判断。
fn fact_audit_split(d: &Value) -> (Vec<Value>, Vec<Value>) {
    let null = Value::Null;
    let clean_item = |x: &Value, fallback: &str| -> Value {
        let w_raw = n15_py_str(x.get("why").unwrap_or(&null));
        let w = if w_raw.trim().is_empty() {
            fallback.to_string()
        } else {
            w_raw.trim().to_string()
        };
        let q_raw = n15_py_str(x.get("quote").unwrap_or(&null));
        let qq = q_raw.trim().to_string();
        json!({"why": w, "quote": qq})
    };
    let raw: Vec<Value> = d
        .get("矛盾")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter(|x| x.is_object()).cloned().collect())
        .unwrap_or_default();
    let mut conflicts: Vec<Value> = Vec::new();
    let mut repeats: Vec<Value> = d
        .get("重复")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter(|x| x.is_object())
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .iter()
        .map(|x| clean_item(x, "本章有重复内容"))
        .collect();
    for x in raw {
        if x.get("type").and_then(|v| v.as_str()) == Some("duplicate") {
            repeats.push(clean_item(&x, "本章有重复内容"));
        } else {
            conflicts.push(clean_item(&x, "本章与人物状态卡有矛盾"));
        }
    }
    (conflicts, repeats)
}

#[cfg(test)]
mod fact_audit_split_tests {
    use super::*;

    #[test]
    fn 只有重复_不进矛盾() {
        let d =
            json!({"矛盾": [], "重复": [{"why": "人物甲的台词写了两遍", "quote": "剧情要点A"}]});
        let (conflicts, repeats) = fact_audit_split(&d);
        assert!(conflicts.is_empty());
        assert_eq!(repeats.len(), 1);
        assert_eq!(repeats[0]["why"].as_str(), Some("人物甲的台词写了两遍"));
        assert_eq!(repeats[0]["quote"].as_str(), Some("剧情要点A"));
    }

    #[test]
    fn 只有矛盾_不进重复() {
        let d = json!({"矛盾": [{"type": "quantity", "why": "数量对不上", "quote": "三件"}], "重复": []});
        let (conflicts, repeats) = fact_audit_split(&d);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0]["why"].as_str(), Some("数量对不上"));
        assert_eq!(conflicts[0]["quote"].as_str(), Some("三件"));
        assert!(repeats.is_empty());
    }

    #[test]
    fn 多处矛盾_逐条保留不合并() {
        let d = json!({
            "矛盾": [
                {"type": "address", "why": "人物甲的称呼安给了人物乙", "quote": "剧情要点A"},
                {"type": "quantity", "why": "婴儿重量前后不一致", "quote": "剧情要点B"},
                {"type": "fact", "why": "人物乙已终结又出场", "quote": "剧情要点C"},
            ],
            "重复": [],
        });
        let (conflicts, repeats) = fact_audit_split(&d);
        assert_eq!(conflicts.len(), 3);
        assert!(repeats.is_empty());
        let whys: Vec<&str> = conflicts
            .iter()
            .map(|x| x["why"].as_str().unwrap_or(""))
            .collect();
        assert_eq!(
            whys,
            vec![
                "人物甲的称呼安给了人物乙",
                "婴儿重量前后不一致",
                "人物乙已终结又出场"
            ]
        );
    }

    #[test]
    fn 混合_两边都有() {
        let d = json!({
            "矛盾": [{"type": "fact", "why": "人物乙状态倒退", "quote": "剧情要点B"}],
            "重复": [{"why": "同一件事交代两次", "quote": "剧情要点A"}],
        });
        let (conflicts, repeats) = fact_audit_split(&d);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0]["why"].as_str(), Some("人物乙状态倒退"));
        assert_eq!(repeats.len(), 1);
        assert_eq!(repeats[0]["why"].as_str(), Some("同一件事交代两次"));
    }

    #[test]
    fn 旧输出type为duplicate_移入重复() {
        let d =
            json!({"矛盾": [{"type": "duplicate", "why": "同一句对白出现两遍", "quote": "台词"}]});
        let (conflicts, repeats) = fact_audit_split(&d);
        assert!(conflicts.is_empty());
        assert_eq!(repeats.len(), 1);
        assert_eq!(repeats[0]["why"].as_str(), Some("同一句对白出现两遍"));
    }

    #[test]
    fn 空对象_全空() {
        let d = json!({});
        let (conflicts, repeats) = fact_audit_split(&d);
        assert!(conflicts.is_empty());
        assert!(repeats.is_empty());
    }

    #[test]
    fn 空白why_用兜底文案() {
        let d = json!({"矛盾": [], "重复": [{"why": "  ", "quote": ""}]});
        let (conflicts, repeats) = fact_audit_split(&d);
        assert!(conflicts.is_empty());
        assert_eq!(repeats.len(), 1);
        assert_eq!(repeats[0]["why"].as_str(), Some("本章有重复内容"));
        assert_eq!(repeats[0]["quote"].as_str(), Some(""));
        assert_eq!(fact_item_text(&repeats[0]), "本章有重复内容");
    }

    #[test]
    fn 条目文本_带正文引用并截断() {
        let long = "剧".repeat(60);
        let d = json!({
            "矛盾": [{"type": "fact", "why": "数量对不上", "quote": long.as_str()}],
            "重复": [],
        });
        let (conflicts, _) = fact_audit_split(&d);
        let line = fact_item_text(&conflicts[0]);
        assert!(line.starts_with("数量对不上（正文：剧"));
        assert!(line.ends_with('）'));
        // why 缺项时 fact_item_text 用兜底文案，不会只剩半个括号
        assert_eq!(
            fact_item_text(&json!({"quote": "剧情要点A"})),
            "本章与人物状态卡有矛盾（正文：剧情要点A）"
        );
        assert_eq!(fact_item_text(&json!({"why": "称呼写错"})), "称呼写错");
    }
}

#[cfg(test)]
mod old_history_audit_tests {
    use super::*;

    #[test]
    fn 旧章时间线验收提示明确不是本章场景要求() {
        let items = vec![json!({
            "text": "【旧章时间线·只防倒退】第20章｜旧场景",
            "terms": [],
            "约束": true,
            "旧章历史": true
        })];
        let p = _audit_prompt(&items, "第21章 新场景正文", None);
        assert!(p.contains("【约束·旧章历史】"));
        assert!(p.contains("不是本章要重写的场景"));
        assert!(p.contains("不要因为条目里写的是旧章而本章是新章就判违反"));
        // QCK-239：旧章历史条目也豁免人物可变属性的跨章/跨天自然变化
        assert!(p.contains(CONTINUITY_OLD_HISTORY_EXEMPT));
    }
}

#[cfg(test)]
mod continuity_rules_tests {
    use super::*;

    const TL: &str = "【时间线（精简；按时间点判断可变属性，持续状态无改变交代默认延续）】\n\
当前故事时间：第1年 第3天（第3天）夜里\n节点（按时间顺序）：\n- 剧情要点A（第3天）";

    /// 四处校验共用的统一口径必须包含这四条，且不带任何具体书名/人物/物品例子。
    #[test]
    fn 统一口径四条齐全() {
        assert!(CONTINUITY_RULES.contains("带「（第N章）」标注的条目按截至该章理解"));
        assert!(CONTINUITY_RULES.contains("持续/恒定事实"));
        assert!(CONTINUITY_RULES.contains("默认延续到本章"));
        assert!(CONTINUITY_RULES.contains("以最新明确状态为准"));
        assert!(CONTINUITY_RULES.contains("数量/件数写错"));
        assert!(CONTINUITY_RULES_SHORT.contains("默认延续"));
        assert!(CONTINUITY_RULES_SHORT.contains("可变属性"));
    }

    #[test]
    fn 事实复核提示词含统一口径并可注入精简时间线() {
        let state = "## 人物甲\n- 身份：甲职\n- 状态：[进行中] 剧情要点A（第3章）\n";
        let p = fact_audit_prompt("剧情要点A 正文", state, "", "上一章结尾", TL);
        assert!(p.contains(CONTINUITY_RULES));
        assert!(p.contains(
            "可变属性跨章/跨天自然变化、以及持续状态没有改变交代时按原状态延续，都不能报冲突"
        ));
        assert!(p.contains("【时间线（精简"));
        // 旧的「一律算矛盾」写法不再出现
        assert!(!p.contains("已写明的物品数量/佩戴/持有状态/外观/处境不能无交代改变"));
        assert!(!p.contains("本章没有交代变化就写成不同数量或状态，也算矛盾"));
        // 数量/不可逆/作者确认的硬校验保留
        assert!(p.contains("本章有没有写错（单数写成多个、多出人来、件数对不上）"));
        assert!(p.contains("[不可逆]/[作者确认]口径"));
        // 时间线为空就不注入这一节
        let p2 = fact_audit_prompt("剧情要点A 正文", state, "", "", "");
        assert!(!p2.contains("【时间线（精简"));
        assert!(!p2.contains("【上一章结尾"));
    }

    #[test]
    fn 写前计划核对提示词含统一口径() {
        let p = plan_fact_check_prompt("第4章计划：剧情要点A", "## 人物甲\n- 身份：甲职\n", "");
        assert!(p.contains(CONTINUITY_RULES));
        assert!(p.contains("只有计划与状态卡的最新明确记录"));
        assert!(p.contains("只有状态卡明确标成不可逆/不可变的事实"));
    }
}

#[cfg(test)]
mod book_req_tests {
    use super::*;

    #[test]
    fn book_requirements_precheck_prompts_carry_requirements() {
        let req = "人物甲的称呼全程只用甲名";
        let pf = plan_fact_check_prompt("第7章 计划：事件A", "## 人物甲\n- 身份：甲职\n", req);
        assert!(pf.contains("【本书写作要求"));
        assert!(pf.contains(req));
        assert!(pf.contains("与本章无关的要求不用管"));
        let pf0 = plan_fact_check_prompt("第7章 计划：事件A", "## 人物甲\n- 身份：甲职\n", "");
        assert!(!pf0.contains("【本书写作要求"), "空要求不注入");
        let cs = plan_common_sense_prompt("第7章 计划：事件A", "## 人物甲\n- 身份：甲职\n", req);
        assert!(cs.contains("【本书写作要求"));
        assert!(cs.contains(req));
        assert!(cs.contains("与本章无关的要求不用管"));
        let cs0 = plan_common_sense_prompt("第7章 计划：事件A", "## 人物甲\n- 身份：甲职\n", "");
        assert!(!cs0.contains("【本书写作要求"), "空要求不注入");
    }

    #[test]
    fn book_requirements_audit_prompt_has_skip_rule() {
        let items = vec![json!({"text": "人物甲之后不得黑化", "terms": [], "约束": true})];
        let p = _audit_prompt(&items, "人物甲把茶喝了，说改天再来。", None);
        assert!(
            p.contains("（1）【约束】人物甲之后不得黑化"),
            "约束标记照旧渲染"
        );
        assert!(
            p.contains("与本章无关的【约束】条目"),
            "缺只判违反的跳过规则句"
        );
        assert!(
            p.contains("不得因后续章节才该发生的事没在本章出现而判违反"),
            "缺不得按后续章节判违反的规则句"
        );
    }
}
