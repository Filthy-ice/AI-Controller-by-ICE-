//! n06::plan_volume
//! 全书分卷固化：用户写了卷就沿用其章节范围，没有卷或卷没覆盖到总章数时让模型按剧情阶段补分成卷。
use super::*;

#[derive(Clone, Debug)]
pub struct PlanVol {
    pub start: u64,
    pub end: u64,
    pub content: String,
}

/// 用模型把作者的自由文本/按卷行整理成带起止章的分卷划分；只在文本包含“卷”时才调用。
pub fn normalize_author_volumes_by_model(
    text: &str,
    total: u64,
    floor_no: u64,
) -> Option<Vec<PlanVol>> {
    let text = text.trim();
    if text.is_empty() || total == 0 || floor_no >= total || !text.contains('卷') || cur_port() == 0
    {
        return None;
    }
    let start = floor_no + 1;
    let q = format!(
        "你是小说续写计划的分卷解析员。请从【续写蓝图】中解析并整理出分卷划分，只输出 JSON，第一个字符就得是 {{。\n\
规则：\n\
1. 蓝图已写明的分卷卷数、卷号、章号范围和每卷内容必须原样保留，不得增删改卷数或改范围；\n\
2. 蓝图写了关键阶段/每卷内容但没写分卷章号范围时，按蓝图阶段顺序和续写范围第{}到第{}章合理分配连续、不重叠、不断档的起止章，并完整覆盖第{}到第{}章；\n\
3. 蓝图没有明确分卷时，按关键阶段的自然分段整理为分卷并完整覆盖第{}到第{}章；\n\
4. 每卷内容保留蓝图的原意和要点，不要编造成别的剧情；\n\
5. 只输出 JSON：{{\"卷\":[{{\"起\":{}, \"止\":{}, \"内容\":\"\"}}]}}；不要解释，JSON 外不要有任何字。\n\n\
【续写蓝图】\n{}",
        start, total, start, total, start, total, start, total, text
    );
    let sys = "你是小说续写计划的分卷解析员。只输出分卷 JSON，不写解释、不写正文。";
    let mut last_err = String::new();
    for _ in 0..2 {
        let r = match chat_semantic_auto(&q, sys, MAX_OUT, 0.1) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("调用失败：{e}");
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        let t = r.text.trim();
        let Some(i) = t.find('{') else {
            last_err = "模型没按 JSON 返回".to_string();
            continue;
        };
        let Some(j) = t.rfind('}') else {
            last_err = "模型没按 JSON 返回".to_string();
            continue;
        };
        let Ok(d) = serde_json::from_str::<Value>(&t[i..=j]) else {
            last_err = "模型 JSON 解析失败".to_string();
            continue;
        };
        let items = d
            .get("卷")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut vs: Vec<PlanVol> = Vec::new();
        for it in items {
            if !it.is_object() {
                continue;
            }
            let a = it
                .get("起")
                .or_else(|| it.get("start"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let b = it
                .get("止")
                .or_else(|| it.get("end"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let content = it
                .get("内容")
                .or_else(|| it.get("content"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if a == 0 || b < a || b > total {
                continue;
            }
            vs.push(PlanVol {
                start: a,
                end: b,
                content,
            });
        }
        vs.sort_by_key(|v| (v.start, v.end));
        let mut cur = start;
        let mut ok = !vs.is_empty();
        for v in &vs {
            if v.end < start {
                continue;
            }
            if v.start != cur {
                ok = false;
                break;
            }
            cur = v.end.saturating_add(1);
        }
        if cur != total + 1 {
            ok = false;
        }
        if ok {
            return Some(vs.into_iter().filter(|v| v.end >= start).collect());
        }
        last_err = "分卷范围没有连续覆盖续写范围".to_string();
    }
    let _ = last_err;
    None
}

/// 蓝图没有显式「分卷」行时，按「关键阶段」里每条的章号范围直接拆成卷（纯代码，不调模型）。
/// 支持 第16-25章 / 第16～25章 / 第16到25章 / 第16—25章 等写法；只有范围连续覆盖续写区间时调用方才会采用。
pub fn parse_blueprint_stage_volumes(blueprint: &str, total: u64) -> Vec<PlanVol> {
    let lines: Vec<&str> = blueprint.lines().collect();
    let Some(mut i) = lines
        .iter()
        .position(|l| l.trim_start().starts_with("关键阶段"))
    else {
        return Vec::new();
    };
    i += 1;
    let mut blocks: Vec<Vec<String>> = Vec::new();
    while i < lines.len() {
        let t = lines[i].trim_start();
        if is_blueprint_section_after_stage(t) && !stage_text_overlaps(t, 0, u64::MAX) {
            break;
        }
        if t.is_empty() {
            i += 1;
            continue;
        }
        if blocks.is_empty() || is_stage_item_start(lines[i]) {
            blocks.push(vec![lines[i].trim().to_string()]);
        } else if let Some(last) = blocks.last_mut() {
            last.push(lines[i].trim().to_string());
        }
        i += 1;
    }
    let re = Regex::new(r"第\s*(\d+)\s*[~～—\-–到至]\s*(\d+)\s*章").unwrap();
    let mut out: Vec<PlanVol> = Vec::new();
    for b in blocks {
        let txt = b.join(" ");
        let Some(c) = re.captures(&txt) else { continue };
        let a: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let bb: u64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        if a == 0 || bb < a || (total > 0 && bb > total) {
            continue;
        }
        if out.iter().any(|v| v.start == a && v.end == bb) {
            continue;
        }
        out.push(PlanVol {
            start: a,
            end: bb,
            content: txt,
        });
    }
    out.sort_by_key(|v| (v.start, v.end));
    out
}

/// 解析作者规划里明确写出的分卷行（如「续写第一卷（第16-25章）：…」），连同每卷内容原样保留。
pub fn parse_author_volumes(text: &str, total: u64) -> Vec<PlanVol> {
    let re = Regex::new(
        r"第\s*[0-9一二两三四五六七八九十百]+\s*卷\s*[（(]?\s*第?\s*(\d+)\s*[-~—～到至]\s*(\d+)\s*章\s*[）)]?\s*[:：]?\s*(.*)$",
    )
    .unwrap();
    let mut out: Vec<PlanVol> = Vec::new();
    for line in text.lines() {
        let Some(c) = re.captures(line) else { continue };
        let a: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let b: u64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        if a == 0 || b < a || (total > 0 && b > total) {
            continue;
        }
        if out.iter().any(|v| v.start == a && v.end == b) {
            continue;
        }
        let content = c
            .get(3)
            .map(|m| m.as_str().trim())
            .unwrap_or("")
            .to_string();
        out.push(PlanVol {
            start: a,
            end: b,
            content,
        });
    }
    out.sort_by_key(|v| (v.start, v.end));
    out
}

pub fn parse_volume_lines(text: &str) -> Vec<PlanVol> {
    let re = Regex::new(r"第\s*(\d+)\s*[-~—到至]\s*(\d+)\s*章\s*[)）]?\s*[:：]?\s*(.*)$").unwrap();
    let mut out: Vec<PlanVol> = Vec::new();
    for raw in text.lines() {
        let ln = raw.trim().trim_start_matches(['-', '*', '·', '、', ' ']);
        let Some(c) = re.captures(ln) else { continue };
        let a: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let b: u64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let content = c.get(3).map(|m| m.as_str().trim()).unwrap_or("");
        if a > 0 && b >= a {
            out.push(PlanVol {
                start: a,
                end: b,
                content: content.trim().to_string(),
            });
        }
    }
    out.sort_by_key(|v| (v.start, v.end));
    out
}

/// 从 start 起连续被卷覆盖到的最大章号；有缺口就停在那里。
pub fn volumes_covered_end(vols: &[PlanVol], start: u64, total: u64) -> u64 {
    if vols.is_empty() || start == 0 || start > total {
        return start.saturating_sub(1);
    }
    let mut cur = start;
    while cur <= total {
        let hit = vols.iter().find(|v| v.start <= cur && cur <= v.end);
        match hit {
            Some(v) => cur = v.end.saturating_add(1),
            None => break,
        }
    }
    cur.saturating_sub(1)
}

/// 从蓝图/全书计划的关键阶段文本里提取明确的章号范围（如 第16～25章）。
pub fn parse_stage_ranges(text: &str, total: u64) -> Vec<(u64, u64)> {
    let re = Regex::new(r"第\s*(\d+)\s*[~～—\-–到至]\s*(\d+)\s*章").unwrap();
    let mut out: Vec<(u64, u64)> = Vec::new();
    for c in re.captures_iter(text) {
        let a: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let b: u64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        if a > 0 && b >= a && (total == 0 || b <= total) && !out.iter().any(|x| *x == (a, b)) {
            out.push((a, b));
        }
    }
    out.sort_by_key(|x| (x.0, x.1));
    out
}

fn stage_text_overlaps(text: &str, start: u64, end: u64) -> bool {
    let re = Regex::new(r"第\s*(\d+)\s*[~～—\-–到至]\s*(\d+)\s*章").unwrap();
    re.captures_iter(text).any(|c| {
        let a: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let b: u64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        a > 0 && b >= a && a <= end && b >= start
    })
}

fn is_blueprint_section_after_stage(t: &str) -> bool {
    [
        "建议总章数",
        "说明：",
        "说明:",
        "作者",
        "必须遵守",
        "结局",
        "时间跨度",
        "重要人物成长",
        "分卷",
        "【",
    ]
    .iter()
    .any(|k| t.starts_with(k))
}

fn is_stage_item_start(line: &str) -> bool {
    let t = line.trim_start();
    let mut chars = t.chars();
    if let Some(c) = chars.next() {
        if c.is_ascii_digit() || c == '第' || c == '-' || c == '*' || c == '·' {
            return true;
        }
    }
    false
}

/// 按当前卷章号范围，从续写蓝图里只取出全局约束和与本卷重叠的关键阶段分支。
/// 蓝图没有关键阶段或没有可识别章号时原样返回整份蓝图，避免丢信息。
pub fn blueprint_branch_text(blueprint: &str, start: u64, end: u64) -> String {
    let bp = blueprint.trim();
    if bp.is_empty() || start == 0 || end < start {
        return bp.to_string();
    }
    let lines: Vec<&str> = bp.lines().collect();
    let Some(stage_i) = lines
        .iter()
        .position(|l| l.trim_start().starts_with("关键阶段"))
    else {
        return bp.to_string();
    };
    let mut stage_end = lines.len();
    for (i, line) in lines.iter().enumerate().skip(stage_i + 1) {
        let t = line.trim_start();
        if is_blueprint_section_after_stage(t) && !stage_text_overlaps(t, 0, u64::MAX) {
            stage_end = i;
            break;
        }
    }
    let stage_lines: Vec<&str> = lines[stage_i..stage_end].to_vec();
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for line in &stage_lines {
        if blocks.is_empty() || is_stage_item_start(line) {
            blocks.push(vec![line.to_string()]);
        } else if let Some(last) = blocks.last_mut() {
            last.push(line.to_string());
        }
    }
    let mut picked: Vec<String> = Vec::new();
    for b in &blocks {
        let txt = b.join("\n");
        if stage_text_overlaps(&txt, start, end) {
            picked.push(txt);
        }
    }
    if picked.is_empty() {
        picked = blocks.iter().map(|b| b.join("\n")).collect();
    }
    if picked.is_empty() {
        return bp.to_string();
    }
    let keep_other = |line: &str| {
        if stage_text_overlaps(line, 0, u64::MAX) {
            stage_text_overlaps(line, start, end)
        } else {
            true
        }
    };
    let mut out: Vec<String> = Vec::new();
    for x in &lines[..stage_i] {
        if keep_other(x) {
            out.push((*x).to_string());
        }
    }
    out.push(format!(
        "关键阶段（仅注入与第 {}-{} 章重叠的本卷分支）：",
        start, end
    ));
    out.push(picked.join("\n"));
    for x in &lines[stage_end..] {
        if keep_other(x) {
            out.push((*x).to_string());
        }
    }
    out.join("\n").trim().to_string()
}

fn cn_num(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Ok(n) = s.parse::<u64>() {
        return Some(n);
    }
    let mut total = 0u64;
    let mut cur = 0u64;
    for ch in s.chars() {
        match ch {
            '一' => cur = 1,
            '二' | '两' => cur = 2,
            '三' => cur = 3,
            '四' => cur = 4,
            '五' => cur = 5,
            '六' => cur = 6,
            '七' => cur = 7,
            '八' => cur = 8,
            '九' => cur = 9,
            '十' => {
                if cur == 0 {
                    cur = 1;
                }
                total += cur * 10;
                cur = 0;
            }
            _ => return None,
        }
    }
    total += cur;
    if total == 0 { None } else { Some(total) }
}

/// 作者明确写的“共N卷/分成N卷/分N卷”等卷数指令。
pub fn parse_volume_count_hint(text: &str) -> Option<u64> {
    let re = Regex::new(
        r"(?:一共|总共|共|分成|拆成|分为|划分为|设为|写成|做成|规划为|分)\s*([0-9]{1,3}|[一二两三四五六七八九十]{1,3})\s*卷",
    )
    .ok()?;
    if let Some(c) = re.captures(text) {
        if let Some(n) = c.get(1).and_then(|m| cn_num(m.as_str())) {
            if (1..=100).contains(&n) {
                return Some(n);
            }
        }
    }
    let re2 =
        Regex::new(r"(?m)^\s*([一二两三四五六七八九十]{1,3})\s*卷(?:\s|$|[，。；;：:、])").ok()?;
    if let Some(n) = re2
        .captures(text)
        .and_then(|c| c.get(1).and_then(|m| cn_num(m.as_str())))
        .filter(|n| (1..=100).contains(n))
    {
        return Some(n);
    }
    let re3 = Regex::new(r"(?:^|([\s\S]))([一二两三四五六七八九十]{1,3})\s*卷").ok()?;
    for c in re3.captures_iter(text) {
        let prev = c.get(1).map(|m| m.as_str()).unwrap_or("");
        if matches!(
            prev,
            "第" | "上" | "下" | "前" | "后" | "每" | "本" | "该" | "同" | "这" | "那"
        ) {
            continue;
        }
        if let Some(n) = c.get(2).and_then(|m| cn_num(m.as_str())) {
            if (1..=100).contains(&n) {
                return Some(n);
            }
        }
    }
    None
}

fn planning_hint_text(_name: &str, blueprint: &str) -> String {
    // 分卷只从已经生成/确认的续写蓝图里解析或拆分；作者原始想法只作为生成蓝图的输入，不再直接拆成卷。
    blueprint.trim().to_string()
}

fn volume_breaks_stage(vols: &[PlanVol], ranges: &[(u64, u64)]) -> Option<String> {
    for v in vols {
        for (a, b) in ranges {
            let merges = (v.start < *a && *a <= v.end) || (v.start <= *b && *b < v.end);
            if merges {
                return Some(format!(
                    "第{}-{}章的卷跨越/合并了蓝图阶段第{}-{}章的范围",
                    v.start, v.end, a, b
                ));
            }
        }
    }
    None
}

pub fn plan_volumes_struct(name: &str) -> Vec<PlanVol> {
    novel_plan_volumes(name)
        .into_iter()
        .filter_map(|v| {
            Some(PlanVol {
                start: v["start"].as_u64()?,
                end: v["end"].as_u64()?,
                content: v["content"].as_str().unwrap_or("").to_string(),
            })
        })
        .collect()
}

fn volumes_block(vols: &[PlanVol]) -> String {
    let mut out = String::new();
    out.push_str("分卷：\n");
    for (i, v) in vols.iter().enumerate() {
        let content = if v.content.trim().is_empty() {
            "（待补）"
        } else {
            v.content.trim()
        };
        out.push_str(&format!(
            "第{}卷（第{}-{}章）：{}\n",
            i + 1,
            v.start,
            v.end,
            content
        ));
    }
    out
}

/// 把分卷写回全书计划正文（保持其他行，只替换/追加 分卷 段）。
pub fn apply_volumes_to_block(block: &str, vols: &[PlanVol]) -> String {
    let mut kept: Vec<String> = Vec::new();
    for line in block.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("分卷") {
            continue;
        }
        if parse_volume_lines(t).first().is_some() && t.contains('章') {
            continue;
        }
        kept.push(line.trim_end().to_string());
    }
    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&volumes_block(vols));
    out.trim_end().to_string()
}

fn ask_volumes(
    name: &str,
    total: u64,
    ending: &str,
    block_body: &str,
    blueprint: &str,
    existing: &[PlanVol],
    start: u64,
    end: u64,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> Result<Vec<PlanVol>, String> {
    if stop() {
        return Err("已取消".to_string());
    }
    let req = novel_requirements_block(name);
    let existing_txt = if existing.is_empty() {
        "（还没有分卷）".to_string()
    } else {
        existing
            .iter()
            .map(|v| format!("第{}-{}章：{}", v.start, v.end, v.content))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let hint = planning_hint_text(name, blueprint);
    let want_count = parse_volume_count_hint(&hint);
    let count_rule = match want_count {
        Some(n) => format!(
            "作者/蓝图明确指定全书共 {} 卷：必须严格只输出 {} 卷，不得多拆或合并成别的卷数；每卷章数按内容和剧情阶段合理分配（蓝图关键阶段可作为内容参考，但不要把每个阶段机械当成一卷）",
            n, n
        ),
        None => "卷数按剧情阶段/总章数和蓝图节奏合理拆分；蓝图关键阶段可作为内容参考，但不要把每个关键阶段机械拆成同数卷；作者明确写了分卷章节范围时必须沿用其范围".to_string(),
    };
    let plan_txt = first_n(block_body.trim(), 6000);
    let next_idx = existing.len() + 1;
    let base = format!(
        "你是《{}》的章节计划分卷规划员。请为全书第 {}～{} 章补出分卷规划，只输出分卷行，每行一条：\n第N卷（第A-B章）：本卷剧情阶段、关键事件、人物成长与结果（1～2 句）\n\n规则：\n1. 必须连续覆盖第 {} 到第 {} 章，不重叠、不断档、不超过总章数 {}；\n2. 每卷章数按剧情阶段/蓝图阶段合理拆分，不要机械按每卷 10 章；{}；\n3. 如果下面已有分卷，必须原样沿用已有分卷的章节范围，只补缺口，卷号从第 {} 卷开始；\n4. 用户已在续写蓝图/全书计划里写出的分卷阶段、结局走向、人物成长和禁止项必须遵守，不能改写、不能新增禁止的人物/关系/事件；\n5. 只输出分卷行，不要输出章节行、解释、正文、代码块。\n\n【全书总章数】{}\n【结局】{}\n【全书计划】\n{}\n{}\n【续写蓝图】\n{}\n【已有分卷（必须保留）】\n{}",
        name,
        start,
        end,
        start,
        end,
        total,
        count_rule,
        next_idx,
        total,
        ending,
        plan_txt,
        req.trim(),
        blueprint.trim(),
        existing_txt
    );
    progress(
        &format!("正在让模型规划分卷（第 {}～{} 章）…", start, end),
        0.04,
    );
    let mut last_err = String::new();
    let mut last_txt = String::new();
    for attempt in 0..2 {
        if stop() {
            return Err("已取消".to_string());
        }
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请严格输出连续覆盖第 {}～{} 章的分卷行；上一次输出片段：{}",
                base,
                last_err,
                start,
                end,
                first_n(&last_txt, 400)
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出分卷（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "分卷输出被截断（finish=length）".to_string();
            continue;
        }
        last_txt = r.text.trim().to_string();
        let parsed_all = parse_volume_lines(&last_txt);
        let parsed: Vec<PlanVol> = parsed_all
            .into_iter()
            .filter(|v| v.start >= start && v.end <= end)
            .collect();
        let covered = volumes_covered_end(&parsed, start, end);
        if covered < end || parsed.is_empty() {
            last_err = format!(
                "没有连续覆盖第 {}～{} 章（只覆盖到第 {} 章）",
                start, end, covered
            );
            continue;
        }
        if let Some(n) = want_count {
            let total_n = existing.len() as u64 + parsed.len() as u64;
            if total_n != n {
                last_err = format!(
                    "作者明确要求共 {} 卷，但这次输出后有 {} 卷；请严格按 {} 卷重排，不要多拆或少拆",
                    n, total_n, n
                );
                continue;
            }
        }
        return Ok(parsed);
    }
    Err(format!(
        "分卷规划失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用分卷".to_string()
        } else {
            last_err
        }
    ))
}

/// 校正全书计划正文里的分卷：有用户分卷且覆盖后续范围就沿用，缺尾/没有分卷时让模型拆卷。
/// floor_no：已写章节数（导入书>0）；返回 (新全书计划正文, 分卷列表)。
pub fn ensure_volumes_in_block(
    name: &str,
    total: u64,
    ending: &str,
    block_body: &str,
    blueprint: &str,
    floor_no: u64,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> Result<(String, Vec<PlanVol>), String> {
    if total == 0 {
        return Ok((block_body.to_string(), Vec::new()));
    }
    let hint = planning_hint_text(name, blueprint);
    let start = floor_no.saturating_add(1);
    let mut explicit = parse_author_volumes(&hint, total);
    if explicit.is_empty() {
        let staged = parse_blueprint_stage_volumes(&hint, total);
        if volumes_covered_end(&staged, start, total) >= total {
            explicit = staged;
        }
    }
    if floor_no < total
        && (explicit.is_empty() || volumes_covered_end(&explicit, start, total) < total)
    {
        if let Some(vs) = normalize_author_volumes_by_model(&hint, total, floor_no) {
            explicit = vs;
        }
    }
    if !explicit.is_empty() && floor_no < total {
        if volumes_covered_end(&explicit, start, total) >= total {
            let new_block = apply_volumes_to_block(block_body, &explicit);
            return Ok((new_block, explicit));
        }
    }
    let want_count = parse_volume_count_hint(&hint);
    let existing0 = parse_volume_lines(block_body);
    let count_bad = want_count
        .map(|n| existing0.len() as u64 != n)
        .unwrap_or(false);
    let existing = if count_bad { Vec::new() } else { existing0 };
    let check_from = if existing.is_empty() { 1 } else { floor_no + 1 };
    let covered = volumes_covered_end(&existing, check_from, total);
    if covered >= total && !count_bad {
        return Ok((block_body.to_string(), existing));
    }
    let missing_start = covered.saturating_add(1);
    let keep: Vec<PlanVol> = existing
        .into_iter()
        .filter(|v| v.end < missing_start)
        .collect();
    let ask_block = if count_bad {
        apply_volumes_to_block(block_body, &[])
    } else {
        block_body.to_string()
    };
    let add = ask_volumes(
        name,
        total,
        ending,
        &ask_block,
        blueprint,
        &keep,
        missing_start,
        total,
        progress,
        stop,
    )?;
    let mut all = keep;
    all.extend(add);
    let new_block = apply_volumes_to_block(block_body, &all);
    Ok((new_block, all))
}

/// 对已有书：确保 大纲.md 的【全书计划】有可用的分卷；有就沿用，没有就用模型补。
pub fn ensure_plan_volumes_for_book(
    name: &str,
    blueprint: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> Result<String, String> {
    let plan = novel_plan(name);
    let Some(total) = plan["total"].as_u64().filter(|t| *t > 0) else {
        return Ok("还没有总章数，暂不拆卷".to_string());
    };
    let floor_no = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p).map(|x| x as u64))
        .max()
        .unwrap_or(0);
    let ending = plan["ending"].as_str().unwrap_or("");
    let old_txt = novel_outline_read(name);
    let sec = _outline_cut(&old_txt, "全书计划");
    let body = if sec.is_empty() {
        format!("总章数：{}\n结局：{}", total, ending)
    } else {
        let first_nl = sec.find('\n').map(|i| i + 1).unwrap_or(sec.len());
        sec[first_nl..].trim().to_string()
    };
    let (new_body, vols) = ensure_volumes_in_block(
        name, total, ending, &body, blueprint, floor_no, progress, stop,
    )?;
    if new_body.trim() == body.trim() {
        return Ok(format!("沿用已有分卷：{} 卷", vols.len()));
    }
    let d = _novel_dir(name);
    let ts = stamp_short();
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let _ = _write(&bak_dir.join(format!("大纲.{}.md", ts)), &old_txt);
    novel_outline_set(name, Some(&new_body), None);
    act_log(
        "小说工坊",
        &format!(
            "《{}》全书计划分卷固化：{} 卷（沿用作者已有分卷范围，缺失部分由模型补齐）",
            name,
            vols.len()
        ),
    );
    Ok(format!("已固化分卷：{} 卷", vols.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_cover_existing_volume_ranges() {
        let t = "总章数：45\n结局：收束\n分卷：\n第一卷（第1-8章）：开局\n分卷：第二卷（第9-15章）：推进\n第三卷（第16-23章）：转折\n";
        let vs = parse_volume_lines(t);
        assert_eq!(vs.len(), 3);
        assert_eq!((vs[0].start, vs[0].end), (1, 8));
        assert_eq!((vs[1].start, vs[1].end), (9, 15));
        assert_eq!((vs[2].start, vs[2].end), (16, 23));
        assert_eq!(volumes_covered_end(&vs, 16, 30), 23);
        assert_eq!(volumes_covered_end(&vs, 1, 23), 23);
    }

    #[test]
    fn blueprint_stage_ranges_are_not_merged_by_volume() {
        let bp = "关键阶段：\n1. 第16～25章：A\n2. 第26～30章：B\n3. 第31～35章：C\n4. 第36～41章：D\n5. 第42～45章：E";
        let ranges = parse_stage_ranges(bp, 45);
        assert_eq!(
            ranges,
            vec![(16, 25), (26, 30), (31, 35), (36, 41), (42, 45)]
        );
        let good = vec![
            PlanVol {
                start: 1,
                end: 15,
                content: String::new(),
            },
            PlanVol {
                start: 16,
                end: 25,
                content: String::new(),
            },
            PlanVol {
                start: 26,
                end: 30,
                content: String::new(),
            },
            PlanVol {
                start: 31,
                end: 35,
                content: String::new(),
            },
            PlanVol {
                start: 36,
                end: 41,
                content: String::new(),
            },
            PlanVol {
                start: 42,
                end: 45,
                content: String::new(),
            },
        ];
        assert!(volume_breaks_stage(&good, &ranges).is_none());
        let bad = vec![
            PlanVol {
                start: 1,
                end: 15,
                content: String::new(),
            },
            PlanVol {
                start: 16,
                end: 25,
                content: String::new(),
            },
            PlanVol {
                start: 26,
                end: 30,
                content: String::new(),
            },
            PlanVol {
                start: 31,
                end: 35,
                content: String::new(),
            },
            PlanVol {
                start: 36,
                end: 45,
                content: String::new(),
            },
        ];
        assert!(volume_breaks_stage(&bad, &ranges).is_some());
    }

    #[test]
    fn parse_explicit_volume_count_from_blueprint_or_idea() {
        assert_eq!(parse_volume_count_hint("作者想法：这本书按三卷写"), Some(3));
        assert_eq!(
            parse_volume_count_hint("续写蓝图：\n三卷，分别写少年、成家、收尾"),
            Some(3)
        );
        assert_eq!(parse_volume_count_hint("全书共 5 卷"), Some(5));
        assert_eq!(
            parse_volume_count_hint("第一卷（第1-10章）：开局\n第二卷（第11-20章）：收尾"),
            None
        );
    }

    #[test]
    fn blueprint_branch_keeps_global_and_current_stage_only() {
        let bp = "时间跨度：3年\n结局走向：收束\n重要人物成长：\n- 甲：12岁→15岁\n关键阶段：\n1. 第1～10章：开局\n2. 第11～20章：推进\n3. 第21～30章：收尾\n建议总章数：30\n说明：保留约束";
        let b = blueprint_branch_text(bp, 11, 20);
        assert!(b.contains("时间跨度：3年"));
        assert!(b.contains("结局走向：收束"));
        assert!(b.contains("建议总章数：30"));
        assert!(b.contains("第11～20章"));
        assert!(!b.contains("第1～10章"));
        assert!(!b.contains("第21～30章"));
        let fallback = blueprint_branch_text("自由蓝图：没有阶段章号", 11, 20);
        assert_eq!(fallback, "自由蓝图：没有阶段章号");
    }

    #[test]
    fn blueprint_stage_ranges_split_into_volumes_without_model() {
        let bp = "续写蓝图\n关键阶段：\n1. 第16-25章/ 本卷内容A\n2. 第26-35章/ 本卷内容B\n3. 第36-41章/ 本卷内容C\n4. 第42-45章/ 本卷内容D\n建议总章数：45";
        let vs = parse_blueprint_stage_volumes(bp, 45);
        assert_eq!(vs.len(), 4);
        assert_eq!((vs[0].start, vs[0].end), (16, 25));
        assert_eq!((vs[3].start, vs[3].end), (42, 45));
        assert_eq!(volumes_covered_end(&vs, 16, 45), 45);
        let b = blueprint_branch_text(bp, 36, 41);
        assert!(b.contains("第36-41章"));
        assert!(!b.contains("第16-25章"));
    }

    #[test]
    fn parse_author_explicit_volumes_with_ranges_and_content() {
        let txt = "续写第一卷（第16-25章）：第一卷剧情要点A\n续写第二卷（第26-35章）：第二卷剧情要点B\n续写第三卷（第36-41章）：第三卷剧情要点C\n续写第四卷（第42-45章）：第四卷剧情要点D";
        let vs = parse_author_volumes(txt, 45);
        assert_eq!(vs.len(), 4);
        assert_eq!((vs[0].start, vs[0].end), (16, 25));
        assert!(vs[0].content.contains("剧情要点A"));
        assert_eq!((vs[3].start, vs[3].end), (42, 45));
        assert!(vs[3].content.contains("剧情要点D"));
        assert!(parse_author_volumes("普通说明，没有分卷", 45).is_empty());
    }

    #[test]
    fn apply_volumes_replaces_old_volume_lines_only() {
        let block = "总章数：30\n结局：收束\n分卷：\n第一卷（第1-8章）：旧\n备注：保留";
        let vols = vec![
            PlanVol {
                start: 1,
                end: 10,
                content: "新".into(),
            },
            PlanVol {
                start: 11,
                end: 30,
                content: "收尾".into(),
            },
        ];
        let out = apply_volumes_to_block(block, &vols);
        assert!(out.contains("总章数：30"));
        assert!(out.contains("结局：收束"));
        assert!(out.contains("备注：保留"));
        assert!(!out.contains("第1-8章"));
        assert!(out.contains("第1卷（第1-10章）：新"));
        assert!(out.contains("第2卷（第11-30章）：收尾"));
    }
}
