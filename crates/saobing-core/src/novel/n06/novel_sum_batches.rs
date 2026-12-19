//! n06::novel_sum_batches
use super::*;

// ---------------------------------------------------------------- 7114–7187 补摘要底座

/// 旧版 `novel_sum_batches`：把要补摘要的章分成批（不把一章拆开）。
/// 返回 [(这一批第一章的章号, [(章号, 章名, 正文节选), …]), …]。
pub fn novel_sum_batches(
    parts: &[(String, String)],
    titles: &[String],
    max_chars: usize,
    chap_chars: usize,
    last: usize,
    max_items: Option<usize>,
) -> Vec<(usize, Vec<(usize, String, String)>)> {
    let start = if last != 0 {
        parts.len().saturating_sub(last)
    } else {
        0
    };
    let mut out: Vec<(usize, Vec<(usize, String, String)>)> = Vec::new();
    let mut cur: Vec<(usize, String, String)> = Vec::new();
    let mut n_chars = 0usize;
    let mut first = start + 1;
    let blank_re = Regex::new(r"\n{3,}").unwrap();
    for i in start..parts.len() {
        let raw = parts[i].1.as_str();
        let body: String = first_n(blank_re.replace_all(raw, "\n\n").trim(), chap_chars);
        let too_many = max_items.map(|m| m > 0 && cur.len() >= m).unwrap_or(false);
        if !cur.is_empty() && (n_chars + ch_len(&body) > max_chars || too_many) {
            out.push((first, std::mem::take(&mut cur)));
            n_chars = 0;
            first = i + 1;
        }
        let ti = if i < titles.len() {
            titles[i].clone()
        } else {
            String::new()
        };
        cur.push((i + 1, ti, body.clone()));
        n_chars += ch_len(&body);
    }
    if !cur.is_empty() {
        out.push((first, cur));
    }
    out
}

/// 旧版 `novel_sum_name`：截章名别截在半句话上（能在标点处收就在标点处收）。
pub fn novel_sum_name(s: &str, limit: usize) -> String {
    let ws = Regex::new(r"\s+").unwrap();
    let t: String = ws.replace_all(s.trim(), "").into_owned();
    let chars: Vec<char> = t.chars().collect();
    if chars.len() <= limit {
        return t;
    }
    let cut: Vec<char> = chars[..limit].to_vec();
    let mut i: i64 = -1;
    for c in ['，', '、', ',', '；', ';', '。'] {
        if let Some(p) = cut.iter().rposition(|x| *x == c) {
            if (p as i64) > i {
                i = p as i64;
            }
        }
    }
    let kept: String = if i >= 6 {
        cut[..i as usize].iter().collect()
    } else {
        cut.iter().collect()
    };
    kept.trim_end_matches(|c| "，、,；;。".contains(c))
        .to_string()
}

pub(super) fn sum_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:第\s*)?[0-9零一二三四五六七八九十百千两]{1,8}\s*[、.．,，:：)）]\s*")
            .unwrap()
    })
}

/// 旧版 `^\(?(\d{1,3})\)?\s*[、.．)）]\s*(?=第\s*\d+\s*章)` 的手写版。
pub(super) fn strip_num_prefix_before_chapter(ln: &str) -> String {
    let chars: Vec<char> = ln.chars().collect();
    let mut i = 0usize;
    if i < chars.len() && chars[i] == '(' {
        i += 1;
    }
    let d0 = i;
    while i < chars.len() && chars[i].is_ascii_digit() && i - d0 < 3 {
        i += 1;
    }
    if i == d0 || (i < chars.len() && chars[i].is_ascii_digit()) {
        return ln.to_string();
    }
    if i < chars.len() && chars[i] == ')' {
        i += 1;
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    if i < chars.len() && "、.．)）".contains(chars[i]) {
        i += 1;
    } else {
        return ln.to_string();
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    // lookahead: 第\s*\d+\s*章
    let mut j = i;
    if j < chars.len() && chars[j] == '第' {
        j += 1;
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        let d1 = j;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        if j > d1 {
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '章' {
                return chars[i..].iter().collect();
            }
        }
    }
    ln.to_string()
}

/// 旧版 `novel_sum_parse`：把模型交回来的一批章摘要解析成 {章号: (章名, 一句话)}。
pub fn novel_sum_parse(txt: &str, nos: &HashSet<usize>) -> BTreeMap<usize, (String, String)> {
    let mut got: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut loose: Vec<(String, String)> = Vec::new();
    let re_full = Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.*?)[：:]\s*(.+)$").unwrap();
    let re_short = Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.+)$").unwrap();
    for raw_ln in txt.split('\n') {
        let t = raw_ln.trim();
        if t.is_empty() {
            continue;
        }
        let ln = t.trim_start_matches(|c: char| {
            c == '-' || c == '*' || c == '•' || c == '·' || c.is_whitespace()
        });
        let ln = strip_num_prefix_before_chapter(ln);
        if let Some(c) = re_full.captures(&ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                let name = novel_sum_name(
                    c.get(2).map(|m| m.as_str()).unwrap_or(""),
                    NOVEL_SUM_NAME_CHARS,
                );
                let one = first_n(c.get(3).map(|m| m.as_str()).unwrap_or("").trim(), 60);
                got.insert(no, (name, one));
                continue;
            }
        }
        if let Some(c) = re_short.captures(&ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                let one = first_n(c.get(2).map(|m| m.as_str()).unwrap_or("").trim(), 60);
                got.insert(no, (String::new(), one));
                continue;
            }
        }
        if ln.contains('：') || ln.contains(':') {
            let (a, b) = match ln.find(['：', ':']) {
                Some(i) => (
                    ln[..i].to_string(),
                    ln[i + ln[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1)..].to_string(),
                ),
                None => (ln.clone(), String::new()),
            };
            loose.push((
                novel_sum_name(&sum_num_re().replace(&a, ""), NOVEL_SUM_NAME_CHARS),
                first_n(b.trim(), 60),
            ));
        } else {
            loose.push((String::new(), first_n(&sum_num_re().replace(&ln, ""), 60)));
        }
    }
    let mut free: Vec<usize> = nos
        .iter()
        .copied()
        .filter(|n| !got.contains_key(n))
        .collect();
    free.sort();
    let mut idx = 0usize;
    for item in loose {
        if idx >= free.len() {
            break;
        }
        got.insert(free[idx], item);
        idx += 1;
    }
    got
}
