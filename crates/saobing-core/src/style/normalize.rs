//! style::normalize
use super::*;

// ---------------------------------------------------------------- 归一化与重复率

pub(super) fn is_punct(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '，' | '。'
                | '、'
                | '；'
                | '：'
                | '？'
                | '！'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '（'
                | '）'
                | '《'
                | '》'
                | '〈'
                | '〉'
                | '【'
                | '】'
                | '…'
                | '—'
                | '～'
                | '·'
                | ','
                | '.'
                | '!'
                | '?'
                | ';'
                | ':'
                | '"'
                | '\''
                | '('
                | ')'
                | '['
                | ']'
                | '<'
                | '>'
                | '~'
                | '-'
        )
}

/// 旧版 `_style_norm`：去标点与空白，字序不动。
pub fn norm(text: &str) -> String {
    text.chars().filter(|c| !is_punct(*c)).collect()
}

/// 旧版 `_style_norm_map`：去标点的同时记下每个字在原文里的下标。
pub fn norm_map(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut chars = Vec::new();
    let mut idx = Vec::new();
    for (i, ch) in text.char_indices() {
        if !is_punct(ch) {
            chars.push(ch);
            idx.push(i);
        }
    }
    (chars, idx)
}

/// 旧版 `style_grams`：去标点后按步长取 n 字窗口。步长 4 是入库去重用，1 是查重扫描用。
pub fn grams(text: &str, n: usize, step: usize) -> HashSet<String> {
    let s: Vec<char> = norm(text).chars().collect();
    if s.len() < n || step == 0 {
        return HashSet::new();
    }
    let mut out = HashSet::new();
    let mut i = 0;
    while i + n <= s.len() {
        out.insert(s[i..i + n].iter().collect());
        i += step;
    }
    out
}

/// 旧版 `_bigrams`：相邻两字，做字面重合打分用。
pub fn bigrams(text: &str) -> HashSet<String> {
    let s: Vec<char> = norm(text).chars().collect();
    let mut out = HashSet::new();
    for w in s.windows(2) {
        out.insert(w.iter().collect());
    }
    out
}

/// 旧版 `_jac`
pub fn jac(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    inter / union
}

/// 新写的文字跟一堆旧文字的重复程度：返回（命中率, [像抄的片段…]）。
/// 命中率＝新文里落在旧文 12 字窗口上的位置占比（旧版 `style_overlap`）。
pub fn overlap(new: &str, olds: &[String]) -> (f64, Vec<String>) {
    let mut pool: HashSet<String> = HashSet::new();
    let mine = norm(new);
    for o in olds {
        if norm(o) == mine {
            // 拿一章去跟"包含它自己"的书比必然 100%，跳过
            continue;
        }
        pool.extend(grams(o, GRAM, 1));
    }
    let (chars, idx) = norm_map(new);
    let n = GRAM;
    if pool.is_empty() || chars.len() < n {
        return (0.0, Vec::new());
    }
    let total = chars.len() - n + 1;
    let mut frags: Vec<(usize, usize)> = Vec::new();
    let mut hits = 0usize;
    for i in 0..total {
        let w: String = chars[i..i + n].iter().collect();
        if !pool.contains(&w) {
            continue;
        }
        hits += 1;
        // 旧版：i <= 上一段的结尾 - n + 2 就算同一段（窗口有重叠）
        let merge = frags
            .last()
            .map(|l| i as i64 <= l.1 as i64 - n as i64 + 2)
            .unwrap_or(false);
        if merge {
            frags.last_mut().unwrap().1 = i + n - 1;
        } else {
            frags.push((i, i + n - 1));
        }
    }
    frags.sort_by_key(|f| f.0 as i64 - f.1 as i64);
    let mut out = Vec::new();
    for (a, b) in frags.into_iter().take(5) {
        let start = idx[a];
        let last_byte = idx[b.min(idx.len() - 1)];
        let end = last_byte
            + new[last_byte..]
                .chars()
                .next()
                .map(|c| c.len_utf8())
                .unwrap_or(0);
        let cut = &new[start..end];
        if norm(cut).chars().count() >= n {
            out.push(cut.to_string());
        }
    }
    (hits as f64 / total as f64, out)
}
