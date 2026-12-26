//! n18::lead_items
use super::*;

// ---------------------------------------------------------------- 线索与故事线（旧版 15297–15586）

/// 旧版 `plot_section`：从故事线卡里取出某一节的内容（到下一个小标题为止）。
pub fn plot_section(txt: &str, key: &str) -> String {
    let starts = line_starts(txt);
    const STOPS: [&str; 7] = [
        "主线",
        "已发生",
        "在跑的线索",
        "下一章接点",
        "物品与资源",
        "时间线",
        "其他",
    ];
    for &i in &starts {
        if i >= txt.len() {
            break;
        }
        let rest = &txt[i..];
        if !rest.starts_with(key) {
            continue;
        }
        let after_key = i + key.len();
        let Some(cl) = colon_len_at(txt, after_key) else {
            continue;
        };
        let p0 = skip_ws(txt, after_key + cl);
        let end = find_section_end(txt, p0, &STOPS, true, false, &starts);
        if end < p0 {
            return String::new();
        }
        return txt[p0..end].trim().to_string();
    }
    String::new()
}
