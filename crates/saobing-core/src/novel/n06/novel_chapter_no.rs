//! n06::novel_chapter_no
use super::*;

// ---------------------------------------------------------------- 7210–7220

/// 旧版 `novel_chapter_no`：从 `第008章·xxx.md` 这种文件名里取章号；取不出来返回 None。
pub fn novel_chapter_no(path: &Path) -> Option<i64> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)\s*章").unwrap());
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    re.captures(&stem)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

/// 旧版 `_prewrite_dir`：`.写前/第NNN章`。
pub fn _prewrite_dir(name: &str, n: u64) -> PathBuf {
    _novel_dir(name)
        .join(NOVEL_PREWRITE)
        .join(format!("第{:03}章", n))
}
