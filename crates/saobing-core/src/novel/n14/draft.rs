//! n14::draft
use super::*;

// ---------------------------------------------------------------- 小工具

pub(super) fn phase_stage(phase: &str, stage: &str) -> String {
    format!("\u{1f}{phase}\u{1f}{stage}")
}

/// 旧版 `nws = lambda s: len(re.sub(r"\s", "", s))`：去掉所有空白后的字数。

/// Python 真值判断（None／False／0／""／[]／{} 为假）。

/// Python 整数取值（数字／数字字符串）。
pub(super) fn py_int(v: &Value) -> i64 {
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

/// 旧版 `round(x, d)`。

/// 旧版 `novel_chat` 返回的 dict 形状（`text`／`finish`／`secs`／`tokens`／`think_only`…）。
pub(super) fn chat_to_val(c: &Chat) -> Value {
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
pub(super) fn parse_rewrites(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut pos = 0usize;
    while pos <= text.len() {
        let Some(rel) = text[pos..].find("【原】") else {
            break;
        };
        let after_o = pos + rel + "【原】".len();
        let rest = &text[after_o..];
        let trimmed = rest.trim_start();
        let lead = rest.len() - trimmed.len();
        let Some(rel2) = trimmed.find("【改】") else {
            break;
        };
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

pub(super) const DRAFT_SYS: &str =
    "你是中文网络小说的细纲编辑。只输出分场情节草稿，不写正文，不解释，不用客套话。";

pub(super) fn draft_scenes_text(rows: &[Value], hook: &str) -> (usize, String) {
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
            if place.is_empty() {
                "按上下文"
            } else {
                place
            },
            if ev.is_empty() {
                "按本章要求推进"
            } else {
                ev
            },
            if md.is_empty() {
                "按上下文自然变化"
            } else {
                md
            }
        ));
    }
    if !hook.trim().is_empty() {
        out.push_str(&format!("本章钩子：{}\n", hook.trim()));
    }
    (k, out)
}

pub(super) fn draft_call_with(sys: &str, q: &str, max_out: u64, temp: f64) -> Option<String> {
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

pub(super) fn draft_call(q: &str, max_out: u64, temp: f64) -> Option<String> {
    draft_call_with(DRAFT_SYS, q, max_out, temp)
}

pub(super) const DRAFT_CHECK_SYS: &str = "你是中文网络小说的细纲校对员。逐项核对草稿，只列出明确需要修改的关键问题；没有明确问题就只输出「无」，不要为了找问题而找问题，但明确问题不能漏报；不改写草稿，不写正文，不解释，不用客套话。";

/// 剥掉 Markdown 强调/代码标记：`*` 与反引号一律删除；`_` 仅在连续两个及以上、
/// 或位于行首/行尾的单个时删除，避免误伤正文里的下划线。
fn strip_md_marks(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '*' || c == '`' {
            i += 1;
            continue;
        }
        if c == '_' {
            let mut j = i;
            while j < chars.len() && chars[j] == '_' {
                j += 1;
            }
            if j - i >= 2 || i == 0 || j == chars.len() {
                i = j;
                continue;
            }
            out.push('_');
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out.trim().to_string()
}

pub(super) fn parse_draft_issues(text: &str) -> Vec<String> {
    let re = Regex::new(r"^\s*(?:[-*•·]|\d+\s*[.、)）]|[（(]\s*\d+\s*[)）])\s*").unwrap();
    let only_scene = Regex::new(r"^第\s*(\d+)\s*场\s*[：:]?$").unwrap();
    let scene_head = Regex::new(r"^第\s*(\d+)\s*场\s*[：:]").unwrap();
    let mut out = Vec::new();
    let mut pending_scene: Option<String> = None;
    for raw in text.lines() {
        let mut ln = raw.trim().to_string();
        // 行首列表符可能叠加（`**第1场：**` 先被剥掉一个 `*` 再剩强调符），循环剥净
        loop {
            let once = re.replace(ln.as_str(), "").trim().to_string();
            if once == ln {
                break;
            }
            ln = once;
        }
        ln = strip_md_marks(&ln);
        if ln.is_empty() || !ln.chars().any(|c| c.is_alphanumeric()) {
            continue;
        }
        if let Some(cap) = only_scene.captures(&ln) {
            pending_scene = Some(format!("第{}场", &cap[1]));
            continue;
        }
        let plain: String = ln.chars().filter(|c| !c.is_whitespace()).collect();
        if matches!(
            plain.as_str(),
            "无" | "无问题" | "没有问题" | "暂无" | "暂无问题"
        ) || plain.starts_with("没有发现明显问题")
            || plain.starts_with("未发现明显问题")
        {
            continue;
        }
        if let Some(cap) = scene_head.captures(&ln) {
            pending_scene = Some(format!("第{}场", &cap[1]));
        } else if let Some(scene) = pending_scene.clone() {
            ln = format!("{scene}：{ln}");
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

/// QCK-239：草稿校验提示词（纯函数）。时间线单独成节拼在【上下文】之后，
/// 上下文按 10000 字截断把时间线挤掉的老问题就此避开；语义判断仍交给模型。
#[allow(clippy::too_many_arguments)]
pub(super) fn draft_check_prompt(
    name: &str,
    n: i64,
    ctx: &str,
    note: &str,
    hint: &str,
    draft: &str,
    rows_txt: &str,
    k: usize,
    tl_text: &str,
) -> String {
    // QCK-285 v0.3 REQ-005：草稿查问题是拿作者拍板过的硬性要求当对照口径找违反，吃硬块。
    // 没有要求文件时 novel_requirements_block 返回空串，附加口径也整段不出现，提示词与注入前逐字一致。
    let mut req = novel_requirements_block(name);
    if !req.is_empty() {
        req.push_str("本趟仍以「只列明确需要修改的关键问题、不改写草稿」为限：草稿明确违反上面某一条的，按所属场列成问题并写清违反了哪一条；要求里写明必须有而正文没有的算漏写，正文写了但与要求相反的算矛盾；不得因为要求里另有更好写法就把措辞偏好列成问题，也不得照着要求去改写正文。\n\n");
    }
    let mut q = format!(
        "下面是《{name}》第 {n} 章的**分场情节草稿**、分场表和本章要求。请检查草稿，只列出明确需要修改的关键问题。\n\
**核对口径：只列明确需要修改的关键问题；没有明确问题就只输出「无」（0 条是正常结果）。不要为了凑数硬找，不要把可改可不改的措辞偏好/风格建议/“更好写法”/不确定猜测列成问题；但下面这些明确错误一旦出现就必须列出，不能因为想宽松而漏报。**\n\
逐项检查：本章计划/任务单里的本场关键事件、人物情绪变化、章末钩子有没有漏；有没有两场明确重复同一件事或对白；有没有把后面场的事件明确提前写进前面场；有没有与上下文、人物状态、时间地点、称呼或身份关系明确矛盾；有没有明确违反本章要求、本章计划或作者已确认口径；**有没有场景转换缺过场/缺时间地点跳转或人物凭空换场；对白对象突然切换且中间没有切换交代**。\n\
只按**本章**的计划/要求核对，不要拿其他章节的事件要求当前草稿。\
按上下文/人物状态/时间线判断矛盾时一律用下面这套口径：\n{CONTINUITY_RULES}\n\
上面这些明确问题都不存在时才输出「无」。\n\
**作者已在当前草稿里手动修改或已拍板过的内容以当前草稿为准；分场表只作补漏参考，不要因为草稿与分场表措辞/安排不同就要求改回原样，也不要把作者改好的地方再列成问题。**\n\
**上一轮问题已按作者确认口径修改时，复核只检查当前草稿是否有明确残留：已经按口径改好的旧问题绝对不要再列（也不要换个说法再列）；只有当前草稿仍明确违反口径或仍有明确关键错误时才列出，并写清当前稿具体还差什么，不要照抄上一轮问题原句；没有明确残留就只输出「无」。**\n\
每条一行，格式严格为「第X场：具体问题」，必须写清这一场具体哪里有问题/缺什么/和什么冲突（不能只写人物名或一个词）；如果没有明确问题，只输出「无」。\n\
不要改写草稿，不要写正文，不要解释。\n\n\
{}【本章分场表（共 {k} 场，仅作补漏参考；作者改过的地方以当前草稿为准）】\n{rows_txt}\n\
【本章要求】\n{}\n\
【必须解决的问题/修改口径（含作者已确认口径；复核当前草稿是否已落实）】\n{}\n\n\
【当前分场草稿（作者手动修改优先）】\n{}\n\n\
【上下文】\n{}",
        req,
        if note.trim().is_empty() {
            "按大纲自然推进"
        } else {
            note.trim()
        },
        if hint.trim().is_empty() {
            "（无）"
        } else {
            hint.trim()
        },
        tchars(draft, 8000),
        tchars(ctx, 10000)
    );
    if !tl_text.trim().is_empty() {
        q.push_str("\n\n");
        q.push_str(tl_text.trim());
    }
    q
}

#[allow(clippy::too_many_arguments)]
pub(super) fn check_chapter_draft(
    name: &str,
    n: i64,
    ctx: &str,
    note: &str,
    hint: &str,
    draft: &str,
    rows: &[Value],
    hook: &str,
    tl_text: &str,
) -> Vec<Value> {
    let (k, rows_txt) = draft_scenes_text(rows, hook);
    let q = draft_check_prompt(name, n, ctx, note, hint, draft, &rows_txt, k, tl_text);
    let issues = draft_call_with(DRAFT_CHECK_SYS, &q, 700, 0.15)
        .map(|t| parse_draft_issues(&t))
        .unwrap_or_default();
    let raw_state = _read(&_novel_dir(name).join("人物状态.md"));
    let names = cast_mod::card_blocks(&novel_state_fmt(&raw_state)).order;
    let issues: Vec<String> = issues
        .into_iter()
        .filter(|x| !issue_looks_names_only(x, &names))
        .collect();
    draft_issue_objects(&issues, draft, &names, &novel_requirements_read(name))
}

pub(super) fn issue_looks_names_only(issue: &str, names: &[String]) -> bool {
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
        .filter(|c| {
            !matches!(
                c,
                ' ' | '、' | ',' | '，' | '。' | '；' | ';' | '和' | '与' | '、'
            )
        })
        .collect();
    rest.is_empty()
}

pub(super) fn clean_draft_options(opts: &[String], names: &[String]) -> Vec<String> {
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

pub(super) const DRAFT_OPTIONS_SYS: &str =
    "你是中文网络小说的细纲编辑。只给每条草稿问题列候选修改口径，不改写草稿，不解释，不用客套话。";

pub(super) fn parse_issue_option_lines(text: &str, n: usize) -> Vec<(String, Vec<String>)> {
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
                    .trim_matches(|ch| {
                        matches!(
                            ch,
                            '"' | '\'' | '“' | '”' | '‘' | '’' | '「' | '」' | '『' | '』' | ' '
                        )
                    })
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
                || first.chars().count() <= 8
                    && !first.chars().any(|c| {
                        matches!(
                            c,
                            '，' | ','
                                | '。'
                                | '：'
                                | ':'
                                | '改'
                                | '删'
                                | '补'
                                | '按'
                                | '把'
                                | '让'
                                | '写'
                                | '留'
                        )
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

pub(super) fn normalize_draft_who(raw: &str, names: &[String]) -> String {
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

pub(super) fn draft_issue_objects(
    issues: &[String],
    draft: &str,
    names: &[String],
    req_text: &str,
) -> Vec<Value> {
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
        "{}下面是分场草稿的问题清单和人物名单。给每一条问题列 2~3 个候选修改口径，供作者点选；作者也可以自己写。\n\
每个口径必须是一句**具体可执行的修改办法**（6~40字，针对这条问题说明改哪里、改成什么），互相排斥，第一个写你建议的那个；禁止只写人名/称谓/两三个字/“保留/删除/修改”这种空话，不要用引号、JSON、解释。\n\
严格按下面格式输出：每条问题独占一行，行首用「1.」「2.」按问题编号；第一段固定写「人物=涉及人物」（必须从【人物名单】照抄一个，牵涉不到具体人就写「人物=无」），后面每个口径用全角竖线「｜」分隔，不要把多个口径拆成多行。\n\
格式示例：\n1. 人物=张三｜把第1场改成傍晚在书房发生｜按分场表补上漏掉的事件｜删掉与第2场重复的句子\n2. 人物=无｜重写这一场的开头并交代怎么从上一场过来｜只改重复的那几句\n\n\
== 人物名单 ==\n{}\n\n\
== 问题清单（共 {} 条，必须输出 {} 行，编号 1 到 {}） ==\n{}\n\n\
== 当前分场草稿（节选） ==\n{}\n",
        // QCK-285 REQ-005：草稿修订候选口径按本书写作要求给（本函数无书名，调用点传原文）。
        novel_requirements_block_text(req_text),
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
            vec![
                "按分场表重写这一场".to_string(),
                "只改有问题的那几句".to_string(),
            ]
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

pub(super) fn draft_answer_text(d: &Value, a: Option<&Value>) -> String {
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

pub(super) fn write_kept_draft_answers(name: &str, n: i64, issues: &[Value], answers: &[Value]) {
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
        let who = d
            .get("who")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if who.is_empty() {
            act_log(
                "小说工坊",
                &format!(
                    "‖ 第 {} 章草稿口径勾了写卡，但没指明人物，只这一章生效：{}",
                    n, chosen
                ),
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

pub(super) fn prev_chapter_end_scene(name: &str, n: i64) -> String {
    if n <= 1 {
        return String::new();
    }
    let tl = timeline_load(name);
    let evs = tl["events"].as_array().cloned().unwrap_or_default();
    if let Some(last) = evs.iter().rev().find(|e| {
        e.get("status").and_then(Value::as_str).unwrap_or("actual") == "actual"
            && e.get("chapter").and_then(Value::as_i64).unwrap_or(0) < n
    }) {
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

pub(super) fn parse_updated_plan_line(text: &str, n: i64) -> Option<String> {
    let re = Regex::new(&format!(r"(?m)^\s*(?:[-*•]\s*)?第\s*{}\s*章.*$", n)).unwrap();
    for raw in text.lines() {
        let ln = raw.trim().trim_matches('`').trim();
        if let Some(m) = re.find(ln) {
            let line = m.as_str().trim().to_string();
            if let Some(t) = novel_task_parse(&line) {
                if novel_task_ok(&t) {
                    let title = t
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let events: Vec<String> = t
                        .get("events")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default();
                    let moods = t.get("moods").cloned().unwrap_or(Value::Null);
                    let mood_arg = if moods.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                        moods
                    } else {
                        t.get("mood").cloned().unwrap_or(Value::Null)
                    };
                    let hook = t
                        .get("hook")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    return Some(novel_task_line(
                        n as u64, &title, &events, &mood_arg, &hook, None,
                    ));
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
        return (
            false,
            "章节计划里没有这一章的行，回答只在本章生效".to_string(),
        );
    }
    let qa_txt = qa
        .iter()
        .enumerate()
        .map(|(i, (q, a))| format!("{}. 问：{}\n   答：{}", i + 1, q, a))
        .collect::<Vec<_>>()
        .join("\n");
    let base_q = format!(
        "{}下面是《{name}》第 {n} 章当前章节计划行，以及作者刚才对写前问题的回答。请把作者回答落实到这一行的固定格式里。\n\
规则：\n\
1. 只输出修改后的第{n}章这一行；禁止解释、禁止输出其他章节、禁止代码块。\n\
2. 格式固定为：第{n}章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：起始情绪→结束情绪；人物乙：… 2.…｜钩子：……\n\
3. 作者回答改了什么就改对应的事件/场景/时间/地点/称呼/事实；回答没涉及的部分（含事件里的时间定位）保持原样，不得改丢。\n\
4. 若某场事件被改/被换，对应情绪也要按新事件重写；情绪按场编号、一场一条，用「人物：起→终」，多人用「；」隔开，条数与事件一一对应。\n\
5. 章名默认不改；只有回答明确要求改章名才改。\n\
6. 不要写正文。\n\n【当前章节计划行】\n{cur}\n\n【作者问答】\n{qa_txt}\n",
        // QCK-285 REQ-005：写前问答回写章节计划行同样按本书硬性要求落。
        novel_requirements_block(name)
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
        let r = match chat_auto(&q, sys, 2048, 0.25) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("调用失败：{}", e);
                continue;
            }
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
            &format!(
                "‖ 写前问答已回写章节计划（第 {} 章）：{}",
                n,
                tchars(&line, 120)
            ),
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
    (
        false,
        if last_err.is_empty() {
            "章节计划回写失败".to_string()
        } else {
            format!("章节计划回写失败：{}", last_err)
        },
    )
}

pub(super) fn draft_issue_prompt(issues: &[Value], answers: &[Value]) -> String {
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
            "按最优方式解决本条（优先与上下文、人物状态和作者已确认口径一致，不引入新矛盾）"
                .to_string()
        } else {
            chosen
        };
        lines.push(format!(
            "{}. 问题：{}
   修改口径：{}",
            i + 1,
            text,
            how
        ));
    }
    format!(
        "作者已检查草稿并对下面的问题给出了修改口径。只做必要的小改，逐条按口径修掉这些问题；作者手动改过但没被点名的内容保持原样，不要重写整篇：
{}

最后一句：上面列出的所有问题都要逐一解决；没有特别指定修改口径的，按你认为最优、最稳妥且不破坏作者已确认内容的方式解决，不要遗漏，不要引入新矛盾。",
        lines.join("
")
    )
}

pub(super) fn parse_scene_draft(text: &str, k: usize) -> Vec<String> {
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
pub(super) fn make_chapter_draft(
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
        if note.trim().is_empty() {
            "按大纲自然推进"
        } else {
            note.trim()
        },
        if hint.trim().is_empty() {
            "（无，按分场表写全且不重复）"
        } else {
            hint.trim()
        },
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

pub(super) fn revise_chapter_draft(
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
【当前草稿（作者手动修改优先）】\n{}\n\n\
【最后一句】请把上面列出的所有问题逐一解决；没有指定修改口径的问题，按最优、最稳妥且不破坏作者已确认内容与当前草稿的方式解决，不要遗漏，不要引入新矛盾。",
        k,
        k,
        if author_answers.trim().is_empty() {
            "（无）"
        } else {
            author_answers.trim()
        },
        if note.trim().is_empty() {
            "按大纲自然推进"
        } else {
            note.trim()
        },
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

#[cfg(test)]
mod continuity_tests {
    use super::*;

    const TL: &str = "【时间线（精简；按时间点判断可变属性，持续状态无改变交代默认延续）】\n\
当前故事时间：第1年 第3天（第3天）夜里\n节点（按时间顺序）：\n- 剧情要点A（第3天）";

    #[test]
    fn 草稿校验提示词含统一口径且时间线不被上下文截断() {
        let rows = vec![json!({"场景": "剧情要点A", "事件": "剧情要点B"})];
        let (k, rows_txt) = draft_scenes_text(&rows, "");
        let long_ctx = "上".repeat(12000);
        let p = draft_check_prompt(
            "测试专用书",
            4,
            &long_ctx,
            "",
            "",
            "草稿正文",
            &rows_txt,
            k,
            TL,
        );
        assert!(p.contains(CONTINUITY_RULES));
        assert!(p.contains("只按**本章**的计划/要求核对，不要拿其他章节的事件要求当前草稿"));
        assert!(p.contains("按上下文/人物状态/时间线判断矛盾时一律用下面这套口径"));
        // 时间线独立成节，排在【上下文】之后：上下文截到 10000 字也不会把它挤掉
        let ctx_at = p.find("【上下文】").unwrap();
        let tl_at = p.find("【时间线（精简").unwrap();
        assert!(tl_at > ctx_at);
        assert!(p.contains(&"上".repeat(10000)));
        assert!(!p.contains(&"上".repeat(10001)));
        let p2 = draft_check_prompt(
            "测试专用书",
            4,
            "上下文",
            "",
            "",
            "草稿正文",
            &rows_txt,
            k,
            "",
        );
        assert!(!p2.contains("【时间线（精简"));
    }

    /// QCK-285 v0.3：跑一趟草稿查问题提示词，返回模型会看到的原文。
    /// `mode`：none＝没有要求文件；blank＝只有空白；req＝写了脱敏要求。
    /// 测试只写临时目录与脱敏串，绝不碰真实书数据。
    fn draft_req_prompt(tag: &str, mode: &str) -> String {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285d-{}-{}-{:?}",
            tag,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("小说").join(name);
        std::fs::create_dir_all(&book).unwrap();
        let req = match mode {
            "req" => "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓",
            "blank" => "   \n\t \n",
            _ => "",
        };
        if !req.is_empty() {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), req).unwrap();
        }
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port: 1,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let want = mode == "req";
        let mut p = String::new();
        for _ in 0..5 {
            p = draft_check_prompt(
                name,
                4,
                "上下文",
                "本场要点A",
                "口径B",
                "草稿正文",
                "第1场：剧情要点A",
                1,
                "",
            );
            // 并发用例可能临时改走全局 env，重试到本次 env 生效为止。
            if p.contains("人物甲之后不得黑化") == want {
                break;
            }
            crate::novel::set_env(crate::novel::Env {
                home: root.clone(),
                novel_root: root.join("小说"),
                style_root: root.join("文笔库"),
                logs_dir: root.join("日志"),
                port: 1,
                model: "假模型".to_string(),
                ctx: 8192,
            });
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        let _ = std::fs::remove_dir_all(&root);
        p
    }

    /// REQ-005 v0.3：草稿查问题是核对创作稿，本书要求以硬块进提示词，
    /// 并且明确「只列问题不改写」的原限定不被推翻。
    #[test]
    fn book_requirements_hard_block_in_draft_check_prompt() {
        let p = draft_req_prompt("hard", "req");
        assert!(
            p.contains("【本书必须遵守的硬性要求"),
            "草稿查问题应吃硬约束块：{}",
            &p[..p.len().min(200)]
        );
        assert!(
            p.contains("事件A的真相只能由人物乙揭晓"),
            "硬块要带要求原文"
        );
        let at = p.find("【本书必须遵守的硬性要求").unwrap();
        let tbl = p.find("【本章分场表").unwrap();
        assert!(at < tbl, "要求块应排在分场表之前");
        assert!(
            p.contains("本趟仍以「只列明确需要修改的关键问题、不改写草稿」为限"),
            "应有「当对照口径、不改写」的限定句"
        );
        assert!(
            p.contains("不要改写草稿，不要写正文，不要解释。"),
            "原有的只查不改限定必须保留"
        );
        assert!(
            p.contains("只按**本章**的计划/要求核对"),
            "按本章核对的原口径不得被要求块改掉"
        );
    }

    /// v0.3 兼容性：没有要求文件（多数存量书）时，提示词与注入前逐字一致——
    /// 空文件与全空白文件两条路径产出的提示词彼此相同，且不含任何要求块字样。
    #[test]
    fn book_requirements_empty_file_keeps_draft_check_prompt_unchanged() {
        let none = draft_req_prompt("e1", "none");
        let blank = draft_req_prompt("e2", "blank");
        assert!(!none.is_empty());
        assert_eq!(
            none, blank,
            "要求为空时提示词必须逐字不变（空块等同没注入）"
        );
        assert!(!none.contains("本书写作要求"), "空要求时不该出现参照块字样");
        assert!(
            !none.contains("【本书必须遵守的硬性要求"),
            "空要求时不该出现硬约束块字样"
        );
        assert!(!none.contains("对照口径"), "空要求时附加口径句也不该出现");
    }
}
