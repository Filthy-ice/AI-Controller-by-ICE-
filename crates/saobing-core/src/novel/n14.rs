//! 旧版 llama-console.py 11881–12695 的逐函数迁移（写章主流水线）。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use regex::Regex;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版 2930–2986 段；底座 novel.rs 没收这几个）

/// 旧版 `NOVEL_THINK_MAX_OUT`：Qwen4 思考档的单次上限（模型卡 high 档就是 12288）。
const NOVEL_THINK_MAX_OUT: u64 = 12288;
/// 旧版 `NOVEL_DRAFT_RETRY`：第一版字数相差太大就重写，最多写这么多遍。
const NOVEL_DRAFT_RETRY: usize = 3;
/// 旧版 `NOVEL_FACT_AUDIT`：落盘前事实一致性复核（模型语义判断）。
const NOVEL_FACT_AUDIT: bool = true;
/// 旧版 `NOVEL_PLAN_FACT_CHECK`：写前事实核对（计划跟状态卡对不对得上）。
const NOVEL_PLAN_FACT_CHECK: bool = true;
/// 旧版 `NOVEL_COMMON_SENSE`：写前常识核对（计划里的事件在现实里成不成立）。
const NOVEL_COMMON_SENSE: bool = true;
/// 旧版 `NOVEL_HOOK_TOPOFF`：整章都没写到钩子 → 结尾后补 1～3 句。
const NOVEL_HOOK_TOPOFF: bool = true;
/// 旧版 `NOVEL_DRAFT_PER_SCENE`：第一版按分镜一场一趟写。
const NOVEL_DRAFT_PER_SCENE: bool = true;
/// 旧版 `NOVEL_DRAFT_THINK`：Qwen4 主稿改「整章一趟 + 开思考」。
const NOVEL_DRAFT_THINK: bool = true;

/// 旧版 `NOVEL_REQ_DONE`（13463）：实现度低于这个数就带着缺陷清单让它自己重写一遍。
/// 本片自己留一份（同值 0.95），不与后面分片抢同一个常量名。
const NOVEL_REQ_DONE: f64 = 0.95;

// ---------------------------------------------------------------- 小工具

fn tchars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn phase_stage(phase: &str, stage: &str) -> String {
    format!("\u{1f}{phase}\u{1f}{stage}")
}

fn tail_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    v[v.len().saturating_sub(n)..].iter().collect()
}

/// 旧版 `nws = lambda s: len(re.sub(r"\s", "", s))`：去掉所有空白后的字数。
fn nws(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

/// Python 真值判断（None／False／0／""／[]／{} 为假）。
fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Python 整数取值（数字／数字字符串）。
fn py_int(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        Value::Bool(b) => {
            if *b {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// 旧版 `"%s" % r["finish"]`：None 印成 "None"，字符串原样。
fn py_disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// 旧版 `round(x, d)`。
fn round_n(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

/// 旧版 `novel_chat` 返回的 dict 形状（`text`／`finish`／`secs`／`tokens`／`think_only`…）。
fn chat_to_val(c: &Chat) -> Value {
    json!({
        "text": c.text,
        "finish": if c.finish.is_empty() { Value::Null } else { json!(c.finish) },
        "secs": c.secs,
        "tokens": c.tokens,
        "prompt_tokens": c.prompt_tokens,
        "reasoning_len": c.reasoning_len,
        "think_only": c.think_only,
        "role_leak": c.role_leak,
    })
}

/// 旧版 `re.findall(r"【原】\s*(.*?)\s*【改】\s*(.*?)(?=\n\s*【原】|\Z)", text, re.S)`：
/// Rust regex 没有回溯/lookahead，手写等价的顺序扫描。
fn parse_rewrites(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut pos = 0usize;
    while pos <= text.len() {
        let Some(rel) = text[pos..].find("【原】") else { break };
        let after_o = pos + rel + "【原】".len();
        let rest = &text[after_o..];
        let trimmed = rest.trim_start();
        let lead = rest.len() - trimmed.len();
        let Some(rel2) = trimmed.find("【改】") else { break };
        let o_raw = &trimmed[..rel2];
        let o = o_raw.trim().to_string();
        let g_start = after_o + lead + rel2 + "【改】".len();
        let rest2 = &text[g_start..];
        // 找下一个 `\n\s*【原】`，找不到就到文末
        let mut end = text.len();
        for (i, ch) in rest2.char_indices() {
            if ch == '\n' {
                let after = &rest2[i + 1..];
                if after.trim_start().starts_with("【原】") {
                    end = g_start + i;
                    break;
                }
            }
        }
        let g = rest2[..end - g_start].trim().to_string();
        out.push((o, g));
        if end <= pos {
            break;
        }
        pos = end;
    }
    out
}

// ---------------------------------------------------------------- 写章前分场草稿

const DRAFT_SYS: &str = "你是中文网络小说的细纲编辑。只输出分场情节草稿，不写正文，不解释，不用客套话。";

fn draft_scenes_text(rows: &[Value], hook: &str) -> (usize, String) {
    let k = rows.len().max(1);
    let mut out = String::new();
    if rows.is_empty() {
        out.push_str("第1场｜按本章大纲、上一章结尾和作者要求推进本章事件。\n");
    }
    for (i, r) in rows.iter().enumerate() {
        let ev = r.get("event").and_then(|v| v.as_str()).unwrap_or("").trim();
        let place = r.get("place").and_then(|v| v.as_str()).unwrap_or("").trim();
        let md = r
            .get("emotions")
            .and_then(|v| v.as_str())
            .filter(|x| !x.trim().is_empty())
            .or_else(|| r.get("mood_how").and_then(|v| v.as_str()))
            .or_else(|| r.get("mood").and_then(|v| v.as_str()))
            .unwrap_or("")
            .trim();
        out.push_str(&format!(
            "第{}场｜地点：{}｜事件：{}｜人物情绪：{}\n",
            i + 1,
            if place.is_empty() { "按上下文" } else { place },
            if ev.is_empty() { "按本章要求推进" } else { ev },
            if md.is_empty() { "按上下文自然变化" } else { md }
        ));
    }
    if !hook.trim().is_empty() {
        out.push_str(&format!("本章钩子：{}\n", hook.trim()));
    }
    (k, out)
}

fn draft_call_with(sys: &str, q: &str, max_out: u64, temp: f64) -> Option<String> {
    let (t, sp) = novel_sampling_env(temp, None);
    match chat_opt_auto(
        q,
        sys,
        max_out,
        t,
        sp.think,
        sp.top_p,
        sp.top_k,
        sp.presence_penalty,
    ) {
        Ok(c) => {
            if c.think_only {
                return None;
            }
            let txt = c.text.trim().to_string();
            if txt.is_empty() { None } else { Some(txt) }
        }
        Err(_) => None,
    }
}

fn draft_call(q: &str, max_out: u64, temp: f64) -> Option<String> {
    draft_call_with(DRAFT_SYS, q, max_out, temp)
}

const DRAFT_CHECK_SYS: &str =
    "你是中文网络小说的细纲编辑。只逐条列出草稿问题，不改写草稿，不写正文，不解释，不用客套话。";

fn parse_draft_issues(text: &str) -> Vec<String> {
    let re = Regex::new(r"^\s*(?:[-*•·]|\d+\s*[.、)）]|[（(]\s*\d+\s*[)）])\s*").unwrap();
    let mut out = Vec::new();
    for raw in text.lines() {
        let ln = re.replace(raw.trim(), "").trim().to_string();
        if ln.is_empty() {
            continue;
        }
        let plain: String = ln.chars().filter(|c| !c.is_whitespace()).collect();
        if matches!(plain.as_str(), "无" | "无问题" | "没有问题" | "暂无" | "暂无问题")
            || plain.starts_with("没有发现明显问题")
            || plain.starts_with("未发现明显问题")
        {
            continue;
        }
        if !out.contains(&ln) {
            out.push(ln);
        }
        if out.len() >= 8 {
            break;
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn check_chapter_draft(
    name: &str,
    n: i64,
    ctx: &str,
    note: &str,
    hint: &str,
    draft: &str,
    rows: &[Value],
    hook: &str,
) -> Vec<Value> {
    let (k, rows_txt) = draft_scenes_text(rows, hook);
    let q = format!(
        "下面是《{name}》第 {n} 章的**分场情节草稿**、分场表和本章要求。请检查草稿，只列出真正需要修改的问题，最多 6 条。\n\
检查项：漏掉本场关键事件/人物情绪变化/本章钩子；两场重复同一件事或对白；把后面场的事件提前写进前面场；与上下文、人物状态、时间地点、称呼或身份关系矛盾；违反本章要求或修改口径；**场景转换缺过场/缺时间地点跳转或人物凭空换场；对白对象突然切换（上一段还在和甲说话，下一段突然变成和乙已经说过话，中间没有切换交代）**。\n\
**作者已在当前草稿里手动修改或已拍板过的内容以当前草稿为准；分场表只作补漏参考，不要因为草稿与分场表措辞/安排不同就要求改回原样，也不要把作者改好的地方再列成问题。**\n\
每条一行，格式严格为「第X场：具体问题」，必须写清这一场具体哪里有问题/缺什么/和什么冲突（不能只写人物名或一个词）；如果确实没有明显问题，只输出「无」。\n\
不要改写草稿，不要写正文，不要解释。\n\n\
【本章分场表（共 {k} 场，仅作补漏参考；作者改过的地方以当前草稿为准）】\n{rows_txt}\n\
【本章要求】\n{}\n\
【必须解决的问题/修改口径】\n{}\n\n\
【当前分场草稿（作者手动修改优先）】\n{}\n\n\
【上下文】\n{}",
        if note.trim().is_empty() { "按大纲自然推进" } else { note.trim() },
        if hint.trim().is_empty() { "（无）" } else { hint.trim() },
        tchars(draft, 8000),
        tchars(ctx, 10000)
    );
    let issues = draft_call_with(DRAFT_CHECK_SYS, &q, 700, 0.15)
        .map(|t| parse_draft_issues(&t))
        .unwrap_or_default();
    let raw_state = _read(&_novel_dir(name).join("人物状态.md"));
    let names = cast_mod::card_blocks(&novel_state_fmt(&raw_state)).order;
    let issues: Vec<String> = issues
        .into_iter()
        .filter(|x| !issue_looks_names_only(x, &names))
        .collect();
    draft_issue_objects(&issues, draft, &names)
}

fn issue_looks_names_only(issue: &str, names: &[String]) -> bool {
    let t = issue
        .split(|c| c == '：' || c == ':')
        .last()
        .unwrap_or(issue)
        .trim();
    let mut rest = t.to_string();
    for n in names {
        if !n.trim().is_empty() {
            rest = rest.replace(n.trim(), "");
        }
    }
    let rest: String = rest
        .chars()
        .filter(|c| !matches!(c, ' ' | '、' | ',' | '，' | '。' | '；' | ';' | '和' | '与' | '、'))
        .collect();
    rest.is_empty()
}

fn clean_draft_options(opts: &[String], names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for o in opts {
        let t = o.trim();
        let ol = t.chars().count();
        if !(4..=50).contains(&ol) || out.contains(&t.to_string()) {
            continue;
        }
        // 只写了一串人名的“选项”不算修复口径
        let mut rest = t.to_string();
        for n in names {
            if !n.trim().is_empty() {
                rest = rest.replace(n.trim(), "");
            }
        }
        let rest: String = rest
            .chars()
            .filter(|c| !matches!(c, ' ' | '、' | ',' | '，' | '。' | '；' | ';' | '和' | '与'))
            .collect();
        if rest.is_empty() {
            continue;
        }
        out.push(t.to_string());
        if out.len() >= 3 {
            break;
        }
    }
    out
}

const DRAFT_OPTIONS_SYS: &str =
    "你是中文网络小说的细纲编辑。只给每条草稿问题列候选修改口径，不改写草稿，不解释，不用客套话。";

fn parse_issue_option_lines(text: &str, n: usize) -> Vec<(String, Vec<String>)> {
    let mut out = vec![(String::new(), Vec::new()); n];
    let re = Regex::new(r"^\s*(?:第\s*)?(\d+)\s*(?:条|题|个)?\s*[：:、.)）\-]\s*(.+)$").unwrap();
    for raw in text.lines() {
        let ln = raw.trim().trim_start_matches('`').trim();
        let Some(c) = re.captures(ln) else { continue };
        let idx: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        if idx == 0 || idx > n {
            continue;
        }
        let body = c.get(2).map(|m| m.as_str()).unwrap_or("");
        let parts: Vec<String> = body
            .split(|ch| ch == '｜' || ch == '|')
            .map(|part| {
                let opt = part
                    .trim()
                    .trim_matches(|ch| matches!(ch, '"' | '\'' | '“' | '”' | '‘' | '’' | '「' | '」' | '『' | '』' | ' '))
                    .trim_end_matches(['。', '；', ';']);
                opt.trim().to_string()
            })
            .filter(|x| !x.is_empty())
            .collect();
        if parts.is_empty() {
            continue;
        }
        let mut labeled_who: Option<String> = None;
        let mut labeled_opts: Vec<String> = Vec::new();
        for part in &parts {
            let p = part.trim();
            let mut got_who = false;
            for pre in ["人物=", "涉及人物=", "人物：", "人物:"] {
                if let Some(rest) = p.strip_prefix(pre) {
                    labeled_who = Some(rest.trim().to_string());
                    got_who = true;
                    break;
                }
            }
            if !got_who {
                labeled_opts.push(p.to_string());
            }
        }
        let (who, opts) = if let Some(w) = labeled_who {
            (w, labeled_opts)
        } else {
            let first = parts[0].as_str();
            let is_who = matches!(first, "无" | "无人物" | "没人" | "不涉及人物")
                || first.chars().count() <= 8 && !first.chars().any(|c| {
                    matches!(c, '，' | ',' | '。' | '：' | ':' | '改' | '删' | '补' | '按' | '把' | '让' | '写' | '留')
                });
            if is_who && parts.len() >= 2 {
                (first.to_string(), parts[1..].to_vec())
            } else {
                (String::new(), parts)
            }
        };
        let mut clean: Vec<String> = Vec::new();
        for o in opts {
            let ol = o.chars().count();
            if ol > 50 || clean.contains(&o) {
                continue;
            }
            if ol > 0 {
                clean.push(o);
            }
            if clean.len() >= 3 {
                break;
            }
        }
        if !clean.is_empty() {
            out[idx - 1] = (who, clean);
        }
    }
    out
}

fn normalize_draft_who(raw: &str, names: &[String]) -> String {
    let w = raw.trim();
    if w.is_empty() || matches!(w, "无" | "无人物" | "没人" | "不涉及人物") {
        return String::new();
    }
    if names.iter().any(|n| n == w) {
        return w.to_string();
    }
    names
        .iter()
        .find(|n| w.contains(n.as_str()) || n.contains(w))
        .cloned()
        .unwrap_or_default()
}

fn draft_issue_objects(issues: &[String], draft: &str, names: &[String]) -> Vec<Value> {
    let mut out: Vec<Value> = issues
        .iter()
        .map(|x| json!({"src": "草稿", "text": x, "why": "草稿检查发现的问题", "who": ""}))
        .collect();
    if issues.is_empty() {
        return out;
    }
    let lines = issues
        .iter()
        .enumerate()
        .map(|(i, x)| format!("{}）{}", i + 1, x))
        .collect::<Vec<_>>()
        .join("\n");
    let names_show = if names.is_empty() {
        "（没有人物名单，涉及人物都写「无」）".to_string()
    } else {
        names.join("、")
    };
    let base_q = format!(
        "下面是分场草稿的问题清单和人物名单。给每一条问题列 2~3 个候选修改口径，供作者点选；作者也可以自己写。\n\
每个口径必须是一句**具体可执行的修改办法**（6~40字，针对这条问题说明改哪里、改成什么），互相排斥，第一个写你建议的那个；禁止只写人名/称谓/两三个字/“保留/删除/修改”这种空话，不要用引号、JSON、解释。\n\
严格按下面格式输出：每条问题独占一行，行首用「1.」「2.」按问题编号；第一段固定写「人物=涉及人物」（必须从【人物名单】照抄一个，牵涉不到具体人就写「人物=无」），后面每个口径用全角竖线「｜」分隔，不要把多个口径拆成多行。\n\
格式示例：\n1. 人物=张三｜把第1场改成傍晚在书房发生｜按分场表补上漏掉的事件｜删掉与第2场重复的句子\n2. 人物=无｜重写这一场的开头并交代怎么从上一场过来｜只改重复的那几句\n\n\
== 人物名单 ==\n{}\n\n\
== 问题清单（共 {} 条，必须输出 {} 行，编号 1 到 {}） ==\n{}\n\n\
== 当前分场草稿（节选） ==\n{}\n",
        names_show,
        issues.len(),
        issues.len(),
        issues.len(),
        lines,
        tchars(draft, 8000)
    );
    let mut groups = vec![(String::new(), Vec::<String>::new()); issues.len()];
    let mut last_txt = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base_q.clone()
        } else {
            format!(
                "{}\n\n【上一次格式不合格】上次没有按「编号. 人物=xxx｜口径1｜口径2」给全 {} 条问题，或某个口径只是人名/空话/太短/超过50字。请重新输出，只输出 {} 行编号 1 到 {}，每行第一段「人物=姓名或人物=无」，后面跟 2~3 个具体可执行口径（6~40字）用｜分隔，不要解释。\n上一次输出：{}",
                base_q,
                issues.len(),
                issues.len(),
                issues.len(),
                tchars(&last_txt, 700)
            )
        };
        if let Some(t) = draft_call_with(DRAFT_OPTIONS_SYS, &q, 1100, 0.25) {
            let parsed = parse_issue_option_lines(&t, issues.len());
            let mut all = true;
            for (i, g) in groups.iter_mut().enumerate() {
                if g.1.is_empty() {
                    let clean = clean_draft_options(&parsed[i].1, names);
                    if clean.len() >= 2 {
                        *g = (normalize_draft_who(&parsed[i].0, names), clean);
                    }
                }
                if g.1.len() < 2 {
                    all = false;
                }
            }
            if all {
                break;
            }
            last_txt = t;
        }
    }
    for (i, o) in out.iter_mut().enumerate() {
        let (who, picks) = groups.get(i).cloned().unwrap_or_default();
        let final_picks = if picks.len() < 2 {
            vec!["按分场表重写这一场".to_string(), "只改有问题的那几句".to_string()]
        } else {
            picks
        };
        if let Some(m) = o.as_object_mut() {
            m.insert("opts".to_string(), json!(final_picks));
            m.insert("who".to_string(), json!(who));
        }
    }
    out
}

fn draft_answer_text(d: &Value, a: Option<&Value>) -> String {
    let custom = a
        .and_then(|v| v.get("text"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if !custom.is_empty() {
        return custom;
    }
    let pick = a
        .and_then(|v| v.get("pick"))
        .and_then(Value::as_i64)
        .unwrap_or(-1);
    if pick >= 0 {
        if let Some(opt) = d
            .get("opts")
            .and_then(Value::as_array)
            .and_then(|arr| arr.get(pick as usize))
            .and_then(Value::as_str)
        {
            return opt.to_string();
        }
    }
    String::new()
}

fn write_kept_draft_answers(name: &str, n: i64, issues: &[Value], answers: &[Value]) {
    for (i, d) in issues.iter().enumerate() {
        let a = answers.get(i);
        let keep = a
            .and_then(|v| v.get("keep"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !keep {
            continue;
        }
        let chosen = draft_answer_text(d, a);
        if chosen.is_empty() {
            continue;
        }
        let who = d.get("who").and_then(Value::as_str).unwrap_or("").trim().to_string();
        if who.is_empty() {
            act_log(
                "小说工坊",
                &format!("‖ 第 {} 章草稿口径勾了写卡，但没指明人物，只这一章生效：{}", n, chosen),
            );
            continue;
        }
        let (okp, pmsg) = novel_confirm_write(name, n, &chosen, &who);
        act_log(
            "小说工坊",
            &format!(
                "‖ 第 {} 章草稿口径{}人物状态卡（{}）：{}",
                n,
                if okp { "写入" } else { "没能写入" },
                who,
                if pmsg.is_empty() { chosen } else { pmsg }
            ),
        );
    }
}

fn prev_chapter_end_scene(name: &str, n: i64) -> String {
    if n <= 1 {
        return String::new();
    }
    let tl = timeline_load(name);
    let evs = tl["events"].as_array().cloned().unwrap_or_default();
    if let Some(last) = evs
        .iter()
        .rev()
        .find(|e| {
            e.get("status").and_then(Value::as_str).unwrap_or("actual") == "actual"
                && e.get("chapter").and_then(Value::as_i64).unwrap_or(0) < n
        })
    {
        return format!(
            "第{}天 {}｜{}",
            last["day"].as_i64().unwrap_or(1),
            last["time"].as_str().unwrap_or(""),
            last["place"].as_str().unwrap_or("")
        );
    }
    let (sec, _fp, _k) = _novel_storyboard_load(name, n - 1);
    let rows = _novel_storyboard_parse_table(&sec);
    if let Some(r) = rows.last() {
        return format!(
            "{}｜{}",
            r.get("time").and_then(Value::as_str).unwrap_or(""),
            r.get("place").and_then(Value::as_str).unwrap_or("")
        );
    }
    String::new()
}

fn parse_updated_plan_line(text: &str, n: i64) -> Option<String> {
    let re = Regex::new(&format!(r"(?m)^\s*(?:[-*•]\s*)?第\s*{}\s*章.*$", n)).unwrap();
    for raw in text.lines() {
        let ln = raw.trim().trim_matches('`').trim();
        if let Some(m) = re.find(ln) {
            let line = m.as_str().trim().to_string();
            if let Some(t) = novel_task_parse(&line) {
                if novel_task_ok(&t) {
                    let title = t.get("title").and_then(Value::as_str).unwrap_or("").to_string();
                    let events: Vec<String> = t
                        .get("events")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                        .unwrap_or_default();
                    let moods = t.get("moods").cloned().unwrap_or(Value::Null);
                    let mood_arg = if moods.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                        moods
                    } else {
                        t.get("mood").cloned().unwrap_or(Value::Null)
                    };
                    let hook = t.get("hook").and_then(Value::as_str).unwrap_or("").to_string();
                    return Some(novel_task_line(n as u64, &title, &events, &mood_arg, &hook, None));
                }
            }
            return None;
        }
    }
    None
}

/// 把作者对写前问答的回答按固定章节计划格式回写第 n 章计划行；失败保留旧行。
pub fn sync_plan_with_answers(name: &str, n: i64, qa: &[(String, String)]) -> (bool, String) {
    if qa.is_empty() {
        return (false, String::new());
    }
    let rows = novel_plan_rows(name);
    let cur = rows
        .iter()
        .find(|r| r["no"].as_i64() == Some(n))
        .and_then(|r| r["line"].as_str())
        .unwrap_or("")
        .to_string();
    if cur.trim().is_empty() {
        return (false, "章节计划里没有这一章的行，回答只在本章生效".to_string());
    }
    let qa_txt = qa
        .iter()
        .enumerate()
        .map(|(i, (q, a))| format!("{}. 问：{}\n   答：{}", i + 1, q, a))
        .collect::<Vec<_>>()
        .join("\n");
    let base_q = format!(
        "下面是《{name}》第 {n} 章当前章节计划行，以及作者刚才对写前问题的回答。请把作者回答落实到这一行的固定格式里。\n\
规则：\n\
1. 只输出修改后的第{n}章这一行；禁止解释、禁止输出其他章节、禁止代码块。\n\
2. 格式固定为：第{n}章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：起始情绪→结束情绪；人物乙：… 2.…｜钩子：……\n\
3. 作者回答改了什么就改对应的事件/场景/时间/地点/称呼/事实；回答没涉及的部分保持原样。\n\
4. 若某场事件被改/被换，对应情绪也要按新事件重写；情绪按场编号、一场一条，用「人物：起→终」，多人用「；」隔开，条数与事件一一对应。\n\
5. 章名默认不改；只有回答明确要求改章名才改。\n\
6. 不要写正文。\n\n【当前章节计划行】\n{cur}\n\n【作者问答】\n{qa_txt}\n"
    );
    let sys = "你是中文网络小说的细纲编辑，只按固定格式输出修改后的章节计划行，不写正文，不解释，不用客套话。";
    let mut last_err = String::new();
    let mut last_txt = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base_q.clone()
        } else {
            format!(
                "{}\n\n【上一次格式不合格】{}\n请严格按固定格式重新输出第{}章这一行；上一次输出片段：{}",
                base_q,
                last_err,
                n,
                tchars(&last_txt, 400)
            )
        };
        let r = match chat_auto(&q, sys, 900, 0.25) {
            Ok(r) => r,
            Err(e) => { last_err = format!("调用失败：{}", e); continue; }
        };
        if r.think_only {
            last_err = "只输出了思考块，没有计划行".to_string();
            continue;
        }
        let text = r.text.trim().to_string();
        last_txt = text.clone();
        let Some(line) = parse_updated_plan_line(&text, n) else {
            last_err = "没有按「第N章 章名｜事件：…｜情绪：…｜钩子：…」格式返回".to_string();
            continue;
        };
        let (ok, msg) = novel_plan_put_line(name, n, &line);
        if !ok {
            last_err = msg;
            continue;
        }
        act_log(
            "小说工坊",
            &format!("‖ 写前问答已回写章节计划（第 {} 章）：{}", n, tchars(&line, 120)),
        );
        if timeline_path(name).is_file() {
            let (tl_ok, tl_msg) = novel_timeline_plan_sync_one(name, n);
            if tl_ok && !tl_msg.is_empty() {
                act_log(
                    "小说工坊",
                    &format!("‖ 第 {} 章计划时间线已随新计划刷新：{}", n, tl_msg),
                );
            } else if !tl_ok && !tl_msg.is_empty() {
                act_log(
                    "小说工坊",
                    &format!("‖ 第 {} 章计划时间线没刷新：{}", n, tl_msg),
                );
            }
        }
        return (true, line);
    }
    (false, if last_err.is_empty() { "章节计划回写失败".to_string() } else { format!("章节计划回写失败：{}", last_err) })
}

fn draft_issue_prompt(issues: &[Value], answers: &[Value]) -> String {
    if issues.is_empty() {
        return "只做必要的轻微修改：逐场检查是否漏场、漏事件/人物情绪变化/本章钩子，是否两场重复同一件事或对白，是否把后面场的事件提前写进前面场，是否人物称呼/时间地点/事实矛盾；没有问题的场保持原样，不要重写整篇。".to_string();
    }
    let mut lines = Vec::new();
    for (i, d) in issues.iter().enumerate() {
        let text = d.get("text").and_then(Value::as_str).unwrap_or("");
        let a = answers.get(i);
        let pick = a
            .and_then(|v| v.get("pick"))
            .and_then(Value::as_i64)
            .unwrap_or(-1);
        let custom = a
            .and_then(|v| v.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let opts = d
            .get("opts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let chosen = if !custom.is_empty() {
            custom
        } else if pick >= 0 {
            opts.get(pick as usize)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let how = if chosen.is_empty() {
            "按你的判断把这一条改掉".to_string()
        } else {
            chosen
        };
        lines.push(format!("{}. 问题：{}
   修改口径：{}", i + 1, text, how));
    }
    format!(
        "作者已检查草稿并对下面的问题给出了修改口径。只做必要的小改，逐条按口径修掉这些问题；作者手动改过但没被点名的内容保持原样，不要重写整篇：
{}",
        lines.join("
")
    )
}

fn parse_scene_draft(text: &str, k: usize) -> Vec<String> {
    let re = Regex::new(r"(?m)^\s*第\s*([0-9]+)\s*场\s*[：:、.\-]?\s*").unwrap();
    let ms: Vec<_> = re.find_iter(text).collect();
    let mut out = vec![String::new(); k];
    for (i, m) in ms.iter().enumerate() {
        let num: usize = re
            .captures(m.as_str())
            .and_then(|c| c.get(1))
            .and_then(|x| x.as_str().parse::<usize>().ok())
            .unwrap_or(0);
        let end = ms.get(i + 1).map(|x| x.start()).unwrap_or(text.len());
        let body = text[m.end()..end].trim();
        if num >= 1 && num <= k && !body.is_empty() {
            out[num - 1] = body.to_string();
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn make_chapter_draft(
    name: &str,
    n: i64,
    ctx: &str,
    note: &str,
    hint: &str,
    rows: &[Value],
    hook: &str,
) -> Option<String> {
    let (k, rows_txt) = draft_scenes_text(rows, hook);
    let mut q = format!(
        "为《{name}》第 {n} 章写一份**分场情节草稿**（不是正文，只写每场要发生什么的骨架）。\n\
这一章共 {k} 场，必须严格按下面分场表逐场写，输出必须以「第1场：」开头，依次写到「第{k}场：」，一场也不能少。\n\
每场写清：地点/时间；按顺序发生的事件和动作（必须写进本场事件）；关键对话/称呼的意图；人物情绪从什么变到什么；这一场停在哪里、怎么接下一场。\n\
硬规矩：\n\
1. 同一件事、同一个提问、同一句对话、同一个动作只能在一场里写一次，绝对不许在两场重复；\n\
2. 前面场已经发生过的事，后面场不要重写；不要把后面场的事件提前写进本场；\n\
3. 最后一个场必须落到本章钩子；\n\
4. 有【本章要求/修订要求】时优先落实，不得和人物状态/设定冲突；\n\
5. 不要写正文、不要抒情、不要解释；直接输出分场草稿。\n\n\
【本章分场表】\n{rows_txt}\n\
【本章要求】\n{}\n\
【必须解决的问题/修改口径】\n{}\n\n\
【上下文】\n{}",
        if note.trim().is_empty() { "按大纲自然推进" } else { note.trim() },
        if hint.trim().is_empty() { "（无，按分场表写全且不重复）" } else { hint.trim() },
        tchars(ctx, 16000)
    );
    for attempt in 0..2 {
        if let Some(mut txt) = draft_call(&q, 2048, 0.55) {
            let parsed = parse_scene_draft(&txt, k);
            let ok = parsed.iter().filter(|x| !x.trim().is_empty()).count() >= k;
            if ok || k <= 1 {
                return Some(txt);
            }
            if attempt == 0 {
                txt.clear();
                q.push_str(&format!(
                    "\n\n【上一次草稿格式不对】必须每场单独一行开头写「第1场：」到「第{}场：」，共 {} 场，不能合并或漏掉场次。请重新输出完整草稿。",
                    k, k
                ));
            }
            continue;
        }
    }
    None
}

fn revise_chapter_draft(
    name: &str,
    n: i64,
    draft: &str,
    problems: &str,
    note: &str,
    rows: &[Value],
    hook: &str,
    author_answers: &str,
) -> String {
    let (k, rows_txt) = draft_scenes_text(rows, hook);
    let prob = if problems.trim().is_empty() {
        "按下面逐条检查并修草稿：\n1. 有没有漏掉某一场事件、人物情绪或作者要求？\n2. 有没有同一事件/提问/对白/动作在两场重复？\n3. 有没有把后面场的事件提前写进前面场？\n4. 每场结尾是否自然接下一场，最后一场是否落到本章钩子？换场是否缺简短时间跳转/过场接口，人物是否凭空换场？\n5. 对白对象是否突然切换：上一段还在和甲说话，下一段突然变成和乙已经说过话，中间没有交代？\n6. 人物称呼/时间/地点/事实是否和上下文及人物状态一致？\n没有问题的场保持原样，有问题的改掉。"
    } else {
        problems.trim()
    };
    let q = format!(
        "下面是《{name}》第 {n} 章的当前分场草稿，以及必须修改的问题/口径。请按问题逐条做必要的小改：漏掉的补上，重复的删掉/合并，写错位置或事实的改正；没有问题的部分不要乱改。\n\
**当前草稿里作者手动改过或已经拍板的内容优先级最高，必须保留；如果某个问题/口径和当前草稿里作者已改好的内容冲突，以当前草稿为准，只修仍未解决的部分，不要把内容恢复成旧版或分场表原样。**\n\
**最终草稿必须以【当前草稿】为底稿做最小必要修改：只改问题/口径点到的地方；不要按旧蓝图、旧章节规划或分场表重新生成整篇草稿，也不要丢掉当前草稿里没问题的内容。**\n\
只输出修改后的完整分场草稿，仍然严格以「第1场：」开头依次写到「第{}场：」，共 {} 场，每场一段；不要解释，不要写正文。\n\n\
【必须修改的问题/口径（与作者当前草稿冲突的地方以当前草稿为准）】\n{prob}\n\n\
【作者已确认的口径（整章全程必须遵守；旧计划/旧分场表冲突以这里为准）】\n{}\n\n\
【本章要求】\n{}\n\n\
【本章分场表（仅作补漏参考）】\n{rows_txt}\n\n\
【当前草稿（作者手动修改优先）】\n{}",
        k, k,
        if author_answers.trim().is_empty() { "（无）" } else { author_answers.trim() },
        if note.trim().is_empty() { "按大纲自然推进" } else { note.trim() },
        tchars(draft, 8000)
    );
    match draft_call(&q, 2048, 0.35) {
        Some(txt) => {
            let parsed = parse_scene_draft(&txt, k);
            if k <= 1 || parsed.iter().filter(|x| !x.trim().is_empty()).count() >= k {
                txt
            } else {
                draft.to_string()
            }
        }
        None => draft.to_string(),
    }
}

// ---------------------------------------------------------------- 11881 `_novel_write_chapter`

/// 旧版 `_novel_write_chapter`：写章主流水线（写前核对／写前问答／按场写／整章润色／
/// 复读与收尾修理／查重定点重写／验收／事实复核／落盘／更新记忆／报告）。
#[allow(clippy::too_many_arguments)]
pub fn _novel_write_chapter(
    name: &str,
    note: &str,
    words: u64,
    progress: &mut dyn FnMut(&str, f64),
    hint: &str,
    style_ref: bool,
    stop: &dyn Fn() -> bool,
    confirm: Option<&dyn Fn(&str, &str, &str) -> (bool, String)>,
    ask: Option<&dyn Fn(i64, &[Value]) -> Vec<Value>>,
    revise: Option<&dyn Fn(&[Value]) -> Option<Vec<Value>>>,
    draft_review: Option<&dyn Fn(&Value) -> Option<Value>>,
) -> (bool, String) {
    write_chapter_impl(name, note, words, progress, hint, style_ref, stop, confirm, ask, revise, draft_review, None, "")
}

#[allow(clippy::too_many_arguments)]
fn write_chapter_impl(
    name: &str,
    note: &str,
    words: u64,
    progress: &mut dyn FnMut(&str, f64),
    hint: &str,
    style_ref: bool,
    stop: &dyn Fn() -> bool,
    confirm: Option<&dyn Fn(&str, &str, &str) -> (bool, String)>,
    ask: Option<&dyn Fn(i64, &[Value]) -> Vec<Value>>,
    revise: Option<&dyn Fn(&[Value]) -> Option<Vec<Value>>>,
    draft_review: Option<&dyn Fn(&Value) -> Option<Value>>,
    draft_seed: Option<&str>,
    carried_answers: &str,
) -> (bool, String) {
    let mut author_blk = carried_answers.trim().to_string();
    let req_txt = novel_requirements_read(name);
    if !req_txt.is_empty() && !author_blk.contains(&req_txt) {
        let req_block = novel_requirements_block(name);
        author_blk = if author_blk.is_empty() {
            req_block.trim().to_string()
        } else {
            format!("{}\n\n{}", req_block.trim(), author_blk)
        };
    }
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let mut c = novel_context(name);
    if !_novel_dir(name).is_dir() {
        return (false, format!("没有《{}》这本书", name));
    }
    let n: i64 = c["next_no"].as_i64().unwrap_or(1);
    let mut plan = novel_plan(name);
    let total: u64 = plan["total"].as_u64().unwrap_or(0);
    if total > 0 && (n as u64) > total {
        return (
            false,
            format!(
                "《{}》计划写 {} 章，第 {} 章就是结局章，已经写完了。\n\
想接着写就先点「排大纲」把总章数往后加，\
或者在长期记忆里选中 大纲 点「改这张卡」，把总章数改成你要的数字。",
                name, total, total
            ),
        );
    }
    // 动笔前把会随这一章变的卡整张存一份：删章时整张还原（人物状态和设定卡也能退回去）
    let _ = novel_snapshot_before_write(name, n as u64);
    // 任务单闸门（他 2026-11-04 定的"自动补，写章前顺手补"）：这一章的计划要是还停在
    // 一句话概述（或情绪没拆到场），先花十几秒把它排成"每场一件事＋每场一个心情"能逐条核的任务单再动笔。
    // 为什么拦：没有清单，落盘前的验收就只剩记忆卡那两条，实现度算出来 100% 也是假的——
    // 这正是他说的"写出来的剧情和人物要表达的情感跟章节计划对不上，还没人拦"。
    // 一次补齐的是整段计划里所有未写的章，补过就不再问，所以只有第一次会多花这一趟。
    let (gap, _unplanned) = novel_plan_task_gap(name, plan["plan"].as_str());
    if gap.contains(&(n as u64)) {
        progress(
            &phase_stage("prepare", "这一章的计划还没拆到场，先花十几秒排成任务单（每场一件事＋每场一个心情）…"),
            0.15,
        );
        let mut prep_prog = |st: &str, pc: f64| progress(&phase_stage("prepare", st), pc);
        let (ok_t, t_msg0) = novel_task_expand(name, &mut prep_prog);
        let t_msg = t_msg0.trim_end_matches('。').to_string(); // 后面还要套括号，别让句号夹在括号里
        plan = novel_plan(name);
        let (gap, _unplanned) = novel_plan_task_gap(name, plan["plan"].as_str());
        if gap.contains(&(n as u64)) {
            // 补不成的两种情况分开对待（2026-11-04 真跑实测：事件和钩子都排好了、
            // 只是每场心情问不出来，也照样被拦死，那是拦错了）：
            // ① 单子本来就在（他自己排的事件＋钩子，或上一轮已补上）→ 照写，
            //    验收仍然逐条核事件与钩子，情绪退化成整章那条弧线；
            // ② 连单子都没有（还是一句话概述）→ 不能写，核无可核。
            let t = novel_plan_task_of(name, n, Some(&plan));
            let t_ok = t
                .as_ref()
                .map(|tv| {
                    tv.get("events")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len() >= 2)
                        .unwrap_or(false)
                        && tv.get("hook").map(py_truthy).unwrap_or(false)
                })
                .unwrap_or(false);
            let why = if !ok_t {
                t_msg.clone()
            } else {
                "模型答的几条不合格，已退回".to_string()
            };
            if t_ok {
                let tv = t.as_ref().unwrap();
                let mood = tv.get("mood").and_then(|v| v.as_str()).unwrap_or("");
                let mood_part = if !mood.is_empty() {
                    format!("（{}）", mood)
                } else {
                    "（没定，不核这条）".to_string()
                };
                progress(
                    &phase_stage("prepare", &format!(
                        "第 {} 章的每场心情没能问出来（{}），事件和钩子是你自己排的，\
这一章照这张单子写，情绪按整章那条弧线{}走；\
想拆到场就在「章节计划」里选中这一章点「手动编辑」。",
                        n, why, mood_part
                    )),
                    0.45,
                );
            } else {
                return (
                    false,
                    format!(
                        "第 {} 章的计划行没能排成任务单（{}）。\n\
清单凑不出来就别写了：写完要逐条核的就是这张单子，\
没它等于验收没设。两个办法：在「章节计划」里选中这一章点\
「手动编辑」自己排一行\
（格式：第N章 章名｜事件：1.谁做了什么 2.谁做了什么｜\
情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…｜钩子：留什么悬念——每条写本场各人物「人物：起始情绪→结束情绪」（用→表示变化，多人用「；」隔开）），\
或者再点一次写下一章让模型再排一遍。",
                        n, why
                    ),
                );
            }
        }
    }
    {
        let end_tag = if total > 0 && (n as u64) == total {
            " · 结局章"
        } else {
            ""
        };
        progress(
            &phase_stage("prepare", &format!("正在准备第 {} 章{}（目标 {} 字）…", n, end_tag, words)),
            0.9,
        );
    }
    // 这一章的计划：只在【章节计划】段里找；没排到就把全书计划里管着这一章那一卷附上。
    let mut outline_hint = novel_plan_hint(name, n, Some(&plan));
    let mut _pf_warn = String::new();
    let mut _cs_why = String::new(); // 下面两道核对没跑（被开关关掉、或计划是空的）时保持空串
    let mut _pf_why = String::new();
    // 写前常识核对（12-12 他批的）：跟下面那道书内事实核对分工，这道查"现实里可不可能"。
    // 单独成块注入，不往 outline_hint 里追加——outline_hint 还要拿去挑文笔参考，
    // 塞进去会让它按提醒里的词去捡素材。
    let mut cs_blk = String::new();
    let state_fmt0 = novel_state_fmt(c["人物状态"].as_str().unwrap_or(""));
    if NOVEL_COMMON_SENSE && hint.is_empty() && !outline_hint.trim().is_empty() {
        let (cs_bad, why) = novel_plan_common_sense(&outline_hint, &state_fmt0);
        _cs_why = why;
        if cs_bad {
            cs_blk = format!(
                "\n\n【写前常识提醒】{}\n\
计划里这类说法按现实成立的那种写：时间词照字面、不要自行升级或降级，\
身体条件／数量／器械场所／人物做不做得得到都按常理来。\
只改这一处说法，不要把整章计划换掉，也不要因此少写一场。\n",
                _cs_why
            );
            act_log(
                "小说工坊",
                &format!("‖ 写前常识核对（第 {} 章）：{}", n, _cs_why),
            );
        }
    }
    if NOVEL_PLAN_FACT_CHECK && hint.is_empty() {
        let (pf_bad, why) = novel_plan_fact_check(&outline_hint, &state_fmt0);
        _pf_why = why;
        if pf_bad {
            _pf_warn = _pf_why.clone();
            outline_hint += &format!(
                "\n\n【写前事实提醒】{}\n\
如果只是位置/姿势/时间/场景的推进，不要回避：在正文里交代\
角色怎么从上一处到这一处、从上一姿势换到这一姿势；\
只有已结束/不可逆事实被重演、数量写错、称呼或身份关系被改，才需要改计划。",
                _pf_why
            );
        }
    }
    // 写前问一句（12-12 他提的）：模型把这一章拿不准的地方提出来，作者当面答，
    // 答完拼成【作者已确认的口径】注进提示词。没给 ask（别的调用方、回归夹具）就跳过，
    // 行为跟没这个功能一模一样；下面那两次整章重写带着 hint，也不会再问第二遍。
    if ask.is_some() && hint.is_empty() {
        let found: Vec<String> = [_cs_why.clone(), _pf_why.clone()]
            .into_iter()
            .filter(|x| !x.trim().is_empty())
            .collect();
        let card_txt = novel_state_fmt(c["人物状态"].as_str().unwrap_or(""));
        let qs = novel_open_questions(
            name,
            n,
            note,
            &outline_hint,
            &card_txt,
            Some(&found),
        );
        if !qs.is_empty() {
            progress(
                &phase_stage("prepare", &format!("模型对第 {} 章有 {} 处拿不准，摆给你答…", n, qs.len())),
                0.6,
            );
        }
        let ans: Vec<Value> = if !qs.is_empty() {
            match ask {
                Some(f) => f(n, &qs),
                None => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let mut lines: Vec<String> = Vec::new();
        let mut to_card: Vec<String> = Vec::new();
        let mut qa_pairs: Vec<(String, String)> = Vec::new();
        let re_ws = Regex::new(r"\s+").unwrap();
        for (i, qt) in qs.iter().enumerate() {
            let a = if i < ans.len() { Some(&ans[i]) } else { None };
            let (atxt_raw, prm): (String, bool) = match a {
                Some(Value::Array(arr)) => {
                    let t = arr
                        .get(0)
                        .map(|v| match v {
                            Value::Null => String::new(),
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default();
                    let p = arr.get(1).map(py_truthy).unwrap_or(false);
                    (t, p)
                }
                Some(Value::Null) | None => (String::new(), false),
                Some(Value::String(s)) => (s.clone(), false),
                Some(other) => (other.to_string(), false),
            };
            let atxt = re_ws.replace_all(atxt_raw.trim(), " ").into_owned();
            if atxt.is_empty() {
                continue;
            }
            let qtxt = qt["q"].as_str().unwrap_or("");
            let mut ln = format!(
                "{}. 拿不准的是：{}\n   作者答：{}",
                lines.len() + 1,
                qtxt,
                atxt
            );
            let who = qt
                .get("who")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            act_log(
                "小说工坊",
                &format!(
                    "‖ 写前问答（第 {} 章）：{} → {}{}",
                    n,
                    tchars(qtxt, 60),
                    tchars(&atxt, 60),
                    if prm { "（要写进卡）" } else { "" }
                ),
            );
            qa_pairs.push((qtxt.to_string(), atxt.clone()));
            if prm {
                let (okp, pmsg) = novel_confirm_write(name, n, &atxt, &who);
                ln += &format!("（{}）", pmsg);
                if okp {
                    to_card.push(who.clone());
                }
            }
            lines.push(ln);
        }
        if !lines.is_empty() {
            // 先把作者回答回写到本章章节计划行，再重载 plan/outline_hint，后续草稿/分镜/正文/验收都带新计划。
            if !qa_pairs.is_empty() {
                progress(
                    &phase_stage("prepare", &format!("第 {} 章：正在把作者回答回写章节计划…", n)),
                    0.68,
                );
                let (ok_plan, plan_msg) = sync_plan_with_answers(name, n, &qa_pairs);
                if ok_plan {
                    plan = novel_plan(name);
                    outline_hint = novel_plan_hint(name, n, Some(&plan));
                    act_log(
                        "小说工坊",
                        &format!("‖ 第 {} 章写前回答已同步到章节计划（后续生成用新计划）", n),
                    );
                    let _ = plan_msg;
                } else if !plan_msg.is_empty() {
                    act_log(
                        "小说工坊",
                        &format!("‖ 第 {} 章写前回答没回写章节计划：{}", n, plan_msg),
                    );
                }
            }
            let raw = lines.join("\n");
            if !author_blk.is_empty() {
                author_blk.push_str("\n\n");
            }
            author_blk.push_str(&raw);
            // 写前回答和写进卡的条目都可能改过人物状态；重读一次，后续提示词用最新卡。
            c["人物状态"] = json!(_read(&_novel_dir(name).join("人物状态.md")));
            let _ = &to_card;
        }
    }
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    // 结局章要单独交代：不说的话模型会照样留钩子，读者等不到结尾
    let mut end_blk = String::new();
    if total > 0 && (n as u64) == total {
        let ending_raw = plan["ending"].as_str().unwrap_or("");
        let ending = if ending_raw.is_empty() {
            "（没写，自己按主线收一个完整的尾）"
        } else {
            ending_raw
        };
        end_blk = format!(
            "【这是全书最后一章：第 {} 章，总章数就是 {}】\n\
大纲定的结局是：{}\n\
这一章要把书写完：把【故事线】里还标着[未回收]的线索全部收掉，\
交代清楚主要人物最后的下落；结尾不要再留新钩子，最后一句要像个结尾。\n\n",
            n, total, ending
        );
    }
    // 上一章全文（12-04 换掉的「上一章结尾」700 字）：文风、称呼、场景都要它才保得住。
    let (prev_txt, mut prev_note) = novel_prev_chapter_block(name, n, 8000);
    if prev_note.is_empty() {
        prev_note = if n <= 1 {
            "上一章全文 0 字（第 1 章）".to_string()
        } else {
            "上一章全文 0 字（上一章的文件不在了）".to_string()
        };
    }
    // 文笔库取素材的新口径（他 2026-12-03 定的）：先把这一章拆成几个描写类目词，
    // 拿类目词命中库内首标签，再从池子里随机抽几十段借鉴；默认不按人物表筛——
    // 老路子四堆分类筛成 0 段时，报告谎称"库是空的"，真因说不出口。
    let pick: Option<Value> = if style_ref {
        let genre0 = novel_meta(name)
            .get("genre")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        Some(style_pick_for_chapter(
            cur_port() != 0,
            &outline_hint,
            note,
            c["人物状态"].as_str().unwrap_or(""),
            30,
            200,
            None,
            None,
            None,
            Some(name),
            &genre0,
        ))
    } else {
        None
    };
    let ref_block: String = pick
        .as_ref()
        .and_then(|p| p.get("block"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let refs: Vec<Value> = pick
        .as_ref()
        .and_then(|p| p.get("picked"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if let Some(p) = &pick {
        act_log(
            "小说工坊",
            &format!(
                "‖ 文笔参考（第 {} 章）：{}",
                n,
                p["report"].as_str().unwrap_or("")
            ),
        );
    }
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    // 每章都注一小份人名池：老角色靠【人物当前状态】锁死，新出场的路人要有名有姓，
    // 又不能又是那几个顺手名。这里给每档 1 个候选就够，省 token。
    let names_blk = names_block(None, 1, 900, None, None);
    // 人物关系表：这一章真要用到的人，连表里的辈分／亲疏一起注进去。
    // 挑人只看要求、计划、人物状态和上一章全文里的字面称呼，不问模型。
    let (cast_block, cast_info) = novel_cast_block(
        name,
        note,
        &outline_hint,
        c["人物状态"].as_str().unwrap_or(""),
        &prev_txt,
        "",
    );
    if !cast_block.is_empty() {
        let people_n = cast_info["people"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0);
        act_log(
            "小说工坊",
            &format!(
                "‖ 人物关系表：注入 {} 人 / {} 条关系（{}）",
                people_n,
                py_disp(&cast_info["edges"]),
                cast_info["why"].as_str().unwrap_or("")
            ),
        );
    } else {
        act_log(
            "小说工坊",
            &format!(
                "‖ 人物关系表：这次没注——{}",
                cast_info
                    .get("why")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
            ),
        );
    }
    let (skill_blk, skill_info) = novel_skill_block(name, true);
    let task_now: Option<Value> = novel_plan_task_of(name, n, Some(&plan));
    let task_title: String = task_now
        .as_ref()
        .and_then(|t| t.get("title"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("章名")
        .to_string();
    let task_events: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_moods: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("moods"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_hook_raw: String = task_now
        .as_ref()
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    // 分镜表（他 12-04 批的）：有表就注分镜块**替代**场景账块；没算成就照旧注场景账。
    // 场景账这次照样算——它的 people/hook 计数还要进写前清单，纯代码不花模型。
    let sb = novel_storyboard(name, n, words as i64, false, note);
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let (sb_blk, sb_info) = novel_storyboard_block(
        &sb,
        &task_events,
        &task_moods,
        &task_hook_raw,
    );
    // 前情时间线（他 12-04 批的）：紧挨【上一章全文】块之后注入；没有可用分镜是空串，
    // 一个字不多注。
    let tl_canon = timeline_block(name, n);
    let tl_blk = if tl_canon.is_empty() { novel_timeline_block(name, n, 10) } else { tl_canon };
    let tl_n = Regex::new(r"(?m)^第\d+章｜")
        .unwrap()
        .find_iter(&tl_blk)
        .count();
    // 物品/资源与时间线卡：只喂已经写定的，哪怕这章用不到也不占多少字。
    let facts_blk = novel_other_facts_block(name, 1800);
    // 跨章检索：查询词＝这一章计划＋作者要求＋上一章结尾；不把当前章和上一章算进候选。
    let retr_query = format!(
        "{}\n{}\n{}",
        outline_hint,
        note,
        tail_chars(&prev_txt, 700)
    );
    let retr_query = tchars(retr_query.trim(), 3000);
    let (retr_blk, retr_rep) = novel_retrieve_block(name, n, &retr_query, None);
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    act_log(
        "小说工坊",
        &format!("‖ 前文检索（第 {} 章）：{}", n, retr_rep),
    );
    let (scene_blk0, scene_info0) = novel_scene_block(name, n, task_now.as_ref(), &c);
    let mut scene_blk = scene_blk0;
    let mut scene_info = scene_info0;
    if !sb_blk.is_empty() {
        if let Some(obj) = scene_info.as_object_mut() {
            obj.insert("scenes".to_string(), sb_info["scenes"].clone());
            obj.insert("sb".to_string(), sb.clone());
        }
        scene_blk = sb_blk;
    }
    let hook_last = novel_hook_last_line(task_now.as_ref());
    let (ck_line, _ck_empty) = novel_ctx_checklist(
        &c,
        Some(&skill_info),
        task_now.as_ref(),
        refs.len() as i64,
        Some(&cast_info),
        &prev_txt,
        &prev_note,
        Some(&sb),
        Some(tl_n as i64),
    );
    act_log(
        "小说工坊",
        &format!(
            "‖ 写前清单（第 {} 章）：{}；场景账 {}场／位置 {}人／钩子「{}」",
            n,
            ck_line,
            py_disp(&scene_info["scenes"]),
            py_disp(&scene_info["people"]),
            {
                let h = scene_info["hook"].as_str().unwrap_or("");
                if h.is_empty() {
                    "没排"
                } else {
                    h
                }
            }
        ),
    );
    let setting_card = format!("【设定卡】\n{}\n\n", c["设定卡"].as_str().unwrap_or(""));
    let state_blk = format!("【人物当前状态】\n{}\n\n", c["人物状态"].as_str().unwrap_or(""));
    let summary_blk = format!("【前情摘要】\n{}\n\n", c["前情摘要"].as_str().unwrap_or(""));
    let plot_clean = plot_no_hook(&plot_no_leads(&plot_no_other(
        c["故事线"].as_str().unwrap_or(""),
    )));
    let plot_blk = format!(
        "【故事线】\n{}\n\n",
        if plot_clean.is_empty() {
            "（还没有，按前情摘要和上一章全文接）"
        } else {
            plot_clean.as_str()
        }
    );
    let bp_blk = novel_blueprint_block(name);
    let arch_blk = novel_archive_block(name, 6);
    let fores = c["伏笔清单"].as_str().unwrap_or("");
    let fores_blk = if fores.is_empty() {
        String::new()
    } else {
        format!(
            "【还挂着没回收的伏笔】\n{}\n这一章按后面【大纲里这一章的计划】走；伏笔挑顺手的可以推一把，但不许为了推伏笔新开支线、不许提前把后面的章节写完；\n\n",
            fores
        )
    };
    let prev_end_scene = prev_chapter_end_scene(name, n);
    let prev_blk = format!(
        "下面是上一章的全文，接它的结尾往下写，文风、称呼、场景以此为准。\n{}\n【上一章全文】\n{}\n\n{}\n\
【跨章衔接规则】同一地点/相邻场景就直接接着上一章结尾写；如果换了时间或地点，开头用一句简短的时间跳转或过场句作接口（如「第二天傍晚，…」「半小时后，…」），不用长篇解释路上经过，但不能毫无过渡直接切到新地点。\n",
        if prev_end_scene.is_empty() { String::new() } else { format!("【上一章结尾场景】{}\n", prev_end_scene) },
        if prev_txt.is_empty() { "（这是第一章，没有上文）" } else { prev_txt.as_str() },
        novel_style_std_line(&prev_txt)
    );
    let note_trim = note.trim();
    let note_part = if note_trim.is_empty() {
        if !end_blk.is_empty() {
            "把这本书写完，收掉所有伏笔。"
        } else {
            "按大纲自然推进，自己决定这一章的重点。"
        }
    } else {
        note_trim
    };
    let note_blk = format!("【本章要求·最高优先级】\n{}\n", note_part);
    let rule7 = if !refs.is_empty() {
        "7. 上面的【文笔参考】只学用词和句子长短，不学修辞花样：比喻、排比、四字成语堆砌都不要，一句原话都不许搬过来；同样的情绪要换一套不同的动作和对话来写。\n8. ".to_string()
    } else {
        "7. ".to_string()
    };
    let words_cap = (words as f64 * WORDS_SLACK) as u64;
    let author_prompt_blk = if author_blk.trim().is_empty() {
        String::new()
    } else {
        format!(
            "\n\n【作者已确认的口径（整章全程必须遵守·比旧计划和状态卡高）】\n{}\n",
            author_blk.trim()
        )
    };
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "write_chapter",
        &[
            ("name", name.to_string()),
            ("n", n.to_string()),
            ("setting_card", setting_card),
            ("state", state_blk),
            ("cast", cast_block),
            ("summary", summary_blk),
            ("plot", plot_blk),
            ("blueprint", bp_blk),
            ("archive", arch_blk),
            ("facts", facts_blk),
            ("retrieval", retr_blk),
            ("foreshadow", fores_blk),
            ("prev", prev_blk),
            ("timeline", tl_blk),
            ("end_anchor", end_blk),
            ("outline_hint", outline_hint.clone()),
            ("cs_block", cs_blk),
            ("scene_block", scene_blk.clone()),
            ("ask_block", author_prompt_blk),
            ("note_block", note_blk),
            ("refs", ref_block),
            ("names", names_blk),
            ("skill", skill_blk.clone()),
            ("words", words.to_string()),
            ("words_cap", words_cap.to_string()),
            ("reg_line", REG_LINE.to_string()),
            ("rule7", rule7),
            ("en_line", EN_LINE.to_string()),
        ],
    );
    let prompt = format!(
        "{}\n\n【场景转换与对白衔接规则（硬规则）】\n\
1. 章内换场：如果本场时间或地点与上一场不同，开头用一句简短时间/地点跳转或过场句作接口（如「半小时后，客厅」「第二天上午，…」），不能直接硬切；同一地点同一刻就紧接上一场结尾写。\n\
2. 换场时在场人物变化：交代谁离开、谁怎么到场/加入，人物不能凭空出现在新场景。\n\
3. 对白对象连续：上一段在跟甲说话，想转去跟乙说话，必须先写清甲的话收尾/甲离开/乙过来/喊话等过渡；不能上一段还在和甲说话，下一段突然变成和乙已经说过话。\n",
        prompt
    );
    // 第一版两条路（2026-12-05）：
    // ① 按场写（NOVEL_DRAFT_PER_SCENE，分镜 ≥2 场时）：一场一趟写，每场带字数目标，上一场的结尾递给
    //    下一场，最后一场落在钩子上。治的是"整章一口气写，模型提前收尾，第一版就短"——按场写时
    //    短的是某一场，那场单独补写一遍，不用整章重来。
    // ② 整章一趟（退回路径）：字数相差太大（离目标 ≥NOVEL_TOPUP_MIN_LACK，短了长了都算）就重写，
    //    最多 NOVEL_DRAFT_RETRY 遍，每遍写明上一版多少字，都差太多用最后一版。
    let rows: Vec<Value> = sb
        .get("rows")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let draft_think = NOVEL_DRAFT_THINK
        && _qwen4_srv(None)
        && !_is_gguf_qwen4()
        && srv_info(cur_port()).engine != "basalt";
    let scene_mode = NOVEL_DRAFT_PER_SCENE && rows.len() >= 2 && !draft_think;
    // 按场写时每场只该看到本场事件；整章分镜表/大纲提示里带着完整事件和“本章钩子（哪一场都行）”，
    // 留在每场上下文里会让模型在每一场都重复写钩子和同一场面。
    let scene_base_prompt = if scene_mode {
        let mut b = prompt.clone();
        if !scene_blk.is_empty() {
            b = b.replace(&scene_blk, "");
        }
        if !outline_hint.is_empty() {
            b = b.replace(&outline_hint, "");
        }
        b
    } else {
        prompt.clone()
    };

    /// 旧版 `_one_scene(idx, row, tgt, prev_seg)`：按场写的一趟（写一场，短的补一遍）。
    #[allow(clippy::too_many_arguments)]
    fn one_scene(
        idx: usize,
        row: &Value,
        tgt: u64,
        prev_seg: &str,
        rows: &[Value],
        prompt: &str,
        n: i64,
        task_title: &str,
        hint: &str,
        extra: &str,
        hook_last: &str,
        words: u64,
        scene_draft: &str,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<Value>, String> {
        if stop() {
            return Ok(Some(json!({
                "text": "", "finish": "stop", "secs": 0, "tokens": 0,
                "think_only": false, "cancelled": true
            })));
        }
        let k = rows.len();
        let ev = row
            .get("event")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let md_raw = match row.get("emotions").and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => s,
            _ => match row.get("mood_how").and_then(|v| v.as_str()) {
                Some(s) if !s.is_empty() => s,
                _ => row.get("mood").and_then(|v| v.as_str()).unwrap_or(""),
            },
        };
        let md = md_raw.trim().to_string();
        let last = idx + 1 == k;
        let sc_time = row.get("time").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let sc_place = row.get("place").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let sc_tr = row.get("transition").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let who_of = |r: &Value| -> String {
            r.get("who")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("、"))
                .unwrap_or_default()
        };
        let cur_who = who_of(row);
        let prev_row_ref = if idx > 0 { rows.get(idx - 1) } else { None };
        let prev_who = prev_row_ref.map(who_of).unwrap_or_default();
        let prev_time_s = prev_row_ref
            .and_then(|r| r.get("time"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let prev_place_s = prev_row_ref
            .and_then(|r| r.get("place"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        // 按场写时曾出现第2场把第3场才要写的场面提前写了、第3场又写一遍，
        // 同一件事在一章里出现两次。原来只告诉它「下一场要发生什么」——它知道下一场
        // 要写什么，还是提前写了。整张分场表都给它，标清哪场是本场、哪些已经写过、
        // 哪些还没写，再明写「其余几场的事一件都不要写进来」。
        let mut map: Vec<String> = Vec::new();
        for (i, r) in rows.iter().enumerate() {
            let e = r
                .get("event")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let p = r
                .get("place")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let tag = if i == idx {
                "★本场"
            } else if i < idx {
                "前面写过的场"
            } else {
                "后面还没写的场"
            };
            let prefix = if p.is_empty() {
                String::new()
            } else {
                format!("{}／", p)
            };
            let e_txt = if e.is_empty() {
                "（分镜表里没写事件）"
            } else {
                e
            };
            map.push(format!("{}：{}{}", tag, prefix, e_txt));
        }
        let scene_blk = format!(
            "\n【这一章的分场表——这一趟只写★本场那一件事。其余几场的事一件都不要\
写进来，哪怕它跟本场挨得近、看着像顺便就能带出来；\
已经写过的场也不要再交代一遍。\n{}\n",
            map.join("\n")
        );
        // 按场写只带按场的规则：整章那套"写到 words 字、封顶、不到不许收尾"不能进来，
        // 否则每一场都按整章的 4000 字写，整章撑成两倍长（12-05 真机两轮都是这样）。
        let ctx = prompt
            .splitn(2, "写作规则：")
            .next()
            .unwrap_or("")
            .to_string();
        let mut rules = String::new();
        rules.push_str("写作规则（这一趟只写这一场）：\n");
        if idx == 0 {
            rules.push_str(&format!(
                "第一行只写「第{}章 {}」，第二行开始就是这一场的正文。\n",
                n, task_title
            ));
        } else {
            rules.push_str("不要写章节标题，只写这一场的正文。\n");
        }
        rules.push_str(&format!(
            "这一场写到约 {} 字（稍多一点没事，到 {} 字左右就收尾）。\
整章目标是 {} 字，那是 {} 场加起来的数，不是这一场要写的数。\n",
            tgt,
            (tgt as f64 * 1.2) as u64,
            words,
            k
        ));
        if !prev_seg.is_empty() {
            rules.push_str("开头接住上一场的结尾（下面给出最后一段），只写这一场的事。\n");
            if !sc_tr.is_empty() && sc_tr != "直接接" {
                rules.push_str(&format!("本场转场要求：{}；开头自然写出来，不能硬切。\n", sc_tr));
            } else {
                rules.push_str("同一地点/同一刻就顺着上一场结尾写；换地点或时间用一句简短时间跳转/过场句作接口。\n");
            }
        } else {
            rules.push_str("【跨章衔接】同一地点/相邻场景就直接接着上一章结尾写；如果本场时间或地点与上一章结尾不同，开头用一句简短的时间跳转或过场句作接口（如「第二天傍晚，…」「半小时后，…」），不用长篇写路途，但不能毫无过渡直接切到新地点。\n");
            if !sc_tr.is_empty() && sc_tr != "直接接" {
                rules.push_str(&format!("本场转场要求：{}；开头按它自然过渡。\n", sc_tr));
            }
        }
        rules.push_str(
            "人物姓名、称呼、性格必须和【人物当前状态】完全一致；新出场的人按上面【人名池】起名。\n",
        );
        if idx > 0 && !prev_who.is_empty() && !cur_who.is_empty() && prev_who != cur_who {
            rules.push_str("本场在场人物和上一场不同：开头要交代谁离开、谁怎么到/加入，不能凭空换人。\n");
        }
        rules.push_str("对白连续性：本场对白只能在【本场在场】人物之间进行；如果要换对话对象，必须先写清上一段对话收尾/对方离开/新人怎么过来或喊话，不能上一段还在和甲说话，下一段突然变成和乙已经说过话。\n");
        rules.push_str(NAME_LINE);
        rules.push_str("时间必须按分镜/计划往前走：跨章要体现时间流逝（几小时/几天/几个月/几年），人物年龄随故事时间变化，不能把多章压缩在同一天。\n");
        rules.push_str("多用对话和具体动作推进，少写大段心理独白和设定说明。\n");
        rules.push_str(REG_LINE);
        rules.push_str("不许复述前情、不许写「话说」「前文提到」这类回顾，不要分节号。\n");
        rules.push_str("不要重复前面场已经写过的提问、对话或动作：同一个问题整章只问一次，同一个动作只做一次，前面场写过的不要再换个说法写一遍。\n");
        if !scene_draft.is_empty() {
            rules.push_str("下面【本场草稿】里的情节都要写到，漏掉的不算写完；只写本场草稿的事，不要提前写后面的场。\n");
        }
        if last {
            rules.push_str(
                "这一场是整章最后一场：最后两三句里把这件事带出来就收住——读者看得出还有什么没解决就够了，\
不必让它正好是最后一句；不要写「而这一切才刚刚开始」这类套话，也不要另写一句抒情或总结：\n",
            );
            rules.push_str(hook_last);
            rules.push_str("\n");
        } else {
            rules.push_str("本场最后一句要自然把话头交到下一场那件事上，别提前写它。\n");
        }
        rules.push_str(EN_LINE);
        rules.push_str("只输出这一场的正文，不要「第几场」字样。");
        let mut q = String::new();
        q.push_str(&ctx);
        q.push_str(hint);
        if !extra.trim().is_empty() {
            q.push_str("\n\n");
            q.push_str(extra);
        }
        q.push_str(&format!(
            "\n\n【改成按场写】这一章按分镜分 {} 场，现在只写第 {} 场。\n",
            k,
            idx + 1
        ));
        if !sc_time.is_empty() || !sc_place.is_empty() {
            q.push_str(&format!(
                "本场时间：{}｜地点：{}\n",
                if sc_time.is_empty() { "（按分镜）" } else { &sc_time },
                if sc_place.is_empty() { "（按分镜）" } else { &sc_place }
            ));
        }
        if idx > 0 {
            q.push_str(&format!(
                "上一场（时间：{}｜地点：{}｜在场：{}）\n",
                if prev_time_s.is_empty() { "（未写）" } else { &prev_time_s },
                if prev_place_s.is_empty() { "（未写）" } else { &prev_place_s },
                if prev_who.is_empty() { "（未写）" } else { &prev_who }
            ));
        }
        if !cur_who.is_empty() {
            q.push_str(&format!("本场在场：{}\n", cur_who));
        }
        if !sc_tr.is_empty() && sc_tr != "直接接" {
            q.push_str(&format!("本场转场：{}\n", sc_tr));
        }
        if !ev.is_empty() {
            q.push_str(&format!("这一场的事件：{}\n", ev));
        }
        if !md.is_empty() {
            q.push_str(&format!(
                "这一场要演的人物情绪变化：{}（按人物把起→终演出来，不写情绪词本身）\n",
                md
            ));
        }
        if !prev_seg.is_empty() {
            q.push_str(&format!(
                "【上一场的结尾】\n{}\n\n",
                tail_chars(prev_seg, 300)
            ));
        }
        q.push_str(&scene_blk);
        if !scene_draft.is_empty() {
            q.push_str(&format!("\n【本场草稿（照它写，别漏，也别重复别的场）】\n{}\n", scene_draft));
        }
        q.push_str(&rules);
        let (t, sp) = novel_sampling_env(0.85, None);
        for a in 0..2 {
            let mt = (budget(tgt) + 256).min(token_cap(tgt.max(1024), false));
            let rv = match chat_opt_auto(
                &q,
                SYS_PROMPT,
                mt,
                t,
                sp.think,
                sp.top_p,
                sp.top_k,
                sp.presence_penalty,
            ) {
                Ok(c) => chat_to_val(&c),
                Err(e) => return Err(e),
            };
            if rv["think_only"].as_bool().unwrap_or(false)
                || rv["text"].as_str().unwrap_or("").trim().is_empty()
            {
                continue;
            }
            let gw = nws(rv["text"].as_str().unwrap_or("")) as i64;
            if a == 0 && (gw as f64) < 0.8 * (tgt as f64) && gw >= 100 {
                q.push_str(&format!(
                    "\n\n【上一遍只写了 {} 字】这一场要写到约 {} 字：把动作、对白、感官写足，\
不到 {} 字不许收尾。",
                    gw, tgt, tgt
                ));
                continue;
            }
            return Ok(Some(rv));
        }
        Ok(None)
    }

    /// 旧版 `_one_draft(extra)`：按场写时逐场拼成整章；退回路径整章一趟（Qwen4 走思考档）。
    #[allow(clippy::too_many_arguments)]
    fn one_draft(
        extra: &str,
        scene_mode: bool,
        words: u64,
        draft_think: bool,
        prompt: &str,
        hint: &str,
        hook_last: &str,
        rows: &[Value],
        n: i64,
        task_title: &str,
        drafts: &[String],
        draft_full: &str,
        stop: &dyn Fn() -> bool,
    ) -> Result<Value, String> {
        if !scene_mode {
            let mut mt = budget_think(words, draft_think).min(token_cap(words, draft_think));
            if draft_think {
                // 思考档按 Strata 的 3/4 规则倒推总预算：正文要多少 token，总预算就给它的 4 倍
                let base = (words as f64 * TOKENS_PER_CHAR) as u64;
                let base = if base < 1024 { 1024 } else { base };
                mt = mt.max(NOVEL_THINK_MAX_OUT.min(base * 4));
            }
            let draft_blk = if draft_full.trim().is_empty() {
                String::new()
            } else {
                format!("\n\n【本章草稿（必须按场写全，不漏事件、不重复场面）】\n{}\n", draft_full.trim())
            };
            let q = format!("{}{}{}{}{}", prompt, draft_blk, hint, hook_last, extra);
            let c = chat_prose_auto(&q, SYS_PROMPT, mt, 0.85, Some(draft_think))?;
            return Ok(chat_to_val(&c));
        }
        let bw: Vec<u64> = rows
            .iter()
            .map(|r| {
                let w = match r.get("words") {
                    Some(Value::Number(x)) => x
                        .as_u64()
                        .or_else(|| x.as_f64().map(|f| f as u64))
                        .unwrap_or(0),
                    Some(Value::String(s)) => s.trim().parse::<u64>().unwrap_or(0),
                    _ => 0,
                };
                if w < 1 { 1 } else { w }
            })
            .collect();
        let tot: u64 = bw.iter().sum();
        let mut segs: Vec<String> = Vec::new();
        let mut secs_sum = 0.0f64;
        for (idx, row) in rows.iter().enumerate() {
            let tgt = if tot == 0 {
                300
            } else {
                (((words as f64) * (bw[idx] as f64) / (tot as f64)) as u64).max(300)
            };
            let prev_seg = segs.last().cloned().unwrap_or_default();
            let scene_draft = drafts.get(idx).map(|x| x.as_str()).unwrap_or("");
            let rr = one_scene(
                idx,
                row,
                tgt,
                &prev_seg,
                rows,
                prompt,
                n,
                task_title,
                hint,
                extra,
                hook_last,
                words,
                scene_draft,
                stop,
            )?;
            let Some(rr) = rr else {
                return Ok(json!({
                    "text": "", "finish": "stop", "secs": secs_sum, "tokens": 0,
                    "think_only": true, "segs": []
                }));
            };
            secs_sum += rr.get("secs").and_then(|v| v.as_f64()).unwrap_or(0.0);
            segs.push(
                rr.get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string(),
            );
        }
        let mut title_line = String::new();
        if !segs.is_empty() {
            let mut sp = segs[0].splitn(2, '\n');
            let first = sp.next().unwrap_or("").to_string();
            let rest = sp.next().unwrap_or("").to_string();
            if first.trim().starts_with('第') && nws(&first) <= 40 {
                title_line = first.trim().to_string(); // 模型自己起的名优先
                segs[0] = rest.trim_start_matches('\n').to_string();
            }
        }
        if title_line.is_empty() {
            title_line = format!("第{}章 {}", n, task_title);
        }
        // segs 一并带出去：正文就是「章名＋每场原文用空行拼起来」，所以每一场在
        // 正文里的起点是**已知的**，断裂核对的⑤⑥不必再拿事件词去猜（见 _novel_seg_spans）。
        let text = format!("{}\n\n{}", title_line, segs.join("\n\n"));
        Ok(json!({
            "text": text, "finish": "stop", "secs": secs_sum, "tokens": 0,
            "think_only": false, "segs": segs
        }))
    }

    let mut body = String::new();
    let mut secs = 0.0f64;
    let mut draft_note = String::new();
    let mut draft_hint = String::new();
    let mut draft_bad: Vec<String> = Vec::new();
    let mut draft_ok = false;
    // 按场写时每一场的原文（断裂核对⑤⑥拿它精确定位场界，不用再猜）
    let mut segs: Vec<String> = Vec::new();
    // 写正文前先写分场草稿：先按分场表写骨架，再把验收/修订问题用在草稿上，最后按改好的草稿写正文。
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let mut draft_ctx = prompt.splitn(2, "写作规则：").next().unwrap_or("").to_string();
    let mut draft_full = if let Some(seed) = draft_seed {
        let seed = seed.to_string();
        if !hint.trim().is_empty() && !seed.trim().is_empty() {
            progress(&phase_stage("draft_revise", &format!("第 {} 章：正在按修改口径改分场草稿…", n)), 0.65);
            revise_chapter_draft(name, n, &seed, hint, note, &rows, &hook_last, &author_blk)
        } else {
            seed
        }
    } else if let Some(review) = draft_review {
        progress(&phase_stage("draft", &format!("第 {} 章：正在写分场草稿…", n)), 0.15);
        let d0 = make_chapter_draft(name, n, &draft_ctx, note, hint, &rows, &hook_last).unwrap_or_default();
        if d0.trim().is_empty() {
            String::new()
        } else {
            let mut cur = d0;
            let mut round = 0usize;
            loop {
                if stop() {
                    return (false, "已中断，本章没有保存".to_string());
                }
                progress(&phase_stage("draft", &format!("第 {} 章：正在检查草稿问题…", n)), 0.85);
                let issues = check_chapter_draft(name, n, &draft_ctx, note, hint, &cur, &rows, &hook_last);
                act_log(
                    "小说工坊",
                    &format!(
                        "‖ 第 {} 章草稿检查：{} 个问题；等你检查/修改{}",
                        n,
                        issues.len(),
                        if round > 0 { format!("（改稿第 {} 轮）", round) } else { String::new() }
                    ),
                );
                progress(
                    &phase_stage(
                        "draft",
                        &format!("第 {} 章：草稿已生成（{} 处问题），等你检查/选修改口径…", n, issues.len()),
                    ),
                    1.0,
                );
                progress(&phase_stage("wait", &format!("第 {} 章：等你检查/修改草稿…", n)), 0.0);
                act_log(
                    "小说工坊",
                    &format!(
                        "‖ 第 {} 章草稿审阅：草稿 {} 字 / {} 个问题（第 {} 轮）",
                        n,
                        nws(&cur),
                        issues.len(),
                        round + 1
                    ),
                );
                let payload = json!({
                    "no": n,
                    "draft": cur,
                    "problems": issues,
                    "round": round,
                });
                let ans = match review(&payload) {
                    Some(v) => v,
                    None => return (false, "已取消，本章没有保存".to_string()),
                };
                if stop()
                    || ans.get("cancel").and_then(Value::as_bool).unwrap_or(false)
                    || ans.get("action").and_then(Value::as_str) == Some("cancel")
                {
                    return (false, "已取消，本章没有保存".to_string());
                }
                let mut action = ans.get("action").and_then(Value::as_str).unwrap_or("use");
                if action == "revise" && round >= 1 {
                    action = "use";
                }
                let edited = ans.get("draft").and_then(Value::as_str).unwrap_or("").trim().to_string();
                let answers = ans
                    .get("answers")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                write_kept_draft_answers(name, n, &issues, &answers);
                // 草稿问题的所有已选/自写口径都进入整章“作者已确认口径”，后续改稿/复核/正文/验收都带着。
                let qa_pairs: Vec<(String, String)> = issues
                    .iter()
                    .enumerate()
                    .filter_map(|(i, d)| {
                        let chosen = draft_answer_text(d, answers.get(i));
                        if chosen.is_empty() {
                            None
                        } else {
                            Some((
                                d.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
                                chosen,
                            ))
                        }
                    })
                    .collect();
                if !qa_pairs.is_empty() {
                    let raw = qa_pairs
                        .iter()
                        .enumerate()
                        .map(|(i, (q, a))| format!("{}. 问：{}\n   答：{}", i + 1, q, a))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let blk = format!("\n\n【作者对草稿问题的回答（已确认，必须遵守）】\n{}\n", raw);
                    if !author_blk.is_empty() {
                        author_blk.push_str("\n\n");
                    }
                    author_blk.push_str(&raw);
                    draft_ctx.push_str(&blk);
                    draft_hint.push_str(&blk);
                }
                if action == "revise" {
                    if !edited.is_empty() && edited != cur {
                        cur = edited;
                    }
                    // 草稿问题回答也回写到章节计划，后续正文/验收以新计划为准。
                    if !qa_pairs.is_empty() {
                        progress(
                            &phase_stage("draft_revise", &format!("第 {} 章：正在把草稿问题的修改口径回写章节计划…", n)),
                            0.25,
                        );
                        let (ok_plan, plan_msg) = sync_plan_with_answers(name, n, &qa_pairs);
                        if ok_plan {
                            plan = novel_plan(name);
                            outline_hint = novel_plan_hint(name, n, Some(&plan));
                            let latest = novel_plan_rows(name)
                                .iter()
                                .find(|r| r["no"].as_i64() == Some(n))
                                .and_then(|r| r["line"].as_str())
                                .unwrap_or("")
                                .to_string();
                            if !latest.is_empty() {
                                let prev_hint = draft_hint.clone();
                                draft_hint = format!(
                                    "\n\n【作者已确认并回写章节计划的最新计划（优先级最高；旧计划/旧分场表冲突以这里为准）】\n{}\n{}",
                                    latest, prev_hint
                                );
                                if !author_blk.contains(&latest) {
                                    author_blk.push_str(&format!(
                                        "\n\n【回写到章节计划的最新计划（最新，优先于旧计划/旧分场表）】\n{}\n",
                                        latest
                                    ));
                                }
                            }
                            act_log(
                                "小说工坊",
                                &format!("‖ 第 {} 章草稿修改口径已同步到章节计划", n),
                            );
                        } else if !plan_msg.is_empty() {
                            act_log(
                                "小说工坊",
                                &format!("‖ 第 {} 章草稿修改口径没回写章节计划：{}", n, plan_msg),
                            );
                        }
                    }
                    progress(
                        &phase_stage("draft_revise", &format!("第 {} 章：正在按问题和修改口径轻微修改草稿…", n)),
                        0.35,
                    );
                    let prob_txt = draft_issue_prompt(&issues, &answers);
                    let revised = revise_chapter_draft(name, n, &cur, &prob_txt, note, &rows, &hook_last, &author_blk);
                    if !revised.trim().is_empty() {
                        cur = revised;
                    }
                    round += 1;
                    continue;
                }
                if !edited.is_empty() {
                    cur = edited;
                }
                act_log("小说工坊", &format!("‖ 第 {} 章草稿已确认，开始写正文", n));
                break cur;
            }
        }
    } else {
        progress(&phase_stage("draft", &format!("第 {} 章：正在写分场草稿…", n)), 0.15);
        let d0 = make_chapter_draft(name, n, &draft_ctx, note, hint, &rows, &hook_last).unwrap_or_default();
        if !d0.trim().is_empty() {
            if stop() {
                return (false, "已中断，本章没有保存".to_string());
            }
            progress(&phase_stage("draft_revise", &format!("第 {} 章：正在按要求和问题修改分场草稿…", n)), 0.7);
            revise_chapter_draft(name, n, &d0, hint, note, &rows, &hook_last, &author_blk)
        } else {
            String::new()
        }
    };
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    if !draft_full.trim().is_empty() {
        act_log("小说工坊", &format!("‖ 第 {} 章分场草稿 {} 字", n, nws(&draft_full)));
    } else {
        act_log("小说工坊", &format!("‖ 第 {} 章分场草稿没生成，直接写正文", n));
    }
    let draft_scenes = if scene_mode {
        parse_scene_draft(&draft_full, rows.len())
    } else {
        Vec::new()
    };
    progress(&phase_stage("prose", &format!("第 {} 章：正在写正文…", n)), 0.03);
    let tries = if scene_mode {
        1usize
    } else {
        NOVEL_DRAFT_RETRY.max(1)
    };
    if scene_mode {
        draft_note = format!("；按场写（{} 场，每场一趟，短的场补写一遍）", rows.len());
    }
    let mut r: Value = Value::Null;
    let mut tries_done = 0usize;
    for try_no in 1..=tries {
        tries_done = try_no;
        if stop() {
            return (false, "已中断，本章没有保存".to_string());
        }
        if try_no > 1 {
            progress(
                &phase_stage("prose", &format!(
                    "第 {} 章重新生成（第 {}／{} 遍）：上一版 {} 字，目标 {} 字，字数相差太大…",
                    n,
                    try_no,
                    tries,
                    nws(&body),
                    words
                )),
                0.1,
            );
        }
        r = match one_draft(
            &draft_hint,
            scene_mode,
            words,
            draft_think,
            &scene_base_prompt,
            hint,
            &hook_last,
            &rows,
            n,
            &task_title,
            &draft_scenes,
            &draft_full,
            stop,
        ) {
            Ok(v) => v,
            Err(e) => return (false, e),
        };
        if r["think_only"].as_bool().unwrap_or(false) {
            draft_bad.push(format!("第 {} 遍没写出正文", try_no));
            body = String::new();
            segs = Vec::new();
            continue;
        }
        body = fix_title(r["text"].as_str().unwrap_or(""));
        let _s = r["secs"].as_f64().unwrap_or(0.0);
        segs = r
            .get("segs")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        secs += _s;
        let wc = nws(&body) as i64;
        let wi = words as i64;
        let far = wc < wi - TOPUP_MIN_LACK as i64 || wc > wi + TOPUP_MIN_LACK as i64;
        if !far {
            draft_ok = true;
            if try_no > 1 {
                draft_note = format!(
                    "；第一版字数相差太大，重写到第 {} 遍（{} 字）才要",
                    try_no, wc
                );
            }
            break;
        }
        draft_bad.push(format!("{} 字", wc));
        act_log(
            "小说工坊",
            &format!(
                "第 {} 章第 {} 遍生成 {} 字（目标 {} 字，字数相差太大）",
                n, try_no, wc, words
            ),
        );
        if try_no < tries {
            let ceiling = (words as f64 * WORDS_SLACK) as u64;
            draft_hint = if wc < wi {
                format!(
                    "\n\n【上一次生成的字数不对】上一版只有 {} 字，离 {} 字差太多。\
这次务必写到 {} 字左右，不到 {} 字不许收尾，封顶 {} 字。",
                    wc, words, words, words, ceiling
                )
            } else {
                format!(
                    "\n\n【上一次生成的字数不对】上一版写了 {} 字，比 {} 字多太多。\
这次写到 {} 字左右就收尾，封顶 {} 字。",
                    wc, words, words, ceiling
                )
            };
        }
    }
    if body.is_empty() {
        if scene_mode {
            return (
                false,
                format!(
                    "按场写第 {} 章时有场次没写出正文（模型回空或预算全花在思考上），\
这一章没保存。再点一次，或把每章字数调小一点",
                    n
                ),
            );
        }
        return (
            false,
            format!(
                "模型把输出预算全用在思考上，没写出正文（连试 {} 遍）。把每章字数调小一点再试",
                tries
            ),
        );
    }
    if !draft_ok && tries_done > 1 {
        let joined = draft_bad
            .iter()
            .filter(|x| !x.starts_with('第'))
            .cloned()
            .collect::<Vec<_>>()
            .join("、");
        draft_note = format!(
            "；⚠ 写了 {} 遍字数都相差太大（{}），用的最后一版 {} 字",
            tries_done,
            joined,
            nws(&body)
        );
    }
    // 残留的英文在这儿清掉，赶在字数闸门和验收之前：后面几道都拿 body 当正文。
    let (b_de, _de) = novel_de_en(&body);
    body = b_de;
    if !_de.is_empty() {
        draft_note = if !draft_note.is_empty() {
            format!("{}{}", draft_note, _de)
        } else {
            _de.trim_start_matches('；').to_string()
        };
        act_log(
            "小说工坊",
            &format!(
                "‖ 残留英文清理（第 {} 章）：{}",
                n,
                _de.trim_start_matches('；')
            ),
        );
    }
    // 性别错位也在这儿清：同样赶在记忆卡之前——「下一章接点」会把章尾
    // 抄进卡里，章尾若带错性别用词，卡就会带着它喂下一章。
    let sex_of = _novel_sex_of(name);
    let (b_ss, _ss) = novel_fix_sex_slip(&body, Some(&sex_of));
    body = b_ss;
    if !_ss.is_empty() {
        draft_note = if !draft_note.is_empty() {
            format!("{}{}", draft_note, _ss)
        } else {
            _ss.trim_start_matches('；').to_string()
        };
        act_log(
            "小说工坊",
            &format!(
                "‖ 性别错位清理（第 {} 章）：{}",
                n,
                _ss.trim_start_matches('；')
            ),
        );
    }
    // 闸门按界面上看到的字数（不含空白）算，不足目标的 95% 才追这一趟。
    let mut topup = String::new();
    let mut rounds = 0usize;
    let mut exp_st: Value = json!({});
    let mut end_anchors: Vec<String> = Vec::new();
    // 差不到 NOVEL_TOPUP_MIN_LACK 字就别追了：一轮要 20～40 秒，换来的那几百字
    // 常常不如直接进验收（2026-10-30 他定的"相差不到 1000 字就不要补写，直接校验是否达标"）。
    // 2026-11-04 改：够 1000 字这一档不再"掐着尾巴往下续写"——那样补出来的段落和前面
    // 接不上（他点名要改的），改成把整章重写一遍（novel_expand_whole，走「改这一章·扩写」
    // 那三道闸门：半章／改短／整章换成另一章，三种都保持原样不动）。
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let wc0 = nws(&body);
    if wc0 >= 200
        && (wc0 as f64) < (words as f64) * 0.95
        && (words as i64 - wc0 as i64) >= TOPUP_MIN_LACK as i64
    {
        progress(
            &phase_stage("prose", &format!(
                "第 {} 章只有 {} 字（目标 {} 字），正在整章润色…",
                n, wc0, words
            )),
            0.7,
        );
        let mut exp_prog = |st: &str, pc: f64| progress(&phase_stage("prose", st), pc);
        let (ok_e, res, st) = novel_expand_whole(name, n, &body, words, note, &mut exp_prog);
        secs += st.get("secs").and_then(|v| v.as_f64()).unwrap_or(0.0);
        if ok_e {
            let before = nws(&body);
            end_anchors = novel_end_anchor(&body, 3);
            body = res;
            let _added = nws(&body) as i64 - before as i64;
            exp_st = st;
            rounds = 1;
            if let Some(sp_v) = exp_st.get("short_pass").filter(|v| py_truthy(v)) {
                // 12-05 二改：第一遍比第一版短被退回、第二遍才采纳的，报告要写清两遍的账
                topup = format!(
                    "；润了两遍：第一遍 {} 字（比第一版短，没要）→第二遍 {} 字，采纳",
                    py_disp(sp_v),
                    nws(&body)
                );
            } else {
                let rv = exp_st
                    .get("rounds")
                    .filter(|v| py_truthy(v))
                    .cloned()
                    .unwrap_or(json!(1));
                topup = format!(
                    "；整章润色 {} 遍，{} 字 → {} 字",
                    py_disp(&rv),
                    before,
                    nws(&body)
                );
            }
            if let Some(cut_v) = exp_st.get("cut").filter(|v| py_truthy(v)) {
                topup += &format!("（润出来的稿子里有 {} 字原地复读，已砍掉）", py_disp(cut_v));
            }
            if let Some(ec_v) = exp_st.get("endcut").filter(|v| py_truthy(v)) {
                topup += &format!(
                    "（写到章尾之后的 {} 字已删掉，这一章还停在原来的结尾）",
                    py_disp(ec_v)
                );
            }
            if let Some(gw) = exp_st.get("gate_warn").filter(|v| py_truthy(v)) {
                topup += &format!("；⚠ {}", py_disp(gw));
            }
        } else {
            topup = format!(
                "；⚠ 整章润色没通过检查（{}），这一章停在 {} 字",
                res,
                nws(&body)
            );
            act_log(
                "小说工坊",
                &format!("‖ 整章润色没采纳：{}", tchars(&res, 200)),
            );
        }
    }
    // 标点修理（12-05）：模型偶尔吐一长段一个标点都没有的（第 17 章 464 字）。让模型只补
    // 标点，程序核"去标点后一字不差"才采纳；核不过原样留着、报告里点名请他目检。
    let (b_jd, _jd, _ji) = jargon_strip(&body);
    body = b_jd;
    if _jd > 0 {
        topup += &format!(
            "；删了 {} 行漏进正文的分镜备注词（直接接／紧接着）",
            _jd
        );
    }
    if _ji > 0 {
        topup += &format!(
            "；⚠ 正文里有 {} 处像分镜备注的字眼（依据：／转场：），没动请目检",
            _ji
        );
    }
    let port_opt = {
        let p = cur_port();
        if p == 0 {
            None
        } else {
            Some(p)
        }
    };
    let (b_pf, _pf, _pb) = punct_fix(&body, port_opt);
    body = b_pf;
    if _pf > 0 {
        topup += &format!("；补了 {} 段漏掉的标点（只加标点，字没动）", _pf);
    }
    if !_pb.is_empty() {
        topup += &format!(
            "；⚠ 有 {} 段一个标点都没有、补标点那趟核不过，原样留着请目检：{}",
            _pb.len(),
            _pb.iter().take(2).cloned().collect::<Vec<_>>().join("、")
        );
    }
    if nws(&body) < 200 {
        return (
            false,
            format!(
                "只写了 {} 字就停了（finish={}），这一章没保存，重试或把字数调小",
                nws(&body),
                py_disp(&r["finish"])
            ),
        );
    }
    // 尾巴修理，最多两次模型调用。跨章查重（下面那段）管不到"这一章自己复读"，
    // 实测第 2 章「江之欢走到车旁，拉开车门」重复 16 次、第 3 章一句对话重复 36 次，
    // 全都从跨章查重底下溜过去了。这里三步：
    // ① 从循环起点整段砍掉，砍在句末；② 砍短了就让它接着写；③ 还差收尾就补 2～4 句。
    let mut wrapped = 0usize;
    let mut cutn = 0usize;
    let (rate0, mut worst, _) = self_repeat(&body, SELF_GRAM);
    let looping = rate0 > SELF_RATE || worst >= SELF_HITS;
    if looping || tail_degenerate(&body) {
        let pre = body.clone();
        let (b_cut, c_cut) = cut_loop(&body, SELF_GRAM);
        body = b_cut;
        cutn = c_cut;
        // 砍复读是从循环起点一路砍到篇尾，结尾那一段常常跟着被砍掉。先把它接回去，
        // 续写再插在它**之前**——否则续写自己另收一个结尾，等于把这一章的钩子换掉了
        // （2026-11-11 真跑：扩写明明停在"回声久久不散"，修理完变成"留下一道浅浅的水痕"，
        // 拿扩写稿的结尾当锚点量，章尾之后还多出 619 字）。
        let a0: Vec<String> = if !end_anchors.is_empty() {
            end_anchors.clone()
        } else {
            novel_end_anchor(&pre, 3)
        };
        let e0 = novel_end_lost(&body, &pre, &a0);
        if !e0.is_empty() {
            body = format!("{}\n\n{}", body.trim_end(), e0);
        }
        if cutn > 0 {
            progress(
                &phase_stage("prose", &format!(
                    "这一章有 {} 字在原地复读（一句最多重复 {} 次），已砍掉，正在接着写…",
                    cutn, worst
                )),
                0.86,
            );
        }
        let lack: i64 = ((words as f64 * 0.85) as i64) - nws(&body) as i64;
        if cutn > 0 && lack > 300 {
            let (head, end_blk2) = novel_split_end(&body, &a0);
            let splice = !e0.is_empty() && !end_blk2.is_empty();
            let end_rule = if splice {
                format!(
                    "【这一章的结尾——不许改动，也不许在它后面再加东西】\n{}\n\n\
请把缺的场面写足，新写的段落必须全部落在【这一章的结尾】那段的**前面**，\
不许再写一个结尾或钩子。\n",
                    end_blk2
                )
            } else {
                String::new()
            };
            let tail_ceiling = (lack as f64 * WORDS_SLACK) as i64;
            let tail_rule = if splice {
                format!(
                    "再写 {} 字左右（封顶 {} 字，含标点，到顶就收尾），\
直接从新的一段开始，不要标题。",
                    lack, tail_ceiling
                )
            } else {
                format!(
                    "再写 {} 字左右（封顶 {} 字，含标点，到顶就收尾），\
写完把这个场景收在句号上。",
                    lack, tail_ceiling
                )
            };
            let q = format!(
                "{}下面这一章写到一半断了，请接着往下写，把它写完。\n\n\
【已经写好的正文】\n{}\n\n{}要求：第一行直接接上一句，不要标题；\
不许重复上面出现过的任何一句话，换新的动作、新的对话往下推；{}",
                skill_blk,
                tail_chars(&body, 800),
                end_rule,
                tail_rule
            );
            let mt = budget(lack.max(0) as u64).min(token_cap(lack.max(0) as u64, false));
            let cont = match chat_prose_auto(&q, SYS_PROMPT, mt, 0.85, None) {
                Ok(c) => chat_to_val(&c),
                Err(e) => return (false, e),
            };
            let ctext = cont["text"].as_str().unwrap_or("");
            let cthink = cont["think_only"].as_bool().unwrap_or(false);
            if !ctext.is_empty() && !cthink {
                let (add, c2) = cut_loop(ctext, SELF_GRAM); // 续的这段自己也可能滑进循环
                if !add.is_empty() {
                    body = if splice {
                        format!("{}\n\n{}\n\n{}", head, add.trim(), end_blk2)
                    } else {
                        format!("{}\n\n{}", body.trim_end(), add)
                    };
                }
                cutn += c2;
                secs += cont["secs"].as_f64().unwrap_or(0.0);
            }
        }
        let (_, w2, _) = self_repeat(&body, SELF_GRAM);
        worst = w2;
    }
    // 这个模型经常不收尾：关掉思考后实测多次都是写到 token 上限被砍断，结尾停在半句上。
    // 与其把额度放大让它继续写，不如花几秒补一个收尾——正文一个字不改，只往后接 2～4 句。
    // 但整章扩写成功之后，正文已经停在原来那个结尾上，r["finish"] 说的是被换掉的那份初稿：
    // 照着它再往后接就是写到章尾之后去了（他 2026-11-11 报的"扩写后的内容超出了一章的范围"）。
    let kept_end = !end_anchors.is_empty() && novel_end_kept(&body, &end_anchors);
    // 钩子写在全文哪一段都行（他 12-05："钩子不一定在最后一个大场景里"）；
    // 只有整章都没写到才在结尾补一句。NOVEL_HOOK_TOPOFF=False＝只报告不补（离线测试默认）。
    let hook_txt = task_hook_raw.trim().to_string();
    let hook_missing =
        NOVEL_HOOK_TOPOFF && !hook_txt.is_empty() && !novel_hook_in_text(&body, &hook_txt);
    let need_end =
        (r["finish"].as_str() == Some("length") && !kept_end) || tail_degenerate(&body);
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    if need_end || hook_missing {
        progress(
            &phase_stage("prose", if need_end {
                "正在补一个收尾…"
            } else {
                "这一章还没写到钩子，正在补一句…"
            }),
            0.92,
        );
        let head_txt = if need_end {
            format!(
                "下面这一段小说被硬截断了，请给它补一个收尾。\n\n\
【被截断的结尾】\n{}\n\n\
要求：只写 2～4 句话、不超过 150 字，把当前这个场景收住。\n",
                tail_chars(&body, 700)
            )
        } else {
            format!(
                "这一章写到结尾了，但任务单里的钩子还没在正文里出现过。\n\n\
【这一章的结尾】\n{}\n\n\
要求：只写 1～3 句话、不超过 120 字，从最后一句后面接着写，\
把这件没解决的事带出来（一个动作、一句对话或一个新出现的细节都行）；\
不要重写前面的结尾，不要总结。\n",
                tail_chars(&body, 700)
            )
        };
        let hook_line = if !hook_txt.is_empty() && !novel_hook_in_text(&body, &hook_txt) {
            format!(
                "这一章的钩子是「{}」——整章正文里都还没写到，在这里自然带出来；\
不要写总结，也不要写「而这一切才刚刚开始」这类套话。\n",
                hook_txt
            )
        } else {
            "钩子已经在这一章里写过了，不要重复它。\n".to_string()
        };
        let q = format!(
            "{}{}{}最后一句不要是写景或抒情概括；不要重复上面的句子，不要标题，第一行直接接上一句；\
别用「一个字……一个省略号」那种写法。",
            skill_blk, head_txt, hook_line
        );
        let end = match chat_prose_auto(&q, SYS_PROMPT, 512, 0.85, None) {
            Ok(c) => chat_to_val(&c),
            Err(e) => return (false, e),
        };
        let etext = end["text"].as_str().unwrap_or("");
        let ethink = end["think_only"].as_bool().unwrap_or(false);
        if !etext.is_empty() && !ethink {
            let (add0, c2) = cut_loop(etext, SELF_GRAM);
            let add = if add0.is_empty() {
                etext.trim().to_string()
            } else {
                add0
            };
            let (head, end_blk3) = if kept_end {
                novel_split_end(&body, &end_anchors)
            } else {
                (String::new(), String::new())
            };
            body = if !end_blk3.is_empty() {
                format!("{}\n\n{}\n\n{}", head, add, end_blk3)
            } else {
                format!("{}\n\n{}", body.trim_end(), add)
            };
            secs += end["secs"].as_f64().unwrap_or(0.0);
            cutn += c2;
            wrapped = add.chars().count(); // 记字数而不是记标记：后面查重还会改正文长度
            if !need_end && hook_missing {
                topup += &format!("；钩子整章没写到，结尾后补了 {} 字", add.chars().count());
            }
        }
    }
    // 查重自检：跟文笔参考、跟前面几章比。12 字滑窗命中率超过 STYLE_MAX_OVERLAP
    // 就定点重写那几处——这一步才是"换个故事别只是换个名字重演一遍"的保险。
    let mut olds: Vec<String> = refs.iter().map(style_text).collect();
    let chs_all = novel_chapters(name);
    let start = chs_all.len().saturating_sub(3);
    for p in &chs_all[start..] {
        olds.push(_read(p));
    }
    let (mut ov, mut frags) = style_overlap(&body, &olds);
    let mut rewrote = 0usize;
    if ov > style_mod::MAX_OVERLAP && !frags.is_empty() {
        progress(
            &phase_stage("prose", &format!(
                "查到 {} 处跟已有文字雷同（重复率 {:.1}%），正在定点重写…",
                frags.len(),
                ov * 100.0
            )),
            0.82,
        );
        let mut q = String::new();
        q.push_str(
            "下面这一章有几处跟别的文字雷同，需要改写。剧情、人物、时间线都不许变，\
只换说法：换比喻、换动作、换感官出现的顺序、换句子的长短节奏。\n\n【雷同的地方】\n",
        );
        q.push_str(
            &frags
                .iter()
                .enumerate()
                .map(|(i, f)| format!("（{}）{}", i + 1, f))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        q.push_str("\n\n【这一章全文】\n");
        q.push_str(&body);
        q.push_str(
            "\n\n对上面每一处，严格按这个格式输出，不要输出别的内容：\n\
【原】原来那段文字（照抄，一个字不改）\n\
【改】改写后的那段文字",
        );
        let mt = budget(1200).min(token_cap(1200, false));
        let rw = match chat_auto(&q, SYS_PROMPT, mt, 0.95) {
            Ok(c) => c,
            Err(e) => return (false, e),
        };
        secs += rw.secs;
        if !rw.text.is_empty() && !rw.think_only {
            for (o, g) in parse_rewrites(&rw.text) {
                let o = o.trim().to_string();
                let g = g.trim().to_string();
                if !o.is_empty()
                    && !g.is_empty()
                    && body.contains(&o)
                    && _style_norm(&o) != _style_norm(&g)
                {
                    body = body.replacen(&o, &g, 1);
                    rewrote += 1;
                }
            }
            let (o2, f2) = style_overlap(&body, &olds);
            ov = o2;
            frags = f2;
            let _ = &frags;
        }
    }
    // 「严格按我的要求来」：作者写的本章要求＋大纲里这一章那条计划，逐条交给验收模型判
    // （判「做到了」必须抄正文里的句子当证据），程序复核证据＋字面线索。
    // 判「没写」的（这事在正文里连影子都没有）带着缺陷清单整章重写一次——实测"缺哪补哪"
    // 那种锚点插入会自己编出新剧情、跟上下文打架，比不听话更糟。
    // 重写一轮还缺就照常落盘＋在报告里点名：几万 token 的正文直接扔掉太亏，
    // 哪条缺了他可以选中这一章用「让模型改…」补。
    progress(&phase_stage("prose", &format!("第 {} 章正文已生成，正在复核…", n)), 0.98);
    progress(&phase_stage("check", &format!("第 {} 章：正在进行事实和验收复核…", n)), 0.05);
    // 事实一致性复核（模型语义判断，不拆词）：有矛盾就带这句话整章重写一次
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let mut _fact_bad = false;
    let mut _fact_why = String::new();
    if NOVEL_FACT_AUDIT && nws(&body) >= 1500 {
        let state_now = novel_state_fmt(c["人物状态"].as_str().unwrap_or(""));
        let (fb, fw) = novel_fact_audit(&body, &state_now, &author_blk);
        _fact_bad = fb;
        _fact_why = fw;
    }
    // 修订闭环（CHG-001）：交互写章（给了 revise）不再静默重写，硬缺口与事实矛盾
    // 汇成问题清单走问答；没给 revise 的调用方（改章/双书等）保持旧的一轮静默重写。
    if _fact_bad && hint.is_empty() && revise.is_none() {
        progress(
            &phase_stage("check", &format!("事实复核：{}；带着这条整章重写…", tchars(&_fact_why, 60))),
            0.3,
        );
        let new_hint = format!(
            "\n\n【上一版与人物状态冲突，重写必须避开】\n{}",
            _fact_why
        );
        return write_chapter_impl(
            name,
            note,
            words,
            &mut *progress,
            &new_hint,
            style_ref,
            stop,
            confirm,
            None,
            revise,
            draft_review,
            Some(&draft_full),
            &author_blk,
        );
    }
    let plan_plan = plan["plan"].as_str().unwrap_or("").to_string();
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let note_audit = if author_blk.trim().is_empty() {
        note.to_string()
    } else {
        format!("{}\n{}", note, author_blk)
    };
    let (items, cut, cut_why) = novel_req_set(name, &note_audit, &plan_plan, n);
    let (audit, asecs) = novel_req_audit(&items, &body);
    let hard = novel_req_hard(&audit);
    let (score, ok_n, tot_n) = novel_req_score(&audit);
    let gaps = novel_req_gaps(&audit);
    let redo: i64 = if hint.is_empty() { 0 } else { 1 };
    // 修订闭环（CHG-001）：硬缺口＋事实矛盾汇成问题清单，模型给候选口径，问答后整章重写再验；
    // 循环无次数上限，直到通过或取消。软缺口与实现度分数不进循环。
    let problems = novel_revise_problems(&hard, _fact_bad, &_fact_why);
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    if !problems.is_empty() {
        if let Some(rev) = revise {
            let with_opts = novel_revise_options(&problems, &body);
            if stop() {
                return (false, "已中断，本章没有保存".to_string());
            }
            progress(
                &phase_stage("check", &format!(
                    "校验没通过：{} 处问题（硬缺口/事实矛盾），摆给你选修改口径…",
                    with_opts.len()
                )),
                0.45,
            );
            match rev(&with_opts) {
                None => return (false, "已取消，本章没有保存".to_string()),
                Some(answers) => {
                    if stop() {
                        return (false, "已中断，本章没有保存".to_string());
                    }
                    let new_hint = novel_revise_hint(&with_opts, &answers);
                    return write_chapter_impl(
                        name,
                        note,
                        words,
                        &mut *progress,
                        &new_hint,
                        style_ref,
                        stop,
                        confirm,
                        ask,
                        revise,
                        draft_review,
                        Some(&draft_full),
                        &author_blk,
                    );
                }
            }
        }
    }
    if !gaps.is_empty() && score < NOVEL_REQ_DONE && hint.is_empty() && revise.is_none() {
        progress(
            &phase_stage("check", &format!(
                "验收：{} 条里真写到的只有 {} 条（实现度 {:.0}%，要求 ≥95%），\
带着清单重写第 {} 章…",
                tot_n,
                ok_n,
                score * 100.0,
                n
            )),
            0.55,
        );
        return write_chapter_impl(
            name,
            note,
            words,
            &mut *progress,
            &gaps,
            style_ref,
            stop,
            confirm,
            None,
            revise,
            draft_review,
            Some(&draft_full),
            &author_blk,
        );
    }
    secs += asecs;
    let first_line = body
        .splitn(2, '\n')
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches('#')
        .trim()
        .to_string();
    let mut title = if first_line.is_empty() {
        format!("第{}章", n)
    } else {
        first_line
    };
    // 模型爱把「第 6 章 副会长的邀约」整行当标题交回来。文件名那一步本来就剥了前缀，
    // 只有报给用户的那份没剥，看着像章号重复了一遍。
    let re_chap = Regex::new(r"^第\s*\d+\s*章[\s·、:：]*").unwrap();
    title = re_chap.replace(&title, "").trim().to_string();
    if title.is_empty() {
        title = format!("第{}章", n);
    }
    // 正文首行自带「第 N 章」，文件名再拼一遍就成了"第001章·第 1 章 xxx"
    let short0 = re_chap.replace(&title, "").trim().to_string();
    let short = if short0.is_empty() {
        title.clone()
    } else {
        short0
    };
    let safe: String = Regex::new(r#"[/\\:*?"<>|]"#)
        .unwrap()
        .replace_all(&short, "")
        .chars()
        .take(40)
        .collect();
    if !hard.is_empty() {
        if let Some(confirm_fn) = confirm {
            let why_hard = hard
                .iter()
                .map(|d| {
                    format!(
                        "{}（{}）",
                        tchars(d["text"].as_str().unwrap_or(""), 30),
                        tchars(d["why"].as_str().unwrap_or(""), 60)
                    )
                })
                .collect::<Vec<_>>()
                .join("；");
            let (okc, newb) = confirm_fn(&body, &title, &why_hard);
            if !okc {
                return (
                    false,
                    format!("验收有硬缺口，按你的选择这一章没写入：{}", why_hard),
                );
            }
            if !newb.is_empty() {
                body = newb;
            }
        }
    }
    if stop() {
        return (false, "已中断，本章没有保存".to_string());
    }
    let path = _novel_dir(name)
        .join("章节")
        .join(format!("第{:03}章·{}.md", n, safe));
    if let Err(e) = _write(&path, &format!("{}\n", body)) {
        return (false, e);
    }
    _novel_storyboard_sync_name(name, n); // 分镜关联文件跟章节文件同名（先排表后写章的）
    let mut meta = novel_meta(name);
    if !meta.is_object() {
        meta = json!({});
    }
    // 整章扩写这一步的账：原来多少字、交回多少字、原文句子还剩几成、砍掉几字复读、
    // 最后那场是补的还是整章一次写完的。出问题时这行就是现场。
    let ex: Value = if exp_st.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
        let mut o = serde_json::Map::new();
        for k in ["was", "got", "ov", "cut", "rounds"] {
            o.insert(
                k.to_string(),
                exp_st.get(k).cloned().unwrap_or(Value::Null),
            );
        }
        Value::Object(o)
    } else {
        json!(0)
    };
    let req_plan_n = items
        .iter()
        .filter(|d| d.get("src").and_then(|v| v.as_str()) == Some("计划"))
        .count();
    let req_ok_n = audit
        .iter()
        .filter(|d| !d["bad"].as_bool().unwrap_or(false))
        .count();
    let hist = json!({
        "no": n,
        "file": path.file_name().and_then(|s| s.to_str()).unwrap_or(""),
        "chars": body.chars().count(),
        "secs": round_n(secs, 1),
        "tokens": r["tokens"],
        "finish": r["finish"],
        "style": refs.len(),
        "overlap": round_n(ov, 4),
        "rewrote": rewrote,
        "req": items.len(),
        "expand": ex,
        "req_plan": req_plan_n,
        "req_cut": cut.len(),
        "req_ok": req_ok_n,
        "req_score": round_n(score, 3),
        "req_hard": hard.len(),
        "redo": redo,
        "sb": sb.get("hash").and_then(|v| v.as_str()).unwrap_or(""),
        "ts": now_ts(),
    });
    if let Some(obj) = meta.as_object_mut() {
        let entry = obj
            .entry("history".to_string())
            .or_insert_with(|| json!([]));
        if !entry.is_array() {
            *entry = json!([]);
        }
        entry.as_array_mut().unwrap().push(hist);
        obj.insert("model".to_string(), json!(cur_model()));
        obj.insert("port".to_string(), json!(cur_port()));
    }
    let final_ = total > 0 && (n as u64) >= total;
    if final_ {
        meta["finished"] = json!(now_ts()); // 写到结局章就标记完结，界面上不再让你顺手往下写
    } else if let Some(obj) = meta.as_object_mut() {
        obj.remove("finished"); // 手工删掉最后一章或改了总章数，就恢复成没写完
    }
    let _ = _novel_save_meta(name, &meta);
    progress(
        &phase_stage("memory", &format!("第 {} 章写完（{} 字），正在更新长期记忆…", n, nws(&body))),
        0.0,
    );
    let mut mem_prog = |stage: &str, pc: f64| {
        progress(&phase_stage("memory", stage), pc.clamp(0.0, 1.0));
    };
    let (ok, msg) = novel_update_memory(name, &path, &mut mem_prog);
    let tail = if ok {
        String::new()
    } else {
        format!("；但记忆更新失败：{}", msg)
    };
    let sty = if !refs.is_empty() {
        format!(
            "参考了 {} 段文笔，重复率 {:.2}%{}{}",
            refs.len(),
            ov * 100.0,
            if rewrote > 0 {
                format!("，定点重写 {} 处", rewrote)
            } else {
                String::new()
            },
            style_mode_text()
        )
    } else if !style_ref {
        "这次没参考文笔库（你勾掉了），全凭记忆卡和大纲写".to_string()
    } else {
        let rep = pick
            .as_ref()
            .and_then(|p| p.get("report"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if rep.is_empty() {
            "文笔参考 0 段：原因没记下来".to_string()
        } else {
            rep.to_string()
        }
    };
    // finish=length 说明是被 token 上限硬砍断的，结尾必然缺半句；超字数说明模型没管
    // 字数上限。两种都得摆到界面上，不然你以为写完了其实没写完。
    let mut warn = String::new();
    let wc_body = nws(&body);
    if r["finish"].as_str() == Some("length") && !kept_end {
        if wrapped > 0 {
            warn = format!(
                "\n⚠ 这一章写到 token 上限（{} token），程序自动补了 {} 字的收尾；\
实际 {} 字 / 目标 {} 字{}",
                py_disp(&r["tokens"]),
                wrapped,
                wc_body,
                words,
                if (wc_body as f64) > (words as f64) * 1.15 {
                    "，长了不少，下次把每章字数调小一档"
                } else {
                    ""
                }
            );
        } else {
            warn = format!(
                "\n⚠ 这一章被 token 上限截断（用了 {} token），补收尾也没成功，\
结尾可能缺半句：选中它点「按一句话改写」补完",
                py_disp(&r["tokens"])
            );
        }
    } else if (wc_body as f64) > (words as f64) * 1.25 {
        warn = format!(
            "\n⚠ 模型没管字数上限，写了 {} 字（要求 {} 字）\
（封顶按 token 换算≈{} tokens，模型没在顶上收尾）",
            wc_body,
            words,
            token_cap(words, false)
        );
    }
    if (wc_body as f64) < (words as f64) * 0.95 {
        let lack0 = words as i64 - wc_body as i64;
        if lack0 < TOPUP_MIN_LACK as i64 {
            warn += &format!(
                "\n⚠ 目标 {} 字，实际只有 {} 字，还差 {} 字——差得不到 {} 字，\
按你定的规矩没做整章润色，直接进的验收。",
                words, wc_body, lack0, TOPUP_MIN_LACK
            );
        } else if rounds > 0 {
            warn += &format!(
                "\n⚠ 目标 {} 字，实际只有 {} 字，还差 {} 字——整章润色了两遍还是没够，\
这个模型润不动这么厚的章。",
                words, wc_body, lack0
            );
        } else {
            warn += &format!(
                "\n⚠ 目标 {} 字，实际只有 {} 字，还差 {} 字——整章润色那一步没通过检查\
（原因见上面），这一章保持第一遍写的样子。",
                words, wc_body, lack0
            );
        }
        warn += &format!(
            "要补足就选中这一章点「让模型改…」，字数框填 {}、要求框留空，\
那是专门扩写这一章的路子",
            words
        );
    }
    if cutn > 0 {
        warn += &format!(
            "\n⚠ 模型在这一章里原地复读了 {} 字（一句话最多重复 {} 次），\
已从循环起点砍掉重写。这是模型自己退化，不是提示词写错",
            cutn, worst
        );
    }
    if redo > 0 && score >= NOVEL_REQ_DONE {
        // 只在重问那一遍真的全补上了才报喜——第一版无条件打印，撞上"重写后仍然没写"
        // 就同一段里既说"全部写进去了"又说"这几条还是没在正文里"（2026-10-28 离线测出）
        warn += &format!(
            "\n✓ 第一遍验收有没写够的，带着清单重写这一遍全部写进去了（实现度 {:.0}%）。",
            score * 100.0
        );
    }
    if !hard.is_empty() {
        let parts = hard
            .iter()
            .map(|d| {
                format!(
                    "{}（{}）",
                    tchars(d["text"].as_str().unwrap_or(""), 24),
                    tchars(d["why"].as_str().unwrap_or(""), 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        warn += &format!(
            "\n⚠ 带清单重写了一遍，这几条还是没在正文里：{}\n\
这一章照常保存了（几万 token 的正文直接扔掉太亏）。要补就选中它点\
「让模型改…」，把这几条原样贴进要求框。",
            parts
        );
    } else if tot_n > 0 && score < NOVEL_REQ_DONE {
        // 没到 95% 但不是"影子都没有"——是写了不够／跟卡对不上。已经追着改过一轮了，
        // 这种照常保存：拿验收模型的主观"不够"扔一整章，比留着更亏（同一取舍见下面注释）。
        let parts = audit
            .iter()
            .filter(|d| d["bad"].as_bool().unwrap_or(false))
            .map(|d| {
                let why = d["why"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| d["verdict"].as_str())
                    .unwrap_or("");
                format!(
                    "{}（{}）",
                    tchars(d["text"].as_str().unwrap_or(""), 24),
                    tchars(why, 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        warn += &format!(
            "\n⚠ 实现度 {:.0}%（{}／{} 条），没到 95%，差在：{}\n\
已经带清单重写了一遍还差这些。这一章照常保存；要补够就选中它点\
「让模型改…」，把这几条原样贴进要求框。",
            score * 100.0,
            ok_n,
            tot_n,
            parts
        );
    }
    let softw = novel_req_soft(&audit);
    if !softw.is_empty() {
        warn += &format!(
            "\n△ 这几条验收模型判没做到／写得不够，可这条要求的字样还在稿子里\
（不是影子都没有），只提醒不拦：{}",
            novel_req_soft_txt(&softw)
        );
    }
    warn += &novel_req_report(&audit, asecs);
    warn += &cut_why;
    let (b_jd2, _jd2, _ji2) = jargon_strip(&body);
    body = b_jd2;
    if _jd2 > 0 || _ji2 > 0 {
        let a = if _jd2 > 0 {
            format!("\n删了 {} 行漏进正文的分镜备注词（直接接／紧接着）", _jd2)
        } else {
            String::new()
        };
        let b = if _ji2 > 0 {
            format!(
                "\n⚠ 正文里有 {} 处像分镜备注的字眼（依据：／转场：），没动请目检",
                _ji2
            )
        } else {
            String::new()
        };
        warn += &format!("{}{}", a, b);
    }
    let (b_pf2, _pf2, _pb2) = punct_fix(&body, port_opt);
    body = b_pf2;
    if _pf2 > 0 {
        warn += &format!("\n补了 {} 段漏掉的标点（只加标点，字没动）", _pf2);
    }
    if !_pb2.is_empty() {
        warn += &format!(
            "\n⚠ 有 {} 段一个标点都没有、补标点那趟核不过，原样留着请目检：{}",
            _pb2.len(),
            _pb2.iter().take(2).cloned().collect::<Vec<_>>().join("、")
        );
    }
    warn += &novel_break_note(
        name,
        n,
        &body,
        Some(&c),
        task_now.as_ref(),
        Some(&sb),
        Some(&segs),
    );
    let sus = novel_plan_audit(name, Some(plan_plan.as_str()));
    if !sus.is_empty() {
        warn += &format!(
            "\n⚠ 大纲【章节计划】里这几行对应的章已经有正文，可章名在这本书的正文/素材里\
对不上（章名的二字词组一半以上都找不到）——多半是之前提料少交时被编出来的：{}\n\
这一章是照着计划写的，所以先点「让模型重读全书」把那几章的素材补真，\
再「排大纲」重排，不然会越写越歪",
            sus.join("；")
        );
    }
    warn += &novel_plan_gap_warn(name, Some(plan_plan.as_str()));
    let mut prog_txt = String::new();
    if total > 0 {
        prog_txt = format!("；进度 {}/{} 章", n, total);
        if final_ {
            prog_txt = format!("；🎉 全书 {} 章到此完结", n);
        } else {
            let pmax = plan["planned_max"].as_u64().unwrap_or(0);
            if pmax > 0 && (n as u64) >= pmax.saturating_sub(1) {
                warn += &format!(
                    "\n大纲只排到第 {} 章：写下一章之前先点「排大纲」再排 10 章，\
不然第 {} 章往后就是模型自己瞎编",
                    pmax,
                    pmax + 1
                );
            }
        }
    }
    let sb_line = novel_storyboard_report(&sb);
    if !sb_line.is_empty() {
        warn += &format!("\n{}", sb_line);
    }
    if tl_n > 0 {
        warn += &format!("\n时间线 {} 章（照它接时间）", tl_n);
    }
    let mut sb_tail = String::new();
    if !sb_line.is_empty() {
        // 整张表原文追加到报告末尾（他能看见）；同一张表在 分镜/ 那一章的关联文件里，可以手改。
        let sb_rows: Vec<Value> = sb
            .get("rows")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        sb_tail = format!(
            "\n\n【分镜表——同一张存在这本书的 分镜/ 目录里（每章一个文件，\
跟章节同名），表里的字可以直接改】\n{}\n",
            _novel_storyboard_table(&sb_rows, &task_events, &task_hook_raw)
        );
    }
    (
        true,
        format!(
            "第 {} 章《{}》已保存：{} 字，用时 {:.0} 秒{}；{}{}{}{}{}\n{}{}",
            n,
            title,
            nws(&body),
            secs,
            prog_txt,
            sty,
            topup,
            draft_note,
            tail,
            warn,
            path.display(),
            sb_tail
        ),
    )
}

#[cfg(test)]
mod draft_tests {
    use super::*;

    #[test]
    fn 分场草稿按场解析() {
        let t = "第1场：家里吃饭，父子争执。\n第2场：学校走廊，老师劝解。\n第3场：回家路上，和解。";
        let v = parse_scene_draft(t, 3);
        assert_eq!(v.len(), 3);
        assert!(v[0].contains("父子争执"));
        assert!(v[1].contains("老师劝解"));
        assert!(v[2].contains("和解"));
        let missing = parse_scene_draft("第1场：只有第一场", 3);
        assert!(missing[0].contains("第一场"));
        assert!(missing[1].is_empty());
        assert!(missing[2].is_empty());
    }

    #[test]
    fn 草稿问题逐行解析() {
        let v = parse_draft_issues("1. 第1场：漏了父子争执\n- 第2场：和第1场重复\n无\n2、第3场：钩子没落到本章钩子");
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], "第1场：漏了父子争执");
        assert_eq!(v[1], "第2场：和第1场重复");
        assert_eq!(v[2], "第3场：钩子没落到本章钩子");
        assert!(parse_draft_issues("无\n没有问题").is_empty());
    }

    #[test]
    fn 草稿选项带人物字段且拒绝纯人名() {
        let names = vec!["张三".to_string(), "李四".to_string()];
        assert!(issue_looks_names_only("第1场：张三、李四", &names));
        assert!(!issue_looks_names_only("第1场：漏了父子争执", &names));
        let parsed = parse_issue_option_lines("1. 人物=张三｜把第1场改成傍晚在书房发生｜删掉与第2场重复的句子\n2. 人物=无｜按分场表补上漏掉的事件｜只改重复的那几句", 2);
        assert_eq!(parsed[0].0, "张三");
        assert_eq!(parsed[0].1[0], "把第1场改成傍晚在书房发生");
        assert_eq!(parsed[1].0, "无");
        let cleaned = clean_draft_options(&["张三".to_string(), "李四、张三".to_string(), "删掉重复的句子".to_string(), "按分场表补上漏掉的事件".to_string()], &names);
        assert_eq!(cleaned.len(), 2);
        assert!(cleaned.iter().all(|x| !x.contains("张三") && !x.contains("李四")));
    }

    #[test]
    fn 写前回答回写计划行按固定格式解析() {
        let evs = vec!["甲把钥匙交给乙".to_string(), "乙夜里离开".to_string()];
        let moods = json!(["1.甲：怀疑→放心", "2.甲：放心→担忧"]);
        let raw = novel_task_line(7, "交接", &evs, &moods, "乙方消失", None);
        let text = format!("解释一下\n{}\n多余", raw);
        let out = parse_updated_plan_line(&text, 7).expect("parse plan line");
        assert!(out.starts_with("第7章"));
        assert!(out.contains("事件：1."));
        assert!(out.contains("情绪：1."));
        assert!(out.contains("钩子："));
    }

    #[test]
    fn 草稿问题修改口径取选项或自写() {
        let issues = vec![json!({"src": "草稿", "text": "第1场：事件重复", "opts": ["删掉第二场重复", "把重复合并到第一场"]})];
        let pick = draft_issue_prompt(&issues, &[json!({"pick": 1, "text": "", "keep": false})]);
        assert!(pick.contains("把重复合并到第一场"));
        assert!(!pick.contains("删掉第二场重复"));
        let custom = draft_issue_prompt(&issues, &[json!({"pick": -1, "text": "改成夜里发生", "keep": false})]);
        assert!(custom.contains("改成夜里发生"));
        let none = draft_issue_prompt(&issues, &[]);
        assert!(none.contains("按你的判断把这一条改掉"));
    }

    #[test]
    fn 选项逐行解析不依赖JSON() {
        let t = "1. 张三｜改成傍晚｜保留原时间｜删掉这一场\n2. 无｜补上具体地点｜按分场表写明";
        let v = parse_issue_option_lines(t, 2);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, "张三");
        assert_eq!(v[0].1[0], "改成傍晚");
        assert_eq!(v[0].1[2], "删掉这一场");
        assert_eq!(v[1].0, "无");
        assert_eq!(v[1].1[0], "补上具体地点");
        let names = vec!["张三".to_string(), "李四".to_string()];
        assert_eq!(normalize_draft_who(&v[0].0, &names), "张三");
        assert_eq!(normalize_draft_who(&v[1].0, &names), "");
    }
}
