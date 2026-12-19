//! cast::names
use super::*;

// ---------------------------------------------------------------- 称呼判定

/// 旧版 `_cast_short`：去空白截前 n 个字。
pub fn cast_short(s: &str, n: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    t.chars().take(n).collect()
}

/// 旧版 `_cast_is_generic`：空、整词在通用表里、指示词＋通用词（那个女人／这少妇）。
pub fn is_generic(name: &str) -> bool {
    let n = cast_short(name, 12);
    if n.is_empty() || generic().contains(n.as_str()) {
        return true;
    }
    let chars: Vec<char> = n.chars().collect();
    if chars.len() >= 3 && DEIXIS.contains(chars[0]) {
        let rest: String = chars[1..].iter().collect();
        let rest_after: String = chars[2..].iter().collect();
        if generic().contains(rest.as_str())
            || generic().contains(rest_after.as_str())
            || kin().contains(rest.as_str())
            || kin().contains(rest_after.as_str())
        {
            return true;
        }
    }
    false
}

/// 旧版 `_cast_is_kin`：「爸爸／妈妈／女儿」这类关系称呼。
pub fn is_kin(name: &str) -> bool {
    kin().contains(cast_short(name, 12).as_str())
}

/// 旧版 `style_cast_kin_notes`：表里靠关系称呼撑起来的那几行，把歧义报出来。
pub fn kin_notes(cast: &Value, text: &str) -> Vec<String> {
    let mut notes = Vec::new();
    for p in people(cast) {
        let mut terms: Vec<String> = vec![s(p, "name")];
        terms.extend(str_arr(p, "aliases"));
        let kin_terms: Vec<String> = terms
            .into_iter()
            .filter(|t| !t.is_empty() && is_kin(t))
            .collect();
        if kin_terms.is_empty() {
            continue;
        }
        let hits: i64 = if !text.is_empty() {
            kin_terms
                .iter()
                .map(|t| text.matches(t.as_str()).count() as i64)
                .sum()
        } else {
            i64_of(p, "hits")
        };
        notes.push(format!(
            "「{}」是按字面匹配的称呼，全书出现 {} 次——书里要是有第二个同样叫这个的，\
这些段落都会算他在场；要么在那行改成书里的姓名，要么删掉这行",
            kin_terms.join("、"),
            hits
        ));
    }
    notes
}
