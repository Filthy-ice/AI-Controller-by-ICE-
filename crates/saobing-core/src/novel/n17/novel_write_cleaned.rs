//! n17::novel_write_cleaned
use super::*;

// ---------------------------------------------------------------- 14604 _novel_write_cleaned

/// 旧版 `_novel_write_cleaned`：清理成功但续写失败时，至少把清理的结果落盘（旧版留回收站），别白烧一次模型。
pub fn _novel_write_cleaned(
    name: &str,
    path: &Path,
    old: &str,
    base: &str,
    n: i64,
    srep: &str,
    _progress: &mut dyn FnMut(&str, f64),
) -> bool {
    let bak_dir = _novel_dir(name).join("回收站").join("修改前");
    let _ = std::fs::create_dir_all(&bak_dir);
    let base_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bak = _novel_ch_bak(&bak_dir, &base_name);
    let _ = _write(&bak, &format!("{}\n", old));
    let _ = _write(path, &format!("{}\n", base));
    act_log(
        "小说工坊",
        &format!(
            "✔ 第 {} 章只落了清理结果（{}），续写没成功，原文一字未改；原版在 {}",
            n,
            srep,
            bak.display()
        ),
    );
    true
}
