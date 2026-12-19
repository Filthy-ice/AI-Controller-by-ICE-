//! 旧版 llama-console.py 10762–11265 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---------------------------------------------------------------- 本片常量（旧版 10741–10759、11228 段）

/// 旧版 `NOVEL_ENTER_RE`：进场动作（①位置回退／二次进场核对用）。
const NOVEL_ENTER_RE_PAT: &str = r"(推门|进门|进了门|走进来|走了进来|走入|进屋|走进店|跨进|迈进门|出现在门口|站在门口|走到门口|来到门口)";

/// 旧版 `NOVEL_LEAVE_RE`：离场动作。
const NOVEL_LEAVE_RE_PAT: &str =
    r"(离开|走了出去|走出去|出门|转身走|消失在|离去|走远|退出|退了出去|送走)";

/// 旧版 `NOVEL_QUOTE_RE`：引号里的话。
const NOVEL_QUOTE_RE_PAT: &str = r#"[「“]([^」”]{2,120})[」”]"#;

/// 旧版 `NOVEL_OBJ_NOUNS`：会被写成"前面蓝后面鲜红"这样属性的物件名词。
const NOVEL_OBJ_NOUNS: &str = "印章|收据|发票|信封|信纸|纸张|钢笔|铅笔|圆珠笔|台灯|灯泡|门|窗|衣|裙|鞋|袜|\
手表|手机|刀|杯|碗|钥匙|信件|照片|戒指|项链|伞|包|箱|柜|抽屉|车|墙|布|巾|帽|\
镜|瓶|罐|绳|链|牌|章";

/// 旧版 `NOVEL_COLOR_NOT`：复合词／老化词，不当颜色算。
const NOVEL_COLOR_NOT: [&str; 6] = ["黑白", "泛黄", "发黄", "黄旧", "褪色", "枯黄"];

/// 旧版 `NOVEL_TIME_CLUE_RE`：时间线索固定词表（他 12-04 批的正则）。
const NOVEL_TIME_CLUE_PAT: &str = r"\d+\s*(?:天|日|周|小时|分钟|个月)|次日|第二天|隔天|几天后|过了|傍晚|夜里|清晨|早上|中午|下午|周[一二三四五六日天]";

/// 旧版 `NOVEL_SPAN_NUM_RE`：从分镜 time 里抠「三天／10月」这种数字时段。
const NOVEL_SPAN_NUM_PAT: &str =
    r"[一二三四五六七八九十百半两\d]{1,3}\s*(?:天|日|周|小时|分钟|个月|月|年)";

fn enter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(NOVEL_ENTER_RE_PAT).unwrap())
}

fn leave_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(NOVEL_LEAVE_RE_PAT).unwrap())
}

fn quote_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(NOVEL_QUOTE_RE_PAT).unwrap())
}

fn time_clue_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(NOVEL_TIME_CLUE_PAT).unwrap())
}

fn span_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(NOVEL_SPAN_NUM_PAT).unwrap())
}

fn neg_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(没有|没|不曾|未|别|不要|不想|不肯)").unwrap())
}

fn mem_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(想起|记得|记忆|回忆|那时候|当年|以前|仿佛|梦里)").unwrap())
}

/// 旧版 `NOVEL_COLOR_RE`：颜色词＋物件名（颜色词按长度降序，与 Python sorted(..., key=len, reverse=True) 同序）。
fn color_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let colors = "鲜红|湛蓝|赤|红|蓝|黑|白|黄|绿|灰|紫|橙|青";
        Regex::new(&format!("({})色?的?({})", colors, NOVEL_OBJ_NOUNS)).unwrap()
    })
}

fn color_fam(c: &str) -> &'static str {
    match c {
        "鲜红" | "赤" | "红" => "红",
        "湛蓝" | "蓝" => "蓝",
        "黑" => "黑",
        "白" => "白",
        "黄" => "黄",
        "绿" => "绿",
        "灰" => "灰",
        "紫" => "紫",
        "橙" => "橙",
        "青" => "青",
        _ => "",
    }
}

fn trans_near_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"紧接|接着").unwrap())
}

/// 旧版 `NOVEL_LOCK_MSG`（`%s` 换成本书书名）。
pub fn novel_lock_msg(name: &str) -> String {
    format!(
        "《{}》正在被另一路写着。同一本书不能同时写两章：\
两路都从同一份记忆卡出发，出来的两章会各说各话，\
后一次记忆更新还会把前一次覆盖掉。等那边写完再来。",
        name
    )
}

// ---------------------------------------------------------------- 文本小工具

fn find_from(s: &str, pat: &str, from: usize) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    let mut f = from;
    while f > 0 && !s.is_char_boundary(f) {
        f -= 1;
    }
    s[f..].find(pat).map(|k| k + f)
}

/// 字节位置 → 字符下标（越界按最后一个字符算）。

/// 字节位置 → 字符下标（与 `_novel_sent` 的钳位语义一致：越界给最后一个字符）。
fn ch_idx_at_byte(s: &str, pos: usize) -> usize {
    if pos >= s.len() {
        return s.chars().count().saturating_sub(1);
    }
    let mut p = pos;
    while p > 0 && !s.is_char_boundary(p) {
        p -= 1;
    }
    s[..p].chars().count()
}

/// 从字节位置 `byte` 往前数 `n` 个字符，返回那儿的字节位置（不够就 0）。
fn back_chars(s: &str, byte: usize, n: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    if n == 0 {
        return b;
    }
    let mut cnt = 0usize;
    let mut pos = 0usize;
    for (i, _) in s[..b].char_indices().rev() {
        cnt += 1;
        pos = i;
        if cnt == n {
            break;
        }
    }
    if cnt < n { 0 } else { pos }
}

/// 从字节位置 `byte` 往后数 `n` 个字符，返回那儿的字节位置（不够就到结尾）。
fn forward_chars(s: &str, byte: usize, n: usize) -> usize {
    let mut b = byte.min(s.len());
    while b < s.len() && !s.is_char_boundary(b) {
        b += 1;
    }
    if n == 0 {
        return b;
    }
    let mut cnt = 0usize;
    let mut pos = b;
    for (i, c) in s[b..].char_indices() {
        if cnt == n {
            break;
        }
        cnt += 1;
        pos = b + i + c.len_utf8();
    }
    pos
}

fn split_events_words_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[的了上里中和与、，,。；;：:！？\s]+").unwrap())
}

fn han_run_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[\u{4e00}-\u{9fff}]{2,}").unwrap())
}

// ---------------------------------------------------------------- 函数

/// 旧版 `_novel_sent`：pos 落在哪一句里，就把那一句照抄出来（当证据用，不许改写）。
/// pos 正好压在句末标点／换行上时往回退一格，不然引出来的是空串。
pub fn _novel_sent(txt: &str, pos: usize) -> String {
    let cs: Vec<char> = txt.chars().collect();
    if cs.is_empty() {
        return String::new();
    }
    let n = cs.len();
    let mut pos = ch_idx_at_byte(txt, pos);
    if pos >= n {
        pos = n - 1;
    }
    while pos > 0 && matches!(cs[pos], '。' | '！' | '？' | '\n' | '\r') {
        pos -= 1;
    }
    let a: isize = "。！？\n"
        .chars()
        .filter_map(|x| cs[..pos].iter().rposition(|&c| c == x))
        .map(|i| i as isize)
        .max()
        .unwrap_or(-1);
    let b: usize = "。！？\n"
        .chars()
        .filter_map(|x| cs[pos..].iter().position(|&c| c == x).map(|i| pos + i))
        .min()
        .unwrap_or(n);
    let start = (a + 1).max(0) as usize;
    let end = (b + 1).min(n);
    if start >= end {
        return String::new();
    }
    cs[start..end].iter().collect::<String>().trim().to_string()
}

/// 旧版 `_novel_time_clue`：这一段里有没有时间线索：固定词表（次日／傍晚／过了…）命中，
/// 或者分镜 time 里的数字时段（「三天」）原样出现在这段里。纯字面，不问模型。
pub fn _novel_time_clue(win: &str, t: &str) -> bool {
    if time_clue_re().is_match(win) {
        return true;
    }
    span_num_re().find_iter(t).any(|m| win.contains(m.as_str()))
}

/// 旧版 `_novel_event_words`：事件那句的候选实词，按长度降序：先去虚词切段，
/// 每段取 2～4 字的子串里**正文里真出现**的。
pub fn _novel_event_words(ev: &str, txt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for seg in split_events_words_re().split(ev) {
        for run in han_run_re().find_iter(seg) {
            let chars: Vec<char> = run.as_str().chars().collect();
            for n in [4usize, 3, 2] {
                if chars.len() < n {
                    continue;
                }
                for i in 0..=(chars.len() - n) {
                    let w: String = chars[i..i + n].iter().collect();
                    if !out.contains(&w) && txt.contains(&w) {
                        out.push(w);
                    }
                }
            }
        }
    }
    let mut uniq: Vec<String> = Vec::new();
    for w in out {
        if !uniq.contains(&w) {
            uniq.push(w);
        }
    }
    uniq.sort_by(|a, b| ch_len(b).cmp(&ch_len(a)));
    uniq
}

/// 旧版 `novel_scene_spans`：分镜每一场在正文里的粗位置 → 每场 (start, end)，定位不到记 None。
pub fn novel_scene_spans(body: &str, events: &[String]) -> Vec<Option<(usize, usize)>> {
    let txt = body;
    let mut starts: Vec<Option<usize>> = Vec::new();
    let mut floor: usize = 0;
    let mut seen_ev = String::new();
    for ev in events {
        // 上一场事件里也有的词（同一批人名）不当这一场的锚。
        let ws: Vec<String> = _novel_event_words(ev, txt)
            .into_iter()
            .filter(|w| !seen_ev.contains(w.as_str()))
            .collect();
        seen_ev.push_str(&format!("｜{}", ev));
        let mut start: Option<usize> = None;
        if !ws.is_empty() {
            let longest = ws[0].clone();
            let pick = |words: &[String], need: usize, floor: usize| -> Option<usize> {
                let mut occ: Vec<Vec<(usize, usize)>> = Vec::new();
                for w in words {
                    let mut ps: Vec<(usize, usize)> = Vec::new();
                    let mut k = find_from(txt, w, floor);
                    while let Some(p) = k {
                        ps.push((p, ch_pos(txt, p)));
                        let step = txt[p..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                        k = find_from(txt, w, p + step);
                    }
                    if !ps.is_empty() {
                        occ.push(ps);
                    }
                }
                let mut qs: Vec<(usize, usize)> = occ
                    .iter()
                    .flat_map(|ps| ps.iter().copied())
                    .filter(|&(b, _)| b >= floor)
                    .collect();
                qs.sort_by_key(|&(b, _)| b);
                for (qb, qc) in qs {
                    let hits = occ
                        .iter()
                        .filter(|ps| ps.iter().any(|&(_, pc)| pc <= qc && qc < pc + 200))
                        .count();
                    let longest_hit = ch_len(&longest) >= 3
                        && occ
                            .first()
                            .map(|ps| ps.iter().any(|&(_, pc)| pc <= qc && qc < pc + 200))
                            .unwrap_or(false);
                    if hits >= need || longest_hit {
                        return Some(qb);
                    }
                }
                None
            };
            let need = ((ws.len() + 2) / 3).max(1); // ceil(len/3)：3 个词要 1 个
            start = pick(&ws, need, floor);
            if start.is_none() && ch_len(&longest) >= 3 {
                let single = [longest.clone()];
                start = pick(&single, 1, floor); // 退一步只用最长词
            }
        }
        match start {
            None => starts.push(None),
            Some(s) => {
                starts.push(Some(s));
                floor = s; // 下一场只许在这场后面找
            }
        }
    }
    let mut out: Vec<Option<(usize, usize)>> = Vec::new();
    for i in 0..starts.len() {
        match starts[i] {
            None => out.push(None),
            Some(s) => {
                let mut e = txt.len();
                for s2 in &starts[i + 1..] {
                    if let Some(x) = *s2 {
                        e = x;
                        break;
                    }
                }
                out.push(Some((s, e)));
            }
        }
    }
    out
}

/// 旧版 `_novel_seg_spans`：按场写时每一场真写在哪儿：拿每一场开头那一小串字去正文里精确找。
/// 只要有一场找不到就整份退回事件词定位（返回 None）。
pub fn _novel_seg_spans(txt: &str, segs: Option<&[String]>) -> Option<Vec<(usize, usize)>> {
    let segs = match segs {
        Some(s) if !s.is_empty() => s,
        _ => return None,
    };
    let mut out: Vec<Option<usize>> = Vec::new();
    let mut floor: usize = 0;
    let mut ok = true;
    for sg in segs {
        let raw = sg.trim();
        let raw_chars: Vec<char> = raw.chars().collect();
        let mut s: Option<usize> = None;
        for l in [24usize, 16, 10] {
            if raw_chars.len() >= l {
                let pat: String = raw_chars[..l].iter().collect();
                if let Some(k) = find_from(txt, &pat, floor) {
                    s = Some(k);
                    break;
                }
            }
        }
        out.push(s);
        if s.is_none() {
            ok = false;
        } else {
            floor = s.unwrap();
        }
    }
    if !ok {
        return None;
    }
    let mut res: Vec<(usize, usize)> = Vec::new();
    for i in 0..out.len() {
        let s = out[i];
        let mut e = txt.len();
        for s2 in &out[i + 1..] {
            if let Some(x) = *s2 {
                e = x;
                break;
            }
        }
        if let Some(sv) = s {
            res.push((sv, e));
        }
    }
    Some(res)
}

/// 旧版 `novel_scene_find`：每场"在不在"的四路证据 → [(事件词, 情绪词, 地点词, 结尾锚点), …]。
pub fn novel_scene_find(
    body: &str,
    events: &[String],
    rows: Option<&[Value]>,
    moods: Option<&[String]>,
    anchors: Option<&[String]>,
) -> Vec<(bool, bool, bool, bool)> {
    let txt = body;
    let evs: Vec<String> = events.to_vec();
    let _rows: Vec<&Value> = rows
        .map(|rs| rs.iter().filter(|r| r.is_object()).collect())
        .unwrap_or_default();
    let spans = novel_scene_spans(txt, &evs);
    let mut out: Vec<(bool, bool, bool, bool)> = Vec::new();
    let mut floor: usize = 0;
    for (k, _ev) in evs.iter().enumerate() {
        let r1 = k < spans.len() && spans[k].is_some();
        if r1 {
            if let Some(sp) = spans[k] {
                floor = floor.max(sp.0);
            }
        }
        let empty_row = json!({});
        let row: &Value = if k < _rows.len() {
            _rows[k]
        } else {
            &empty_row
        };
        let mut r2 = false;
        let mut r3 = false;
        let mk = moods
            .and_then(|m| m.get(k))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if ch_len(&mk) >= 2 && find_from(txt, &mk, floor).is_some() {
            r2 = true;
        }
        let how = row
            .get("emotions")
            .and_then(|v| v.as_str())
            .filter(|x| !x.trim().is_empty())
            .or_else(|| row.get("mood_how").and_then(|v| v.as_str()))
            .unwrap_or("")
            .trim()
            .to_string();
        if !how.is_empty() {
            for w in _novel_event_words(&how, txt) {
                if find_from(txt, &w, floor).is_some() {
                    r2 = true;
                    break;
                }
            }
        }
        let place = row.get("place").and_then(|v| v.as_str()).unwrap_or("");
        for m in han_run_re().find_iter(place) {
            if find_from(txt, m.as_str(), floor).is_some() {
                r3 = true;
                break;
            }
        }
        out.push((r1, r2, r3, false));
    }
    if !evs.is_empty() {
        if let Some(anch) = anchors {
            if !anch.is_empty() && novel_end_kept(txt, anch) {
                if let Some(last) = out.last_mut() {
                    let (a, b, c, _) = *last;
                    *last = (a, b, c, true);
                }
            }
        }
    }
    out
}

/// 旧版 `novel_break_scan`：→ [{kind,msg,quotes,note?}]。六条机械判据，全部只提醒不拦。
pub fn novel_break_scan(
    body: &str,
    people: &[Value],
    hook: &str,
    moods: &[String],
    sb: Option<&Value>,
    events: Option<&[String]>,
    segs: Option<&[String]>,
) -> Vec<Value> {
    let txt = body;
    let mut out: Vec<Value> = Vec::new();
    let quotes: Vec<(usize, usize)> = quote_re()
        .find_iter(txt)
        .map(|m| (m.start(), m.end()))
        .collect();
    let names: Vec<String> = people
        .iter()
        .filter_map(|p| {
            p.get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .filter(|n| ch_len(n) >= 2)
        .collect();
    // ① 位置回退／二次进场：这个动作的主语＝紧挨在它前面那个人名（24 字内）。
    let mut flagged: HashSet<String> = HashSet::new();
    for m in enter_re().find_iter(txt) {
        let ms = m.start();
        let pre = &txt[back_chars(txt, ms, 30)..ms];
        // 否定只看同一个分句。
        let clause = pre
            .rsplit(|c: char| matches!(c, '，' | '。' | '；' | '！' | '？' | '\n'))
            .next()
            .unwrap_or("");
        if neg_re().is_match(clause) {
            continue; // 「没有立刻走进来」不是进场
        }
        if mem_re().is_match(pre) {
            continue; // 回忆里别人站在门口，不算这一场
        }
        let before = &txt[..ms];
        let mut subj = String::new();
        let mut at: Option<usize> = None;
        for nm in &names {
            if let Some(k) = before.rfind(nm.as_str()) {
                if at.map(|a| k > a).unwrap_or(true) {
                    subj = nm.clone();
                    at = Some(k);
                }
            }
        }
        let Some(at_b) = at else { continue };
        if subj.is_empty() || flagged.contains(&subj) {
            continue;
        }
        let m_ch = ch_pos(txt, ms);
        let at_ch = ch_pos(txt, at_b);
        if m_ch.saturating_sub(at_ch) > 24 + ch_len(&subj) {
            continue;
        }
        // 谁说的这句话：引号后头同一个分句里点到的名字最准，后窗放到 60 字。
        let mut said: Vec<(usize, usize)> = Vec::new();
        for &(q0, q1) in &quotes {
            if q1 <= ms {
                let tail = take_chars(&txt[q1..], 40);
                let first = tail
                    .split(|c: char| matches!(c, '。' | '！' | '？' | '\n'))
                    .next()
                    .unwrap_or("");
                let head = &txt[back_chars(txt, q0, 60)..q0];
                let hay = format!("{}{}", first, head);
                if hay.contains(subj.as_str()) {
                    said.push((q0, q1));
                }
            }
        }
        if said.is_empty() {
            continue;
        }
        let prev = *said.last().unwrap();
        if leave_re().is_match(&txt[prev.1..ms]) {
            continue;
        }
        flagged.insert(subj.clone());
        out.push(json!({
            "kind": "二次进场",
            "msg": format!("{}已经在这一场里说过话了，后面又写他进门／站在门口，中间没写他离开过", subj),
            "quotes": [_novel_sent(txt, prev.0), _novel_sent(txt, ms)],
        }));
    }
    // ② 道具属性：同一样东西前后写了两种颜色。
    let mut seen: Vec<(String, Vec<(String, usize)>)> = Vec::new();
    for cap in color_re().captures_iter(txt) {
        let Some(full) = cap.get(0) else { continue };
        let window = &txt[back_chars(txt, full.start(), 2)..forward_chars(txt, full.end(), 2)];
        if NOVEL_COLOR_NOT.iter().any(|w| window.contains(w)) {
            continue;
        }
        let col = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let noun = cap.get(2).map(|m| m.as_str()).unwrap_or("");
        let fam = color_fam(col);
        let pos = full.start();
        let idx = match seen.iter().position(|(n, _)| n == noun) {
            Some(i) => i,
            None => {
                seen.push((noun.to_string(), Vec::new()));
                seen.len() - 1
            }
        };
        if !seen[idx].1.iter().any(|(f, _)| f == fam) {
            seen[idx].1.push((fam.to_string(), pos));
        }
    }
    for (noun, fams) in &seen {
        if fams.len() < 2 {
            continue;
        }
        let pos: Vec<usize> = fams.iter().map(|(_, p)| *p).collect();
        let fam_txt = fams
            .iter()
            .map(|(f, _)| f.as_str())
            .collect::<Vec<_>>()
            .join("／");
        out.push(json!({
            "kind": "道具变色",
            "msg": format!("同一件「{}」前后写了 {} 两种颜色，物件属性写定了就不许变", noun, fam_txt),
            "quotes": [_novel_sent(txt, pos[0]), _novel_sent(txt, pos[1])],
        }));
    }
    // ③ 钩子有没有写到：整章都没有才提醒。
    if !hook.is_empty() && !novel_hook_in_text(txt, hook) {
        out.push(json!({
            "kind": "章末钩子",
            "msg": format!("这一章没写到任务单里的钩子「{}」——正文哪一段写到了都行，整章都没有才提这一句", hook),
            "quotes": [],
        }));
    }
    // ④ 贴标签：任务单里那个情绪词，正文里写成「这就是“松”」「这就叫“紧”」这种下定义句。
    let mut seen_mood: HashSet<String> = HashSet::new();
    for m0 in moods {
        let m = m0.trim().to_string();
        if m.is_empty() || seen_mood.contains(&m) {
            continue;
        }
        seen_mood.insert(m.clone());
        let pat = format!(r#"这(?:就是|就叫)[「“"‘']?{}"#, regex::escape(&m));
        if let Ok(re) = Regex::new(&pat) {
            if let Some(hit) = re.find(txt) {
                out.push(json!({
                    "kind": "贴标签",
                    "msg": format!("『这就是“{}”』——心情不许直接写出来，要用动作演", m),
                    "quotes": [_novel_sent(txt, hit.start())],
                }));
            }
        }
    }
    // ⑤ 转场核对 + ⑥ 吞章核对：只有递了分镜才核。
    let raw_rows: Vec<Value> = match sb {
        Some(Value::Object(o)) => o
            .get("rows")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    let _sb_rows: Vec<Value> = raw_rows.into_iter().filter(|r| r.is_object()).collect();
    if !_sb_rows.is_empty() {
        let _evs: Vec<String> = events.map(|e| e.to_vec()).unwrap_or_default();
        let _ev_rows: Vec<String> = _sb_rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                if i < _evs.len() {
                    _evs[i].clone()
                } else {
                    r.get("event")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                }
            })
            .collect();
        let spans: Vec<Option<(usize, usize)>> = match _novel_seg_spans(txt, segs) {
            Some(v) if !v.is_empty() => v.into_iter().map(Some).collect(),
            _ => novel_scene_spans(txt, &_ev_rows),
        };
        let anchors = novel_end_anchor(txt, 3);
        let _pres = novel_scene_find(txt, &_ev_rows, Some(&_sb_rows), Some(moods), Some(&anchors));
        let mut prev_idx: Option<usize> = None;
        for (idx, r) in _sb_rows.iter().enumerate() {
            let k = idx + 1;
            let sp = spans.get(idx).copied().flatten();
            let Some(sp) = sp else {
                let pres = _pres
                    .get(idx)
                    .copied()
                    .unwrap_or((false, false, false, false));
                if !(pres.0 || pres.1 || pres.2 || pres.3) {
                    out.push(json!({
                        "kind": "转场",
                        "msg": format!("第 {} 场在正文里定位不到，没核", k),
                        "quotes": [],
                    }));
                }
                prev_idx = Some(idx);
                continue;
            };
            if let Some(pi) = prev_idx {
                let prev_row = &_sb_rows[pi];
                let time_raw = jstr(r.get("time"));
                let time0 = jstr(prev_row.get("time"));
                let t1: String = time_raw
                    .split('（')
                    .next()
                    .unwrap_or("")
                    .split('(')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let t0: String = time0
                    .split('（')
                    .next()
                    .unwrap_or("")
                    .split('(')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let p1 = jstr(r.get("place")).trim().to_string();
                let p0 = jstr(prev_row.get("place")).trim().to_string();
                let win = &txt[sp.0..forward_chars(txt, sp.0, 150)];
                let tr = jstr(r.get("transition")).trim().to_string();
                let t_miss = !t1.is_empty()
                    && !trans_near_re().is_match(&t1)
                    && t1 != t0
                    && !_novel_time_clue(win, &time_raw);
                let _pc: String = p1
                    .chars()
                    .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
                    .collect();
                let pc_chars: Vec<char> = _pc.chars().collect();
                let mut pws: Vec<String> = Vec::new();
                for w in [3usize, 4] {
                    if pc_chars.len() >= w {
                        for i in 0..=(pc_chars.len() - w) {
                            let s: String = pc_chars[i..i + w].iter().collect();
                            if !pws.contains(&s) {
                                pws.push(s);
                            }
                        }
                    }
                }
                if pc_chars.len() >= 2 && pws.is_empty() {
                    pws.push(_pc.clone());
                }
                let p_need = !p1.is_empty() && p1 != "（没定）" && p1 != p0 && !pws.is_empty();
                let p_hit = !pws.is_empty() && pws.iter().any(|w| win.contains(w.as_str()));
                let mut miss = t_miss || (p_need && !p_hit);
                if t_miss && p_need && p_hit && !tr.is_empty() && tr != "直接接" {
                    miss = false;
                }
                if miss {
                    let q = take_chars(&_novel_sent(txt, sp.0), 40);
                    let tt = if t1.is_empty() {
                        "紧接着".to_string()
                    } else {
                        t1.clone()
                    };
                    let pp = if p1.is_empty() {
                        "（没定）".to_string()
                    } else {
                        p1.clone()
                    };
                    out.push(json!({
                        "kind": "转场",
                        "msg": format!("转场缺线索：分镜要『{}／{}』，这一场开头 150 字里没有时间或地点变化的痕迹", tt, pp),
                        "quotes": [q],
                    }));
                }
                let who_vec = |r: &Value| -> Vec<String> {
                    r.get("who")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str())
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect()
                        })
                        .unwrap_or_default()
                };
                let prev_who = who_vec(prev_row);
                let cur_who = who_vec(r);
                let new_who: Vec<String> = cur_who
                    .into_iter()
                    .filter(|nm| !prev_who.contains(nm))
                    .collect();
                if !new_who.is_empty() {
                    let named = new_who
                        .iter()
                        .any(|nm| win.contains(nm.as_str()) || tr.contains(nm.as_str()));
                    if !named {
                        out.push(json!({
                            "kind": "转场",
                            "msg": format!("场景转换缺人物进出线索：本场新出现『{}』，开头没有交代怎么到场/加入", new_who.join("、")),
                            "quotes": [take_chars(&_novel_sent(txt, sp.0), 40)],
                        }));
                    }
                }
            }
            prev_idx = Some(idx);
        }
        // ⑥ 吞章核对：≥3 场且全定位到才算；某一场占全章七成以上＝这一天的戏写太满。
        if _sb_rows.len() >= 3 && spans.iter().all(|s| s.is_some()) {
            let seg: Vec<i64> = spans
                .iter()
                .map(|sp| {
                    let (s, e) = sp.unwrap();
                    no_ws_len(&txt[s..e]) as i64
                })
                .collect();
            let tot: i64 = seg.iter().sum();
            let pct: Vec<i64> = if tot != 0 {
                seg.iter()
                    .map(|&x| ((100.0 * x as f64) / tot as f64).round() as i64)
                    .collect()
            } else {
                Vec::new()
            };
            for (ki, &p) in pct.iter().enumerate() {
                if p > 70 {
                    let others: Vec<i64> = pct
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != ki)
                        .map(|(_, &x)| x)
                        .collect();
                    let max_other = others.iter().copied().max().unwrap_or(0);
                    let words_row = _sb_rows
                        .get(ki)
                        .and_then(|r| r.get("words"))
                        .map(to_i64_val)
                        .unwrap_or(0);
                    let note = pct
                        .iter()
                        .enumerate()
                        .map(|(i, &x)| format!("{}:{}%", i + 1, x))
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push(json!({
                        "kind": "吞章",
                        "msg": format!(
                            "吞章：第 {} 场约占 {}%（其余每场 ≤{}%），分镜给它预算的是 {} 字——这一天的戏写太满了",
                            ki + 1,
                            p,
                            max_other,
                            words_row
                        ),
                        "quotes": [],
                        "note": format!("各场占比：{}", note),
                    }));
                    break;
                }
            }
        }
    }
    out
}

fn novel_cross_chapter_breaks(name: &str, n: i64, body: &str, rows: &[Value]) -> Vec<Value> {
    if n <= 1 || rows.is_empty() {
        return Vec::new();
    }
    let (psec, _pfp, _pk) = _novel_storyboard_load(name, n - 1);
    let prs = _novel_storyboard_parse_table(&psec);
    let Some(prev) = prs.last() else {
        return Vec::new();
    };
    let cur = &rows[0];
    let clean_t = |s: &str| {
        s.split('（')
            .next()
            .unwrap_or("")
            .split('(')
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let t0 = clean_t(prev.get("time").and_then(Value::as_str).unwrap_or(""));
    let p0 = prev
        .get("place")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let raw_t1 = cur
        .get("time")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let t1 = clean_t(&raw_t1);
    let p1 = cur
        .get("place")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let same_t = t0 == t1 && t0 != "紧接着";
    let same_p = p0 == p1 || p1.is_empty() || p1 == "（没定）";
    if same_t && same_p {
        return Vec::new();
    }
    let txt = body.trim_start();
    let after_title = match txt.find('\n') {
        Some(i) => &txt[i + 1..],
        None => txt,
    };
    let win = take_chars(after_title.trim_start(), 240);
    let has_time = _novel_time_clue(&win, &raw_t1) || trans_near_re().is_match(&win);
    let p_chars: String = p1
        .chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect();
    let mut p_hit = false;
    let pc: Vec<char> = p_chars.chars().collect();
    for w in [2usize, 3, 4] {
        if pc.len() >= w {
            for i in 0..=(pc.len() - w) {
                let s: String = pc[i..i + w].iter().collect();
                if win.contains(&s) {
                    p_hit = true;
                    break;
                }
            }
        }
        if p_hit {
            break;
        }
    }
    if has_time || p_hit {
        return Vec::new();
    }
    vec![json!({
        "kind": "跨章转场",
        "msg": format!(
            "跨章转场缺接口：上一章结尾『{}／{}』，本章第1场『{}／{}』，开头没有用简短时间跳转或过场句作接口，像是直接硬切场景",
            if t0.is_empty() { "时间未定" } else { &t0 },
            if p0.is_empty() { "地点未定" } else { &p0 },
            if t1.is_empty() { "时间未定" } else { &t1 },
            if p1.is_empty() { "地点未定" } else { &p1 }
        ),
        "quotes": [_novel_sent(txt, 0)],
    })]
}

/// 旧版 `novel_break_report`：断裂核对结果 → 给作者看的那段报告。
pub fn novel_break_report(breaks: &[Value]) -> String {
    if breaks.is_empty() {
        return String::new();
    }
    let mut out: Vec<String> = vec![format!(
        "\n⚠ 这一章有 {} 处前后接不上（程序按字面核对出来的，不是模型自己说的）：",
        breaks.len()
    )];
    for b in breaks {
        let kind = b.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let msg0 = b.get("msg").and_then(|v| v.as_str()).unwrap_or("");
        let prefix = format!("{}：", kind);
        let msg = msg0.strip_prefix(&prefix).unwrap_or(msg0);
        out.push(format!("· {}：{}", kind, msg));
        if let Some(qs) = b.get("quotes").and_then(|v| v.as_array()) {
            for q in qs {
                if let Some(s) = q.as_str() {
                    if !s.is_empty() {
                        out.push(format!("    原句：{}", take_chars(s, 80)));
                    }
                }
            }
        }
        if let Some(note) = b.get("note") {
            let truthy = match note {
                Value::Null => false,
                Value::Bool(bv) => *bv,
                Value::String(s) => !s.is_empty(),
                Value::Array(a) => !a.is_empty(),
                Value::Object(o) => !o.is_empty(),
                Value::Number(_) => true,
            };
            if truthy {
                let n = match note {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                out.push(n);
            }
        }
    }
    out.push(
        "这一章照常保存。要修就选中它点「让模型改…」，把上面这几条原样贴进要求框。".to_string(),
    );
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// 旧版 `novel_break_note`：三个落盘口共用的接法：有断裂就往报告里追一段，同时写进 act-novel.log。
#[allow(clippy::too_many_arguments)]
pub fn novel_break_note(
    name: &str,
    n: i64,
    body: &str,
    c: Option<&Value>,
    task: Option<&Value>,
    sb: Option<&Value>,
    segs: Option<&[String]>,
) -> String {
    let c_owned: Value;
    let c_ref: &Value = match c {
        Some(x) => x,
        None => {
            c_owned = novel_context(name);
            &c_owned
        }
    };
    let task_owned: Option<Value>;
    let task_ref: Option<&Value> = match task {
        Some(t) => Some(t),
        None => {
            task_owned = novel_plan_task_of(name, n, None);
            task_owned.as_ref()
        }
    };
    let mut rows_val: Option<Value> = match sb {
        None => None,
        Some(Value::Object(m)) => m.get("rows").cloned(),
        Some(other) => Some(other.clone()),
    };
    if rows_val.is_none() {
        let (sb_body, _fp, _kind) = _novel_storyboard_load(name, n);
        rows_val = Some(Value::Array(_novel_storyboard_parse_table(&sb_body)));
    }
    // 任务单的情绪词（按场的＋整章弧线）递给第 ④ 条核对。
    let mut t_moods: Vec<String> = task_ref
        .and_then(|t| t.get("moods"))
        .and_then(|m| m.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default();
    if t_moods.is_empty() {
        if let Some(m) = task_ref
            .and_then(|t| t.get("mood"))
            .and_then(|v| v.as_str())
        {
            if !m.is_empty() {
                t_moods = vec![m.to_string()];
            }
        }
    }
    let hook = task_ref
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let events_vec: Vec<String> = task_ref
        .and_then(|t| t.get("events"))
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let events_opt = if events_vec.is_empty() {
        None
    } else {
        Some(events_vec.as_slice())
    };
    let people = state_people(c_ref.get("人物状态").and_then(|v| v.as_str()).unwrap_or(""));
    let mut br = novel_break_scan(
        body,
        &people,
        hook,
        &t_moods,
        rows_val.as_ref(),
        events_opt,
        segs,
    );
    if let Some(Value::Array(rows)) = rows_val.as_ref() {
        br.extend(novel_cross_chapter_breaks(name, n, body, rows));
    }
    // 文风偏移（2026-12-04）：有上一章全文才量一遍，只提醒不拦。
    let (prev_txt, _drift_prev_note): (String, String) = novel_prev_chapter_block(name, n, 8000);
    let drift: Vec<String> = if !prev_txt.is_empty() {
        novel_style_drift(&prev_txt, body)
    } else {
        Vec::new()
    };
    if br.is_empty() && drift.is_empty() && prev_txt.is_empty() {
        return String::new();
    }
    if !br.is_empty() {
        let joined = br
            .iter()
            .map(|b| {
                b.get("msg")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("；");
        act_log(
            "小说工坊",
            &format!("‖ 断裂核对（第 {} 章）：{}", n, joined),
        );
    }
    let mut rep = if !br.is_empty() {
        novel_break_report(&br)
    } else {
        String::new()
    };
    if !prev_txt.is_empty() {
        let line = format!(
            "文风偏移（以上章为尺）：{}",
            if drift.is_empty() {
                "无".to_string()
            } else {
                drift.join("；")
            }
        );
        rep = if !rep.is_empty() {
            format!("{}\n{}\n", rep.trim_end_matches('\n'), line)
        } else {
            format!("{}\n", line)
        };
        if !drift.is_empty() {
            act_log("小说工坊", &format!("‖ {}", line));
        }
    }
    rep
}

// ---------------------------------------------------------------- 书锁（旧版 novel_book_lock）

thread_local! {
    static NOVEL_LOCKS_OWNED: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

/// 旧版 `novel_book_lock` 的守卫：持有书目录里 `.写.lock` 的 File，Drop 时解锁。
pub struct NovelBookLock {
    file: Option<std::fs::File>,
    name: String,
    reent: bool,
}

impl NovelBookLock {
    /// 是否拿到了锁（拿到才返回守卫；拿不到由 Err 报）。
    pub fn got(&self) -> bool {
        true
    }
}

impl Drop for NovelBookLock {
    fn drop(&mut self) {
        NOVEL_LOCKS_OWNED.with(|m| {
            let mut m = m.borrow_mut();
            let remove = match m.get_mut(&self.name) {
                Some(c) => {
                    if *c > 1 {
                        *c -= 1;
                        false
                    } else {
                        true
                    }
                }
                None => false,
            };
            if remove {
                m.remove(&self.name);
            }
        });
        if !self.reent {
            if let Some(f) = self.file.take() {
                let _ = f.unlock();
            }
        }
    }
}

/// 旧版 `novel_book_lock(name, block=False)` contextmanager：同一本书同时只能有一路在写。
/// 同一线程重入放行（写章途中会自动更新记忆）；不同线程、不同进程都得排队。
/// 拿不到锁返回 Err（错误文案＝旧版 NOVEL_LOCK_MSG 换书名）。
pub fn novel_book_lock(name: &str, block: bool) -> Result<NovelBookLock, String> {
    let reent = NOVEL_LOCKS_OWNED.with(|m| m.borrow().get(name).copied().unwrap_or(0) > 0);
    if reent {
        NOVEL_LOCKS_OWNED.with(|m| {
            *m.borrow_mut().entry(name.to_string()).or_insert(0) += 1;
        });
        return Ok(NovelBookLock {
            file: None,
            name: name.to_string(),
            reent: true,
        });
    }
    let dir = _novel_dir(name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    let f = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(LOCK_FILE))
        .map_err(|e| format!("打开书锁失败：{e}"))?;
    let locked = if block {
        f.lock().is_ok()
    } else {
        f.try_lock().is_ok()
    };
    if !locked {
        return Err(novel_lock_msg(name));
    }
    NOVEL_LOCKS_OWNED.with(|m| {
        *m.borrow_mut().entry(name.to_string()).or_insert(0) += 1;
    });
    Ok(NovelBookLock {
        file: Some(f),
        name: name.to_string(),
        reent: false,
    })
}

/// 旧版 `novel_write_chapter`：写下一章的入口（拿书锁 → 对删章残留 → 调 `_novel_write_chapter`）。
pub fn novel_write_chapter(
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
    let guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(msg) => {
            act_log("小说工坊", &format!("✗ {}", msg));
            return (false, msg);
        }
    };
    let _ = guard.got();
    // 开写前先对一遍删章残留（12-12 他定的：删了章不能留下还在喂模型的残留）。
    let _nxt: Option<u64> = novel_context(name).get("next_no").and_then(|v| v.as_u64());
    let _rm = novel_audit_residue(name, _nxt);
    if !_rm.is_empty() {
        act_log("小说工坊", &format!("‖ 开写前{}", _rm));
    }
    let out = _novel_write_chapter(
        name,
        note,
        words,
        progress,
        hint,
        style_ref,
        stop,
        confirm,
        ask,
        revise,
        draft_review,
    );
    drop(guard);
    out
}
