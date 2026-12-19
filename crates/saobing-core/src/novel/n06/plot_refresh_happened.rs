//! n06::plot_refresh_happened
use super::*;

// ---------------------------------------------------------------- 7190

/// 旧版 `plot_refresh_happened`：把故事线卡的「已发生」整节换成按大纲【已写章节】重建的结果。
pub fn plot_refresh_happened(name: &str) -> usize {
    let p = _novel_dir(name).join("故事线.md");
    let txt = _read(&p);
    let hap = plot_happened(name, 40);
    if txt.trim().is_empty() || hap.is_empty() {
        return 0;
    }
    let head_re = Regex::new(r"(?m)^已发生\s*[:：]").unwrap();
    let Some(hm) = head_re.find(&txt) else {
        return 0;
    };
    let start = hm.start();
    let next_re = Regex::new(r"(?m)^(?:主线|在跑的线索|下一章接点)\s*[:：]").unwrap();
    let end = next_re
        .find_at(&txt, hm.end())
        .map(|m| m.start())
        .unwrap_or(txt.len());
    let new = format!("{}已发生：\n{}\n{}", &txt[..start], hap, &txt[end..]);
    if new != txt {
        let out = if new.ends_with('\n') {
            new
        } else {
            format!("{}\n", new)
        };
        let _ = _write(&p, &out);
        return hap.split('\n').filter(|x| !x.trim().is_empty()).count();
    }
    0
}
