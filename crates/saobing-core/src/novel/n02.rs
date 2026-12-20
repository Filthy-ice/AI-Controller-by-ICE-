//! 旧版 llama-console.py 3516–4462 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---------------------------------------------------------------- 小工具

/// Python 真值判断（None／False／0／""／[]／{} 为假）。

/// 旧版 `str.partition(sep)`：(前, 分隔符, 后)；没有分隔符时 (整串, "", "")。
fn partition<'a>(s: &'a str, sep: &'a str) -> (&'a str, &'a str, &'a str) {
    match s.find(sep) {
        Some(i) => (&s[..i], sep, &s[i + sep.len()..]),
        None => (s, "", ""),
    }
}

/// 旧版 `re.sub(r"^\d+\s*[.、．)]\s*", "", s)`：剥掉行首的「1. 」「2、」「3)」。
fn strip_num_prefix(s: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^\d+\s*[.、．)]\s*").unwrap());
    re.replace(s, "").into_owned()
}

/// 旧版 `re.split(r"\s(?=\d+\s*[.、．)])|\s*[；;]\s*|\s*[/／]\s*", v)`：
/// 正则 crate 不支持前后瞻，这里手写扫描（在最早能匹配的位置切开，交替顺序同上）。
fn split_task_event_pieces(v: &str) -> Vec<String> {
    fn alt1(s: &str, i: usize) -> Option<usize> {
        static RE: OnceLock<Regex> = OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"^\d+\s*[.、．)]").unwrap());
        let mut it = s[i..].char_indices();
        let (_, c) = it.next()?;
        if !c.is_whitespace() {
            return None;
        }
        let after = i + c.len_utf8();
        if re.is_match(&s[after..]) {
            Some(after)
        } else {
            None
        }
    }
    fn sep_char(s: &str, i: usize, chs: [char; 2]) -> Option<usize> {
        // `\s*[X]\s*`
        let mut j = i;
        while let Some(c) = s[j..].chars().next() {
            if c.is_whitespace() {
                j += c.len_utf8();
            } else {
                break;
            }
        }
        let c = s[j..].chars().next()?;
        if !chs.contains(&c) {
            return None;
        }
        j += c.len_utf8();
        while let Some(c2) = s[j..].chars().next() {
            if c2.is_whitespace() {
                j += c2.len_utf8();
            } else {
                break;
            }
        }
        Some(j)
    }
    let mut out: Vec<String> = Vec::new();
    let mut pos = 0usize;
    let mut i = 0usize;
    while i < v.len() {
        let m = alt1(v, i)
            .or_else(|| sep_char(v, i, ['；', ';']))
            .or_else(|| sep_char(v, i, ['/', '／']));
        if let Some(end) = m {
            out.push(v[pos..i].to_string());
            pos = end;
            i = end;
        } else {
            i += v[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    out.push(v[pos..].to_string());
    out
}

/// 旧版 `re.split(r"(?=\d+[.、．)])", txt)`：在每个「编号开头」的位置零宽切开。
fn split_before_num(txt: &str) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^\d+[.、．)]").unwrap());
    let mut out: Vec<String> = Vec::new();
    let mut last = 0usize;
    for (i, _) in txt.char_indices() {
        if re.is_match(&txt[i..]) {
            out.push(txt[last..i].to_string());
            last = i;
        }
    }
    out.push(txt[last..].to_string());
    out
}

/// 旧版 `NOVEL_SPLIT_SEPS` 第三条零宽断言 `(?=(?:然后|接着|于是|可是|但是|但|最后|没想到|忽然|突然|这时|转身))`：
/// 在这些连接词前面切开（字都留在后半句）。
fn split_lookahead_kw(txt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut last = 0usize;
    for (i, _) in txt.char_indices() {
        let rest = &txt[i..];
        if NOVEL_SPLIT_KWS.iter().any(|k| rest.starts_with(k)) {
            out.push(txt[last..i].to_string());
            last = i;
        }
    }
    out.push(txt[last..].to_string());
    out
}

// ---------------------------------------------------------------- 任务单缺口

/// 未写章节里**还要补任务单**的章号＋计划里压根没排到的章号。
/// 要补的两种：一句话概述没排成任务单的、排成任务单但情绪没按场编号的。
/// 写章前那一趟自动补齐和界面上「计划没排」的红字都用它。plan_txt 传【章节计划】
/// 那段文字（没传就从盘上的大纲读——导入时核的是还没落盘的那一份）。
/// → (要补任务单的章号, 计划里没排行的章号)
pub fn novel_plan_task_gap(name: &str, plan_txt: Option<&str>) -> (Vec<u64>, Vec<u64>) {
    let p = novel_plan(name);
    let txt: String = match plan_txt {
        Some(t) => t.to_string(),
        None => p
            .get("plan")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    };
    if txt.trim().is_empty() {
        return (Vec::new(), Vec::new());
    }
    let _nos: Vec<u64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as u64))
        .filter(|x| *x != 0)
        .collect();
    let have = _nos.iter().copied().max().unwrap_or(0); // 认最大章号，不认文件数（中间缺章时按文件数会误判）
    let mut gap: Vec<u64> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    for ln in txt.split('\n') {
        let Some(caps) = re.captures(ln) else {
            continue;
        };
        let no: u64 = caps[1].parse::<u64>().unwrap_or(0);
        if seen.contains(&no) || no <= have {
            continue;
        }
        seen.insert(no);
        let t = novel_task_parse(ln);
        // 两种都算缺：① 还是一句话概述；② 排成任务单了，但情绪是整章一条弧线、
        // 没按场编号（2026-11-04 他要"把每章的情感表达拆开"——不拆到场上，
        // 模型就不知道哪一句该换脸色，验收也只能说"这章有过这个心情"）。
        let ok = match &t {
            None => false,
            Some(t) => {
                let moods = t
                    .get("moods")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                !moods.is_empty()
                    && moods
                        .iter()
                        .any(|m| m.as_str().map(|s| !s.is_empty()).unwrap_or(false))
            }
        };
        if !ok {
            gap.push(no);
        }
    }
    let total: Option<u64> = p.get("total").and_then(Value::as_u64);
    let unplanned: Vec<u64> = match total {
        Some(t) if t != 0 => ((have + 1)..=t).filter(|x| !seen.contains(x)).collect(),
        _ => Vec::new(),
    };
    gap.sort();
    (gap, unplanned)
}

/// 任务单缺口 → 一句提醒（没缺口给空串）。写章后的核账和「排大纲」都用它：
/// 没有任务单的章等于验收没人管，光靠一句话概述核不出情绪和钩子。
pub fn novel_plan_gap_warn(name: &str, plan_txt: Option<&str>) -> String {
    let (gap, unplanned) = novel_plan_task_gap(name, plan_txt);
    if gap.is_empty() && unplanned.is_empty() {
        return String::new();
    }

    fn _ls(xs: &[u64]) -> String {
        let s = xs
            .iter()
            .take(8)
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("、");
        if xs.len() > 8 { format!("{}…", s) } else { s }
    }

    let mut parts: Vec<String> = Vec::new();
    if !gap.is_empty() {
        parts.push(format!(
            "这 {} 章的计划还是一句话概述，或者情绪没拆到每一场：第 {} 章",
            gap.len(),
            _ls(&gap)
        ));
    }
    if !unplanned.is_empty() {
        let total = novel_plan(name)
            .get("total")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        parts.push(format!(
            "全书计划要写到第 {} 章，但【章节计划】里没这几行：第 {} 章",
            total,
            _ls(&unplanned)
        ));
    }
    format!(
        "\n△ {}。写下一章前程序会顺手把轮到的那一章补上；\
想一次补完，在「章节计划」那张表里点「补任务单」，或点「排大纲」重排",
        parts.join("；")
    )
}

/// 从 大纲.md 里读全书计划。旧书的大纲没有【全书计划】这一块，total 就是 None，
/// 这时候写章照旧不拦——不给已经写了一半的书凭空安一个结局。
pub fn novel_plan(name: &str) -> Value {
    let txt = novel_outline_read(name);
    let m = Regex::new(r"总章数[:：]\s*(\d+)").unwrap().captures(&txt);
    let e = Regex::new(r"(?m)^\s*结局[:：]\s*(.+)$")
        .unwrap()
        .captures(&txt);
    let parts: Vec<&str> = Regex::new(r"(?m)^【章节计划】\s*$")
        .unwrap()
        .split(&txt)
        .collect();
    let plan0: &str = if parts.len() > 1 {
        parts[parts.len() - 1]
    } else {
        ""
    };
    let plan: String = Regex::new(r"(?m)^【")
        .unwrap()
        .splitn(plan0, 2)
        .next()
        .unwrap_or("")
        .to_string(); // 到下一个【标题】为止
    let nums: Vec<u64> = Regex::new(r"第\s*(\d+)\s*章")
        .unwrap()
        .captures_iter(&format!("{}\n{}", plan, _sec_body(&txt, "已写计划")))
        .filter_map(|c| c[1].parse::<u64>().ok())
        .collect(); // QCK-238：planned_max 跨【章节计划】＋【已写计划】两段统计，计划行搬走也不塌空
    let total: Value = match &m {
        Some(c) => json!(c[1].parse::<u64>().unwrap_or(0)),
        None => Value::Null,
    };
    let ending: String = match &e {
        Some(c) => c[1].trim().to_string(),
        None => String::new(),
    };
    let planned_max: u64 = nums.iter().copied().max().unwrap_or(0);
    // 老书没有分段时要在整份大纲里搜"第N章"那一行，但导入的书有【原书目录】，
    // 里面全是「第N章：原标题」，不剔掉就会拿原书的章名当新章的计划
    let search_txt: String = Regex::new(r"(?sm)^【原书目录】.*")
        .unwrap()
        .replace_all(&txt, "")
        .into_owned();
    // QCK-238：两段计划行的合并文本（章节计划在前），给按章号找行的读取侧用
    let plan_all: String = {
        let wp = _sec_body(&txt, "已写计划");
        let mut s = plan.trim().to_string();
        if !wp.trim().is_empty() {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str(wp.trim());
        }
        s
    };
    json!({
        "total": total,
        "ending": ending,
        "plan": plan.trim(),
        "plan_all": plan_all,
        "planned_max": planned_max,
        "search_txt": search_txt,
        "txt": txt,
        "allow_same_day_start": novel_plan_allow_same_day(name)
    })
}

/// 已写内容之后的第一个计划章节是否允许和已写内容同一天开始（默认不允许，必须次日或更晚）。
pub fn novel_plan_allow_same_day(name: &str) -> bool {
    novel_meta(name)
        .get("allow_same_day_start")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn novel_plan_allow_same_day_set(name: &str, allow: bool) -> (bool, String) {
    let mut meta = novel_meta(name);
    if !meta.is_object() {
        meta = json!({});
    }
    meta["allow_same_day_start"] = json!(allow);
    match _novel_save_meta(name, &meta) {
        Ok(_) => (
            true,
            if allow {
                format!("《{name}》首章计划起始时间已允许由模型决定（可与上一章同一天，也可更晚）")
            } else {
                format!("《{name}》首章计划起始时间已设为必须从已写内容之后的次日或更晚开始")
            },
        ),
        Err(e) => (false, format!("保存首章起始时间设置失败：{e}")),
    }
}

/// 在【章节计划】里找第 n 章那一行。只在计划段里找：分卷行写着「第一卷（第1-20章）」，
/// 拿整份大纲去匹配会先撞上它。
pub fn novel_outline_line(plan_txt: &str, n: u64) -> String {
    let re = Regex::new(&format!(r"^\s*[-*·、]?\s*第\s*{}\s*章", n)).unwrap();
    for ln in plan_txt.split('\n') {
        if re.is_match(ln) {
            return ln
                .trim()
                .trim_start_matches(|c: char| "-*·、 ".contains(c))
                .trim()
                .to_string();
        }
    }
    String::new()
}

// 「第N章 标题：概述」里章名最长这么长
pub const NOVEL_PLAN_TITLE_MAX: usize = 60;

// 「任务单」：【章节计划】那一行从"一句话概述"改成能逐条核的清单。
// 为什么要改：2026-11-04 他问"写出来的剧情和人物要表达的情感怎么跟章节计划对不上"，
// 拿《某测试书》第 16 章实测——计划行 154 字确实喂给了模型，但它坐在提示词
// 四千多字的深处，而且验收把这一行按标点切成 8 条碎片、两条名额又被记忆卡占掉，
// 行尾「她要当场表态」这种情绪要求正好被切掉：验收 100% 其实只核了开头几件场面。
// 一行一个字段，｜分开，界面上给人看时还原成多行（存的时候还得是一行，
// 计划段整段喂模型、且按行算章号）。
pub const NOVEL_TASK_SEP: &str = "｜";
// 一章最多排这几场，再多验收就装不下
pub const NOVEL_TASK_EVENT_MAX: usize = 5;
// 单场事件给模型看的长度（也是验收条度的上限）
pub const NOVEL_TASK_EVENT_CHARS: usize = 30;
// 一次问这么多章的任务单（实测 12 条 × 1200 token 够答）
pub const NOVEL_TASK_BATCH: usize = 12;
// 整批一章都没答出来就按这个梯子拆小重问
pub const NOVEL_TASK_RETRY_SIZES: [usize; 3] = [12, 4, 1];
// 【章节计划】单行最长这么长（整行原样喂模型，不砍）
pub const NOVEL_PLAN_LINE_MAX: usize = 260;
// 2026-11-04 他问"每章的情感表达怎么拆开"。拆开不是给每一章建一个文件（往后的章
// 还不存在，建了也没东西可放），是把「情绪」这一栏**按场编号**：
// 「情绪：1.松 2.空」＝第1场演松、第2场演空，模型知道在**哪一句**该换脸色，
// 验收也就能一场一场报"计划要的是空，文里这句是不是空"。
// 不编号的老写法（「情绪：从松到空」）照旧当整章的一条弧线用，不拦他。
// 单场情绪最长这么长（「从松到空」这种 4～8 字够了）
pub const NOVEL_TASK_MOOD_CHARS: usize = 100;

/// 情绪栏统一口径：按事件编号，每条写本场各人物「人物：起→终」。
pub const NOVEL_MOOD_FORMAT_RULE: &str = "情绪按场编号、一场一条、编号跟事件一一对应；每条写这一场里各个人物的情绪变化，格式「人物：起始情绪→结束情绪」，多个人物用「；」隔开（例：1.周伯：平静→严肃；小陈：轻松→紧张 2.周伯：严肃→缓和；小陈：紧张→释然 3.…）；必须用「→」写出从什么过渡到什么，不能只写一个固定心情，也不要整章只写一条弧线；每条不超过 100 字";
pub const NOVEL_MOOD_EXAMPLE: &str =
    "1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…";
// 「按原话拆」（GUI 按钮名，2026-11-05 他要的）：把他自己写好的那一行**原话**切成一场一场，
// 模型只干一件事——给每场标个心情。程序一个字都不替他改，改字就等于改他的剧情。
// 拆分模式下一场最长这么长（他的原话常比 30 字长）
pub const NOVEL_SPLIT_CLAUSE_CHARS: usize = 60;
// 至少切得出两场才算拆成；最后一句留给钩子
pub const NOVEL_SPLIT_MIN_EVENTS: usize = 2;
// 旧版 NOVEL_SPLIT_SEPS 的前两条（正则可直接用）；第三条是零宽断言
// `(?=(?:然后|接着|于是|可是|但是|但|最后|没想到|忽然|突然|这时|转身))`，
// regex crate 不支持前后瞻，改由 NOVEL_SPLIT_KWS + split_lookahead_kw 手写扫描。
pub const NOVEL_SPLIT_SEPS: [&str; 2] = [r"[。！？；\n｜|]+", r"[，,、]+"];
pub const NOVEL_SPLIT_KWS: [&str; 12] = [
    "然后",
    "接着",
    "于是",
    "可是",
    "但是",
    "但",
    "最后",
    "没想到",
    "忽然",
    "突然",
    "这时",
    "转身",
];

/// 比字面用：去掉空白和标点，只留字。
pub fn novel_flat(s: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"[\s，,。.、；;：:！!？?“”\"'（）()《》【】\-—…·]+"#).unwrap()
    });
    re.replace_all(s, "").into_owned()
}

/// 作者自己写的那一句 → 按原话切成一串场面（**一个字不改**，只找断点）。
/// 先试句末标点（。！？；），切不出两场再退到逗号顿号，还不行就按
/// 「然后／接着／于是／可是／但／最后／没想到／忽然／突然／这时／转身」这类
/// 连接词处断（零宽断言，字都留在后半句）。都切不开就整句当一场返回。
pub fn novel_split_clauses(text: &str) -> Vec<String> {
    let ws = Regex::new(r"\s+").unwrap();
    let t0 = ws.replace_all(text.trim(), " ").into_owned();
    let txt = t0
        .trim_matches(|c: char| " -·、*｜".contains(c))
        .trim()
        .to_string();
    if txt.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<String> = Vec::new();
    for pat in NOVEL_SPLIT_SEPS {
        let re = Regex::new(pat).unwrap();
        let got: Vec<String> = re
            .split(&txt)
            .filter(|p| !novel_flat(p).is_empty())
            .map(|p| p.to_string())
            .collect();
        if got.len() >= 2 {
            parts = got;
            break;
        }
    }
    if parts.is_empty() {
        let got: Vec<String> = split_lookahead_kw(&txt)
            .into_iter()
            .filter(|p| !novel_flat(p).is_empty())
            .collect();
        if got.len() >= 2 {
            parts = got;
        }
    }
    if parts.is_empty() {
        parts = vec![txt.clone()];
    }
    let trim_re =
        Regex::new(r"^[\s，,。.、；;：:！!？?—－\-–~《》]+|[\s，,。.、；;：:！!？?—－\-–~]+$")
            .unwrap();
    parts
        .iter()
        .map(|p| trim_re.replace_all(p, "").into_owned())
        .collect()
}

/// 【章节计划】里那一行（还没成任务单的）→ (章名, 他写的正文那截)。
/// 章名和正文的分界认「：」也认「｜」（2026-11-05 真跑抓到：他自己写的是
/// 「第1章 雨夜的旧书店｜傍晚关门时……」，只认冒号就把「雨夜的旧书店｜傍晚……」
/// 整截当成正文，第一场吞了章名，拼回去再解析就散架）。
/// 分界前面短、不带句读才当章名（跟 novel_outline_beats 一个口径），
/// 否则整段都是他写的内容，章名留空。
pub fn novel_split_seed(ln: &str) -> (u64, String, String) {
    let body = Regex::new(r"^\s*[-*·、]?\s*第\s*\d+\s*章[\s·、:：]*")
        .unwrap()
        .replace(ln, "")
        .into_owned()
        .trim()
        .to_string();
    let m = Regex::new(r"^\s*第\s*(\d+)\s*章").unwrap().captures(ln);
    let no: u64 = m
        .as_ref()
        .and_then(|c| c[1].parse::<u64>().ok())
        .unwrap_or(0);
    if let Some(mt) = Regex::new(r"[：｜|]").unwrap().find(&body) {
        let head = body[..mt.start()].trim();
        let tail = body[mt.end()..].trim();
        if !tail.is_empty()
            && head.chars().count() <= NOVEL_PLAN_TITLE_MAX
            && !Regex::new(r"[，,。；;]").unwrap().is_match(head)
        {
            return (no, head.to_string(), tail.to_string());
        }
    }
    (no, String::new(), body)
}

/// 任务单行 → {"no","title","events","mood","hook"}；不是任务单格式返回 None。
/// 只认「第N章 章名｜事件：…」这种带事件段的行——老的一句话概述继续走老路。
pub fn novel_task_parse(line: &str) -> Option<Value> {
    if line.is_empty() || !line.contains(NOVEL_TASK_SEP) {
        return None;
    }
    let m_re = Regex::new(r"(?s)^\s*[-*·、]?\s*第\s*(\d+)\s*章\s*(.*)$").unwrap();
    let caps = m_re.captures(line)?;
    let no: u64 = caps[1].parse::<u64>().unwrap_or(0);
    let rest = caps[2].trim().to_string();
    let mut events: Vec<String> = Vec::new();
    let mut mood = String::new();
    let mut hook = String::new();
    let mut title = String::new();
    let mut mood_vals: Vec<String> = Vec::new(); // 「情绪」栏可能散成几段，见下面 cur 那段
    let segs: Vec<&str> = rest
        .split(NOVEL_TASK_SEP)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if segs.is_empty() {
        return None;
    }
    let mut cur = ""; // 上一个认得的栏目名；后面没有「栏名：」的段就归它
    for s in segs.iter().copied() {
        let (k, sep, v) = partition(s, "：");
        let k = k.trim();
        let v = v.trim();
        if k == "事件" && !v.is_empty() {
            cur = "事件";
            // 场次之间模型什么分隔都用：编号（1. 2.）、分号、还有「小满落座点单 / 孟茹记账墙面」
            // 这种斜杠（2026-11-04 真跑深夜面馆抓到，整章的场就靠斜杠分开）。
            for e in split_task_event_pieces(v) {
                let cleaned = strip_num_prefix(e.trim());
                if !cleaned.is_empty() {
                    events.push(cleaned);
                }
            }
        } else if (k == "情绪" || k == "心情" || k == "情感") && !v.is_empty() {
            cur = "情绪";
            mood_vals.push(v.to_string());
        } else if (k == "钩子" || k == "章末钩子") && !v.is_empty() {
            cur = "钩子";
            hook = v.to_string();
        } else if sep.is_empty() && cur == "事件" {
            // 模型答任务单时把竖线当"场次之间的分隔"用了（2026-11-04 实测三本书都这样）：
            // 「事件：小满坐下吃面｜孟茹记起他欠了十碗」——后面那些段就是第 2、3 场。
            let e = strip_num_prefix(s).trim().to_string();
            if !e.is_empty() {
                events.push(e);
            }
        } else if sep.is_empty() && cur == "情绪" {
            let m = strip_num_prefix(s).trim().to_string();
            if !m.is_empty() {
                mood_vals.push(m);
            }
        }
    }
    if events.is_empty() {
        return None;
    }
    // 情绪三档对法（2026-11-04 真跑实测，模型什么写法都使得出来）：
    // ① 带编号（1.松 2.空）按编号对；② 散成几段（竖线／斜杠）按场的顺序对；
    // ③ 只有一条的才是整章弧线。
    let mut flat: Vec<String> = Vec::new();
    for v in &mood_vals {
        let (_a, ms) = novel_mood_split(v);
        if !ms.is_empty() {
            flat.extend(ms);
        } else {
            flat.push(v.clone());
        }
    }
    // 还有一种：整章的场次全挤在「事件：」那一段里，用，和。连着写（实测 深夜面馆 调用27：
    // 事件是一整段散文，情绪却规规矩矩编了 3 号）。情绪摊出几场，事件就照几场切回去，
    // 两边才对得上；不切就等于这张单子只有一场，验收没得核。
    if events.len() == 1 && flat.len() >= 2 {
        let parts: Vec<String> = Regex::new(r"[，,。.；;、]")
            .unwrap()
            .split(&events[0])
            .map(|p| p.trim().to_string())
            .filter(|p| p.chars().count() >= 4)
            .collect();
        if parts.len() >= 2 {
            if parts.len() <= NOVEL_TASK_EVENT_MAX {
                events = parts;
            } else {
                // 碎成十来个短句的（一整段散文那种）：并到情绪摊出来的场数，
                // 一场一条，顺序不乱，谁也不许被悄悄丢掉。
                let k = 2usize.max(flat.len().min(NOVEL_TASK_EVENT_MAX));
                let n = (parts.len() + k - 1) / k;
                let mut ev2: Vec<String> = Vec::new();
                let mut i = 0usize;
                while i < parts.len() {
                    let end = (i + n).min(parts.len());
                    ev2.push(parts[i..end].join("，"));
                    i += n;
                }
                ev2.truncate(k);
                events = ev2;
            }
        }
    }
    let num_re = Regex::new(r"^\d+[.、．)]").unwrap();
    let (arc, moods): (String, Vec<String>) = if mood_vals.iter().any(|v| num_re.is_match(v)) {
        novel_mood_split(&mood_vals.join(" "))
    } else if flat.len() >= 2 {
        (String::new(), flat.iter().map(|m| m.to_string()).collect())
    } else {
        (
            flat.first()
                .map(|m| {
                    m.chars()
                        .take(NOVEL_TASK_MOOD_CHARS * 3)
                        .collect::<String>()
                })
                .unwrap_or_default(),
            Vec::new(),
        )
    };
    mood = arc;
    // 只有真的按场编号了才补齐到事件数；「情绪：从不怕到发慌」那种整章弧线
    // 拆出来是空列表，一补就变成 ["", ""]，调用方 `moods or mood` 会把它当成有编号的，
    // 弧线那份反倒丢了（2026-11-04 离线测出来的：老写法的行重拼一遍就没情绪了）。
    let moods_out: Vec<String> = if moods.iter().any(|m| !m.is_empty()) {
        (0..events.len())
            .map(|i| moods.get(i).cloned().unwrap_or_default())
            .collect()
    } else {
        Vec::new()
    };
    let head = segs[0];
    if !Regex::new(r"^(事件|情绪|心情|情感|钩子|章末钩子)[：:]")
        .unwrap()
        .is_match(head)
    {
        let t0 = Regex::new(r"[：:]")
            .unwrap()
            .splitn(head, 2)
            .next()
            .unwrap_or("")
            .trim();
        title = t0.to_string();
    }
    Some(json!({
        "no": no,
        "title": title,
        "events": events,
        "mood": mood,
        "moods": moods_out,
        "hook": hook
    }))
}

/// 「情绪」那一栏 → (整章弧线, 按场编号的列表)。
/// 「1.松 2.空」这种带编号的拆成列表、弧线留空；
/// 「从松到空」这种没编号的还是整章一条弧线（列表为空）。
/// 编号可以跳着写（「1.松 3.空」），中间那场就是空串——按号对齐，不按出现顺序。
pub fn novel_mood_split(v: &str) -> (String, Vec<String>) {
    let txt = Regex::new(r"\s+").unwrap().replace_all(v, "").into_owned();
    if txt.is_empty() {
        return (String::new(), Vec::new());
    }
    if !Regex::new(r"^\d+[.、．)]").unwrap().is_match(&txt) {
        // 模型答「松/惊/静」这种斜杠分场的是当列表用的（2026-11-04 真跑第 2 本书抓到），
        // 不是弧线——弧线只会写「从松到空」，不会用斜杠。
        let parts: Vec<String> = Regex::new(r"[/／]")
            .unwrap()
            .split(&txt)
            .filter(|p| !p.is_empty())
            .map(|p| p.to_string())
            .collect();
        if parts.len() >= 2
            && parts
                .iter()
                .all(|p| p.chars().count() <= NOVEL_TASK_MOOD_CHARS)
        {
            return (String::new(), parts);
        }
        // 用空格分场的也是列表，不是弧线（2026-11-06 02:32 真跑抓到模型答
        // 「情绪：紧张 焦虑 好奇」）：不认的话三个词会被拼成「紧张焦虑好奇」
        // 一条弧线存回盘上，既黏成一坨也对不到场。弧线只会写「从松到空」，不带空格。
        let parts: Vec<String> = v.split_whitespace().map(|p| p.to_string()).collect();
        if parts.len() >= 2
            && parts
                .iter()
                .all(|p| p.chars().count() <= NOVEL_TASK_MOOD_CHARS)
        {
            return (String::new(), parts);
        }
        return (txt, Vec::new());
    }
    let items = split_before_num(&txt);
    let seg_re = Regex::new(r"^(\d+)[.、．)](.*)$").unwrap();
    let mut moods: Vec<String> = Vec::new();
    for seg in items {
        let Some(m) = seg_re.captures(&seg) else {
            continue;
        };
        let idx = m[1].parse::<usize>().unwrap_or(1).saturating_sub(1);
        while moods.len() <= idx {
            moods.push(String::new());
        }
        moods[idx] = m[2].trim().to_string();
    }
    (String::new(), moods)
}

/// 两栏任一有内容 → 「情绪」那一栏的文字（存回一行用）。
pub fn novel_mood_join(mood: &str, moods: &[String]) -> String {
    if !moods.is_empty() && moods.iter().any(|m| !m.is_empty()) {
        let items: Vec<String> = moods
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.is_empty())
            .map(|(i, m)| format!("{}.{}", i + 1, m))
            .collect();
        return format!("情绪：{}", items.join(" "));
    }
    if !mood.is_empty() {
        let txt = Regex::new(r"\s+")
            .unwrap()
            .replace_all(mood, "")
            .into_owned();
        return format!(
            "情绪：{}",
            txt.chars()
                .take(NOVEL_TASK_MOOD_CHARS * 3)
                .collect::<String>()
        );
    }
    String::new()
}

/// 拼成一行。不截断事件、标题、情绪或钩子内容；内容过长由提示词要求模型自行精简。
/// mood 给字符串＝整章一条弧线；给数组（["松","空"]）＝按场编号，存成「情绪：1.松 2.空」。
/// （旧版 `isinstance(mood, (list, tuple))` 的两种形状，这里用 Value 的 String / Array 表示。）
pub fn novel_task_line(
    no: u64,
    title: &str,
    events: &[String],
    mood: &Value,
    hook: &str,
    chars: Option<usize>,
) -> String {
    let _ = chars;
    let ws = Regex::new(r"\s+").unwrap();
    let mut ev: Vec<String> = Vec::new();
    for e in events.iter() {
        let cleaned = ws.replace_all(e, "").into_owned();
        if !cleaned.is_empty() {
            ev.push(cleaned);
        }
    }
    let (mood_s, moods): (String, Vec<String>) = match mood {
        Value::Array(a) => {
            let ms: Vec<String> = a
                .iter()
                .map(|m| {
                    let s = match m {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    ws.replace_all(&s, "").into_owned()
                })
                .collect();
            (String::new(), ms)
        }
        Value::String(s) => (s.clone(), Vec::new()),
        other => (
            if other.is_null() {
                String::new()
            } else {
                other.to_string()
            },
            Vec::new(),
        ),
    };
    let mut parts: Vec<String> = Vec::new();
    let title_s: String = title.trim().to_string();
    parts.push(format!("第{}章 {}", no, title_s));
    if !ev.is_empty() {
        let items: Vec<String> = ev
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect();
        parts.push(format!("事件：{}", items.join(" ")));
    }
    let mk = novel_mood_join(&mood_s, &moods);
    if !mk.is_empty() {
        parts.push(mk);
    }
    if !hook.is_empty() {
        let h: String = ws.replace_all(hook, "").into_owned();
        parts.push(format!("钩子：{}", h));
    }
    parts.join(NOVEL_TASK_SEP).trim().to_string()
}

/// 一行 → 编辑框里给人看的多行。不是任务单的行原样返回。
pub fn novel_task_pretty(line: &str) -> String {
    let Some(t) = novel_task_parse(line) else {
        return line.to_string();
    };
    let mut out: Vec<String> = Vec::new();
    out.push(format!(
        "第{}章 {}",
        t["no"].as_u64().unwrap_or(0),
        t["title"].as_str().unwrap_or("")
    ));
    let events: Vec<String> = t
        .get("events")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if !events.is_empty() {
        out.push("事件：".to_string());
        for (i, e) in events.iter().enumerate() {
            out.push(format!("{}. {}", i + 1, e));
        }
    }
    let moods: Vec<String> = t
        .get("moods")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if !moods.is_empty() {
        out.push("情绪：".to_string());
        for (i, m) in moods.iter().enumerate() {
            if !m.is_empty() {
                out.push(format!("{}. {}", i + 1, m));
            }
        }
    } else if !t["mood"].as_str().unwrap_or("").is_empty() {
        out.push(format!("情绪：{}", t["mood"].as_str().unwrap_or("")));
    }
    let hook = t["hook"].as_str().unwrap_or("");
    if !hook.is_empty() {
        out.push(format!("钩子：{}", hook));
    }
    out.join("\n")
}

/// 编辑框里的多行 → 存回大纲的一行。已经是一行的原样返回（只压空白）。
/// 「情绪」两种写法都认：`情绪：从松到空`（整章一条弧线）和
/// `情绪：` 下面 `1. 松`／`2. 空`（按场编号——界面摊开给人写就是这个样子）。
pub fn novel_task_join(text: &str, no: Option<u64>) -> String {
    let txt = text.replace('\r', "\n").trim().to_string();
    if !txt.is_empty() && !txt.contains(NOVEL_TASK_SEP) && !txt.contains('\n') {
        return txt;
    }
    if !txt.contains('\n') && txt.contains(NOVEL_TASK_SEP) {
        // 整行就是竖线格式（模型答的、或他从别处粘回来的）：交给 novel_task_parse 逐段认。
        // 在这儿按行猜会翻车——「第1章 章名｜…」这一整行会被当成章名，后面全丢。
        // 少了「第N章」开头的（界面上选中哪一行就来改哪一行，号是外面给的），补上再认。
        let start_re = Regex::new(r"^\s*[-*·、]?\s*第\s*\d+\s*章").unwrap();
        let pre: String = if start_re.is_match(&txt) {
            String::new()
        } else {
            match no {
                None => String::new(),
                Some(n) => format!("第{}章 ", n),
            }
        };
        if let Some(t) = novel_task_parse(&format!("{}{}", pre, txt)) {
            let n0 = no.unwrap_or_else(|| t["no"].as_u64().unwrap_or(0));
            let moods = t.get("moods").cloned().unwrap_or_else(|| json!([]));
            let mood_arg = if moods.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                moods
            } else {
                t["mood"].clone()
            };
            let events: Vec<String> = t["events"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            return novel_task_line(
                n0,
                t["title"].as_str().unwrap_or(""),
                &events,
                &mood_arg,
                t["hook"].as_str().unwrap_or(""),
                None,
            );
        }
    }
    let mut ev: Vec<String> = Vec::new();
    let mut mood = String::new();
    let mut hook = String::new();
    let mut title = String::new();
    let mut num: Option<u64> = no;
    let mut mode = "";
    let ch_re = Regex::new(r"^第\s*\d+\s*章").unwrap();
    let ch_full_re = Regex::new(r"^第\s*(\d+)\s*章\s*(.*)$").unwrap();
    for ln in txt.split('\n') {
        let s = ln.trim();
        if s.is_empty() {
            continue;
        }
        let (k, _sep, v) = partition(s, "：");
        let k = k.trim();
        let v = v.trim();
        if ch_re.is_match(s) {
            if let Some(c) = ch_full_re.captures(s) {
                num = c[1].parse::<u64>().ok();
                title = c[2].trim().to_string();
            }
            continue;
        }
        if k == "事件" {
            mode = "ev";
            if !v.is_empty() {
                ev.push(v.to_string());
            }
            continue;
        }
        if k == "情绪" || k == "心情" || k == "情感" {
            if !v.is_empty() {
                mode = "";
                mood = v.to_string();
            } else {
                mode = "mood"; // 编号写在下面几行
            }
            continue;
        }
        if k == "钩子" || k == "章末钩子" {
            mode = "";
            hook = v.to_string();
            continue;
        }
        if mode == "ev" {
            ev.push(s.to_string());
        } else if mode == "mood" {
            mood = format!("{} {}", mood, s).trim().to_string();
        } else if k == "情绪" || k == "心情" || k == "情感" || k == "钩子" {
            // pass
        } else {
            ev.push(s.to_string());
        }
    }
    let num = match num {
        Some(n) => n,
        None => {
            let m = Regex::new(r"^第\s*(\d+)\s*章").unwrap().captures(&txt);
            m.and_then(|c| c[1].parse::<u64>().ok()).unwrap_or(0)
        }
    };
    let ev: Vec<String> = ev
        .iter()
        .map(|e| strip_num_prefix(e).trim().to_string())
        .collect();
    let ev: Vec<String> = ev.into_iter().filter(|e| !e.is_empty()).collect();
    let (arc, moods) = novel_mood_split(&mood);
    let mood_arg = if moods.is_empty() {
        json!(arc)
    } else {
        json!(moods)
    };
    novel_task_line(num, &title, &ev, &mood_arg, &hook, None)
}

/// 任务单 → 验收检查点用的文字。
/// **按场编号的情绪**（「情绪：1.松 2.空」）跟着那一场走，条目按场的先后排：
/// 「2.她自己上了车（这一场要演空）」——验收判的就是"情绪落没落在那一场上"，
/// 不是"全章有没有出现过空"。这正是他要的"情感在某一点上的表达跟给模型的提示词一样不一样"。
/// 没编号的老写法（「情绪：从松到空」）跟钩子一样不单独占条：那是散文，
/// 逐句挑字面线索会误判「没写」——情绪折进第一条、钩子并进最后一条。
pub fn novel_task_beats(t: &Value) -> Vec<Value> {
    let moods: Vec<String> = t
        .get("moods")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let events: Vec<String> = t
        .get("events")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|x| {
                    x.as_str()
                        .map(String::from)
                        .unwrap_or_else(|| x.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    let ws_re = Regex::new(r"\s").unwrap();
    let mut out: Vec<Value> = Vec::new();
    for (idx, e) in events.iter().enumerate() {
        let i = idx + 1;
        if ws_re.replace_all(e, "").chars().count() < 4 {
            continue;
        }
        let mood = moods.get(idx).cloned().unwrap_or_default();
        let text = if !mood.is_empty() {
            format!("{}.{}（这一场要演{}）", i, e, mood)
        } else {
            e.clone()
        };
        let short = _req_norm(e).chars().count() <= NOVEL_TASK_EVENT_CHARS;
        out.push(json!({
            "text": text,
            "情绪": !mood.is_empty(),
            "场": i,
            "要演": mood,
            "短": short
        }));
    }
    let mood_arc = t.get("mood").and_then(Value::as_str).unwrap_or("");
    if !mood_arc.is_empty() {
        if !out.is_empty() {
            let prev = out[0]["text"].as_str().unwrap_or("").to_string();
            out[0]["text"] = json!(format!("{}（之后还写了：{}）", prev, mood_arc));
            out[0]["情绪"] = json!(true);
        } else {
            out.push(json!({"text": format!("情绪转折：{}", mood_arc), "情绪": true, "短": false}));
        }
    }
    let hook = t.get("hook").and_then(Value::as_str).unwrap_or("");
    if !hook.is_empty() {
        if !out.is_empty() {
            let last = out.len() - 1;
            let prev = out[last]["text"].as_str().unwrap_or("").to_string();
            out[last]["text"] = json!(format!("{}｜章末钩子：{}", prev, hook));
        } else {
            out.push(json!({"text": format!("章末钩子：{}", hook), "情绪": false, "短": false}));
        }
    }
    out
}

/// 模型答回来的这一段算不算排成了任务单（机械判，不问模型）。
/// 情绪两种形状都收：整章一条弧线（mood）或按场编号（moods 里至少有一场有）。
pub fn novel_task_ok(d: &Value) -> bool {
    if !py_truthy(d) {
        return false;
    }
    let ws_re = Regex::new(r"\s").unwrap();
    let events: Vec<String> = d
        .get("events")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|x| {
                    x.as_str()
                        .map(String::from)
                        .unwrap_or_else(|| x.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    let n = events
        .iter()
        .filter(|e| ws_re.replace_all(e, "").chars().count() >= 4)
        .count();
    if n < 2 {
        return false;
    }
    let has_mood = !d
        .get("mood")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty()
        || d.get("moods")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .any(|x| x.as_str().map(|s| !s.is_empty()).unwrap_or(false))
            })
            .unwrap_or(false);
    let has_hook = !d
        .get("hook")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty();
    has_mood && has_hook
}

/// 第 n 章在【章节计划】里"要发生什么"那几件事 → [{"text","情绪"}]，验收检查点用它。
/// 不能只认「第N章 标题：概述」这一种写法：实测有的计划行是
/// 「第16章 雨夜的旧书店｜傍晚关门时，店主要关灯锁门，门外突然有人敲门……」（没有冒号），
/// 按冒号一切就是空串——这一章的计划一条检查点都没进验收，只剩记忆卡那两条，
/// 实现度天然 100%，95% 那道闸门等于没设：这就是他说的"最终生成的文章没经过校验、
/// 跟大纲里对应的章节计划对不上"。
pub fn novel_outline_beats(plan_txt: &str, n: u64) -> Vec<Value> {
    let ln = novel_outline_line(plan_txt, n);
    if ln.is_empty() {
        return Vec::new();
    }
    if let Some(t) = novel_task_parse(&ln) {
        return novel_task_beats(&t);
    }
    let mut body = Regex::new(r"^第\s*\d+\s*章[\s·、:：]*")
        .unwrap()
        .replace(&ln, "")
        .into_owned()
        .trim()
        .to_string();
    if body.contains('：') {
        let (h, t) = body.split_once('：').unwrap();
        let head = h.trim();
        let tail = t.trim();
        // 冒号前面确实是个章名（短、不带句读）才丢掉它——章名不是要写的场面，
        // 当检查点会误判「没写」。带逗号的冒号前面是一整句正文（「喊出，……：」），
        // 那种切了就把剧情要点丢了，必须整段留下。
        if !tail.is_empty()
            && head.chars().count() <= NOVEL_PLAN_TITLE_MAX
            && !Regex::new(r"[，,。；;]").unwrap().is_match(head)
        {
            body = tail.to_string();
        }
    }
    if body.is_empty() {
        Vec::new()
    } else {
        vec![json!({"text": body, "情绪": false})]
    }
}

/// 这一章的计划行只给了个章名、没有"要发生什么"——拿它当检查点，验收八成判
/// 「没写」，白白重写一整章，所以不进来核，但必须点名告诉作者。
pub fn novel_plan_title_only(plan_txt: &str, n: u64) -> String {
    let ln = novel_outline_line(plan_txt, n);
    if ln.is_empty() || novel_task_parse(&ln).is_some() {
        return String::new();
    }
    let mut body = Regex::new(r"^第\s*\d+\s*章[\s·、:：]*")
        .unwrap()
        .replace(&ln, "")
        .into_owned()
        .trim()
        .to_string();
    if body.contains('：') {
        let (h, t) = body.split_once('：').unwrap();
        let head = h.trim();
        let tail = t.trim();
        if !tail.is_empty()
            && head.chars().count() <= NOVEL_PLAN_TITLE_MAX
            && !Regex::new(r"[，,。；;]").unwrap().is_match(head)
        {
            body = tail.to_string();
        }
    }
    if !body.is_empty()
        && body.chars().count() <= NOVEL_PLAN_TITLE_MAX
        && !Regex::new(r"[，,。；;]").unwrap().is_match(&body)
    {
        body
    } else {
        String::new()
    }
}

#[cfg(test)]
mod mood_transition_tests {
    use super::*;

    #[test]
    fn numbered_per_person_transitions_survive_parse() {
        let ln = "第6章 家宴定了｜事件：1.周伯宣布家宴 2.小陈提出建议 3.小周有点为难｜情绪：1.周伯：平静→严肃；小陈：轻松→紧张 2.小陈：紧张→从容；小周：为难→释然 3.小周：释然→坚定｜钩子：家宴怎么定";
        let t = novel_task_parse(ln).expect("task line parse");
        assert_eq!(t["events"].as_array().unwrap().len(), 3);
        let moods: Vec<String> = t["moods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap_or("").to_string())
            .collect();
        assert_eq!(moods.len(), 3);
        assert!(moods[0].contains("周伯：平静→严肃"));
        assert!(moods[0].contains("小陈：轻松→紧张"));
        assert!(moods[1].contains("小陈：紧张→从容"));
        assert!(moods[2].contains("小周：释然→坚定"));
        let evs: Vec<String> = t["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap_or("").to_string())
            .collect();
        let line = novel_task_line(
            6,
            "家宴定了",
            &evs,
            &t["moods"],
            t["hook"].as_str().unwrap_or(""),
            None,
        );
        assert!(line.contains("周伯：平静→严肃；小陈：轻松→紧张"));
        assert!(line.contains("小周：释然→坚定"));
    }
}
