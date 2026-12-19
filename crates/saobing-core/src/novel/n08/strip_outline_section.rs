//! n08::strip_outline_section
use super::*;

// ---------------------------------------------------------------- 8374

/// 旧版 `re.sub(r"^【key】.*?(?=^【|\Z)", "", txt, flags=re.S|re.M)` 的手写版：
/// 从行首 `【key】` 那行删到下一处行首 `【`（不含）或结尾。
pub(super) fn strip_outline_section(txt: &str, key: &str) -> String {
    let pat = format!("【{}】", key);
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for line in txt.split('\n') {
        if !skipping && line.starts_with(&pat) {
            skipping = true;
            continue;
        }
        if skipping {
            if line.starts_with('【') {
                skipping = false;
            } else {
                continue;
            }
        }
        kept.push(line);
    }
    kept.join("\n")
}

/// 旧版 `_novel_write_ledger`：模型写好的两段账本整段替换进 大纲.md。
pub fn _novel_write_ledger(name: &str, rows: &BTreeMap<usize, (String, String)>) -> usize {
    let toc = rows
        .iter()
        .filter(|(_k, v)| !v.0.is_empty())
        .map(|(k, v)| format!("第{}章：{}", k, v.0))
        .collect::<Vec<_>>()
        .join("\n");
    let wr = rows
        .iter()
        .filter(|(_k, v)| !v.1.is_empty())
        .map(|(k, v)| format!("第{}章 {}：{}", k, v.0, v.1))
        .collect::<Vec<_>>()
        .join("\n");
    let d = _novel_dir(name);
    let p = d.join("大纲.md");
    let mut txt = novel_outline_read(name);
    for (key, body) in [("原书目录", &toc), ("已写章节", &wr)] {
        if body.is_empty() {
            continue;
        }
        txt = strip_outline_section(&txt, key)
            .trim_end_matches('\n')
            .to_string();
        txt.push_str(&format!("\n\n【{}】\n{}\n", key, body));
    }
    _novel_bak(&d, "大纲.md", &stamp_short());
    _novel_bak(&d, "章节计划.md", &stamp_short());
    let stripped = Regex::new(r"(?m)^# 大纲\s*")
        .unwrap()
        .replace_all(&txt, "")
        .into_owned();
    let body = _outline_reorder(&stripped)
        .trim_end_matches('\n')
        .to_string();
    let _ = novel_outline_write(name, &format!("# 大纲\n\n{}\n", body));
    wr.split('\n').filter(|x| !x.trim().is_empty()).count()
}
