//! n17::novel_dedupe_against
use super::*;

// ---------------------------------------------------------------- 14341 novel_dedupe_against

/// 旧版 `novel_dedupe_against`：模型续写时爱把前文最后那句再抄一遍。程序机械丢掉重复句，不动 base。
pub fn novel_dedupe_against(cont: &str, base: &str) -> (String, usize) {
    let nb = _style_norm(base);
    let mut keep: Vec<String> = Vec::new();
    let mut dropped: usize = 0;
    let sep = Regex::new(r"\n\s*\n").unwrap();
    for blk in sep.split(cont.trim()) {
        for sent in split_after_stops(blk) {
            if sent.trim().is_empty() {
                continue;
            }
            let ns = _style_norm(&sent);
            if ns.chars().count() >= 6 && nb.contains(&ns) {
                dropped += nws(&sent);
                continue;
            }
            keep.push(sent);
        }
    }
    (keep.join("").trim().to_string(), dropped)
}
