//! n06::blueprint_stage
//! QCK-241：续写蓝图「关键阶段」的机械切片与章级绑定覆盖率守卫。
//!
//! 口径：程序只做「按编号行切块 / 章号区间相交 / 覆盖率计算 / 原样拼接落盘文案」，
//! 谁属于哪个阶段、时间或事件锚点落在哪几章，一律交本地模型判定，不用关键词表判语义。
//! 老蓝图没有「判定」字段时默认按章号；蓝图阶段没写章号区间时保留
//! 「按内容顺序合理分配」的口子（不强制每条阶段必须带第A-B章）。
use super::*;

/// 阶段的定位方式（蓝图阶段行可选字段「判定：章号|时间|事件」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageAnchor {
    /// 用「第A-B章」章号区间机械定位。
    Chapter,
    /// 用时间/故事日定位：程序不硬切，交模型对照时间线判归属。
    Time,
    /// 用事件定位：程序不硬切，交模型判归属。
    Event,
}

/// 一条关键阶段（编号行＋其续行）的机械解析结果。
#[derive(Clone, Debug)]
pub struct BlueprintStage {
    /// 蓝图里的阶段序号（1 起，按出现顺序）。
    pub no: usize,
    /// 阶段原文（照抄，不压缩）。
    pub raw: String,
    /// 从阶段原文抠出的章号区间。
    pub ranges: Vec<(i64, i64)>,
    /// 判定方式（没写字段默认章号）。
    pub anchor: StageAnchor,
}

/// 一次阶段切片的完整结果。
#[derive(Clone, Debug, Default)]
pub struct BlueprintSlice {
    /// 注入用的文本块（空串＝切不出，调用方回退现状）。
    pub text: String,
    /// 章号区间机械命中的阶段序号。
    pub hard: Vec<usize>,
    /// 需要模型判归属的阶段序号（时间/事件锚点，或没写章号）。
    pub soft: Vec<usize>,
    /// 命中阶段是否连续覆盖请求区间。
    pub covered: bool,
    /// 没被命中的章号缺口。
    pub missing: Vec<(i64, i64)>,
    /// 切不出/覆盖不全的原因（供重试提示与警告）。
    pub reason: String,
    /// 蓝图里的阶段总数。
    pub stage_total: usize,
}

impl BlueprintSlice {
    /// 是否切出了可用的阶段原文。
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// 关键阶段段的起止行：从含「关键阶段」的标题行开始，遇到下一个顶层字段行结束。
fn stage_section_lines(bp: &str) -> Vec<String> {
    let stop_re = Regex::new(
        r"(?m)^\s*(?:#{1,6}\s*)?(?:[-*]\s*)?(?:时间跨度|结局走向|重要人物成长|建议总章数|说明|若是无限流|【)",
    )
    .unwrap();
    let mut out: Vec<String> = Vec::new();
    let mut in_sec = false;
    for raw in bp.lines() {
        let ln = raw.trim_start();
        if !in_sec {
            let head = ln.trim_start_matches(['#', '-', '*', ' ', '\t', '·']);
            if head.starts_with("关键阶段") {
                in_sec = true;
            }
            continue;
        }
        if stop_re.is_match(ln) {
            break;
        }
        out.push(raw.to_string());
    }
    out
}

/// 阶段原文里的章号区间：先抠「第A-B章」，剩下的位置再抠单章「第N章」。
fn stage_ranges(txt: &str) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = Vec::new();
    let span_re = Regex::new(r"第\s*(\d+)\s*[-~—–到至]\s*(\d+)\s*章").unwrap();
    let mut taken: Vec<(usize, usize)> = Vec::new();
    for c in span_re.captures_iter(txt) {
        let m = match c.get(0) {
            Some(m) => m,
            None => continue,
        };
        let a: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        let b: i64 = c.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if a > 0 && b >= a {
            out.push((a, b));
        }
        taken.push((m.start(), m.end()));
    }
    let one_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    for c in one_re.captures_iter(txt) {
        let m = match c.get(0) {
            Some(m) => m,
            None => continue,
        };
        if taken.iter().any(|(s, e)| m.start() < *e && *s < m.end()) {
            continue;
        }
        let a: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if a > 0 {
            out.push((a, a));
        }
    }
    out.sort_by_key(|x| (x.0, x.1));
    out
}

/// 阶段原文声明的判定方式；没有字段（老格式）默认按章号。
fn stage_anchor(txt: &str) -> StageAnchor {
    let re = Regex::new(r"(?:判定|匹配方式|锚点|定位)\s*[:：]\s*([^\s，。;；、）)])").unwrap();
    match re.captures(txt).and_then(|c| c.get(1)) {
        Some(m) => {
            let t = m.as_str();
            if t.contains('时') {
                StageAnchor::Time
            } else if t.contains('事') {
                StageAnchor::Event
            } else {
                StageAnchor::Chapter
            }
        }
        None => StageAnchor::Chapter,
    }
}

/// 机械解析蓝图「关键阶段」段的编号行（含其缩进续行）。
pub fn blueprint_stages(bp: &str) -> Vec<BlueprintStage> {
    let lines = stage_section_lines(bp);
    if lines.is_empty() {
        return Vec::new();
    }
    let head_re = Regex::new(r"^\s*(?:[-*]\s*)?(\d{1,3})\s*[\.、\)]\s*(.*)$").unwrap();
    let mut out: Vec<BlueprintStage> = Vec::new();
    let mut cur: Option<(usize, Vec<String>)> = None;
    for ln in &lines {
        if let Some(c) = head_re.captures(ln) {
            if let Some((no, acc)) = cur.take() {
                out.push(finish_stage(no, &acc));
            }
            let no: usize = c
                .get(1)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(out.len() + 1);
            cur = Some((no, vec![ln.trim_end().to_string()]));
            continue;
        }
        if ln.trim().is_empty() {
            if let Some((no, acc)) = cur.take() {
                out.push(finish_stage(no, &acc));
            }
            continue;
        }
        if let Some((_, acc)) = cur.as_mut() {
            acc.push(ln.trim_end().to_string());
        }
    }
    if let Some((no, acc)) = cur.take() {
        out.push(finish_stage(no, &acc));
    }
    out
}

fn finish_stage(no: usize, acc: &[String]) -> BlueprintStage {
    let raw = acc.join("\n").trim().to_string();
    let anchor = stage_anchor(&raw);
    let ranges = stage_ranges(&raw);
    BlueprintStage {
        no,
        raw,
        ranges,
        anchor,
    }
}

/// 蓝图的全局约束（时间跨度/结局走向）：逐字照抄这些行，不灌整篇蓝图。
pub fn blueprint_global_block(bp: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for raw in bp.lines() {
        let ln = raw.trim();
        if ln.is_empty() {
            continue;
        }
        let head = ln.trim_start_matches(['#', '-', '*', ' ', '\t', '·']);
        if head.starts_with("时间跨度") || head.starts_with("结局走向") {
            out.push(ln.to_string());
        }
    }
    out.join("\n")
}

/// 相关人物成长条目：只取「重要人物成长」段里字面出现在阶段原文中的那些条目。
/// 纯字符串包含判定（姓名是否被提到），不做语义推断；一条都没命中时不注入该节。
pub fn blueprint_growth_block(bp: &str, stage_text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_sec = false;
    for raw in bp.lines() {
        let ln = raw.trim();
        let head = ln.trim_start_matches(['#', '-', '*', ' ', '\t', '·']);
        if !in_sec {
            if head.starts_with("重要人物成长") {
                in_sec = true;
            }
            continue;
        }
        if head.starts_with("关键阶段")
            || head.starts_with("建议总章数")
            || head.starts_with("时间跨度")
            || head.starts_with("结局走向")
            || head.starts_with("说明")
        {
            break;
        }
        if ln.is_empty() {
            continue;
        }
        let name = head
            .split([':', '：'])
            .next()
            .unwrap_or("")
            .trim_end_matches(['（', '('])
            .trim()
            .to_string();
        if name.chars().count() >= 2 && stage_text.contains(name.as_str()) {
            out.push(ln.to_string());
        }
    }
    out.join("\n")
}

/// 按章号区间切片：命中阶段原样拼接（多阶段全带），未命中的按顺序判定口子保留。
pub fn blueprint_stage_slice_detail(bp: &str, from_ch: i64, to_ch: i64) -> BlueprintSlice {
    let mut sl = BlueprintSlice::default();
    if bp.trim().is_empty() || to_ch < from_ch || from_ch <= 0 {
        sl.reason = "没有续写蓝图或本批章号区间无效".to_string();
        return sl;
    }
    let stages = blueprint_stages(bp);
    sl.stage_total = stages.len();
    if stages.is_empty() {
        sl.reason = "蓝图里没有可切片的「关键阶段」编号行".to_string();
        return sl;
    }
    let mut hits: Vec<&BlueprintStage> = Vec::new();
    let mut judges: Vec<&BlueprintStage> = Vec::new();
    let mut cover: Vec<(i64, i64)> = Vec::new();
    for st in &stages {
        let inter: Vec<(i64, i64)> = st
            .ranges
            .iter()
            .copied()
            .filter(|(a, b)| *a <= to_ch && *b >= from_ch)
            .map(|(a, b)| (a.max(from_ch), b.min(to_ch)))
            .collect();
        match st.anchor {
            StageAnchor::Chapter if !inter.is_empty() => {
                sl.hard.push(st.no);
                cover.extend(inter);
                hits.push(st);
            }
            // 标了章号区间却没跟本批相交：确定不属于本批，不注入（防发散）。
            StageAnchor::Chapter if !st.ranges.is_empty() => {}
            _ => {
                sl.soft.push(st.no);
                judges.push(st);
            }
        }
    }
    cover.sort_by_key(|x| (x.0, x.1));
    let mut cur = from_ch;
    for (a, b) in &cover {
        if *a > cur {
            break;
        }
        cur = cur.max(b.saturating_add(1));
    }
    let mut missing: Vec<(i64, i64)> = Vec::new();
    if cur <= to_ch && !cover.is_empty() {
        missing.push((cur, to_ch));
    }
    if cover.is_empty() {
        missing.push((from_ch, to_ch));
    }
    sl.missing = missing;
    sl.covered = sl.missing.is_empty();
    if hits.is_empty() && judges.is_empty() {
        sl.reason = format!("第{}-{}章没有命中任何蓝图阶段", from_ch, to_ch);
        return sl;
    }
    let hard_txt: Vec<String> = hits
        .iter()
        .map(|s| format!("{}. {}", s.no, s.raw.replace('\n', "\n   ")))
        .collect();
    let soft_txt: Vec<String> = judges
        .iter()
        .map(|s| {
            let tag = match s.anchor {
                StageAnchor::Time => "按时间锚点",
                StageAnchor::Event => "按事件锚点",
                StageAnchor::Chapter => "没写章号区间",
            };
            format!("{}. {}〔{}〕", s.no, s.raw.replace('\n', "\n   "), tag)
        })
        .collect();
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!(
        "【续写蓝图·第{}-{}章命中的关键阶段（作者已确认的硬约束，原文照抄执行，不得压缩成概括、不得改写走向）】\n{}",
        from_ch,
        to_ch,
        if hard_txt.is_empty() {
            "（本批没有按章号命中的阶段）".to_string()
        } else {
            hard_txt.join("\n")
        }
    ));
    if !soft_txt.is_empty() {
        parts.push(format!(
            "【需要按顺序判断归属的阶段】（这些阶段按时间/事件锚点定位，或蓝图没写章号区间：由你对照已排计划与时间线判断是否落在第{}-{}章；落在本批的必须逐条落实，属于后面章节的不得提前写掉）\n{}",
            from_ch,
            to_ch,
            soft_txt.join("\n")
        ));
    }
    if !sl.covered {
        let gap = sl
            .missing
            .iter()
            .map(|(a, b)| format!("第{}-{}章", a, b))
            .collect::<Vec<_>>()
            .join("、");
        parts.push(format!(
            "【分配口径】上面的阶段没有逐章覆盖{}：按蓝图阶段的**内容顺序**把这几章合理分配过去（不要求每条阶段都标第A-B章），不得凭空跳过阶段，也不得把后面阶段的结果提前。",
            gap
        ));
    }
    let g = blueprint_global_block(bp);
    if !g.trim().is_empty() {
        parts.push(format!("【蓝图全局约束（照抄执行）】\n{}", g));
    }
    let gr = blueprint_growth_block(bp, &hard_txt.concat());
    if !gr.trim().is_empty() {
        parts.push(format!("【本节相关的重要人物成长（照抄执行）】\n{}", gr));
    }
    sl.text = parts.join("\n\n");
    if sl.hard.is_empty() {
        sl.reason = format!(
            "蓝图第1-{}条关键阶段都没写出可与第{}-{}章相交的章号区间",
            sl.stage_total, from_ch, to_ch
        );
    } else if !sl.covered {
        sl.reason = format!(
            "命中阶段只覆盖到第{}章之前，第{}-{}章没有章号锚点",
            sl.missing.first().map(|(a, _)| a - 1).unwrap_or(from_ch),
            sl.missing.first().map(|(a, _)| *a).unwrap_or(from_ch),
            to_ch
        );
    }
    sl
}

/// 切片注入文本（空串＝切不出，调用方按现状回退）。
pub fn blueprint_stage_slice(bp: &str, from_ch: i64, to_ch: i64) -> String {
    blueprint_stage_slice_detail(bp, from_ch, to_ch).text
}

/// 绑定覆盖率阈值：低于此值只警告并提示模型复核，不自动重写整批。
pub const BLUEPRINT_BIND_WARN: f64 = 0.35;

/// 纯函数守卫：蓝图阶段提到的人物（标准名或别名）在本批计划行里的覆盖率。
/// `people` 为「标准名 → 含自身的全部写法」；亲属称谓/通用称呼不计为独立人物。
/// 只产出警告文案，不改任何计划行。
pub fn blueprint_binding_warnings(
    stage_text: &str,
    plan_txt: &str,
    people: &[(String, Vec<String>)],
    threshold: f64,
) -> Vec<String> {
    let mut warn: Vec<String> = Vec::new();
    if stage_text.trim().is_empty() || plan_txt.trim().is_empty() {
        return warn;
    }
    let mut hit: Vec<String> = Vec::new();
    let mut miss: Vec<String> = Vec::new();
    for (name, forms) in people {
        if name.trim().is_empty() {
            continue;
        }
        let mut terms: Vec<String> = vec![name.clone()];
        terms.extend(forms.iter().cloned());
        let terms: Vec<String> = terms
            .into_iter()
            .map(|t| t.chars().filter(|c| !c.is_whitespace()).collect::<String>())
            .filter(|t| t.chars().count() >= 2)
            .filter(|t| !cast_mod::is_kin(t) && !cast_mod::is_generic(t))
            .collect();
        if terms.is_empty() {
            continue;
        }
        let in_stage = terms.iter().any(|t| stage_text.contains(t.as_str()));
        if !in_stage {
            continue;
        }
        hit.push(name.clone());
        let in_plan = terms.iter().any(|t| plan_txt.contains(t.as_str()));
        if !in_plan {
            miss.push(name.clone());
        }
    }
    if hit.is_empty() {
        return warn;
    }
    let ratio = (hit.len() - miss.len()) as f64 / hit.len() as f64;
    if ratio < threshold {
        warn.push(format!(
            "本批计划只落实了蓝图阶段人物的 {}/{}（{}）；请复核是否漏人、换人或漏掉阶段事件（亲属称谓与通用称呼不计入）",
            hit.len() - miss.len(),
            hit.len(),
            miss.join("、")
        ));
    }
    warn
}

/// 带磁盘数据的绑定守卫入口：人物表姓名＋别名 vs 蓝图阶段原文 vs 本批计划行。
pub fn blueprint_binding_guard(name: &str, stage_text: &str, lines: &[String]) -> Vec<String> {
    if stage_text.trim().is_empty() || lines.is_empty() {
        return Vec::new();
    }
    let (_, cast) = novel_cast_load(name);
    let cast = match cast {
        Some(c) => c,
        None => return Vec::new(),
    };
    let mut people: Vec<(String, Vec<String>)> = Vec::new();
    for p in cast_mod::people(&cast) {
        let nm = p
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if nm.is_empty() {
            continue;
        }
        let alts = cast_mod::aliases(p)
            .into_iter()
            .filter(|x| *x != nm)
            .collect();
        people.push((nm, alts));
    }
    blueprint_binding_warnings(stage_text, &lines.join("\n"), &people, BLUEPRINT_BIND_WARN)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BP: &str = "时间跨度：跨3年。\n结局走向：一家人收束在新起点。\n重要人物成长：\n- 小甲：3岁→12岁→主持家业\n- 小乙：一直随行\n关键阶段：\n1. 约半年后：县城｜小甲、小乙｜小甲受挫｜小甲站稳\n2. 第6-10章：山下｜小甲｜小甲遇到师父｜踏上修行线\n3. 第11-20章：京城｜小甲、小丙｜小丙登场｜两家和解\n建议总章数：20\n";

    #[test]
    fn 阶段切片按章号区间命中并原样输出() {
        let sl = blueprint_stage_slice_detail(BP, 6, 10);
        assert_eq!(sl.stage_total, 3);
        assert!(sl.hard.contains(&2));
        assert!(
            sl.text
                .contains("第6-10章：山下｜小甲｜小甲遇到师父｜踏上修行线")
        );
        assert!(
            !sl.text.contains("京城｜小甲、小丙"),
            "未命中的阶段不该灌进来"
        );
        assert!(
            sl.text.contains("结局走向：一家人收束在新起点。"),
            "全局约束要伴随注入"
        );
        assert!(
            sl.text.contains("小甲：3岁→12岁"),
            "相关人物成长条目随阶段注入"
        );
        assert!(
            !sl.text.contains("小乙：一直随行"),
            "阶段没提到的人物成长条目不注入"
        );
        assert!(sl.covered, "第2条已按章号连续覆盖本批");
        assert!(!sl.hard.contains(&3), "标了章号却不属本批的阶段不注入");
    }

    #[test]
    fn 无章号的阶段保留顺序分配口子() {
        let sl = blueprint_stage_slice_detail(BP, 1, 5);
        assert!(sl.soft.contains(&1));
        assert!(sl.text.contains("没写章号区间"));
        assert!(
            sl.text.contains("按蓝图阶段的**内容顺序**把这几章合理分配"),
            "切不出连续覆盖时必须回退按顺序分配，不强制第A-B章"
        );
        assert!(!sl.reason.is_empty());
    }

    #[test]
    fn 时间事件锚点只输出原文交模型判定() {
        let bp = "关键阶段：\n1. 判定：时间｜三年后：京城｜小甲｜小甲归来｜家业交棒\n2. 判定：事件｜大婚：县城｜小甲、小乙｜成婚｜两家合一\n";
        let sl = blueprint_stage_slice_detail(bp, 11, 20);
        assert!(sl.hard.is_empty());
        assert_eq!(sl.soft, vec![1, 2]);
        assert!(sl.text.contains("按时间锚点"));
        assert!(sl.text.contains("按事件锚点"));
        assert!(!sl.covered);
    }

    #[test]
    fn 一批跨多阶段时多块拼接不压缩() {
        let bp = "关键阶段：\n1. 第1-3章：地点A｜小甲｜事件A｜结果A\n2. 第3-6章：地点B｜小乙｜事件B｜结果B\n";
        let sl = blueprint_stage_slice_detail(bp, 2, 5);
        assert_eq!(sl.hard, vec![1, 2]);
        assert!(sl.covered);
        assert!(sl.missing.is_empty());
        assert!(sl.text.contains("事件A") && sl.text.contains("事件B"));
        assert!(
            sl.text.contains("地点B｜小乙｜事件B｜结果B"),
            "原样输出不压缩"
        );
    }

    #[test]
    fn 切不出阶段时返回空串并说明原因() {
        let sl = blueprint_stage_slice_detail("随便一段没有关键阶段的自由文本\n", 5, 10);
        assert!(sl.is_empty());
        assert!(sl.reason.contains("关键阶段"));
        assert!(blueprint_stage_slice("", 5, 10).is_empty());
    }

    #[test]
    fn 阶段续行归入同一条() {
        let bp = "关键阶段：\n1. 第4-6章：地点A｜小甲｜事件A｜结果A\n   补充：小甲在这里确认身世\n2. 第7-9章：地点B｜小乙｜事件B｜结果B\n";
        let stages = blueprint_stages(bp);
        assert_eq!(stages.len(), 2);
        assert!(stages[0].raw.contains("补充：小甲在这里确认身世"));
        let sl = blueprint_stage_slice_detail(bp, 5, 5);
        assert!(sl.text.contains("补充：小甲在这里确认身世"));
    }

    #[test]
    fn 绑定守卫只警告且不误杀亲属称谓() {
        let stage = "第6-10章：山下｜小甲｜小甲遇到师父｜踏上修行线";
        let people = vec![
            ("小甲".to_string(), vec!["小甲".to_string()]),
            ("妈妈".to_string(), vec!["妈妈".to_string()]),
            ("小乙".to_string(), vec!["小乙".to_string()]),
        ];
        let plan =
            "第6章 下山｜事件：1.小甲上路 2.小甲找到师父｜情绪：1.小甲：平静→紧张｜钩子：小甲回头";
        let w = blueprint_binding_warnings(stage, plan, &people, 0.35);
        assert!(w.is_empty(), "阶段只提到小甲，亲属称谓不计独立人物：{w:?}");
        let stage2 = "第6-10章：山下｜小甲、小乙、小丙｜同行｜汇合";
        let people2 = vec![
            ("小甲".to_string(), vec!["小甲".to_string()]),
            ("小乙".to_string(), vec!["小乙".to_string()]),
            ("小丙".to_string(), vec!["小丙".to_string()]),
        ];
        let w2 = blueprint_binding_warnings(stage2, plan, &people2, 0.35);
        assert_eq!(w2.len(), 1, "覆盖率 1/3 低于阈值只警告：{w2:?}");
        assert!(w2[0].contains("请复核"));
        assert!(!w2[0].contains("重写"), "守卫文案不得要求整批重写");
    }

    #[test]
    fn 绑定守卫别名命中不算漏人() {
        let stage = "第1-3章：小大、小二到场｜事件A";
        let people = vec![
            (
                "张三".to_string(),
                vec!["张三".to_string(), "小大".to_string()],
            ),
            (
                "李四".to_string(),
                vec!["李四".to_string(), "小二".to_string()],
            ),
        ];
        let plan =
            "第1章 开局｜事件：1.小大到场 2.小二跟上｜情绪：1.小大：平静→紧张｜钩子：小大回头";
        assert!(blueprint_binding_warnings(stage, plan, &people, 0.35).is_empty());
    }

    #[test]
    fn 绑定守卫不要求每条阶段带章号() {
        let bp = "关键阶段：\n1. 地点A｜小甲｜事件A｜结果A\n";
        let sl = blueprint_stage_slice_detail(bp, 1, 10);
        assert!(sl.soft.contains(&1));
        assert!(sl.hard.is_empty());
        assert!(sl.reason.contains("没写出可与第1-10章相交的章号区间"));
    }

    #[test]
    fn 三个入口都改用阶段切片注入() {
        let ext = include_str!("novel_extend_outline.rs");
        assert!(
            ext.contains("blueprint_stage_slice_detail("),
            "手动/自动续排没接阶段切片"
        );
        assert!(
            !ext.contains(
                "Some(_) => String::new(),\n        None => novel_blueprint_block(name),"
            ),
            "续排仍在有卷时清空蓝图"
        );
        let arc = include_str!("novel_archive_path.rs");
        assert!(
            arc.contains("blueprint_stage_slice_detail("),
            "首批计划没接阶段切片"
        );
        let vol = include_str!("../n05/volume.rs");
        assert!(
            vol.contains("blueprint_stage_slice_detail("),
            "细化本卷没接阶段切片"
        );
    }

    #[test]
    fn 事实优先级与绑定规则统一到提示词() {
        let ext = include_str!("novel_extend_outline.rs");
        assert!(
            ext.contains("＞ 续写蓝图命中阶段原文 ＞ 分卷说明"),
            "事实优先级链没插入阶段原文层"
        );
        let fb = include_str!("../../prompt_defaults/plan_from_blueprint.md");
        let dv = include_str!("../../prompt_defaults/detail_volume.md");
        let dvc = include_str!("../../prompt_defaults/detail_volume_confirmed.md");
        for t in [fb, dv, dvc] {
            assert!(t.contains("不许换人"), "缺章级绑定通用规则：{t:?}");
        }
        assert!(
            dv.contains("按故事时间推进人物年龄"),
            "QCK-240 年龄推进文案被摘掉"
        );
        assert!(
            dvc.contains("按故事时间推进人物年龄"),
            "QCK-240 年龄推进文案被摘掉"
        );
    }

    #[test]
    fn 蓝图模板补可选判定字段且不强制章号() {
        let arc = include_str!("novel_archive_path.rs");
        assert!(
            arc.matches("判定：章号|时间|事件").count() >= 3,
            "关键阶段模板三处至少各补一次可选判定字段"
        );
        assert!(arc.contains("不强制每条阶段都写第A-B章"));
    }

    #[test]
    fn 重试三次与逐行回退已接线() {
        let ext = include_str!("novel_extend_outline.rs");
        assert!(ext.contains("for attempt in 0..3"), "本批重试没放宽到三次");
        assert!(
            ext.contains("apply_audit_lines_checked("),
            "审计修正作废仍是整批静默保留"
        );
        let pv = include_str!("plan_volume.rs");
        assert!(pv.contains("for attempt in 0..3"), "分卷重生成没放宽到三次");
        assert!(
            pv.contains("blueprint_stage_slice_detail("),
            "分卷没带切片失败原因"
        );
    }
}
