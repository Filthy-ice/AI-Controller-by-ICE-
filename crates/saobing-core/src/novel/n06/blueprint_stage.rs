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
    /// QCK-274：成长块按窗口裁剪后实际注入的条目数。
    pub growth_injected: usize,
    /// QCK-274：被裁剪/压缩过仍保留的成长条目数。
    pub growth_trimmed: usize,
    /// QCK-274：无章号锚点整条兜底的成长条目数。
    pub growth_fallback: usize,
    /// QCK-274：全部锚点段都在窗口后被整条丢弃的成长条目数。
    pub growth_dropped: usize,
}

impl BlueprintSlice {
    /// 是否切出了可用的阶段原文。
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// QCK-257：是否有按章号区间机械命中的阶段（全落 soft 桶＝无锚点，调用方须回退整篇蓝图）。
    pub fn has_hard(&self) -> bool {
        !self.hard.is_empty()
    }
}

/// 关键阶段段的起止行：从含「关键阶段」的标题行开始，遇到下一个顶层字段行结束。
pub(super) fn stage_section_lines(bp: &str) -> Vec<String> {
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
    let span_re = Regex::new(r"第\s*(\d+)\s*[-~～—–－―到至]\s*(\d+)\s*章").unwrap();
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

/// 编号阶段行的 head_re（`blueprint_stages` 与模型正则应用共用同一口径）。
pub(super) fn stage_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(?:[-*]\s*)?(\d{1,3})\s*[\.、\)]\s*(.*)$").unwrap())
}

/// 机械解析蓝图「关键阶段」段的编号行（含其缩进续行）。
pub fn blueprint_stages(bp: &str) -> Vec<BlueprintStage> {
    let lines = stage_section_lines(bp);
    if lines.is_empty() {
        return Vec::new();
    }
    let head_re = stage_head_re();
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

/// 纯函数合并：模型正则命中的阶段用模型区间覆盖内置抠取；没命中（或列表空）保留内置兜底。
pub(super) fn apply_model_ranges(
    stages: &mut [BlueprintStage],
    mapped: &[(usize, Vec<(i64, i64)>)],
) {
    for st in stages.iter_mut() {
        if let Some((_, r)) = mapped.iter().find(|(no, _)| *no == st.no) {
            if !r.is_empty() {
                st.ranges = r.clone();
            }
        }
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

/// 成长块窗口裁剪统计（QCK-274）：全部为条目级计数。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GrowthWindowStats {
    /// 最终进入输出的条目数（含无锚点兜底）。
    pub injected: usize,
    /// 被机械裁剪/压缩过但仍保留的条目数（已完成段压成状态参照、窗口后段被摘除或补了标注）。
    pub trimmed: usize,
    /// 完全没有章号锚点、整条原样兜底保留的条目数（injected 的子集）。
    pub fallback: usize,
    /// 所有锚点段都整体晚于窗口、无任何已完成段可参照，整条丢弃的条目数。
    pub dropped: usize,
}

/// 成长条目里的章号锚点（第N章／第A-B章）机械解析正则。
fn growth_anchor_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"第\s*(\d+)\s*(?:[-–~～—至到]\s*(\d+)\s*)?章").unwrap())
}

/// 单条成长条目的窗口裁剪：按锚点把条目切成「前导＋各锚点段」，纯机械区间比较，不做语义判断。
/// 段区间与窗口相交→原样保留；整体早于窗口→已完成，只保留最后一个已完成段并加状态参照标注；
/// 整体晚于窗口→丢弃该段；条目无任何锚点→整条兜底；全段晚于窗口且无已完成段→整条丢弃（返回 None）。
fn trim_growth_entry(
    ln: &str,
    from_ch: i64,
    to_ch: i64,
    st: &mut GrowthWindowStats,
) -> Option<String> {
    let re = growth_anchor_re();
    let mut anchors: Vec<(usize, i64, i64)> = Vec::new();
    for c in re.captures_iter(ln) {
        let m0 = match c.get(0) {
            Some(m) => m.start(),
            None => continue,
        };
        let lo: i64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let hi: i64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(lo);
        let (lo, hi) = if hi < lo { (hi, lo) } else { (lo, hi) };
        // 段起点向前吸收紧邻的「（」，避免状态参照标注插进括号中间
        let mut s = m0;
        while s > 0 {
            let prev = ln[..s].chars().next_back().unwrap_or(' ');
            if prev == '（' || prev == '(' {
                s -= prev.len_utf8();
            } else {
                break;
            }
        }
        anchors.push((s, lo, hi));
    }
    if anchors.is_empty() {
        st.injected += 1;
        st.fallback += 1;
        return Some(ln.to_string());
    }
    let mut segs: Vec<(String, i64, i64)> = Vec::new();
    for (i, (s, lo, hi)) in anchors.iter().enumerate() {
        let e = anchors.get(i + 1).map(|a| a.0).unwrap_or(ln.len());
        segs.push((ln[*s..e].to_string(), *lo, *hi));
    }
    let last_done = segs.iter().rposition(|(_, _, hi)| *hi < from_ch);
    let mut parts_out: Vec<String> = Vec::new();
    parts_out.push(ln[..anchors[0].0].to_string());
    let mut changed = false;
    let mut kept_any = false;
    for (i, (txt, lo, hi)) in segs.iter().enumerate() {
        if *hi < from_ch {
            changed = true;
            if Some(i) == last_done {
                parts_out.push(format!("（已完成事实·状态参照，不得重演）{}", txt));
                kept_any = true;
            }
        } else if *lo > to_ch {
            changed = true;
        } else {
            parts_out.push(txt.clone());
            kept_any = true;
        }
    }
    if !kept_any {
        st.dropped += 1;
        return None;
    }
    st.injected += 1;
    if changed {
        st.trimmed += 1;
    }
    Some(parts_out.concat())
}

/// 相关人物成长条目（带本批章号窗口）：人名命中过滤与旧入口完全一致；
/// 命中条目再按锚点做机械裁剪——窗口外已完成事件只留状态参照，不再整条注入（QCK-274）。
pub fn blueprint_growth_block_window(
    bp: &str,
    stage_text: &str,
    from_ch: i64,
    to_ch: i64,
) -> (String, GrowthWindowStats) {
    let mut st = GrowthWindowStats::default();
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
            if let Some(entry) = trim_growth_entry(ln, from_ch, to_ch, &mut st) {
                out.push(entry);
            }
        }
    }
    (out.join("\n"), st)
}

/// 相关人物成长条目：无窗口兼容入口（等价全区间，只按人名 contains 过滤，整条原样保留）。
pub fn blueprint_growth_block(bp: &str, stage_text: &str) -> String {
    blueprint_growth_block_window(bp, stage_text, i64::MIN, i64::MAX).0
}

/// QCK-274：成长块窗口裁剪统计取证日志（统计全零不记）。
pub fn blueprint_growth_stats_log(name: &str, sl: &BlueprintSlice, from_ch: i64, to_ch: i64) {
    if sl.growth_injected == 0
        && sl.growth_trimmed == 0
        && sl.growth_fallback == 0
        && sl.growth_dropped == 0
    {
        return;
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》第{}-{}章 成长块注入{}条（裁剪{}／无锚点兜底{}／窗口外丢弃{}）",
            name,
            from_ch,
            to_ch,
            sl.growth_injected,
            sl.growth_trimmed,
            sl.growth_fallback,
            sl.growth_dropped
        ),
    );
}

/// 按章号区间切片：命中阶段原样拼接（多阶段全带），未命中的按顺序判定口子保留。
/// 老入口：不带书名，只用内置正则（模型正则缓存按书目录寻址，无 name 即无缓存）。
pub fn blueprint_stage_slice_detail(bp: &str, from_ch: i64, to_ch: i64) -> BlueprintSlice {
    blueprint_stage_slice_detail_named("", bp, from_ch, to_ch)
}

/// QCK-257：阶段全无章号锚点时的固定措辞（写入 `BlueprintSlice::reason`，调用方据此回退整篇蓝图）。
pub const BLUEPRINT_NO_ANCHOR_NOTE: &str =
    "蓝图阶段没有可用章号锚点（内置与模型正则都没抠出区间），本批按整篇蓝图执行";

/// QCK-263：hard 块映射表后注入的跨阶段复述硬规则固定文案（测试按字面断言）。
pub const BLUEPRINT_STAGE_RANGE_RULE: &str = "【阶段区间硬规则】每个阶段的事件只许落在该阶段自己的章号区间内；同批含多个阶段时，后面阶段的章节不得复述、重演或再次发生前面阶段已完成的事件；批末章只收束本批最后一个阶段，不得把前阶段事件再写一遍。";

/// QCK-271：窗口外已完成事件不得重演的全书事实参照规则（测试按字面断言）。
pub const BLUEPRINT_WINDOW_DONE_RULE: &str = "【全书事实参照规则】人物成长、蓝图全局约束、结局走向、作者必须遵守、大纲结局都是全书事实参照，不是本批任务清单：凡标注了章号区间或阶段的事件只属于那个区间；本批章号窗口之外的事件一律视为已在前面批次完成，不得重演、不得再次发生（例如已生产不得再怀孕、已结婚不得再初婚、已确认不得再初次确认）；本批只推进窗口内命中阶段的事件，窗口外事实只作状态参照。";

/// QCK-257 带名入口：有缓存的模型正则时，每条阶段的区间优先按模型正则抠；
/// 模型正则对某条没命中 → 回退内置 stage_ranges；两者都空 → 落 soft（口径不变）。
pub fn blueprint_stage_slice_detail_named(
    name: &str,
    bp: &str,
    from_ch: i64,
    to_ch: i64,
) -> BlueprintSlice {
    let mut sl = BlueprintSlice::default();
    if bp.trim().is_empty() || to_ch < from_ch || from_ch <= 0 {
        sl.reason = "没有续写蓝图或本批章号区间无效".to_string();
        return sl;
    }
    let mut stages = blueprint_stages(bp);
    sl.stage_total = stages.len();
    if stages.is_empty() {
        sl.reason = "蓝图里没有可切片的「关键阶段」编号行".to_string();
        return sl;
    }
    if let Some(rx) = cached_blueprint_regex(name, bp) {
        apply_model_ranges(&mut stages, &stage_ranges_by_model(bp, &rx));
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
    // QCK-263：hard 抬头内、阶段原文列表之前注入「阶段→章号」映射表＋区间硬规则（纯机械数字拼接）。
    let fmt_spans = |spans: &[(i64, i64)]| -> String {
        if spans.len() == 1 {
            format!("第{}-{}章", spans[0].0, spans[0].1)
        } else {
            let a = spans.iter().map(|x| x.0).min().unwrap_or(from_ch);
            let b = spans.iter().map(|x| x.1).max().unwrap_or(to_ch);
            let mut one = format!("第{}-{}章", a, b);
            if spans.len() > 1 {
                one.push('（');
                one.push_str(
                    &spans
                        .iter()
                        .map(|(x, y)| format!("第{}-{}章", x, y))
                        .collect::<Vec<_>>()
                        .join("、"),
                );
                one.push('）');
            }
            one
        }
    };
    let mut map_lines: Vec<String> = Vec::new();
    for st in &hits {
        let inter: Vec<(i64, i64)> = st
            .ranges
            .iter()
            .copied()
            .filter(|(a, b)| *a <= to_ch && *b >= from_ch)
            .map(|(a, b)| (a.max(from_ch), b.min(to_ch)))
            .collect();
        map_lines.push(format!(
            "阶段{}→{}（本批内{}）",
            st.no,
            fmt_spans(&st.ranges),
            fmt_spans(&inter)
        ));
    }
    let mut hard_head = format!(
        "【续写蓝图·第{}-{}章命中的关键阶段（作者已确认的硬约束，原文照抄执行，不得压缩成概括、不得改写走向）】",
        from_ch, to_ch
    );
    if !map_lines.is_empty() {
        hard_head.push_str(&format!(
            "\n【阶段章号映射】\n{}\n{}",
            map_lines.join("\n"),
            BLUEPRINT_STAGE_RANGE_RULE
        ));
    }
    hard_head.push_str(&format!(
        "\n{}",
        if hard_txt.is_empty() {
            "（本批没有按章号命中的阶段）".to_string()
        } else {
            hard_txt.join("\n")
        }
    ));
    parts.push(hard_head);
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
        parts.push(format!(
            "【蓝图全局约束（时间跨度照抄执行；结局走向是全书结局参照，不是本批任务，窗口外不得重演）】\n{}",
            g
        ));
    }
    let (gr, gs) = blueprint_growth_block_window(bp, &hard_txt.concat(), from_ch, to_ch);
    sl.growth_injected = gs.injected;
    sl.growth_trimmed = gs.trimmed;
    sl.growth_fallback = gs.fallback;
    sl.growth_dropped = gs.dropped;
    if !gr.trim().is_empty() {
        parts.push(format!(
            "【本节相关人物成长（全书事实·只作状态参照，不是本批任务清单）】\n{}\n{}",
            gr, BLUEPRINT_WINDOW_DONE_RULE
        ));
    }
    // QCK-271：成长块为空时兜底注入一次（机械 contains，不做语义判断）。
    if !parts.iter().any(|p| p.contains(BLUEPRINT_WINDOW_DONE_RULE)) {
        parts.push(BLUEPRINT_WINDOW_DONE_RULE.to_string());
    }
    sl.text = parts.join("\n\n");
    if sl.hard.is_empty() {
        sl.reason = format!(
            "蓝图第1-{}条关键阶段都没写出可与第{}-{}章相交的章号区间；{}",
            sl.stage_total, from_ch, to_ch, BLUEPRINT_NO_ANCHOR_NOTE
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
    fn 内置正则补全角分隔符后各写法都认() {
        let bp = "关键阶段：\n1. 地点A｜人物甲｜事件A｜结果A｜第16～25章\n2. 地点B｜人物乙｜事件B｜结果B｜第26－30章\n3. 地点C｜人物丙｜事件C｜结果C｜第31—35章\n4. 地点D｜人物丁｜事件D｜结果D｜第36–40章\n5. 地点E｜人物戊｜事件E｜结果E｜第41到45章\n6. 地点F｜人物己｜事件F｜结果F｜第46至50章\n7. 地点G｜人物庚｜事件G｜结果G｜第51~55章\n8. 地点H｜人物辛｜事件H｜结果H｜第56-60章\n9. 地点I｜人物壬｜事件I｜结果I｜第61―65章\n";
        let stages = blueprint_stages(bp);
        assert_eq!(stages.len(), 9);
        let want: Vec<(i64, i64)> = vec![
            (16, 25),
            (26, 30),
            (31, 35),
            (36, 40),
            (41, 45),
            (46, 50),
            (51, 55),
            (56, 60),
            (61, 65),
        ];
        for (i, st) in stages.iter().enumerate() {
            assert_eq!(st.ranges, vec![want[i]], "第{}条分隔符抠不出区间", i + 1);
        }
        // 全角～写法不再整批落 soft：切片能按章号硬命中
        let sl = blueprint_stage_slice_detail(bp, 17, 20);
        assert!(sl.hard.contains(&1));
        assert!(!sl.soft.contains(&1));
    }

    #[test]
    fn 无名入口只用内置正则不读缓存() {
        // name 为空：cached_blueprint_regex 一律 None，行为与老签名一致（不碰盘、不调模型）
        let sl = blueprint_stage_slice_detail_named("", BP, 6, 10);
        assert!(sl.hard.contains(&2));
        let sl2 = blueprint_stage_slice_detail(BP, 6, 10);
        assert_eq!(sl.text, sl2.text);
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
            ext.contains("blueprint_stage_slice_detail_named("),
            "手动/自动续排没接阶段切片"
        );
        assert!(
            ext.contains("ensure_blueprint_regex("),
            "手动/自动续排没接模型正则"
        );
        assert!(
            !ext.contains(
                "Some(_) => String::new(),\n        None => novel_blueprint_block(name),"
            ),
            "续排仍在有卷时清空蓝图"
        );
        let arc = include_str!("novel_archive_path.rs");
        assert!(
            arc.contains("blueprint_stage_slice_detail_named("),
            "首批计划没接阶段切片"
        );
        let vol = include_str!("../n05/volume.rs");
        assert!(
            vol.contains("blueprint_stage_slice_detail_named("),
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
            pv.contains("blueprint_stage_slice_detail_named("),
            "分卷没带切片失败原因"
        );
    }

    /// QCK-257 守卫断言用：压掉全部空白再比对，避免 rustfmt 换行使断言脆断。
    fn 压掉空白(s: &str) -> String {
        s.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn 全无章号锚点时判为无硬命中且带兜底原因() {
        let bp = "关键阶段：\n1. 判定：时间｜三年后：京城｜小甲｜小甲归来｜家业交棒\n2. 判定：事件｜大婚：县城｜小甲、小乙｜成婚｜两家合一\n";
        let sl = blueprint_stage_slice_detail(bp, 11, 20);
        assert!(!sl.has_hard(), "全部阶段落 soft 桶必须判为无章号锚点");
        assert!(
            sl.reason.contains(BLUEPRINT_NO_ANCHOR_NOTE),
            "全软桶没带兜底措辞：{}",
            sl.reason
        );
        let ok = blueprint_stage_slice_detail(BP, 6, 10);
        assert!(ok.has_hard(), "有章号区间时应判为有硬命中");
        assert!(ok.reason.is_empty(), "命中且连续覆盖时不该留原因");
    }

    #[test]
    fn 核查解耦到整篇蓝图且四处生成侧都接全软兜底() {
        let arc = include_str!("novel_archive_path.rs");
        let ext = include_str!("novel_extend_outline.rs");
        let vol = include_str!("../n05/volume.rs");
        let pv = include_str!("plan_volume.rs");
        for (tag, src) in [
            ("首批计划", arc),
            ("续排本批", ext),
            ("细化本卷", vol),
            ("分卷重排", pv),
        ] {
            assert!(src.contains("has_hard()"), "{tag}生成侧没接全软兜底判定");
        }
        let a = 压掉空白(arc);
        assert!(
            a.contains(
                "audit_plan_against_blueprint(name,bp,start_noasi64,first_win_endasi64,&mutcl_lines"
            ),
            "首批核查没改喂整篇蓝图＋窗口"
        );
        assert!(
            a.contains("audit_plan_against_blueprint(name,&bp,0,0,&mutlines)"),
            "手动按蓝图校准没传全计划窗口"
        );
        assert!(!a.contains("&bp_inj"), "首批核查仍传切片文本");
        let e = 压掉空白(ext);
        assert!(!e.contains("bp_for_audit"), "续排核查还留着切片选择");
        assert!(
            e.contains(
                "audit_plan_against_blueprint(name,bp_full.trim(),nasi64,want_endasi64,&mutbl",
            ),
            "续排核查没传整篇蓝图＋窗口"
        );
        let v = 压掉空白(vol);
        assert!(!v.contains("bp_for_audit"), "细化本卷核查还留着切片选择");
        assert!(
            v.contains("audit_plan_against_blueprint(name,bp_full.trim(),a,b,&mutlines)"),
            "细化本卷核查没传整篇蓝图＋窗口"
        );
        assert!(arc.contains("【本批章号窗口】"), "核查提示词缺窗口行");
        assert!(
            arc.contains("核对必须以整篇蓝图的全部关键阶段为准"),
            "核查提示词缺整篇蓝图口径"
        );
        assert!(
            arc.contains("逐阶段核对整篇蓝图：计划行把某阶段事件提前、错置、漏掉都要报"),
            "核查缺逐阶段硬性要求"
        );
        assert!(!arc.contains("由你判断归属"), "核查提示词残留归属判定措辞");
    }

    #[test]
    fn 两阶段同批注入映射表与区间硬规则() {
        let bp = "关键阶段：\n1. 第16-25章：地点A｜人物甲｜事件A｜结果A\n2. 第26-30章：地点B｜人物乙｜事件B｜结果B\n3. 第31-35章：地点C｜人物丙｜事件C｜结果C\n";
        let sl = blueprint_stage_slice_detail(bp, 26, 35);
        assert_eq!(sl.hard, vec![2, 3]);
        assert!(
            sl.text
                .contains("阶段2→第26-30章（本批内第26-30章）\n阶段3→第31-35章（本批内第31-35章）"),
            "两阶段映射行数字不对：{}",
            sl.text
        );
        assert!(sl.text.contains(BLUEPRINT_STAGE_RANGE_RULE));
        assert!(sl.text.contains("第26-30章：地点B｜人物乙｜事件B｜结果B"));
        assert!(sl.text.contains("第31-35章：地点C｜人物丙｜事件C｜结果C"));
        let m = sl.text.find("【阶段章号映射】").unwrap();
        let o = sl.text.find("地点B｜人物乙").unwrap();
        assert!(m < o, "映射表必须在阶段原文列表之前");
    }

    #[test]
    fn 单阶段批映射表只一行且部分相交按批窗折算() {
        let sl = blueprint_stage_slice_detail(BP, 6, 10);
        assert!(
            sl.text.contains("阶段2→第6-10章（本批内第6-10章）"),
            "单阶段映射行不对：{}",
            sl.text
        );
        assert_eq!(sl.text.matches("→第").count(), 1, "单阶段批映射表只许一行");
        assert!(!sl.text.contains("阶段1→"), "soft 阶段不得进映射表");
        assert!(
            !sl.text.contains("阶段3→"),
            "没命中本批的 hard 阶段不得进映射表"
        );
        assert!(sl.text.contains(BLUEPRINT_STAGE_RANGE_RULE));
        let sl2 = blueprint_stage_slice_detail(BP, 8, 12);
        assert!(
            sl2.text.contains("阶段2→第6-10章（本批内第8-10章）"),
            "与批窗部分相交时本批内区间要折算：{}",
            sl2.text
        );
    }

    #[test]
    fn 三入口生成侧都引阶段映射硬规则且核查接既定事实块() {
        let arc = include_str!("novel_archive_path.rs");
        let ext = include_str!("novel_extend_outline.rs");
        let vol = include_str!("../n05/volume.rs");
        let rule_ref = "蓝图阶段映射与区间硬规则见注入的蓝图阶段块：事件只落本阶段区间，同批不得跨阶段复述前阶段事件。";
        for (tag, src) in [("首批计划", arc), ("续排本批", ext), ("细化本卷", vol)] {
            assert!(src.contains(rule_ref), "{tag}生成 prompt 缺 QCK-263 引用句");
        }
        assert!(
            arc.contains("复述/重演前面阶段已完成的事件＝错置"),
            "核查缺跨阶段复述判定条"
        );
        assert!(
            arc.contains("【已排计划（既定事实，窗口外事件若已在此落实则不算漏）】"),
            "核查缺窗口外既定事实块头"
        );
        assert!(
            压掉空白(arc).contains("prior_plan_facts(&novel_outline_read(name),win_from,3000)"),
            "核查没接窗口外既定事实纯函数"
        );
    }

    #[test]
    fn 窗口外已完成事件规则随成长块注入一次() {
        let sl = blueprint_stage_slice_detail(BP, 6, 10);
        assert!(
            sl.text.contains(BLUEPRINT_WINDOW_DONE_RULE),
            "成长块非空时全书事实参照规则应随抬头注入：{}",
            sl.text
        );
        assert!(
            sl.text.contains("全书事实·只作状态参照"),
            "成长块抬头要含状态参照措辞"
        );
        assert_eq!(
            sl.text.matches(BLUEPRINT_WINDOW_DONE_RULE).count(),
            1,
            "规则全文只许出现一次，不得重复注入"
        );
    }

    #[test]
    fn 成长块为空时窗口外规则仍兜底注入一次() {
        // 阶段只提人物甲，成长条目全是不相干的人 → 成长块为空，规则仍要机械兜底出现一次
        let bp = "重要人物成长：\n- 小丙：5岁→15岁\n关键阶段：\n1. 第1-3章：地点A｜人物甲｜事件A｜结果A\n";
        let sl = blueprint_stage_slice_detail(bp, 1, 3);
        assert!(
            !sl.text.contains("【本节相关人物成长"),
            "成长条目没命中阶段就不该注入成长块：{}",
            sl.text
        );
        assert_eq!(
            sl.text.matches(BLUEPRINT_WINDOW_DONE_RULE).count(),
            1,
            "成长块为空时规则仍兜底出现一次"
        );
    }

    #[test]
    fn 全局块抬头含窗口外不得重演措辞() {
        let sl = blueprint_stage_slice_detail(BP, 6, 10);
        assert!(
            sl.text
                .contains("【蓝图全局约束（时间跨度照抄执行；结局走向是全书结局参照，不是本批任务，窗口外不得重演）】"),
            "全局块抬头缺新措辞：{}",
            sl.text
        );
        assert!(
            sl.text.contains("结局走向：一家人收束在新起点。"),
            "全局块内容仍要原样伴随注入"
        );
    }

    #[test]
    fn 成长块按本批窗口裁剪已完成段只留状态参照() {
        let bp = "重要人物成长：\n\
- 人物甲：13岁→（第26-30章）事件A→（第30章）事件B→（第36-45章）18岁事件C\n\
- 人物乙：从小体弱→后遇贵人\n\
关键阶段：\n1. 第36-45章：地点A｜人物甲、人物乙｜事件C｜结果C\n";
        let stage = "第36-45章：地点A｜人物甲、人物乙｜事件C｜结果C";
        // 窗口 36-45：本批段原样保留，已完成段只留最后一个（事件B）带状态参照标注，事件A细节丢弃
        let (txt, st) = blueprint_growth_block_window(bp, stage, 36, 45);
        assert!(
            txt.contains("（第36-45章）18岁事件C"),
            "窗口内段要原样保留：{txt}"
        );
        assert!(
            txt.contains("（已完成事实·状态参照，不得重演）（第30章）事件B"),
            "最后一个已完成段要带状态参照标注保留：{txt}"
        );
        assert!(!txt.contains("事件A"), "更早已完成段细节要丢弃：{txt}");
        assert!(txt.starts_with("- 人物甲：13岁→"), "前导要保留：{txt}");
        // 无锚点条目整条兜底
        assert!(
            txt.contains("- 人物乙：从小体弱→后遇贵人"),
            "无锚点条目要整条兜底：{txt}"
        );
        assert_eq!(
            (st.injected, st.trimmed, st.fallback, st.dropped),
            (2, 1, 1, 0),
            "窗口36-45统计不对：{st:?}"
        );
        // 窗口 26-35：事件A/B 在窗内保留，事件C 属窗口后被摘除
        let (txt2, st2) = blueprint_growth_block_window(bp, stage, 26, 35);
        assert!(
            txt2.contains("（第26-30章）事件A") && txt2.contains("（第30章）事件B"),
            "窗内段要保留：{txt2}"
        );
        assert!(!txt2.contains("18岁事件C"), "窗口后段细节要丢弃：{txt2}");
        assert_eq!(
            (st2.injected, st2.trimmed, st2.fallback, st2.dropped),
            (2, 1, 1, 0),
            "窗口26-35统计不对：{st2:?}"
        );
    }

    #[test]
    fn 成长块全段在窗口后整条丢弃且统计正确() {
        let bp = "重要人物成长：\n- 人物丙：（第50-55章）事件D\n关键阶段：\n";
        let (txt, st) = blueprint_growth_block_window(bp, "人物丙", 1, 10);
        assert!(txt.is_empty(), "全段在窗口后要整条丢弃：{txt}");
        assert_eq!(
            (st.injected, st.trimmed, st.fallback, st.dropped),
            (0, 0, 0, 1),
            "丢弃统计不对：{st:?}"
        );
    }

    #[test]
    fn 无窗口兼容入口保持整条原样() {
        let bp =
            "重要人物成长：\n- 人物甲：13岁→（第26-30章）事件A→（第36-45章）事件C\n关键阶段：\n";
        assert_eq!(
            blueprint_growth_block(bp, "人物甲"),
            "- 人物甲：13岁→（第26-30章）事件A→（第36-45章）事件C"
        );
    }

    #[test]
    fn 切片统计字段随成长块窗口填充() {
        let bp = "重要人物成长：\n- 人物甲：（第1-3章）事件A→（第6-10章）事件B\n关键阶段：\n1. 第6-10章：地点A｜人物甲｜事件B｜结果B\n";
        let sl = blueprint_stage_slice_detail(bp, 6, 10);
        assert_eq!(sl.growth_injected, 1, "命中条目应注入一条");
        assert_eq!(sl.growth_trimmed, 1, "已完成段应被压成状态参照");
        assert_eq!(sl.growth_fallback, 0);
        assert_eq!(sl.growth_dropped, 0);
        assert!(
            sl.text
                .contains("（已完成事实·状态参照，不得重演）（第1-3章）事件A"),
            "切片文本要带已完成标注：{}",
            sl.text
        );
    }

    #[test]
    fn 成长块窗口裁剪统计日志已接四个生产切片入口() {
        for (tag, src) in [
            ("首批计划", include_str!("novel_archive_path.rs")),
            ("续排本批", include_str!("novel_extend_outline.rs")),
            ("细化本卷", include_str!("../n05/volume.rs")),
            ("分卷重排", include_str!("plan_volume.rs")),
        ] {
            assert!(
                src.contains("blueprint_growth_stats_log("),
                "{tag}没接成长块裁剪统计日志"
            );
        }
        let self_src = include_str!("blueprint_stage.rs");
        assert!(
            self_src
                .matches("成长块注入{}条（裁剪{}／无锚点兜底{}／窗口外丢弃{}）")
                .count()
                >= 2,
            "统计日志文案字面要同时出现在代码与守卫断言"
        );
    }
}
