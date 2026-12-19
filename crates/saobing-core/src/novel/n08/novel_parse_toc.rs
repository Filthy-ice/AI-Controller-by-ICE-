//! n08::novel_parse_toc
use super::*;

// ---------------------------------------------------------------- 8275

/// 旧版 `_novel_parse_toc`：把模型交的「第N章：章名」行按章号归位。
pub fn _novel_parse_toc(txt: &str, nos: &HashSet<usize>) -> BTreeMap<usize, String> {
    let re = Regex::new(r"^\s*[\-*·、]?\s*第\s*(\d+)\s*章[\s:：]+(.+)$").unwrap();
    let mut out: BTreeMap<usize, String> = BTreeMap::new();
    for ln in txt.split('\n') {
        if let Some(c) = re.captures(ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                out.insert(
                    no,
                    c.get(2)
                        .map(|m| m.as_str().trim().to_string())
                        .unwrap_or_default(),
                );
            }
        }
    }
    out
}
