//! n17::cut_pos
use super::*;

// ---------------------------------------------------------------- 14331 _cut_pos

/// 旧版 `_cut_pos`：把"照抄的那一截"定位回原行里的位置（标点空白差异不影响，只认字面顺序）。
/// 返回的是**字符下标**（与旧版 Python 字符串下标同口径），找不到给 -1。
pub fn _cut_pos(line: &str, frag: &str) -> i64 {
    if let Some(b) = line.find(frag) {
        return line[..b].chars().count() as i64;
    }
    let (nl, idx) = _style_norm_map(line);
    let (nf, _) = _style_norm_map(frag);
    if nf.is_empty() {
        return -1;
    }
    let Some(kb) = nl.find(nf.as_str()) else {
        return -1;
    };
    let k = nl[..kb].chars().count();
    if k < idx.len() {
        let byte_off = idx[k];
        line[..byte_off].chars().count() as i64
    } else {
        -1
    }
}
