//! style::vector
use super::*;

// ---------------------------------------------------------------- 向量（8089 bge-m3 编码器）

/// 旧版 `style_embed_alive`：编码服务在不在（问 `/v1/models`）。
/// 界面每秒刷新时别真连，要给缓存；这里是纯探测，缓存交给调用方。
pub fn embed_alive() -> bool {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static CACHE: OnceLock<Mutex<Option<(Instant, bool)>>> = OnceLock::new();
    let m = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(g) = m.lock() {
        if let Some((t, ok)) = *g {
            if t.elapsed() < Duration::from_secs(15) {
                return ok;
            }
        }
    }
    let ok = matches!(srv::http_get(8089, "/v1/models", 2000), Ok((200, _)));
    if let Ok(mut g) = m.lock() {
        *g = Some((Instant::now(), ok));
    }
    ok
}

/// 旧版 `style_vec_head`：编哪一份是量出来的——标签＋"好在"＋正文，只编正文会漏掉
/// 「药物控制洗脑」这类查询（正文里没有那几个字）。
pub fn vec_head(tags: &[String], why: &str, text: &str) -> String {
    let t: Vec<&str> = tags
        .iter()
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    format!("{}。好在：{}。{}", t.join(" ｜ "), why, text)
}

/// 旧版 `style_embed`：把一段文字变成 1024 维向量；服务没起返回 None，
/// 由调用方把"这次没算向量"说出口（静默降级是要返工的）。
pub fn embed(text: &str) -> Option<Vec<f32>> {
    let body = serde_json::json!({ "input": [text] });
    let (code, resp) =
        srv::http_post(8089, "/v1/embeddings", &body, EMBED_TIMEOUT_SECS * 1000).ok()?;
    if code != 200 {
        return None;
    }
    let v: Value = serde_json::from_str(&resp).ok()?;
    let arr = v
        .get("data")?
        .as_array()?
        .first()?
        .get("embedding")?
        .as_array()?;
    if arr.len() <= 8 {
        return None;
    }
    Some(
        arr.iter()
            .map(|x| x.as_f64().unwrap_or(0.0) as f32)
            .collect(),
    )
}

/// 旧版 `style_vec_put`：一个条目一个文件（1024 个 float32＝4 KB），tmp 写完再 rename。
/// 分文件是刻意的：几个线程同时提取时不会互相盖。
pub fn vec_put(root: &Path, eid: &str, vec: &[f32]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(vec_dir(root))
        .map_err(|e| format!("建 {} 失败：{e}", vec_dir(root).display()))?;
    let p = vec_dir(root).join(format!("{eid}.f32"));
    let tmp = p.with_extension("f32.tmp");
    let mut bytes = Vec::with_capacity(vec.len() * 4);
    for x in vec {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    std::fs::write(&tmp, &bytes).map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    std::fs::rename(&tmp, &p).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))?;
    Ok(p)
}

/// 旧版 `style_vec_matrix`：把 向量/ 目录读进内存备用。
pub fn vec_matrix(root: &Path) -> HashMap<String, Vec<f32>> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(vec_dir(root)) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().map(|x| x != "f32").unwrap_or(true) {
            continue;
        }
        let id = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Ok(raw) = std::fs::read(&p) else { continue };
        if raw.len() < 4 {
            continue;
        }
        let v: Vec<f32> = raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        out.insert(id, v);
    }
    out
}

pub fn vec_count(root: &Path) -> usize {
    vec_matrix(root).len()
}

/// 旧版 `style_vec_state`：这条的向量到底存上没有——存不上必须在界面上说出来。
pub fn vec_state(root: &Path, eid: &str, missed: &[String]) -> String {
    if vec_dir(root).join(format!("{eid}.f32")).is_file() {
        return "向量已存".into();
    }
    if missed.iter().any(|x| x == eid) {
        return "⚠ 向量没算（编码器没起来或超时），这条只能靠标签检索".into();
    }
    "没要向量".into()
}

pub(super) fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for i in 0..n {
        dot += a[i] as f64 * b[i] as f64;
        na += (a[i] as f64).powi(2);
        nb += (b[i] as f64).powi(2);
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}
