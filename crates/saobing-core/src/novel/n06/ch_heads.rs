//! n06::ch_heads
use super::*;

// ---------------------------------------------------------------- 6936–7004 章标题

pub(super) fn ch_heads() -> &'static Vec<(&'static str, Regex)> {
    static HEADS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    HEADS.get_or_init(|| {
        vec![
            ("章回体", Regex::new(NOVEL_CH_HEAD).unwrap()),
            (
                "符号标题",
                Regex::new(r"(?m)^[ \t　]*[☆★◆◇○●◎▲△■□※✦✧⊙＊*#]{1,3}[、.．,，:：]?\s*\S.*$")
                    .unwrap(),
            ),
            (
                "序号标题",
                Regex::new(r"(?m)^[ \t　]*(?:第\s*)?[0-9]{1,4}\s*[、.．)）]\s*\S[^\n]{0,38}$")
                    .unwrap(),
            ),
        ]
    })
}

/// 旧版 `novel_head_style`：这本书用哪种章标题写法 → (说法, 正则)；一种都不像就 (None, None)。
pub fn novel_head_style(text: &str) -> (Option<String>, Option<&'static Regex>) {
    let mut best = 0usize;
    let mut label: Option<String> = None;
    let mut rx: Option<&'static Regex> = None;
    for (lab, r) in ch_heads().iter() {
        let n = r
            .find_iter(text)
            .filter(|m| novel_head_ok(m.as_str()))
            .count();
        if n >= NOVEL_HEAD_MIN && n > best {
            best = n;
            label = Some((*lab).to_string());
            rx = Some(r);
        }
    }
    (label, rx)
}

/// 旧版 `NOVEL_HEAD_CJK` 的手写版：`^[^\u4e00-\u9fff]{4,}?(?=[\u4e00-\u9fff])`
/// ——开头连续 4 个以上非汉字、紧跟着一个汉字就砍掉（花体域名那种广告）。
pub(super) fn strip_head_cjk_prefix(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut r = 0usize;
    while r < chars.len() && !('\u{4e00}'..='\u{9fff}').contains(&chars[r]) {
        r += 1;
    }
    if r >= 4 && r < chars.len() {
        chars[r..].iter().collect()
    } else {
        s.to_string()
    }
}

/// 旧版 `^[0-9]{1,3}(?=[\u4e00-\u9fff])` 的手写版：「1白嫩少女」没分隔符时砍掉前导数字。
pub(super) fn strip_head_digits_before_cjk(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut d = 0usize;
    while d < chars.len() && chars[d].is_ascii_digit() {
        d += 1;
    }
    if (1..=3).contains(&d) && d < chars.len() && ('\u{4e00}'..='\u{9fff}').contains(&chars[d]) {
        chars[d..].iter().collect()
    } else {
        s.to_string()
    }
}

/// 旧版 `novel_head_title`：把切章切到的标题行洗成能当章名用的短标题。
pub fn novel_head_title(raw: &str) -> String {
    let ws = Regex::new(r"\s+").unwrap();
    let re_a = Regex::new(r"^[☆★◆◇○●◎▲△■□※✦✧⊙＊*#\s、.．,，:：()（）\[\]【】]+").unwrap();
    let re_c =
        Regex::new(r"^(?:第\s*)?[0-9零一二三四五六七八九十百千两]{1,8}\s*[、.．,，:：)）]\s*")
            .unwrap();
    let re_e =
        Regex::new(r"^第\s*[0-9零一二三四五六七八九十百千两]+\s*[章节回卷篇]\s*[、.．:：]?\s*")
            .unwrap();
    let mut t: String = ws.replace_all(raw.trim(), " ").into_owned();
    for _ in 0..4 {
        let mut t2 = re_a.replace(&t, "").into_owned();
        t2 = strip_head_cjk_prefix(&t2);
        t2 = re_c.replace(&t2, "").into_owned();
        t2 = strip_head_digits_before_cjk(&t2);
        t2 = re_e.replace(&t2, "").into_owned();
        if t2 == t || t2.is_empty() {
            break;
        }
        t = t2;
    }
    t.trim_matches(|c| " 　、.．,，:：☆★◆◇○●◎▲△■□※✦✧⊙＊*#".contains(c))
        .chars()
        .take(40)
        .collect()
}

/// 旧版 `novel_head_ok`：正则认出来的行还得有两个汉字才算章标题。
pub fn novel_head_ok(line: &str) -> bool {
    let t = line.trim();
    t.chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .count()
        >= 2
}

/// 旧版 `novel_split_chapters`：把一整本书切成章。返回 ([(标题原文, 正文), …], 写法名)。
pub fn novel_split_chapters(
    text: &str,
    fallback_chars: usize,
) -> (Vec<(String, String)>, Option<String>) {
    let (style, rx) = novel_head_style(text);
    let mut parts: Vec<(String, String)> = Vec::new();
    if let Some(rx) = rx {
        let ms: Vec<_> = rx
            .find_iter(text)
            .filter(|m| novel_head_ok(m.as_str()))
            .collect();
        if !ms.is_empty() {
            if text[..ms[0].start()].chars().count() > 200 {
                parts.push(("序言".to_string(), text[..ms[0].start()].trim().to_string()));
            }
            for (i, m) in ms.iter().enumerate() {
                let end = if i + 1 < ms.len() {
                    ms[i + 1].start()
                } else {
                    text.len()
                };
                parts.push((
                    m.as_str().trim().to_string(),
                    text[m.start()..end].trim().to_string(),
                ));
            }
        }
    } else {
        let mut buf = String::new();
        let mut n = 0usize;
        for para in text.split('\n') {
            buf.push_str(para);
            buf.push('\n');
            if ch_len(&buf) >= fallback_chars {
                n += 1;
                parts.push((format!("第{}段", n), buf.trim().to_string()));
                buf.clear();
            }
        }
        if !buf.trim().is_empty() {
            parts.push((format!("第{}段", n + 1), buf.trim().to_string()));
        }
    }
    let out = parts
        .into_iter()
        .filter(|(_, b)| ch_len(b) >= 40)
        .collect::<Vec<(String, String)>>();
    (out, style)
}
