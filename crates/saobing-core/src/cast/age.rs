//! cast::age —— 年龄来源标记、明确值优先并表、年龄锚点与按故事日机械推算。
//! 程序在这里只做两件事：字符串里的算术（加岁）与来源初判（cue 里有没有「N 岁」这类字面线索）。
//! 「这句话写的是谁的年龄」「原文到底有没有明写」仍然交模型判断，程序不用词表做语义裁决。
use super::*;

/// 一年近似天数：与 `novel::story_day_label` 的 (day-1)/365 口径一致。
pub const AGE_DAYS_PER_YEAR: i64 = 365;
pub const AGE_SRC_EXPLICIT: &str = "explicit";
pub const AGE_SRC_INFERRED: &str = "inferred";

/// 年龄串自己带约数/区间记号 → 只当推断值。
pub fn cast_age_is_approx(age: &str) -> bool {
    let t = age.trim();
    if t.is_empty() || t.contains("不详") || t.contains("不明") || t.contains("未知") {
        return true;
    }
    if t.chars().any(|c| {
        matches!(
            c,
            '约' | '许' | '余' | '来' | '-' | '~' | '～' | '—' | '–' | '+' | '≥' | '≤'
        )
    }) {
        return true;
    }
    t.contains("左右") || t.contains("上下") || t.contains("出头") || t.contains("来岁")
}

/// 可用于年龄字面的中文数字字符集（纯字面，不做语义判断）。
const CN_AGE_CHARS: &str = "零一二三四五六七八九两十百";

/// 整串中文数字的字面解析：只接受由 `零一二三四五六七八九两十百` 组成的串，
/// 覆盖 0..=999（一…九、十、十一…十九、二十…九十九、一百…九百九十九，两＝2）。
/// 含其它字符、量位重复（如「十五六」这类含糊说法）、越界一律 None。
pub fn cast_age_cn_parse(t: &str) -> Option<i64> {
    let s: String = t.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return None;
    }
    let digit = |c: char| -> Option<i64> {
        Some(match c {
            '零' => 0,
            '一' => 1,
            '二' => 2,
            '两' => 2,
            '三' => 3,
            '四' => 4,
            '五' => 5,
            '六' => 6,
            '七' => 7,
            '八' => 8,
            '九' => 9,
            _ => return None,
        })
    };
    let unit = |c: char| -> Option<i64> {
        Some(match c {
            '十' => 10,
            '百' => 100,
            _ => return None,
        })
    };
    let mut sec = 0i64; // 已结算到量位的部分
    let mut cur = 0i64; // 待结算的个位数字
    let mut prev_digit: Option<i64> = None;
    let mut prev_unit = false;
    for c in s.chars() {
        if !CN_AGE_CHARS.contains(c) {
            return None;
        }
        if let Some(u) = unit(c) {
            if prev_unit {
                return None;
            }
            // 省写的量位（「十岁」「百岁」）按 1 个量位算
            let m = if cur == 0 { 1 } else { cur };
            if u == 100 {
                sec = m * 100;
            } else {
                sec += m * 10;
            }
            cur = 0;
            prev_digit = None;
            prev_unit = true;
        } else {
            let d = digit(c)?;
            // 连续两个数字只允许「零」占位（一百零五），否则是含糊说法（十五六）
            if let Some(p) = prev_digit {
                if p != 0 {
                    return None;
                }
            }
            cur = d;
            prev_digit = Some(d);
            prev_unit = false;
        }
    }
    let total = sec + cur;
    if total < 0 || total > 999 {
        return None;
    }
    Some(total)
}

/// 0..=999 的中文数字字面渲染（供扫描时回找原句）；超范围 None。
pub fn cast_age_cn_render(n: i64) -> Option<String> {
    if n < 0 || n > 999 {
        return None;
    }
    const D: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    let h = (n / 100) as usize;
    let t = ((n / 10) % 10) as usize;
    let o = (n % 10) as usize;
    let mut out = String::new();
    if h > 0 {
        out.push_str(D[h]);
        out.push('百');
    }
    if t > 0 {
        // 十X 而不是 一十X（原话里更常见），百位以上照写
        if !(h == 0 && t == 1) {
            out.push_str(D[t]);
        }
        out.push('十');
    } else if h > 0 && o > 0 {
        out.push('零');
    }
    if o > 0 {
        out.push_str(D[o]);
    }
    if out.is_empty() {
        out.push_str("零");
    }
    Some(out)
}

/// 年龄值取数字：纯 ASCII 裸值 → parse；否则取紧跟「岁」的字面值；否则整串按中文数字解析。
pub fn cast_age_value_num(age: &str) -> Option<i64> {
    let t: String = age.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    if t.chars().all(|c| c.is_ascii_digit()) {
        return t.parse::<i64>().ok();
    }
    if let Some(n) = cast_age_digit_before_sui(&t) {
        return Some(n);
    }
    cast_age_cn_parse(&t)
}

/// 明写年龄的机械前缀（`SCAN_PROMPT` 规则 3.1 已承诺这些形式算明写）：数字串紧贴其后即可，不要求后接「岁」。
const CN_AGE_PREFIX: [&str; 4] = ["年方", "年满", "年仅", "年已"];

/// 数字串起点之前（可隔空白）是否以「年方/年满/年仅/年已」结尾。纯字面比对，不猜语义。
fn cast_age_nian_prefix_before(head: &[char]) -> bool {
    let Some(last) = head.iter().rposition(|c| !c.is_whitespace()) else {
        return false;
    };
    if last < 1 {
        return false;
    }
    let tail: String = head[last - 1..=last].iter().collect();
    CN_AGE_PREFIX.contains(&tail.as_str())
}

/// 串里第一个字面年龄整数（机械字面初判，不做归属裁决）：ASCII 与中文数字都认。
/// 命中条件：数字串＋可选空白＋紧跟「岁」或「周岁」；或数字串前紧邻（可隔空白）「年方/年满/年仅/年已」前缀（不要求后接「岁」）。
/// 仍不放宽成「出现任意『岁』字就算」，也不引入人名/关系/剧情词表。
pub fn cast_age_digit_before_sui(t: &str) -> Option<i64> {
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0usize;
    while i < cs.len() {
        if cs[i].is_ascii_digit() {
            let mut j = i;
            while j < cs.len() && cs[j].is_ascii_digit() {
                j += 1;
            }
            if cast_age_literal_hit(&cs, i, j) {
                if let Ok(n) = cs[i..j].iter().collect::<String>().parse::<i64>() {
                    return Some(n);
                }
            }
            i = j;
        } else if CN_AGE_CHARS.contains(cs[i]) {
            let mut j = i;
            while j < cs.len() && CN_AGE_CHARS.contains(cs[j]) {
                j += 1;
            }
            if cast_age_literal_hit(&cs, i, j) {
                let run: String = cs[i..j].iter().collect();
                if let Some(n) = cast_age_cn_parse(&run) {
                    return Some(n);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    None
}

/// 一趟扫描共用的命中判定：先看后缀「岁/周岁」（按串顺序判，避免把「周岁」里的「岁」当单字命中），再看「年方/年满/年仅/年已」前缀。
fn cast_age_literal_hit(cs: &[char], i: usize, j: usize) -> bool {
    let mut k = j;
    while k < cs.len() && cs[k].is_whitespace() {
        k += 1;
    }
    if k < cs.len() && cs[k] == '岁' {
        return true;
    }
    if k + 1 < cs.len() && cs[k] == '周' && cs[k + 1] == '岁' {
        return true;
    }
    cast_age_nian_prefix_before(&cs[..i])
}

/// 年龄来源初判：值本身是精确数＋依据里有**与该值相等的**字面「N 岁」→ explicit；否则 inferred。
/// 只是打标记，谁真的写了年龄仍由模型与人工复核裁定（依据里出现别人的年龄句仍会标 explicit）。
pub fn cast_age_src_of(age: &str, cues: &[String]) -> &'static str {
    let a = age.trim();
    if a.is_empty() || cast_age_is_approx(a) {
        return AGE_SRC_INFERRED;
    }
    let bare_number = {
        let t: String = a.chars().filter(|c| !c.is_whitespace()).collect();
        t.chars().all(|c| c.is_ascii_digit()) || cast_age_digit_before_sui(&t).is_some()
    };
    if !bare_number {
        return AGE_SRC_INFERRED;
    }
    let Some(n) = cast_age_value_num(a) else {
        return AGE_SRC_INFERRED;
    };
    if cues.iter().any(|c| cast_age_digit_before_sui(c) == Some(n)) {
        return AGE_SRC_EXPLICIT;
    }
    AGE_SRC_INFERRED
}

/// 年龄串机械加岁：只动紧跟「岁」的数字，或整串就是纯数字/区间的裸值；其余原样返回。
pub fn cast_age_shift(age: &str, years: i64) -> String {
    if years == 0 {
        return age.to_string();
    }
    let t = age.trim();
    if t.is_empty() {
        return age.to_string();
    }
    let cs: Vec<char> = t.chars().collect();
    let is_range_sep = |c: char| matches!(c, '-' | '~' | '～' | '—' | '–' | '至');
    // 切成「数字段／非数字段」交替的 token，从后往前判定哪些数字该加岁
    let mut toks: Vec<(bool, usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < cs.len() {
        let dig = cs[i].is_ascii_digit();
        let mut j = i;
        while j < cs.len() && cs[j].is_ascii_digit() == dig {
            j += 1;
        }
        toks.push((dig, i, j));
        i = j;
    }
    let bare = !cs.contains(&'岁')
        && toks.iter().any(|(d, _, _)| *d)
        && toks.iter().all(|(d, a, b)| {
            *d || cs[*a..*b]
                .iter()
                .all(|c| is_range_sep(*c) || c.is_whitespace())
        });
    let mut shift: Vec<bool> = vec![false; toks.len()];
    for k in (0..toks.len()).rev() {
        if !toks[k].0 {
            continue;
        }
        let mut m = k + 1;
        while m < toks.len() && cs[toks[m].1..toks[m].2].iter().all(|c| c.is_whitespace()) {
            m += 1;
        }
        if m < toks.len() && cs[toks[m].1] == '岁' {
            shift[k] = true;
            continue;
        }
        if m < toks.len()
            && !toks[m].0
            && cs[toks[m].1..toks[m].2].iter().all(|c| is_range_sep(*c))
            && m + 1 < toks.len()
            && shift[m + 1]
        {
            shift[k] = true;
            continue;
        }
        if bare {
            shift[k] = true;
        }
    }
    let mut out = String::with_capacity(t.len() + 4);
    for (k, (dig, a, b)) in toks.iter().enumerate() {
        let seg: String = cs[*a..*b].iter().collect();
        if !dig || !shift[k] {
            out.push_str(&seg);
            continue;
        }
        let n: i64 = seg.parse().unwrap_or(0);
        out.push_str(&(n + years).max(0).to_string());
    }
    out
}

/// 经过的整年数（只向前推，不倒退）。
pub fn cast_age_elapsed(anchor_day: i64, cur_day: i64) -> i64 {
    if anchor_day <= 0 || cur_day <= anchor_day {
        return 0;
    }
    (cur_day - anchor_day) / AGE_DAYS_PER_YEAR
}

/// 并表年龄：明确值优先于推断值；同为明确值时后到覆盖先到；推断值永不压明确值。
/// 只改 `age`/`age_src`，cue 的合并由各调用方自己保留（双方依据都留着）。
pub fn cast_age_union(rec: &mut Value, new_age: &str, new_cues: &[String]) -> bool {
    let incoming = new_age.trim().to_string();
    if incoming.is_empty() || incoming == "不详" {
        return false;
    }
    let cur = s(rec, "age").trim().to_string();
    let nsrc = cast_age_src_of(&incoming, new_cues);
    if cur.is_empty() {
        rec["age"] = json!(incoming);
        rec["age_src"] = json!(nsrc);
        // 首写也存年龄依据（与覆盖分支同规则）：不然 explicit 标记没有字面证据，收尾自愈会误降
        if let Some(c) = new_cues
            .iter()
            .find(|c| !c.trim().is_empty() && cast_age_digit_before_sui(c).is_some())
        {
            let mut cs = str_arr(rec, "cues");
            if !cs.iter().any(|x| x == c) && cs.len() < 5 {
                cs.push(c.clone());
                rec["cues"] = json!(cs);
            }
        }
        return true;
    }
    let csrc_raw = s(rec, "age_src");
    let src_missing = csrc_raw.is_empty();
    let csrc = if src_missing {
        cast_age_src_of(&cur, &str_arr(rec, "cues")).to_string()
    } else {
        csrc_raw.clone()
    };
    let cur_approx = cast_age_is_approx(&cur);
    let new_approx = cast_age_is_approx(&incoming);
    let win = if nsrc == AGE_SRC_EXPLICIT && (csrc != AGE_SRC_EXPLICIT || cur_approx) {
        true
    } else if nsrc == AGE_SRC_EXPLICIT && csrc == AGE_SRC_EXPLICIT && !new_approx && incoming != cur
    {
        true
    } else {
        false
    };
    if !win {
        if csrc_raw.is_empty() {
            rec["age_src"] = json!(csrc);
        }
        return false;
    }
    rec["age"] = json!(incoming);
    rec["age_src"] = json!(nsrc);
    if let Some(c) = new_cues
        .iter()
        .find(|c| !c.trim().is_empty() && cast_age_digit_before_sui(c).is_some())
    {
        let mut cs = str_arr(rec, "cues");
        if !cs.iter().any(|x| x == c) && cs.len() < 5 {
            cs.push(c.clone());
            rec["cues"] = json!(cs);
        }
    }
    true
}

/// 错标自愈：age_src 是 explicit、年龄有数字，但 cues 里没有一条字面年龄等于它 → 降回 inferred 待复核。
/// 只记人名与固定措辞，不带书名与正文。返回被降的人的备注列表。
pub fn cast_age_demote_unsupported(cast: &mut Value) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    let Some(ps) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return notes;
    };
    for p in ps.iter_mut() {
        if s(p, "age_src") != AGE_SRC_EXPLICIT {
            continue;
        }
        let age = s(p, "age");
        let Some(n) = cast_age_value_num(&age) else {
            continue;
        };
        let cues = str_arr(p, "cues");
        if cues.iter().any(|c| cast_age_digit_before_sui(c) == Some(n)) {
            continue;
        }
        p["age_src"] = json!(AGE_SRC_INFERRED);
        let nm = cast_short(&s(p, "name"), 12);
        notes.push(format!("{nm}：明写标记无字面依据，降回推断待复核"));
    }
    notes
}

/// 打锚点：把「这个年龄值成立于哪一天／哪一章」钉住。day≤0 视为未知不写。
/// `age_base`（出场年龄快照）只写一次，之后不覆盖。
pub fn cast_age_pin(rec: &mut Value, day: i64, no: i64) {
    if day <= 0 {
        return;
    }
    if s(rec, "age_base").trim().is_empty() {
        let a = s(rec, "age").trim().to_string();
        if !a.is_empty() {
            rec["age_base"] = json!(a);
        }
    }
    rec["age_anchor_day"] = json!(day);
    if no > 0 {
        rec["age_anchor_no"] = json!(no);
    }
}

/// 单个人的推算当前年龄：锚点缺失或没跨年 → 原值照抄。
pub fn cast_age_now_of(rec: &Value, cur_day: i64) -> String {
    let a = s(rec, "age").trim().to_string();
    if a.is_empty() {
        return String::new();
    }
    let anchor = i64_of(rec, "age_anchor_day");
    let base = if anchor > 0 { anchor } else { cur_day };
    let elapsed = cast_age_elapsed(base, cur_day);
    if elapsed <= 0 {
        return a;
    }
    cast_age_shift(&a, elapsed)
}

/// 注入用的一行年龄：优先用程序推算好的 `age_now`，并带出锚点与来源标记。
pub fn cast_age_cell(rec: &Value) -> String {
    let a = s(rec, "age").trim().to_string();
    if a.is_empty() {
        return String::new();
    }
    let now = {
        let n = s(rec, "age_now").trim().to_string();
        if n.is_empty() { a.clone() } else { n }
    };
    let anchor_no = i64_of(rec, "age_anchor_no");
    let anchor_day = i64_of(rec, "age_anchor_day");
    let mut seg = now.clone();
    let mut tail: Vec<String> = Vec::new();
    if now != a {
        tail.push(format!("出场时{a}"));
    }
    if anchor_no > 0 {
        tail.push(format!("年龄按第{anchor_no}章起算"));
    } else if anchor_day > 0 {
        tail.push(format!("年龄按第{anchor_day}天起算"));
    }
    if s(rec, "age_src") == AGE_SRC_INFERRED {
        tail.push("推断值".to_string());
    }
    if !tail.is_empty() {
        seg += &format!("（{}）", tail.join("｜"));
    }
    seg
}

/// 时间线时钟：有已发生节点才给当前故事日；节点为空（新书没写章／时间线缺失）返回 None → 停推。
pub fn cast_story_clock(novel_root: &Path, name: &str) -> Option<(i64, i64)> {
    let d = novel::book_dir(novel_root, name);
    let raw = novel::read(&d.join(novel::TIMELINE_FILE));
    if raw.trim().is_empty() {
        return None;
    }
    let v = serde_json::from_str::<Value>(&raw).ok()?;
    let n = novel::timeline_normalize(v);
    let events = arr(&n, "events");
    if events.is_empty() {
        return None;
    }
    let day = n
        .get("current")
        .and_then(|c| c.get("day"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if day <= 0 {
        return None;
    }
    let no = events
        .iter()
        .map(|e| e.get("chapter").and_then(Value::as_i64).unwrap_or(0))
        .max()
        .unwrap_or(0);
    Some((day, no))
}

/// 某一章对应的故事日（时间线里该章节点的最大故事日）；取不到给当前故事日。
pub fn cast_chapter_story_day(tl: &Value, no: i64, cur_day: i64) -> i64 {
    let mut best = 0i64;
    for e in arr(tl, "events") {
        let ch = e.get("chapter").and_then(Value::as_i64).unwrap_or(0);
        let d = e.get("day").and_then(Value::as_i64).unwrap_or(0);
        if ch == no && d > best {
            best = d;
        }
    }
    if best > 0 { best } else { cur_day }
}

/// 全书年龄推进（机械）：锚点缺失的先按当前故事日打锚（不追溯），跨年的人改写 `age_now`。
/// 只写派生字段 `age_now`/`age_years`，不覆盖 `age`（`age` 始终是锚点值，避免重复加岁）。
pub fn cast_age_advance(cast: &mut Value, cur_day: i64, cur_no: i64) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if cur_day <= 0 {
        return notes;
    }
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return notes;
    };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let a = s(p, "age").trim().to_string();
        if a.is_empty() {
            if p.get("age_now").is_some() {
                p["age_now"] = json!("");
            }
            continue;
        }
        if i64_of(p, "age_anchor_day") <= 0 {
            cast_age_pin(p, cur_day, cur_no);
        }
        let elapsed = cast_age_elapsed(i64_of(p, "age_anchor_day"), cur_day);
        let prev_now = s(p, "age_now").trim().to_string();
        let now = cast_age_now_of(p, cur_day);
        p["age_now"] = json!(now);
        p["age_years"] = json!(elapsed);
        if elapsed > 0 && now != a && prev_now != now {
            notes.push(format!("{}：{a}→{now}（+{elapsed}岁）", s(p, "name")));
        }
    }
    notes
}

/// 导入收口的年龄校正：表里是区间/约数、而逐字校验过的 cue 里另有明确「N 岁」时，用 cue 的值定死。
/// 只在 cue 逐字含本人姓名/别称时才敢换值（避免把别人的年龄安过来）；不改其它已有值。
pub fn cast_age_correct_from_cues(cast: &mut Value) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return notes;
    };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let a = s(p, "age").trim().to_string();
        if a.is_empty() || !cast_age_is_approx(&a) {
            continue;
        }
        let mut names: Vec<String> = vec![cast_short(&s(p, "name"), 12)];
        names.extend(
            str_arr(p, "aliases")
                .into_iter()
                .map(|x| cast_short(&x, 12)),
        );
        names.retain(|x| !x.is_empty());
        let mut hit: Option<i64> = None;
        for cue in str_arr(p, "cues") {
            if names.iter().all(|n| !cue.contains(n.as_str())) {
                continue;
            }
            if let Some(n) = cast_age_digit_before_sui(&cue) {
                hit = Some(n);
                break;
            }
        }
        let Some(n) = hit else { continue };
        let fixed = format!("{n}岁");
        if fixed == a {
            continue;
        }
        p["age"] = json!(fixed);
        p["age_src"] = json!(AGE_SRC_EXPLICIT);
        if s(p, "age_base").trim().is_empty() {
            p["age_base"] = json!(fixed);
        }
        notes.push(format!(
            "{}：{a}→{fixed}（照 cue 里的明确值）",
            s(p, "name")
        ));
    }
    notes
}

/// 人物状态卡的年龄行同步（行级受控补丁）：卡里还是锚点原值、而推算值已经变了，才改数字。
/// 卡里已被模型改成别的值、或写成出生年一类，一律不碰。
pub fn cast_card_age_sync(card: &str, cast: &Value, cur_no: i64) -> (String, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let mut idx: HashMap<String, String> = HashMap::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let base = {
            let b = s(p, "age_base").trim().to_string();
            if b.is_empty() {
                s(p, "age").trim().to_string()
            } else {
                b
            }
        };
        let now = s(p, "age_now").trim().to_string();
        if base.is_empty() || now.is_empty() || base == now {
            continue;
        }
        idx.insert(nm.clone(), format!("{base}\u{1}{now}"));
        for al in str_arr(p, "aliases") {
            let al = cast_short(&al, 12);
            if !al.is_empty() {
                idx.entry(al).or_insert_with(|| format!("{base}\u{1}{now}"));
            }
        }
    }
    if idx.is_empty() {
        return (card.to_string(), notes);
    }
    let mut who = String::new();
    let mut out_lines: Vec<String> = Vec::new();
    for ln in card.lines() {
        let t = ln.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            who = cast_short(rest.trim(), 12);
            out_lines.push(ln.to_string());
            continue;
        }
        if !who.is_empty() && (t.starts_with("- 年龄：") || t.starts_with("- 年龄:")) {
            let Some(pair) = idx.get(&who).cloned() else {
                out_lines.push(ln.to_string());
                continue;
            };
            let (base, now) = pair.split_once('\u{1}').unwrap_or(("", ""));
            let head = if t.starts_with("- 年龄：") {
                "- 年龄："
            } else {
                "- 年龄:"
            };
            let val = t[head.len()..].trim().to_string();
            let changed = if val.contains('岁') {
                cast_age_digit_before_sui(&val).is_some()
                    && cast_age_digit_before_sui(&val) == cast_age_digit_before_sui(base)
            } else {
                let bare: String = val.chars().filter(|c| c.is_ascii_digit()).collect();
                !bare.is_empty() && bare == base.replace("岁", "").trim().to_string()
            };
            if !changed {
                out_lines.push(ln.to_string());
                continue;
            }
            let rest = val
                .rsplit_once('（')
                .map(|(_, y)| format!("（{y}"))
                .unwrap_or_default();
            let new_val = if rest.is_empty() || rest.contains("截至第") {
                format!("{head}{now}（截至第{cur_no}章）")
            } else {
                format!("{head}{now}{rest}")
            };
            out_lines.push(new_val);
            notes.push(format!("{who}：{val}→{now}"));
            continue;
        }
        out_lines.push(ln.to_string());
    }
    let joined = out_lines.join("\n");
    let tail = if card.ends_with('\n') { "\n" } else { "" };
    (format!("{joined}{tail}"), notes)
}

/// 模型这一章改过年龄的人：把锚点挪到本章对应的故事日（避免程序再叠一次年数）。
/// 新进场的人同样就地打锚；其余人的锚点保持不动。
pub fn cast_age_repin_changed(before: &Value, cast: &mut Value, day: i64, no: i64) -> usize {
    if day <= 0 {
        return 0;
    }
    let mut old: HashMap<String, String> = HashMap::new();
    for p in arr(before, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if !nm.is_empty() {
            old.insert(nm, s(p, "age").trim().to_string());
        }
    }
    let mut n = 0usize;
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return 0;
    };
    for p in ppl.iter_mut() {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() || s(p, "age").trim().is_empty() {
            continue;
        }
        let changed = match old.get(&nm) {
            None => true,
            Some(o) => *o != s(p, "age").trim(),
        };
        if changed {
            cast_age_pin(p, day, no);
            n += 1;
        }
    }
    n
}

/// 写章后/建档后的一次年龄同步：先给改过年龄的人挪锚点，再按故事日机械推算所有人的当前年龄。
/// 时间线没有节点（events 为空）时什么都不做（停推），第 1 天照常推。
pub fn cast_age_sync_book(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    chapter_no: i64,
    before: Option<&Value>,
) -> (Vec<String>, Vec<String>) {
    let mut age_notes: Vec<String> = Vec::new();
    let mut card_notes: Vec<String> = Vec::new();
    let Some((day, tl_no)) = cast_story_clock(novel_root, name) else {
        return (age_notes, card_notes);
    };
    let no = if chapter_no > 0 { chapter_no } else { tl_no };
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (age_notes, card_notes);
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (age_notes, card_notes);
    };
    let snap = cast.clone();
    if let Some(b) = before {
        cast_age_repin_changed(b, &mut cast, day, no);
    }
    let demoted = cast_age_demote_unsupported(&mut cast);
    age_notes = cast_age_advance(&mut cast, day, no);
    for d in demoted.into_iter().rev() {
        age_notes.insert(0, d);
    }
    canon_edge_endpoints(&mut cast);
    if cast != snap {
        let _ = save(style_root, &a, &cast);
    }
    if !age_notes.is_empty() {
        let d = novel::book_dir(novel_root, name);
        let p = d.join("人物状态.md");
        let card = novel::read(&p);
        if !card.trim().is_empty() {
            let (new_card, cn) = cast_card_age_sync(&card, &cast, no);
            if !cn.is_empty() && new_card != card {
                let _ = std::fs::write(&p, &new_card);
                card_notes = cn;
            }
        }
    }
    (age_notes, card_notes)
}

/// 注入用的年龄事实速览：一行一个人，带出场锚点与推算当前年龄（人数多也不被整段截掉）。
pub fn cast_age_facts(cast: &Value, cur_day: i64, limit: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let now = {
            let n = s(p, "age_now").trim().to_string();
            if n.is_empty() {
                cast_age_now_of(p, cur_day)
            } else {
                n
            }
        };
        if now.is_empty() {
            continue;
        }
        let base = s(p, "age").trim().to_string();
        let anchor_no = i64_of(p, "age_anchor_no");
        let mut seg = format!("- {nm}：当前{now}");
        if base != now && !base.is_empty() {
            seg += &format!("（出场{base}）");
        }
        if anchor_no > 0 {
            seg += &format!("（年龄锚点第{anchor_no}章）");
        }
        if s(p, "age_src") == AGE_SRC_INFERRED {
            seg += "（推断值）";
        }
        lines.push(seg);
        if lines.len() >= limit {
            break;
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book_with_timeline(tag: &str, tl: &Value) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sb-age-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let d = root.join("测试书");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join(novel::TIMELINE_FILE),
            serde_json::to_string_pretty(tl).unwrap(),
        )
        .unwrap();
        root
    }

    #[test]
    fn 年龄来源初判只认字面线索() {
        assert_eq!(
            cast_age_src_of("12岁", &["甲今年12岁".to_string()]),
            AGE_SRC_EXPLICIT
        );
        assert_eq!(
            cast_age_src_of("12", &["才十二岁".to_string()]),
            AGE_SRC_EXPLICIT
        );
        assert_eq!(
            cast_age_src_of("16-18岁", &["像高中生".to_string()]),
            AGE_SRC_INFERRED
        );
        assert_eq!(
            cast_age_src_of("约30岁", &["她约莫30岁".to_string()]),
            AGE_SRC_INFERRED
        );
        assert_eq!(cast_age_src_of("12岁", &[]), AGE_SRC_INFERRED);
        assert_eq!(
            cast_age_src_of("", &["甲今年12岁".to_string()]),
            AGE_SRC_INFERRED
        );
    }

    #[test]
    fn 中文字面年龄可解析并往返() {
        assert_eq!(cast_age_digit_before_sui("才十二岁"), Some(12));
        // QCK-244 REQ-001：提示词已承诺的明写形式，程序侧同步兑现
        assert_eq!(cast_age_digit_before_sui("年方二十"), Some(20));
        assert_eq!(cast_age_digit_before_sui("年方二十岁"), Some(20));
        assert_eq!(cast_age_digit_before_sui("他今年 12 岁"), Some(12));
        assert_eq!(cast_age_digit_before_sui("年满十二"), Some(12));
        assert_eq!(cast_age_digit_before_sui("三百六十五天"), None);
        assert_eq!(cast_age_digit_before_sui("十二"), None);
        assert_eq!(cast_age_cn_parse("十二"), Some(12));
        assert_eq!(cast_age_cn_parse("二十"), Some(20));
        assert_eq!(cast_age_cn_parse("一百零五"), Some(105));
        assert_eq!(cast_age_cn_parse("两岁"), None);
        assert_eq!(cast_age_cn_parse("两"), Some(2));
        // 含糊说法（连着两个数字）与含其它字符的串都不认
        assert_eq!(cast_age_cn_parse("十五六"), None);
        assert_eq!(cast_age_cn_parse("十几"), None);
        assert_eq!(cast_age_cn_parse("365"), None);
        assert_eq!(cast_age_cn_parse(""), None);
        for n in [12i64, 20, 99, 105, 999] {
            let cn = cast_age_cn_render(n).unwrap();
            assert_eq!(cast_age_cn_parse(&cn), Some(n), "{n}→{cn}");
            assert_eq!(cast_age_digit_before_sui(&format!("{cn}岁")), Some(n));
        }
        assert_eq!(cast_age_cn_render(1000), None);
        assert_eq!(cast_age_cn_render(-1), None);
        assert_eq!(cast_age_value_num("12岁"), Some(12));
        assert_eq!(cast_age_value_num("12"), Some(12));
        assert_eq!(cast_age_value_num("十二岁"), Some(12));
        assert_eq!(cast_age_value_num("不详"), None);
        assert_eq!(cast_age_value_num(""), None);
    }

    #[test]
    fn 来源初判只认与年龄值相等的字面依据() {
        assert_eq!(
            cast_age_src_of("12岁", &["人物甲的12岁生日".to_string()]),
            AGE_SRC_EXPLICIT
        );
        // 归属由模型判，程序只做字面比对
        assert_eq!(
            cast_age_src_of("12岁", &["旁人丁今年12岁".to_string()]),
            AGE_SRC_EXPLICIT
        );
        // 收紧点：依据里有「岁」但数字不等于 12 → 不算明写
        assert_eq!(
            cast_age_src_of("12岁", &["人物甲大概十几岁的样子".to_string()]),
            AGE_SRC_INFERRED
        );
        assert_eq!(
            cast_age_src_of("12岁", &["人物乙今年15岁".to_string()]),
            AGE_SRC_INFERRED
        );
        assert_eq!(
            cast_age_src_of("12岁", &["她看着像高中生".to_string()]),
            AGE_SRC_INFERRED
        );
        assert_eq!(cast_age_src_of("12岁", &[]), AGE_SRC_INFERRED);
        // 中文精确值同样按字面判
        assert_eq!(
            cast_age_src_of("十二岁", &["人物甲才十二岁".to_string()]),
            AGE_SRC_EXPLICIT
        );
        assert_eq!(
            cast_age_src_of("十二岁", &["人物甲才十五岁".to_string()]),
            AGE_SRC_INFERRED
        );
    }

    #[test]
    fn 明写年龄不被推断区间锁死() {
        // 先到推断区间，后到明写（年龄依据单独逐字核过）→ 明写赢
        let mut r = json!({"name": "人物甲", "age": "15~18岁", "age_src": AGE_SRC_INFERRED, "cues": ["她看着像高中生"]});
        assert!(cast_age_union(
            &mut r,
            "12岁",
            &["人物甲的12岁生日".to_string()]
        ));
        assert_eq!(r["age"], "12岁");
        assert_eq!(r["age_src"], AGE_SRC_EXPLICIT);
        // 反向：表里明写，后来推断区间 → 既不覆盖也不降级来源
        let mut r2 = json!({"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物甲的12岁生日"]});
        assert!(!cast_age_union(
            &mut r2,
            "15~18岁",
            &["她看着像高中生".to_string()]
        ));
        assert_eq!(r2["age"], "12岁");
        assert_eq!(r2["age_src"], AGE_SRC_EXPLICIT);
        // 依据里的数字与年龄值不相等 → 不能把推断值洗成明写
        let mut r3 = json!({"name": "人物甲", "age": "15~18岁", "age_src": AGE_SRC_INFERRED, "cues": ["她背着书包上高中"]});
        assert!(!cast_age_union(
            &mut r3,
            "12岁",
            &["人物乙今年15岁".to_string()]
        ));
        assert_eq!(r3["age"], "15~18岁");
        assert_eq!(r3["age_src"], AGE_SRC_INFERRED);
    }

    #[test]
    fn 写章更新按并表裁决落年龄() {
        // 模拟 update.rs 的写章落表路径：新年龄一律先过 cast_age_union
        let mut a = json!({"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物甲今年12岁"]});
        assert!(!cast_age_union(
            &mut a,
            "16-18岁",
            &["她看着像高中生".to_string()]
        ));
        assert_eq!(a["age"], "12岁");
        assert_eq!(a["age_src"], AGE_SRC_EXPLICIT);
        let mut b = json!({"name": "人物甲", "age": "15-18岁", "age_src": AGE_SRC_INFERRED, "cues": ["她背着书包上高中"]});
        assert!(cast_age_union(
            &mut b,
            "12岁",
            &["人物甲今年12岁".to_string()]
        ));
        assert_eq!(b["age"], "12岁");
        assert_eq!(b["age_src"], AGE_SRC_EXPLICIT);
        assert!(str_arr(&b, "cues").iter().any(|x| x == "人物甲今年12岁"));
    }

    #[test]
    fn 并表明确值优先_后到明确覆盖先到明确() {
        // 先到推断区间，后到明确值：明确值赢，双方依据都留着
        let mut r = json!({"name": "人物甲", "age": "15-18岁", "age_src": AGE_SRC_INFERRED, "cues": ["看着像高中生"]});
        assert!(cast_age_union(
            &mut r,
            "12岁",
            &["人物甲今年12岁".to_string()]
        ));
        assert_eq!(r["age"], "12岁");
        assert_eq!(r["age_src"], AGE_SRC_EXPLICIT);
        assert_eq!(r["cues"].as_array().unwrap().len(), 2);
        // 先到明确值，后到推断区间：不覆盖
        let mut r2 = json!({"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物甲今年12岁"]});
        assert!(!cast_age_union(
            &mut r2,
            "16-18岁",
            &["像初中生".to_string()]
        ));
        assert_eq!(r2["age"], "12岁");
        // 两个明确值冲突：后到覆盖先到（以最新原文为准）
        let mut r3 = json!({"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物甲今年12岁"]});
        assert!(cast_age_union(
            &mut r3,
            "15岁",
            &["三年后人物甲15岁".to_string()]
        ));
        assert_eq!(r3["age"], "15岁");
        // 空值与「不详」不参与裁决
        let mut r4 = json!({"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT});
        assert!(!cast_age_union(&mut r4, "不详", &[]));
        assert!(!cast_age_union(&mut r4, "", &[]));
        assert_eq!(r4["age"], "12岁");
    }

    #[test]
    fn 年龄加岁只做字符串算术() {
        assert_eq!(cast_age_shift("12岁", 3), "15岁");
        assert_eq!(cast_age_shift("16-18岁", 2), "18-20岁");
        assert_eq!(cast_age_shift("约30岁", 1), "约31岁");
        assert_eq!(cast_age_shift("20", 5), "25");
        assert_eq!(
            cast_age_shift("12岁（1990年出生）", 1),
            "13岁（1990年出生）"
        );
        assert_eq!(cast_age_shift("不详", 5), "不详");
        assert_eq!(cast_age_shift("十二岁", 5), "十二岁");
    }

    #[test]
    fn 锚点按365天取整推进() {
        let p = json!({"name": "人物甲", "age": "20岁", "age_anchor_day": 10});
        assert_eq!(cast_age_elapsed(10, 374), 0);
        assert_eq!(cast_age_elapsed(10, 375), 1);
        assert_eq!(cast_age_elapsed(10, 1105), 3);
        assert_eq!(cast_age_elapsed(10, 4), 0);
        assert_eq!(cast_age_now_of(&p, 374), "20岁");
        assert_eq!(cast_age_now_of(&p, 1106), "23岁");
    }

    #[test]
    fn 推进写派生字段不覆盖锚点值() {
        let mut cast = json!({"people": [
            {"name": "人物甲", "age": "20岁", "age_anchor_day": 1, "age_anchor_no": 1},
            {"name": "人物乙", "age": "2岁", "age_anchor_day": 1},
            {"name": "人物丙", "age": "30岁"}
        ], "edges": []});
        let notes = cast_age_advance(&mut cast, 800, 12);
        assert_eq!(notes.len(), 2);
        assert_eq!(cast["people"][0]["age"], "20岁");
        assert_eq!(cast["people"][0]["age_now"], "22岁");
        assert_eq!(cast["people"][0]["age_years"], 2);
        assert_eq!(cast["people"][1]["age_now"], "4岁");
        // 没锚点的人就地按当前故事日打锚，不追溯
        assert_eq!(cast["people"][2]["age_anchor_day"], 800);
        assert_eq!(cast["people"][2]["age_now"], "30岁");
        // 再推一次同样的时点：幂等，不会重复加岁
        let again = cast_age_advance(&mut cast, 800, 12);
        assert!(again.is_empty());
        assert_eq!(cast["people"][0]["age_now"], "22岁");
    }

    #[test]
    fn 时间线为空停推_第一天不停推() {
        let empty = book_with_timeline(
            "empty",
            &json!({"version": 1, "current": {"day": 1}, "events": []}),
        );
        assert_eq!(cast_story_clock(&empty, "测试书"), None);
        std::fs::remove_dir_all(&empty).ok();

        let day1 = book_with_timeline(
            "day1",
            &json!({"version": 1, "current": {"day": 1}, "events": [
                {"day": 1, "chapter": 1, "order": 1, "event": "开场", "status": "actual"}
            ]}),
        );
        assert_eq!(cast_story_clock(&day1, "测试书"), Some((1, 1)));
        let mut cast = json!({"people": [{"name": "人物甲", "age": "20岁"}], "edges": []});
        let notes = cast_age_advance(&mut cast, 1, 1);
        assert!(notes.is_empty());
        assert_eq!(cast["people"][0]["age_anchor_day"], 1);
        assert_eq!(cast["people"][0]["age_now"], "20岁");
        std::fs::remove_dir_all(&day1).ok();
    }

    #[test]
    fn 章号对不上时取当前故事日() {
        let root = book_with_timeline(
            "chday",
            &json!({"version": 1, "current": {"day": 900}, "events": [
                {"day": 880, "chapter": 9, "order": 1, "event": "昨天", "status": "actual"},
                {"day": 900, "chapter": 10, "order": 1, "event": "今天", "status": "actual"}
            ]}),
        );
        let tl = novel::timeline_load_at(&root.join("测试书"));
        assert_eq!(cast_chapter_story_day(&tl, 9, 900), 880);
        assert_eq!(cast_chapter_story_day(&tl, 40, 900), 900);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 导入收口用明确依据校正区间() {
        let mut cast = json!({"people": [
            {"name": "人物甲", "age": "15-18岁", "age_src": AGE_SRC_INFERRED, "aliases": [], "cues": ["人物甲今年12岁，刚上学"]},
            {"name": "人物乙", "age": "15-18岁", "age_src": AGE_SRC_INFERRED, "aliases": [], "cues": ["旁人丁今年12岁"]},
            {"name": "人物丙", "age": "30岁", "age_src": AGE_SRC_EXPLICIT, "aliases": [], "cues": ["人物丙30岁"]}
        ], "edges": []});
        let notes = cast_age_correct_from_cues(&mut cast);
        assert_eq!(notes.len(), 1);
        assert_eq!(cast["people"][0]["age"], "12岁");
        assert_eq!(cast["people"][0]["age_src"], AGE_SRC_EXPLICIT);
        assert_eq!(cast["people"][0]["age_base"], "12岁");
        // 依据里那句写的是别人的年龄 → 不动
        assert_eq!(cast["people"][1]["age"], "15-18岁");
        // 已有精确值的人不受影响
        assert_eq!(cast["people"][2]["age"], "30岁");
    }

    #[test]
    fn 状态卡年龄只换停在锚点原值的那行() {
        let cast = json!({"people": [
            {"name": "人物甲", "age": "20岁", "age_base": "20岁", "age_now": "22岁", "age_anchor_no": 3},
            {"name": "人物乙", "age": "20岁", "age_base": "20岁", "age_now": "22岁"}
        ], "edges": []});
        let card = "# 人物状态\n\n## 人物甲\n- 性别：女\n- 年龄：20岁（截至第3章）\n- 位置：老家\n\n## 人物乙\n- 年龄：21岁（截至第11章）\n\n## 人物丙\n- 年龄：20岁\n";
        let (out, notes) = cast_card_age_sync(card, &cast, 12);
        assert_eq!(notes.len(), 1);
        assert!(out.contains("- 年龄：22岁（截至第12章）"));
        assert!(out.contains("- 年龄：21岁（截至第11章）"));
        assert!(out.contains("## 人物丙\n- 年龄：20岁"));
        assert!(out.contains("- 位置：老家"));
        assert!(out.ends_with('\n'));
    }

    #[test]
    fn 模型改过年龄的人重钉锚点避免重复加岁() {
        let before = json!({"people": [
            {"name": "人物甲", "age": "20岁", "age_anchor_day": 1, "age_anchor_no": 1},
            {"name": "人物乙", "age": "5岁", "age_anchor_day": 1}
        ]});
        let mut cast = json!({"people": [
            {"name": "人物甲", "age": "21岁", "age_anchor_day": 1, "age_anchor_no": 1},
            {"name": "人物乙", "age": "5岁", "age_anchor_day": 1}
        ], "edges": []});
        assert_eq!(cast_age_repin_changed(&before, &mut cast, 400, 12), 1);
        assert_eq!(cast["people"][0]["age_anchor_day"], 400);
        assert_eq!(cast["people"][0]["age_anchor_no"], 12);
        assert_eq!(cast["people"][1]["age_anchor_day"], 1);
        let notes = cast_age_advance(&mut cast, 800, 13);
        assert_eq!(notes.len(), 2);
        // 甲的锚点被挪到第 400 天 → 只再加一次岁，不会把出场年龄到现在的年数叠两遍
        assert_eq!(cast["people"][0]["age"], "21岁");
        assert_eq!(cast["people"][0]["age_now"], "22岁");
        assert_eq!(cast["people"][1]["age_now"], "7岁");
    }

    #[test]
    fn 年龄注入带上锚点与推算值() {
        let p = json!({"name": "人物甲", "age": "20岁", "age_now": "22岁", "age_anchor_no": 3, "age_src": AGE_SRC_INFERRED});
        let cell = cast_age_cell(&p);
        assert!(cell.starts_with("22岁"));
        assert!(cell.contains("出场时20岁"));
        assert!(cell.contains("年龄按第3章起算"));
        assert!(cell.contains("推断值"));
        let facts = cast_age_facts(&json!({"people": [p]}), 800, 10);
        assert!(facts.contains("- 人物甲：当前22岁"));
        assert!(facts.contains("出场20岁"));
    }

    #[test]
    fn 首写年龄也存字面依据() {
        let mut rec = json!({"name": "人物甲", "age": "", "age_src": "", "cues": []});
        assert!(cast_age_union(
            &mut rec,
            "12岁",
            &["人物甲今年12岁".to_string()]
        ));
        assert_eq!(rec["age"], "12岁");
        assert_eq!(rec["age_src"], AGE_SRC_EXPLICIT);
        let cues = str_arr(&rec, "cues");
        assert!(cues.iter().any(|c| c == "人物甲今年12岁"));
    }

    #[test]
    fn 明写无字面依据降回推断() {
        let mut cast = json!({"people": [
            {"name": "人物甲", "age": "30岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["看着像三十来岁"]},
            {"name": "人物乙", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物乙今年12岁"]},
            {"name": "人物丙", "age": "12岁", "age_src": AGE_SRC_INFERRED, "cues": []},
        ]});
        let notes = cast_age_demote_unsupported(&mut cast);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0], "人物甲：明写标记无字面依据，降回推断待复核");
        assert_eq!(cast["people"][0]["age_src"], AGE_SRC_INFERRED);
        assert_eq!(cast["people"][1]["age_src"], AGE_SRC_EXPLICIT);
        assert_eq!(cast["people"][2]["age_src"], AGE_SRC_INFERRED);
    }
}
