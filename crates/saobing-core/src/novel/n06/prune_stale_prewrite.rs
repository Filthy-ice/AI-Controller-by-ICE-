//! n06::prune_stale_prewrite
use super::*;

// ---------------------------------------------------------------- 7363

/// 旧版 `_prune_stale_prewrite`：删章之后，把比这一章大、正文却已经不存在的快照清掉。
pub fn _prune_stale_prewrite(name: &str, above: u64) -> Vec<u64> {
    let d = _novel_dir(name);
    let root = d.join(NOVEL_PREWRITE);
    if !root.is_dir() {
        return Vec::new();
    }
    let mut have: HashSet<u64> = HashSet::new();
    let chd = d.join("章节");
    if chd.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&chd) {
            let re = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
            for e in rd.filter_map(|e| e.ok()) {
                let fn_ = e.file_name().to_string_lossy().into_owned();
                if let Some(c) = re.captures(&fn_) {
                    if let Some(no) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) {
                        have.insert(no);
                    }
                }
            }
        }
    }
    let mut gone: Vec<u64> = Vec::new();
    let re_full = Regex::new(r"^第\s*(\d+)\s*章$").unwrap();
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    for fn_ in names {
        let Some(c) = re_full.captures(&fn_) else {
            continue;
        };
        let Some(k) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) else {
            continue;
        };
        if k <= above || have.contains(&k) {
            continue;
        }
        let p = root.join(&fn_);
        if p.is_dir() {
            let _ = std::fs::remove_dir_all(&p);
            gone.push(k);
        }
    }
    gone
}
