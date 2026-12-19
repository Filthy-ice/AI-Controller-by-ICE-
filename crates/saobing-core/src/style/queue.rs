//! style::queue
use super::*;

// ---------------------------------------------------------------- 队列（提取任务）

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueueItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub msg: String,
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub chunk_chars: u64,
    #[serde(default)]
    pub max_entries: u64,
    #[serde(default = "yes")]
    pub vec: bool,
    #[serde(default)]
    pub ts: u64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

pub(super) fn yes() -> bool {
    true
}

/// 旧版 `style_queue_load`：路径为空的行丢掉；state 缺省按 done/pending 补；其余字段补默认。
pub fn queue_load(root: &Path) -> Vec<QueueItem> {
    let txt = std::fs::read_to_string(queue_path(root)).unwrap_or_default();
    let Ok(v) = serde_json::from_str::<Vec<Value>>(&txt) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for it in v {
        let Some(o) = it.as_object() else { continue };
        if o.get("path")
            .and_then(|p| p.as_str())
            .unwrap_or("")
            .is_empty()
        {
            continue;
        }
        let done = o
            .get("done")
            .map(|d| d.as_bool().unwrap_or(false))
            .unwrap_or(false);
        let mut q: QueueItem = serde_json::from_value(it.clone()).unwrap_or_default();
        if q.status.is_empty() {
            q.status = if done {
                "done".into()
            } else {
                "pending".into()
            };
        }
        if q.max_entries == 0 {
            q.max_entries = QUEUE_MAX_ENTRIES;
        }
        if q.ts == 0 {
            q.ts = now_ts();
        }
        out.push(q);
    }
    out
}

/// 旧版 `style_queue_save`：只留最后 50 条
pub fn queue_save(root: &Path, items: &[QueueItem]) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| format!("建 {} 失败：{e}", root.display()))?;
    let start = items.len().saturating_sub(50);
    let txt = serde_json::to_string_pretty(&items[start..])
        .map_err(|e| format!("队列序列化失败：{e}"))?;
    novel::write(&queue_path(root), &txt)
}

pub fn queue_pending(items: &[QueueItem]) -> Vec<QueueItem> {
    items
        .iter()
        .filter(|it| matches!(it.status.as_str(), "pending" | "running" | "cancelled"))
        .cloned()
        .collect()
}

/// 旧版 `style_queue_drop`：只动 `.队列.json`，不删源文件、不删已存的描写。返回（移掉的路径, 剩下的）。
pub fn queue_drop(root: &Path, paths: &[String]) -> Result<(Vec<String>, Vec<QueueItem>), String> {
    let want: HashSet<PathBuf> = paths
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| abs(p))
        .collect();
    let (mut gone, mut keep) = (Vec::new(), Vec::new());
    for it in queue_load(root) {
        if want.contains(&abs(&it.path)) {
            gone.push(it.path);
        } else {
            keep.push(it);
        }
    }
    if !gone.is_empty() {
        queue_save(root, &keep)?;
    }
    Ok((gone, keep))
}

pub(super) fn abs(p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        pb
    } else {
        std::env::current_dir().map(|d| d.join(&pb)).unwrap_or(pb)
    }
}
