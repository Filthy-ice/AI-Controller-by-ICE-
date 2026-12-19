//! n08::novel_import_cache
//! 导入流程可复用结果缓存：切章结果、文笔文风提案、逐章提料原始结果。
use super::*;
use ring::digest::{SHA256, digest};

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 15) as usize] as char);
    }
    out
}

fn cache_root() -> PathBuf {
    crate::paths::Paths::detect().cache_dir.join("novel-import")
}

fn read_cache(kind: &str, key: &str) -> Option<String> {
    let p = cache_root().join(kind).join(format!("{key}.dat"));
    std::fs::read_to_string(p).ok()
}

fn write_cache(kind: &str, key: &str, text: &str) {
    let dir = cache_root().join(kind);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let p = dir.join(format!("{key}.tmp"));
    let dst = dir.join(format!("{key}.dat"));
    if std::fs::write(&p, text).is_ok() {
        let _ = std::fs::rename(&p, &dst);
    }
}

pub fn load_split_cache(
    text: &str,
    fallback_chars: usize,
) -> Option<(Vec<(String, String)>, Option<String>)> {
    let key = hex(digest(
        &SHA256,
        format!("split-v1|{}|{}", fallback_chars, text).as_bytes(),
    )
    .as_ref());
    let raw = read_cache("split", &key)?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    if v.get("version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    let mut parts: Vec<(String, String)> = Vec::new();
    for it in v.get("parts").and_then(Value::as_array)? {
        let a = it.as_array()?;
        let title = a.first()?.as_str()?.to_string();
        let body = a.get(1)?.as_str()?.to_string();
        parts.push((title, body));
    }
    if parts.is_empty() {
        return None;
    }
    let style = v
        .get("style")
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    Some((parts, style))
}

pub fn save_split_cache(
    text: &str,
    fallback_chars: usize,
    parts: &[(String, String)],
    style: &Option<String>,
) {
    let key = hex(digest(
        &SHA256,
        format!("split-v1|{}|{}", fallback_chars, text).as_bytes(),
    )
    .as_ref());
    let v = json!({
        "version": 1,
        "parts": parts.iter().map(|(t, b)| json!([t, b])).collect::<Vec<_>>(),
        "style": style.clone().unwrap_or_default(),
    });
    if let Ok(s) = serde_json::to_string(&v) {
        write_cache("split", &key, &s);
    }
}

pub fn material_cache_key(prompt: &str) -> String {
    hex(digest(&SHA256, prompt.as_bytes()).as_ref())
}

pub fn load_material_cache(key: &str) -> Option<String> {
    read_cache("material", key)
}

pub fn save_material_cache(key: &str, raw: &str) {
    write_cache("material", key, raw);
}

pub fn style_cache_key(name: &str, genre: &str, sample: &str) -> String {
    hex(digest(
        &SHA256,
        format!("style-v1|{}|{}|{}", name, genre, sample).as_bytes(),
    )
    .as_ref())
}

pub fn load_style_cache(key: &str) -> Option<Value> {
    let raw = read_cache("style", key)?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    if v.get("version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    v.get("data").cloned().filter(|x| x.is_object())
}

pub fn save_style_cache(key: &str, data: &Value) {
    let v = json!({"version": 1, "data": data});
    if let Ok(s) = serde_json::to_string(&v) {
        write_cache("style", key, &s);
    }
}
