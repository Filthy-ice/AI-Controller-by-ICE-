//! n16::novel_revise_problems
use super::*;

// ---------------------------------------------------------------- 修订闭环（CHG-001）

/// 把硬缺口与事实矛盾汇成修订问题清单：硬缺口在前逐条，事实矛盾**逐条独立成问**。
/// 每条事实矛盾的标题用模型给的具体问题句（why），判词放正文引用（quote），
/// 不再合并成一条「事实一致性复核」——否则弹窗里多条矛盾挤在小字里且没法逐条选口径。
/// 软缺口（写得不够等）不进清单——只有硬缺口和事实矛盾触发问答循环。
pub fn novel_revise_problems(hard: &[Value], fact_items: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = hard
        .iter()
        .map(|d| {
            json!({
                "src": "硬缺口",
                "text": d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
                "why": d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            })
        })
        .collect();
    for item in fact_items {
        let why = item
            .get("why")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let quote = item
            .get("quote")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        out.push(json!({
            "src": "事实矛盾",
            "text": if why.is_empty() { "事实一致性复核" } else { &why },
            "why": if quote.is_empty() { "事实一致性复核".to_string() } else { format!("正文：{}", quote) },
        }));
    }
    out
}

/// 模型两轮都没给够候选口径时的兜底选项：保证弹窗每条都有可点项，不只剩「其他（自己写）」。
/// 兜底不替作者做语义判断，只给两种通用处理方向。
const REVISE_FALLBACK_OPTS: [&str; 2] = [
    "按最优解修复这一条（不引入新矛盾）",
    "只改有问题的那几句，保留其余内容",
];

/// 清洗模型给的候选口径：去空白、去重、丢掉空串/纯标点/短于 4 字的空话，每条最多留 3 个。
fn clean_revise_opts(items: Option<&[Value]>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in items.unwrap_or_default() {
        let s = x.as_str().unwrap_or("").trim().to_string();
        if s.chars().count() < 4 || !s.chars().any(|c| c.is_alphanumeric()) {
            continue;
        }
        if out.iter().any(|y| y == &s) {
            continue;
        }
        out.push(s);
        if out.len() >= 3 {
            break;
        }
    }
    out
}

/// 让模型为每条问题现给候选修改口径（每条 2–3 个），供作者点选或自写。
/// 最多两轮：第一轮后仍不足 2 条口径的问题，第二轮把上次输出和格式不合格反馈一起再要一次；
/// 两轮后仍不足 2 条的填兜底口径，保证界面每条至少有 2 个可点选项（模型整体失败时同样兜底）。
pub fn novel_revise_options(problems: &[Value], body: &str, req_text: &str) -> Vec<Value> {
    if problems.is_empty() {
        return problems.to_vec();
    }
    let lines = problems
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                "（{}）[{}] {}｜判词：{}",
                i + 1,
                d.get("src").and_then(|v| v.as_str()).unwrap_or(""),
                d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
                d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let base_q = format!(
        "{}下面是一章正文没通过验收的问题清单。给每一条问题列 2–3 个候选修改口径：\
每条口径说清“改哪里、改成什么口径”，一句话，供作者点选；作者也可以不选、自己写。\
不要解释、不要判对错。\n\
只输出 JSON：{{\"口径\":[[\"…\",\"…\"],[\"…\"]]}}；\
组的个数与问题条数一致、按顺序排。\n\n\
== 问题清单 ==\n{}\n\n== 当前正文（节选）==\n{}\n",
        // QCK-285 REQ-005：修订候选口径必须按本书写作要求给（本函数无书名，调用点传要求原文）。
        novel_requirements_block_text(req_text),
        lines,
        tchars(body, 3000)
    );
    let mut out = problems.to_vec();
    // 调用方可能已带候选口径（例如上一轮残留）：先清洗，免得空串/占位项混进弹窗
    for o in out.iter_mut() {
        let Some(m) = o.as_object_mut() else { continue };
        if m.contains_key("opts") {
            let cleaned = clean_revise_opts(
                m.get("opts")
                    .and_then(|v| v.as_array())
                    .map(|a| a.as_slice()),
            );
            if cleaned.is_empty() {
                m.remove("opts");
            } else {
                m.insert("opts".to_string(), json!(cleaned));
            }
        }
    }
    let mut last_txt = String::new();
    for attempt in 0..2 {
        let short: Vec<String> = out
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                d.get("opts")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len())
                    .unwrap_or(0)
                    < 2
            })
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        if short.is_empty() {
            break;
        }
        let q = if attempt == 0 {
            base_q.clone()
        } else {
            format!(
                "{}\n\n【上一次不合格】第 {} 条问题的候选口径不足 2 个（或格式不对、组数和问题条数不齐）。\
请重新只输出 JSON {{\"口径\":[[\"…\",\"…\"],[\"…\"]]}}：组数必须等于问题条数（共 {} 组）、按顺序排、\
每组 2–3 个具体口径（说清改哪里、改成什么），不要解释、不要在 JSON 前后加说明。\n上一次输出：{}",
                base_q,
                short.join("、"),
                problems.len(),
                tchars(&last_txt, 700)
            )
        };
        let Ok(r) = chat_auto(&q, SYS_PROMPT, 2048, 0.2) else {
            continue;
        };
        let t = if r.think_only {
            String::new()
        } else {
            r.text.trim().to_string()
        };
        last_txt = t.clone();
        let Some(d) = n15_json_obj(&t) else {
            continue;
        };
        let Some(arr) = d.get("口径").and_then(|v| v.as_array()) else {
            continue;
        };
        for (i, o) in out.iter_mut().enumerate() {
            let picks =
                clean_revise_opts(arr.get(i).and_then(|v| v.as_array()).map(|a| a.as_slice()));
            if picks.is_empty() {
                continue;
            }
            let old: Vec<String> = o
                .get("opts")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let mut merged = old;
            for p in picks {
                if merged.iter().any(|x| x == &p) {
                    continue;
                }
                merged.push(p);
                if merged.len() >= 3 {
                    break;
                }
            }
            if let Some(m) = o.as_object_mut() {
                m.insert("opts".to_string(), json!(merged));
            }
        }
    }
    for o in out.iter_mut() {
        let have: Vec<String> = o
            .get("opts")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if have.len() >= 2 {
            continue;
        }
        let mut merged = have;
        for fb in REVISE_FALLBACK_OPTS {
            if merged.iter().any(|x| x == fb) {
                continue;
            }
            merged.push(fb.to_string());
            if merged.len() >= 2 {
                break;
            }
        }
        if let Some(m) = o.as_object_mut() {
            m.insert("opts".to_string(), json!(merged));
        }
    }
    out
}

/// 把作者逐条的所选口径/自写说明拼成整章重写的修改要求。
pub fn novel_revise_hint(problems: &[Value], answers: &[Value]) -> String {
    let mut body = String::new();
    for (i, d) in problems.iter().enumerate() {
        let a = answers.get(i);
        let pick = a
            .and_then(|v| v.get("pick"))
            .and_then(|n| n.as_i64())
            .unwrap_or(-1);
        let custom = a
            .and_then(|v| v.get("text"))
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let opts = d
            .get("opts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let chosen = if pick >= 0 {
            opts.get(pick as usize)
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let how = if !custom.is_empty() {
            custom
        } else if !chosen.is_empty() {
            chosen
        } else {
            "按最优方式解决这一条（优先与人物状态、上下文和作者已确认口径一致，不引入新矛盾），并必须在正文里真的写出来".to_string()
        };
        body.push_str(&format!(
            "- [{}]{}：{}（判词：{}）\n  重写口径：{}\n",
            i + 1,
            d.get("src").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            how
        ));
    }
    format!(
        "\n\n== 上一版这些地方没通过验收，整章重写必须逐条改掉 ==\n{}\n\
每一条都要在正文里有对应的具体文字（谁做了什么、说了哪句话），不许只在结尾概括一句带过，\
也不许删掉已经写好的场面来换；作者没点到的地方保持原意。\n\
最后一句：上面列出的所有问题都要逐一解决；没有特别指定口径的，按最优、最稳妥且不破坏已写内容的方式解决，不要遗漏，不要引入新矛盾。\n",
        body
    )
}

/// 把正文校验问题清单和作者回答整理成可跨轮保留的记录（每一轮都追加进 author_blk）。
pub fn novel_revise_qa_records(problems: &[Value], answers: &[Value]) -> String {
    let mut lines = Vec::new();
    for (i, d) in problems.iter().enumerate() {
        let a = answers.get(i);
        let pick = a
            .and_then(|v| v.get("pick"))
            .and_then(|n| n.as_i64())
            .unwrap_or(-1);
        let custom = a
            .and_then(|v| v.get("text"))
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let opts = d
            .get("opts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let chosen = if !custom.is_empty() {
            custom
        } else if pick >= 0 {
            opts.get(pick as usize)
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let how = if chosen.is_empty() {
            "按最优方式解决这一条（不引入新矛盾）".to_string()
        } else {
            chosen
        };
        lines.push(format!(
            "{}. 问题：[{}] {}（判词：{}）\n   作者回答：{}",
            i + 1,
            d.get("src").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            how
        ));
    }
    lines.join("\n")
}

/// 重复类问题不进问答弹窗：生成"整章重写自动按最优解消除"的修改要求。空输入返回空串。
pub fn novel_repeat_fix_hint(repeat_why: &str) -> String {
    if repeat_why.trim().is_empty() {
        return String::new();
    }
    format!(
        "\n\n== 上一版存在重复内容，整章重写必须自动消除（不需要作者选择口径）==\n{}\n\
按最优方式逐条处理：删掉多余的一句/一段、合并重复叙述、换一种不重复的表达、调整或重写相关句子；\
保留必要信息与已写场面，不许把该交代的内容整块删没，不引入新矛盾；\
已按此改好的重复不得在下一版再重复报。\n",
        repeat_why
    )
}

/// 人物状态卡按「## 姓名」切块：返回 [(姓名, 块正文)]。
pub(super) fn state_blocks(txt: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for ln in txt.lines() {
        if let Some(rest) = ln.trim().strip_prefix("## ") {
            out.push((rest.trim().to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(ln);
            body.push('\n');
        }
    }
    out
}

pub(super) fn state_block_dead(body: &str) -> bool {
    body.contains("[已终结]")
        || body.contains("[不可逆]")
        || body.contains("已死亡")
        || body.contains("已死")
        || body.contains("身亡")
        || body.contains("阵亡")
}

pub(super) fn state_heading_has(txt: &str, nm: &str) -> bool {
    txt.lines()
        .map(|l| l.trim())
        .filter(|l| l.starts_with("## "))
        .any(|l| l.trim_start_matches("## ").contains(nm))
}

/// 程序检索：人物状态里每个人物是否被后续章节计划或续写蓝图提到（可能复活/回归的人要保守保留）。
pub(super) fn state_future_hits(name: &str, old_state: &str) -> HashMap<String, String> {
    let people = state_blocks(old_state);
    if people.is_empty() {
        return HashMap::new();
    }
    let have = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .max()
        .unwrap_or(0);
    let rows = novel_plan_rows(name);
    let bp = novel_blueprint_read(name);
    let mut out: HashMap<String, String> = HashMap::new();
    for (nm, _body) in people {
        let mut bits: Vec<String> = Vec::new();
        if bp.lines().any(|l| l.contains(&nm)) {
            bits.push("续写蓝图提到".to_string());
        }
        let mut plan_nos: Vec<i64> = Vec::new();
        for r in &rows {
            let no = r["no"].as_i64().unwrap_or(0);
            if no <= have || no == 0 {
                continue;
            }
            let line = r["line"].as_str().unwrap_or("");
            if line.contains(&nm) {
                plan_nos.push(no);
            }
        }
        if !plan_nos.is_empty() {
            let shown: Vec<String> = plan_nos
                .iter()
                .take(8)
                .map(|x| format!("第{}章", x))
                .collect();
            let more = if plan_nos.len() > shown.len() {
                format!(" 等共 {} 章计划", plan_nos.len())
            } else {
                String::new()
            };
            bits.push(format!("后续章节计划提到（{}{}）", shown.join("、"), more));
        }
        if !bits.is_empty() {
            out.insert(nm, bits.join("；"));
        }
    }
    out
}

pub(super) fn card_section_labels(card: &str) -> &'static [&'static str] {
    match card {
        "故事线" => &["主线", "已发生", "在跑的线索", "下一章接点"],
        "其他" => &["在跑的线索", "下一章接点", "物品与资源", "时间线", "其他"],
        _ => &[],
    }
}

pub(super) fn line_has_label(line: &str, label: &str) -> bool {
    let mut t = line.trim();
    while let Some(rest) = t.strip_prefix('#') {
        t = rest.trim_start();
    }
    if let Some(rest) = t.strip_prefix(label) {
        let rest = rest.trim_start();
        rest.starts_with('：') || rest.starts_with(':')
    } else {
        false
    }
}

pub(super) fn block_field_names(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| {
            let t = l.trim().strip_prefix("- ")?;
            let name = t.split(['：', ':']).next().unwrap_or("").trim();
            if name.is_empty() {
                None
            } else {
                Some(name.to_string())
            }
        })
        .collect()
}

/// 压缩后必须保持原卡片格式：首行 # 卡名；故事线/其他保留原有小节标题顺序；人物状态保持人块+字段列表。
pub(super) fn validate_compressed_card(
    card: &str,
    old: &str,
    new_txt: &str,
    future_hits: &HashMap<String, String>,
) -> Result<(), String> {
    let mut lines = new_txt.lines();
    let first = lines.next().unwrap_or("").trim();
    if first != format!("# {}", card) {
        return Err(format!("首行必须是「# {}」", card));
    }
    let labels = card_section_labels(card);
    if !labels.is_empty() {
        let mut last_pos: Option<usize> = None;
        let new_lines: Vec<&str> = new_txt.lines().collect();
        for &lab in labels {
            let in_old = old.lines().any(|l| line_has_label(l, lab));
            if !in_old {
                continue;
            }
            let pos = new_lines.iter().position(|l| line_has_label(l, lab));
            let Some(pos) = pos else {
                return Err(format!("缺少原来的小节标题「{}：」", lab));
            };
            if let Some(lp) = last_pos {
                if pos <= lp {
                    return Err(format!("小节标题「{}：」顺序变了", lab));
                }
            }
            last_pos = Some(pos);
        }
        return Ok(());
    }
    if card == "人物状态" {
        // 头部和第一个 ## 之间不能夹解释文字
        let mut seen_person = false;
        for l in new_txt.lines().skip(1) {
            let t = l.trim();
            if t.starts_with("## ") {
                seen_person = true;
                continue;
            }
            if !seen_person && !t.is_empty() {
                return Err("人物状态卡头部和第一个 ## 人物块之间不能写说明文字".to_string());
            }
            if seen_person && !t.is_empty() && !t.starts_with('-') {
                return Err("人物状态块里每一行必须保持「- 字段：值」格式".to_string());
            }
        }
        if !seen_person {
            return Err("人物状态卡没有「## 人物」块".to_string());
        }
        let old_blocks = state_blocks(old);
        let new_blocks = state_blocks(new_txt);
        for (nm, old_body) in &old_blocks {
            let alive = !state_block_dead(old_body);
            let must_keep = alive || future_hits.contains_key(nm);
            let nb = new_blocks
                .iter()
                .find(|(n, _)| n.contains(nm.as_str()) || nm.contains(n.as_str()));
            if must_keep && nb.is_none() {
                return Err(format!("丢了必须保留的人物块「{}」", nm));
            }
            if let Some((_, new_body)) = nb {
                let old_fields = block_field_names(old_body);
                let new_fields = block_field_names(new_body);
                let mut missing: Vec<String> = Vec::new();
                for f in old_fields {
                    let keep_field = must_keep && !new_fields.iter().any(|x| x == &f);
                    if keep_field {
                        missing.push(f);
                    }
                }
                if !missing.is_empty() {
                    return Err(format!(
                        "人物「{}」的字段格式少了：{}",
                        nm,
                        missing.join("、")
                    ));
                }
            }
        }
        return Ok(());
    }
    Ok(())
}

pub(super) fn other_protected_lines(txt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_sec = false;
    for ln in txt.lines() {
        let t = ln.trim();
        let is_head = [
            "在跑的线索：",
            "在跑的线索:",
            "下一章接点：",
            "下一章接点:",
            "物品与资源：",
            "物品与资源:",
            "时间线：",
            "时间线:",
        ]
        .iter()
        .any(|k| t.starts_with(k));
        if is_head {
            in_sec = true;
            continue;
        }
        if t.starts_with("其他：")
            || t.starts_with("其他:")
            || t.starts_with("主线：")
            || t.starts_with("主线:")
            || t.starts_with('#')
        {
            in_sec = false;
            continue;
        }
        if in_sec && !t.is_empty() {
            out.push(t.to_string());
        }
    }
    out
}

/// 手动压缩记忆卡：模型压缩到更短，但不允许截断/省略未回收线索和关键事实；改前留底。
pub fn novel_compress_memory(
    name: &str,
    cards: &[String],
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let d = _novel_dir(name);
    let allowed = ["前情摘要", "故事线", "其他", "人物状态"];
    let mut seen: HashSet<String> = HashSet::new();
    let mut targets: Vec<String> = cards
        .iter()
        .map(|x| x.trim().to_string())
        .filter(|x| allowed.iter().any(|a| *a == x.as_str()))
        .filter(|x| seen.insert(x.clone()))
        .collect();
    if targets.is_empty() {
        targets = allowed
            .iter()
            .filter(|c| d.join(format!("{}.md", c)).is_file())
            .map(|c| c.to_string())
            .collect();
    }
    if targets.is_empty() {
        return (false, "没有可压缩的记忆卡".to_string());
    }
    let mut notes: Vec<String> = Vec::new();
    let mut okn = 0usize;
    let mut failed: Vec<String> = Vec::new();
    if targets
        .iter()
        .any(|c| matches!(c.as_str(), "前情摘要" | "故事线" | "其他"))
    {
        let max_ch = novel_chapters(name)
            .iter()
            .filter_map(|p| novel_chapter_no(p))
            .max()
            .unwrap_or(0);
        if max_ch > 0 {
            progress("压缩记忆：正在按每5章整理/滚动剧情归档…", 0.03);
            let (_ac, amsg) = novel_archive_sync(name, max_ch, progress);
            if !amsg.is_empty() {
                notes.push(amsg);
            }
        }
    }
    for (i, card) in targets.iter().enumerate() {
        let p = d.join(format!("{}.md", card));
        if !p.is_file() {
            failed.push(format!("{}不存在", card));
            continue;
        }
        let old = _read(&p);
        if old.trim().is_empty() {
            continue;
        }
        progress(
            &format!("正在压缩「{}」…（{}/{}）", card, i + 1, targets.len()),
            0.05 + 0.9 * i as f64 / targets.len().max(1) as f64,
        );
        let old_show = old.trim();
        let future_hits = if card == "人物状态" {
            state_future_hits(name, old_show)
        } else {
            HashMap::new()
        };
        let state_extra = if card == "人物状态" {
            let hits_txt = if future_hits.is_empty() {
                "（程序没在后续章节计划和续写蓝图里检索到这些人物；但仍按下面规则判断）".to_string()
            } else {
                future_hits
                    .iter()
                    .map(|(nm, why)| format!("- {}：{}", nm, why))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                "\n\n【人物状态压缩特别规则（必须遵守）】\n1. 活着、状态未终结的人物：整块保留当前状态/位置/目标/关系/称呼/年龄/技能能力/物品/未回收伏笔，只删重复过时枝节，绝对不能删除人物块。\n2. 已死亡/退场（[已终结]/[不可逆]）人物：\n   - 若后续章节计划或续写蓝图里还会出现、可能复活/回归、或还有未回收伏笔涉及他：绝对不能删除、不能压太狠；保留死前完整状态，尤其技能/能力/物品/关系/称呼/年龄/位置/目标/未回收线索，只删重复。\n   - 只有后续章节计划和续写蓝图都完全不提他、也没有复活/回归/遗留影响线索时，才可压成一条「## 姓名 / - 状态：[已终结] 已死亡或已退场（第N章）」，或删除整块。\n3. 无论生死：人物已经获得的技能/能力/物品/关系/称呼不会因死亡消失；如果后续复活/回归必须继续有效，压缩时不得删掉这些。\n【程序检索：后续章节计划/续写蓝图仍提到的人物（这些必须保守保留，不得删除、不得压太狠）】\n{}\n",
                hits_txt
            )
        } else {
            String::new()
        };
        let other_extra = if card == "其他" {
            "\n\n【「其他」卡压缩硬规则】「在跑的线索」「下一章接点」「物品与资源」「时间线」四节必须原样保留，不得改写、删改、合并或压缩；只允许压缩「其他」里的杂项/叙述性内容。伏笔/线索/时间线/物品都不能压掉。"
        } else {
            ""
        };
        let prompt = format!(
            "下面是小说《{}》的「{}」记忆卡。请把它压缩：只删掉重复、过时、可合并的枝节和重复解释；\
必须完整保留所有未回收伏笔/约定/悬念、人物状态/关系/称呼/年龄、时间线/日期、物品与资源、关键事实和因果。\
不许编造、不许改事实、不许截断、不许用省略号省略内容。\
只输出压缩后的完整「{}」卡片全文，第一行写「# {}」，不要解释。{}{}{}\n\n{}",
            name,
            card,
            card,
            card,
            state_extra,
            other_extra,
            novel_requirements_ref_block(name),
            old_show
        );
        let r = match chat_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                failed.push(format!("{}：模型调用失败（{}）", card, e));
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            failed.push(format!(
                "{}：模型没返回内容（{}）",
                card,
                novel_blank_reason(&r)
            ));
            continue;
        }
        if r.finish == "length" {
            failed.push(format!("{}：模型输出被 token 上限截断，未保存", card));
            continue;
        }
        let raw_new = r.text.trim().to_string();
        let body_new = if let Some(pos) = raw_new.find('\n') {
            if raw_new[..pos].trim_start().starts_with('#') {
                raw_new[pos..].trim().to_string()
            } else {
                raw_new.clone()
            }
        } else if raw_new.starts_with('#') {
            String::new()
        } else {
            raw_new.clone()
        };
        let new_txt = format!("# {}\n\n{}", card, body_new);
        if let Err(why) = validate_compressed_card(card, old_show, &new_txt, &future_hits) {
            failed.push(format!("{}：压缩后格式不对（{}），未保存", card, why));
            continue;
        }
        // 未回收线索必须原样保留，防止压缩把悬念删丢
        let lost_open: Vec<String> = old
            .lines()
            .map(|l| l.trim())
            .filter(|l| l.contains("[未回收]"))
            .filter(|l| !new_txt.contains(l))
            .map(|l| l.to_string())
            .collect();
        if !lost_open.is_empty() {
            failed.push(format!(
                "{}：压缩后丢了未回收线索（{}），未保存",
                card,
                lost_open.len()
            ));
            continue;
        }
        if card == "其他" {
            let missing: Vec<String> = other_protected_lines(old_show)
                .into_iter()
                .filter(|l| !new_txt.contains(l.as_str()))
                .collect();
            if !missing.is_empty() {
                failed.push(format!(
                    "其他：压缩后改动了必须原样保留的线索/物品/时间线内容（{}），未保存",
                    missing
                        .iter()
                        .take(2)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                ));
                continue;
            }
        }
        if card == "人物状态" {
            let must_keep: Vec<String> = state_blocks(old_show)
                .into_iter()
                .filter(|(nm, body)| !state_block_dead(body) || future_hits.contains_key(nm))
                .map(|(nm, _)| nm)
                .collect();
            let missing: Vec<String> = must_keep
                .into_iter()
                .filter(|nm| !state_heading_has(&new_txt, nm))
                .collect();
            if !missing.is_empty() {
                failed.push(format!(
                    "人物状态：压缩后丢了必须保留的人物块（{}），未保存",
                    missing.join("、")
                ));
                continue;
            }
        }
        let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = std::fs::write(bak_dir.join(format!("{}.{}.md", card, ts)), old.as_bytes());
        match _write(&p, &format!("{}\n", new_txt)) {
            Ok(_) => {
                okn += 1;
                notes.push(format!(
                    "{}：{}→{} 字",
                    card,
                    old_show.chars().count(),
                    new_txt.trim().chars().count()
                ));
            }
            Err(e) => failed.push(format!("{}：写盘失败（{}）", card, e)),
        }
    }
    progress("压缩记忆完成", 1.0);
    let mut msg = if okn > 0 {
        format!("压缩记忆完成 {} 张（{}）", okn, notes.join("；"))
    } else {
        "压缩记忆：一张都没改".to_string()
    };
    if !failed.is_empty() {
        msg.push_str(&format!(
            "；{} 张没动（{}）",
            failed.len(),
            failed
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        ));
    }
    (okn > 0, msg)
}

#[cfg(test)]
mod revise_tests {
    use super::*;

    fn hard_item(text: &str, why: &str) -> Value {
        json!({"text": text, "why": why, "hard": true})
    }

    #[test]
    fn problems_hard_first_then_fact() {
        let hard = vec![
            hard_item("甲必须发生", "没写"),
            hard_item("乙必须发生", "写得不够"),
        ];
        let facts = vec![json!({"why": "人物甲的称呼写错", "quote": "剧情要点A"})];
        let p = novel_revise_problems(&hard, &facts);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0]["src"].as_str(), Some("硬缺口"));
        assert_eq!(p[1]["src"].as_str(), Some("硬缺口"));
        assert_eq!(p[2]["src"].as_str(), Some("事实矛盾"));
        assert_eq!(p[2]["text"].as_str(), Some("人物甲的称呼写错"));
        assert_eq!(p[2]["why"].as_str(), Some("正文：剧情要点A"));
    }

    #[test]
    fn problems_split_each_fact_item() {
        // 多处矛盾逐条成问：各有各的标题与判词，不再合并成一条「事实一致性复核」
        let facts = vec![
            json!({"why": "人物甲称呼写错", "quote": "剧情要点A"}),
            json!({"why": "物品件数对不上", "quote": "剧情要点B"}),
            json!({"why": "人物乙已终结又出场", "quote": ""}),
        ];
        let p = novel_revise_problems(&[], &facts);
        assert_eq!(p.len(), 3);
        assert!(p.iter().all(|x| x["src"].as_str() == Some("事实矛盾")
            && x["text"].as_str() != Some("事实一致性复核")));
        assert_eq!(p[0]["text"].as_str(), Some("人物甲称呼写错"));
        assert_eq!(p[1]["text"].as_str(), Some("物品件数对不上"));
        assert_eq!(p[2]["text"].as_str(), Some("人物乙已终结又出场"));
        assert_eq!(p[2]["why"].as_str(), Some("事实一致性复核"));
        assert_eq!(p[0]["why"].as_str(), Some("正文：剧情要点A"));
        assert_eq!(p[1]["why"].as_str(), Some("正文：剧情要点B"));
    }

    #[test]
    fn problems_only_hard_when_no_fact_conflict() {
        let hard = vec![hard_item("甲必须发生", "没写")];
        let p = novel_revise_problems(&hard, &[]);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0]["src"].as_str(), Some("硬缺口"));
    }

    #[test]
    fn problems_empty_when_only_soft_gaps() {
        // 软缺口不进清单：hard 为空且无事实矛盾 → 不触发问答循环
        let p = novel_revise_problems(&[], &[]);
        assert!(p.is_empty());
    }

    #[test]
    fn hint_carries_each_answer() {
        let problems = vec![
            json!({"src": "硬缺口", "text": "甲必须发生", "why": "没写", "opts": ["补写这一场", "换一种写法"]}),
            json!({"src": "事实矛盾", "text": "事实一致性复核", "why": "双胞胎叫错"}),
        ];
        let answers = vec![
            json!({"pick": 0}),
            json!({"pick": -1, "text": "以正文为准，改状态卡里的数量"}),
        ];
        let h = novel_revise_hint(&problems, &answers);
        assert!(h.contains("补写这一场"));
        assert!(h.contains("以正文为准，改状态卡里的数量"));
        assert!(h.contains("整章重写必须逐条改掉"));
    }

    #[test]
    fn qa_records_carry_answers_for_followup_rounds() {
        let problems = vec![
            json!({"src": "硬缺口", "text": "剧情要点A", "why": "没写", "opts": ["按计划补写", "换一种写法"]}),
            json!({"src": "事实矛盾", "text": "事实一致性复核", "why": "数量不一致"}),
        ];
        let answers = vec![
            json!({"pick": 0}),
            json!({"pick": -1, "text": "以正文为准"}),
        ];
        let rec = novel_revise_qa_records(&problems, &answers);
        assert!(rec.contains("按计划补写"));
        assert!(rec.contains("以正文为准"));
        assert!(rec.contains("剧情要点A"));
    }

    #[test]
    fn hint_falls_back_when_no_choice_made() {
        let problems = vec![json!({"src": "硬缺口", "text": "甲", "why": "没写"})];
        let h = novel_revise_hint(&problems, &[]);
        assert!(h.contains("按最优方式解决这一条"));
        assert!(h.contains("最后一句"));
    }

    #[test]
    fn options_without_service_fallback_opts() {
        // 离线（无模型服务）：两轮都拿不到候选口径 → 填兜底口径，每条至少 2 个可点选项
        let facts = vec![json!({"why": "人物甲的称呼写错", "quote": "剧情要点A"})];
        let problems = novel_revise_problems(&[hard_item("甲", "没写")], &facts);
        let out = novel_revise_options(&problems, "正文", "");
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["src"].as_str(), Some("硬缺口"));
        assert_eq!(out[1]["src"].as_str(), Some("事实矛盾"));
        for d in &out {
            let opts = d["opts"].as_array().cloned().unwrap_or_default();
            assert!(
                opts.len() >= 2,
                "问题「{}」没有 2 个以上候选口径",
                d["text"].as_str().unwrap_or("")
            );
            assert!(
                opts.iter()
                    .any(|x| x.as_str().unwrap_or("").contains("按最优解修复这一条"))
            );
            assert!(
                opts.iter()
                    .any(|x| x.as_str().unwrap_or("").contains("只改有问题的那几句"))
            );
        }
        // 兜底口径不改变问题本身：作者点了「按最优解修复这一条」仍由 hint 落成重写要求
        let answers = vec![json!({"pick": 0}), json!({"pick": 1})];
        let h = novel_revise_hint(&out, &answers);
        assert!(h.contains("按最优解修复这一条"));
        assert!(h.contains("只改有问题的那几句"));
    }

    #[test]
    fn options_keeps_model_picks_and_pads_short_groups() {
        // 清洗与补齐逻辑离线可测：直接喂构造好的模型输出不可行，这里验证合并分支不丢已有口径
        let problems = vec![
            json!({"src": "硬缺口", "text": "甲必须发生", "why": "没写", "opts": ["把剧情要点A补写成一场戏"]}),
            json!({"src": "事实矛盾", "text": "人物甲称呼写错", "why": "正文：剧情要点A", "opts": ["把称呼改回人物甲的姐姐",""]}),
        ];
        let out = novel_revise_options(&problems, "正文", "");
        assert_eq!(out.len(), 2);
        for d in &out {
            let opts: Vec<&str> = d["opts"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
                .unwrap_or_default();
            assert!(opts.len() >= 2, "{:?}", opts);
            assert!(opts.iter().all(|x| !x.trim().is_empty()), "{:?}", opts);
        }
        assert_eq!(out[0]["opts"][0].as_str(), Some("把剧情要点A补写成一场戏"));
        assert_eq!(out[1]["opts"][0].as_str(), Some("把称呼改回人物甲的姐姐"));
    }

    #[test]
    fn repeat_fix_hint_empty_for_blank() {
        assert_eq!(novel_repeat_fix_hint(""), "");
        assert_eq!(novel_repeat_fix_hint("   \n  "), "");
    }

    #[test]
    fn repeat_fix_hint_carries_best_fix_actions() {
        let h = novel_repeat_fix_hint("剧情要点A写了两遍；人物甲的台词重复");
        assert!(h.contains("剧情要点A写了两遍"));
        assert!(h.contains("不需要作者选择口径"));
        assert!(h.contains("删掉多余"));
        assert!(h.contains("合并重复叙述"));
        assert!(h.contains("换一种不重复的表达"));
        assert!(h.contains("调整或重写相关句子"));
        assert!(h.contains("不引入新矛盾"));
    }
}
