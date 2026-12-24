//! style::base
use super::*;

// ---------------------------------------------------------------- 常量（逐条照旧版）
/// `llama-console.py:6898`
pub const DIRNAME: &str = "文笔库";
pub const SUB_ENTRIES: &str = "条目";
pub const SUB_QUEUE: &str = ".队列.json";
pub const SUB_CKPT: &str = ".进度";
pub const SUB_BUSY: &str = ".编号占用.json";
pub const SUB_VEC: &str = "向量";
pub const SUB_CAST: &str = ".人物";
pub const SUB_TRASH: &str = "回收站";
/// CHG-009：整书技法卡子目录（与 条目/向量 完全隔离）
pub const SUB_TECH: &str = "技法";
pub const LOCK_FILE: &str = ".编号.lock";
/// `llama-console.py:6902`：连着 12 个汉字一样才算"像抄的"
pub const GRAM: usize = 12;
/// `llama-console.py:6906`：实测正常写作 0～0.163%，阈值取三倍多
pub const MAX_OVERLAP: f64 = 0.005;
/// `llama-console.py:6907`
pub const MAX_CHARS: usize = 1200;
/// `llama-console.py:6914`
pub const EMBED_URL: &str = "http://127.0.0.1:8089/v1/embeddings";
pub const EMBED_TIMEOUT_SECS: u64 = 10;
/// `llama-console.py:6920`
pub const COS_MIN: f64 = 0.55;
/// `llama-console.py:6921`
pub const RRF_K: u32 = 60;
/// `llama-console.py:7026`
pub const QUEUE_MAX_ENTRIES: u64 = 60;

pub fn default_root(p: &Paths) -> PathBuf {
    p.home.join(DIRNAME)
}

pub fn entries_dir(root: &Path) -> PathBuf {
    root.join(SUB_ENTRIES)
}

pub fn tech_dir(root: &Path) -> PathBuf {
    root.join(SUB_TECH)
}

/// 技法卡文件：`文笔库/技法/<ckpt_key>.json`（键口径同 harvest 进度档）
pub fn tech_path(root: &Path, key: &str) -> PathBuf {
    tech_dir(root).join(format!("{key}.json"))
}

pub fn index_path(root: &Path) -> PathBuf {
    root.join("index.json")
}

pub fn queue_path(root: &Path) -> PathBuf {
    root.join(SUB_QUEUE)
}

pub fn busy_path(root: &Path) -> PathBuf {
    root.join(SUB_BUSY)
}

pub fn vec_dir(root: &Path) -> PathBuf {
    root.join(SUB_VEC)
}
