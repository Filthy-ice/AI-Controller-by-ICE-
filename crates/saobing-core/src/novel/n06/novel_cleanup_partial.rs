//! n06::novel_cleanup_partial
use super::*;

// ---------------------------------------------------------------- 7223

/// 旧版 `novel_cleanup_partial`：取消/失败后清掉这次操作留下的临时件（只删没做完的）。
pub fn novel_cleanup_partial(name: &str) -> String {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return String::new();
    }
    let mut gone: Vec<String> = Vec::new();
    let mark = d.join(".导入中");
    if mark.is_file() {
        let trash = novel_root().join(TRASH).join("未完成");
        let _ = std::fs::create_dir_all(&trash);
        let dst = trash.join(format!("{}.{}", name, stamp_short()));
        let _ = std::fs::remove_file(&mark);
        if fs_move(&d, &dst).is_ok() {
            return "没做完的导入".to_string();
        }
    }
    let n: u64 = match novel_context(name)["next_no"].as_u64() {
        Some(x) => x,
        None => 0,
    };
    if n != 0 {
        let snap = d.join(NOVEL_PREWRITE).join(format!("第{:03}章", n));
        if snap.is_dir() {
            let prefix = format!("第{:03}章", n);
            let chd = d.join("章节");
            let mut has = false;
            if chd.is_dir() {
                if let Ok(rd) = std::fs::read_dir(&chd) {
                    has = rd
                        .filter_map(|e| e.ok())
                        .any(|e| e.file_name().to_string_lossy().starts_with(&prefix));
                }
            }
            if !has {
                let _ = std::fs::remove_dir_all(&snap);
                gone.push("动笔前快照".to_string());
            }
        }
    }
    let chd = d.join("章节");
    if chd.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&chd) {
            for e in rd.filter_map(|e| e.ok()) {
                let fn_ = e.file_name().to_string_lossy().into_owned();
                if fn_.starts_with(".tmp") {
                    if std::fs::remove_file(e.path()).is_ok() {
                        gone.push("临时文件".to_string());
                    }
                }
            }
        }
    }
    gone.join("、")
}
