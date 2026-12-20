//! n08::novel_import_cache
//! 导入流程可复用结果缓存：切章结果、文笔文风提案、逐章提料原始结果。
//! 另带一份归属索引 `index.json`：只记元数据（类型/键/书名/原书路径/时间/字节），
//! 不记正文，供「删书顺手清缓存」和设置页清单使用。
use super::*;
use ring::digest::{SHA256, digest};
use std::sync::atomic::{AtomicBool, Ordering};

/// 索引文件名（在 novel-import 根下，与各缓存目录同级）。
const INDEX_FILE: &str = "index.json";
/// 三类缓存的目录名。
const CACHE_KINDS: [&str; 3] = ["split", "material", "style"];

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

/// Unix 秒；取不到时间就当 0，不影响功能。
fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 清账文案里的字节数：缓存都是些文本，KB/MB 够用了。
pub fn import_cache_bytes_text(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    }
}

/// 运行期「本次导入不读缓存」开关：勾选「忽略缓存」时由 `IgnoreCacheGuard` 置位，
/// 守卫离开作用域即恢复原值。默认 false＝缓存照常复用。
static CACHE_READS_OFF: AtomicBool = AtomicBool::new(false);

/// 读开关当前状态（只给测试与内部判断用）。
pub fn cache_reads_off() -> bool {
    CACHE_READS_OFF.load(Ordering::SeqCst)
}

/// RAII 守卫：记下进入前的开关原值并置位，`Drop` 时恢复原值（原值为真时恢复成真，不是无脑置假）。
pub struct IgnoreCacheGuard {
    prev: bool,
}

/// 打开「不读缓存」开关。用运行期开关而不是逐层传参：三类缓存读盘口都在 `novel_import` 的
/// 动态范围内（切章／逐章提料闭包／文笔提案），逐层传参会改一串公共签名；导入作业是单槽的，守卫退出即恢复。
pub fn ignore_cache_guard() -> IgnoreCacheGuard {
    IgnoreCacheGuard {
        prev: CACHE_READS_OFF.swap(true, Ordering::SeqCst),
    }
}

impl Drop for IgnoreCacheGuard {
    fn drop(&mut self) {
        CACHE_READS_OFF.store(self.prev, Ordering::SeqCst);
    }
}

/// 唯一读盘口；开关置位时一律当未命中（写盘不受影响）。
fn read_cache_in(root: &Path, kind: &str, key: &str) -> Option<String> {
    if cache_reads_off() {
        return None;
    }
    std::fs::read_to_string(dat_path_in(root, kind, key)).ok()
}

fn read_cache(kind: &str, key: &str) -> Option<String> {
    read_cache_in(&cache_root(), kind, key)
}

/// 写一盘缓存；返回是否真的落盘成功（.tmp → rename）。读开关不影响写。
fn write_cache_in(root: &Path, kind: &str, key: &str, text: &str) -> bool {
    let dir = root.join(kind);
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let p = dir.join(format!("{key}.tmp"));
    let dst = dat_path_in(root, kind, key);
    if std::fs::write(&p, text).is_ok() {
        if std::fs::rename(&p, &dst).is_ok() {
            return true;
        }
        let _ = std::fs::remove_file(&p);
    }
    false
}

/// 公共写盘入口：用真实缓存根。
fn write_cache(kind: &str, key: &str, text: &str) -> bool {
    write_cache_in(&cache_root(), kind, key, text)
}

// ---------------------------------------------------------------- 归属索引（内部函数一律带 root，测试只打临时目录）

fn index_path_in(root: &Path) -> PathBuf {
    root.join(INDEX_FILE)
}

fn dat_path_in(root: &Path, kind: &str, key: &str) -> PathBuf {
    root.join(kind).join(format!("{key}.dat"))
}

fn dat_size_in(root: &Path, kind: &str, key: &str) -> u64 {
    std::fs::metadata(dat_path_in(root, kind, key))
        .map(|m| m.len())
        .unwrap_or(0)
}

/// 读索引条目。文件缺失、JSON 损坏、形状不对——一律当空表，绝不 panic。
fn load_index_in(root: &Path) -> Vec<Value> {
    let Ok(raw) = std::fs::read_to_string(index_path_in(root)) else {
        return Vec::new();
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    v.get("entries")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|e| {
                    e.get("kind").and_then(Value::as_str).is_some()
                        && e.get("key").and_then(Value::as_str).is_some()
                })
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

/// 原子写索引；失败只返回 false，调用方一律忽略（登记失败不许影响导入）。
fn save_index_in(root: &Path, entries: &[Value]) -> bool {
    if std::fs::create_dir_all(root).is_err() {
        return false;
    }
    let p = index_path_in(root);
    let tmp = root.join(format!("{INDEX_FILE}.tmp"));
    let body = match serde_json::to_string(&json!({"version": 1, "entries": entries})) {
        Ok(s) => s,
        Err(_) => return false,
    };
    if std::fs::write(&tmp, body).is_err() {
        return false;
    }
    if std::fs::rename(&tmp, &p).is_ok() {
        return true;
    }
    let _ = std::fs::remove_file(&tmp);
    false
}

/// 目录里实际存在的 .dat：(kind, key, bytes)。
fn scan_dats_in(root: &Path) -> Vec<(String, String, u64)> {
    let mut out = Vec::new();
    for kind in CACHE_KINDS {
        let Ok(rd) = std::fs::read_dir(root.join(kind)) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("dat") {
                continue;
            }
            let Some(key) = p.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
                continue;
            };
            let bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            out.push((kind.to_string(), key, bytes));
        }
    }
    out
}

fn index_get<'a>(entries: &'a [Value], kind: &str, key: &str) -> Option<&'a Value> {
    entries.iter().find(|e| {
        e.get("kind").and_then(Value::as_str) == Some(kind)
            && e.get("key").and_then(Value::as_str) == Some(key)
    })
}

/// 归属是否命中这本（书名相同或原书路径相同；空值不算命中，避免把「未知归属」挂到某本书上）。
fn entry_owned_by(e: &Value, book: &str, src: &str) -> bool {
    let b = e.get("book").and_then(Value::as_str).unwrap_or("");
    let s = e.get("src").and_then(Value::as_str).unwrap_or("");
    (!book.is_empty() && b == book) || (!src.is_empty() && s == src)
}

/// 写盘成功后 upsert 一条归属；任何 IO 失败静默返回，绝不影响导入流程。
fn note_owner_in(root: &Path, kind: &str, key: &str, book: &str, src: &str) {
    let bytes = match std::fs::metadata(dat_path_in(root, kind, key)) {
        Ok(m) => m.len(),
        Err(_) => return,
    };
    let mut entries = load_index_in(root);
    entries.retain(|e| {
        !(e.get("kind").and_then(Value::as_str) == Some(kind)
            && e.get("key").and_then(Value::as_str) == Some(key))
    });
    entries.push(json!({
        "kind": kind,
        "key": key,
        "book": book,
        "src": src,
        "ts": now_ts(),
        "bytes": bytes,
    }));
    let _ = save_index_in(root, &entries);
}

/// 公共入口：用真实缓存根登记归属。静默失败。
pub fn note_cache_owner(kind: &str, key: &str, book: &str, src: &str) {
    note_owner_in(&cache_root(), kind, key, book, src);
}

/// 清单：把目录里的 .dat 与索引合并。索引里没有的标 known:false（book/src 留空）。
/// 只返回元数据，绝不返回缓存正文。
fn info_in(root: &Path) -> Value {
    let entries = load_index_in(root);
    let mut rows: Vec<Value> = Vec::new();
    let mut total_bytes = 0u64;
    let mut unknown = 0usize;
    for (kind, key, bytes) in scan_dats_in(root) {
        let (book, src, ts, known) = match index_get(&entries, &kind, &key) {
            Some(e) => (
                e.get("book")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                e.get("src")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                e.get("ts").and_then(Value::as_u64).unwrap_or(0),
                true,
            ),
            None => (String::new(), String::new(), 0, false),
        };
        if !known {
            unknown += 1;
        }
        total_bytes += bytes;
        rows.push(json!({
            "kind": kind, "key": key, "book": book, "src": src,
            "ts": ts, "bytes": bytes, "known": known,
        }));
    }
    rows.sort_by(|a, b| {
        let k = |v: &Value, f: &str| v.get(f).and_then(Value::as_str).unwrap_or("").to_string();
        (k(a, "kind"), k(a, "book"), k(a, "key")).cmp(&(k(b, "kind"), k(b, "book"), k(b, "key")))
    });
    let total = rows.len();
    json!({
        "ok": true,
        "total": total,
        "total_bytes": total_bytes,
        "unknown": unknown,
        "rows": rows,
    })
}

/// 公共入口：列清单（只读）。
pub fn import_cache_info() -> Value {
    info_in(&cache_root())
}

/// 目录里存在但索引没登记的条目（旧缓存）：条数与字节。
fn unknown_in(root: &Path) -> (usize, u64) {
    let entries = load_index_in(root);
    let mut n = 0usize;
    let mut b = 0u64;
    for (kind, key, bytes) in scan_dats_in(root) {
        if index_get(&entries, &kind, &key).is_none() {
            n += 1;
            b += bytes;
        }
    }
    (n, b)
}

/// 公共入口：未知归属的条数（删书消息里要提示）。
pub fn import_cache_unknown() -> usize {
    unknown_in(&cache_root()).0
}

/// 按归属删缓存：只删索引里书名或原书路径命中的条目，未知归属一律不动。
fn purge_for_in(root: &Path, book: &str, src: &str) -> (usize, u64) {
    if book.is_empty() && src.is_empty() {
        return (0, 0);
    }
    let entries = load_index_in(root);
    let mut keep: Vec<Value> = Vec::new();
    let mut n = 0usize;
    let mut bytes = 0u64;
    for e in entries {
        if entry_owned_by(&e, book, src) {
            let kind = e.get("kind").and_then(Value::as_str).unwrap_or("");
            let key = e.get("key").and_then(Value::as_str).unwrap_or("");
            bytes += dat_size_in(root, kind, key);
            let _ = std::fs::remove_file(dat_path_in(root, kind, key));
            n += 1;
        } else {
            keep.push(e);
        }
    }
    if n > 0 {
        let _ = save_index_in(root, &keep);
    }
    (n, bytes)
}

/// 公共入口：删这本书的导入缓存，返回（条数，字节）。
pub fn import_cache_purge_for(book: &str, src: &str) -> (usize, u64) {
    purge_for_in(&cache_root(), book, src)
}

/// 彻底删除专用：归属命中的清掉之后，把「目录里有、索引没登记」的旧条目也清掉。
/// 未知归属必须一起清——归属登记是后补的，历史遗留永远未知，只按归属清的话
/// 勾「使用缓存」重导入同一本书照样命中旧切章/旧提料/旧文风。
/// 空书名空路径直接返回四个 0：那种情况下无从判断归属，宁可一条不动。
fn purge_book_total_in(root: &Path, book: &str, src: &str) -> (usize, u64, usize, u64) {
    if book.is_empty() && src.is_empty() {
        return (0, 0, 0, 0);
    }
    let (owned, owned_bytes) = purge_for_in(root, book, src);
    let (unknown, unknown_bytes) = clear_unknown_in(root);
    (owned, owned_bytes, unknown, unknown_bytes)
}

/// 公共入口：彻底删书时清这本书的导入缓存（含无法归属的旧条目）。
/// 返回（归属条数，归属字节，未知条数，未知字节）。
pub fn import_cache_purge_book_total(book: &str, src: &str) -> (usize, u64, usize, u64) {
    purge_book_total_in(&cache_root(), book, src)
}

/// 清掉目录里所有 .dat（含未知归属）与整份索引。
fn clear_all_in(root: &Path) -> (usize, u64) {
    let dats = scan_dats_in(root);
    let mut n = 0usize;
    let mut bytes = 0u64;
    for (kind, key, size) in dats {
        bytes += size;
        if std::fs::remove_file(dat_path_in(root, &kind, &key)).is_ok() {
            n += 1;
        }
    }
    for kind in CACHE_KINDS {
        if let Ok(rd) = std::fs::read_dir(root.join(kind)) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("tmp") {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }
    let _ = std::fs::remove_file(index_path_in(root));
    (n, bytes)
}

/// 只清「目录里有、索引里没有」的旧缓存，索引不动。
fn clear_unknown_in(root: &Path) -> (usize, u64) {
    let entries = load_index_in(root);
    let mut n = 0usize;
    let mut bytes = 0u64;
    for (kind, key, size) in scan_dats_in(root) {
        if index_get(&entries, &kind, &key).is_some() {
            continue;
        }
        if std::fs::remove_file(dat_path_in(root, &kind, &key)).is_ok() {
            n += 1;
            bytes += size;
        }
    }
    (n, bytes)
}

fn clear_in(root: &Path, scope: &str, book: &str, src: &str) -> (usize, u64, String) {
    match scope {
        "all" => {
            let u = unknown_in(root).0;
            let (n, b) = clear_all_in(root);
            let tail = if u > 0 {
                format!("，含未知归属 {u} 条")
            } else {
                String::new()
            };
            (
                n,
                b,
                format!(
                    "已清空导入缓存 {n} 条（{btxt}）{tail}",
                    btxt = import_cache_bytes_text(b)
                ),
            )
        }
        "unknown" => {
            let (n, b) = clear_unknown_in(root);
            (
                n,
                b,
                format!(
                    "已清掉未知归属的导入缓存 {n} 条（{btxt}）；有归属记录的缓存没动",
                    btxt = import_cache_bytes_text(b)
                ),
            )
        }
        "book" => {
            let (n, b) = purge_for_in(root, book, src);
            let u = unknown_in(root).0;
            let tail = if u > 0 {
                format!("；另有未知归属 {u} 条没动，可在设置页「导入缓存」里清")
            } else {
                String::new()
            };
            let head = if book.is_empty() && src.is_empty() {
                "没给书名也没给原书路径".to_string()
            } else {
                format!("《{book}》的导入缓存已清")
            };
            (
                n,
                b,
                format!(
                    "{head} {n} 条（{btxt}）{tail}",
                    btxt = import_cache_bytes_text(b)
                ),
            )
        }
        other => (0, 0, format!("不认识的清理范围：{other}")),
    }
}

/// 公共入口：scope = all / unknown / book。返回（条数，字节，清账消息）。
pub fn import_cache_clear(scope: &str, book: &str, src: &str) -> (usize, u64, String) {
    clear_in(&cache_root(), scope, book, src)
}

// ---------------------------------------------------------------- 切章缓存

pub fn split_cache_key(text: &str, fallback_chars: usize) -> String {
    hex(digest(
        &SHA256,
        format!("split-v1|{}|{}", fallback_chars, text).as_bytes(),
    )
    .as_ref())
}

pub fn load_split_cache(
    text: &str,
    fallback_chars: usize,
) -> Option<(Vec<(String, String)>, Option<String>)> {
    let key = split_cache_key(text, fallback_chars);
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
) -> bool {
    let key = split_cache_key(text, fallback_chars);
    let v = json!({
        "version": 1,
        "parts": parts.iter().map(|(t, b)| json!([t, b])).collect::<Vec<_>>(),
        "style": style.clone().unwrap_or_default(),
    });
    match serde_json::to_string(&v) {
        Ok(s) => write_cache("split", &key, &s),
        Err(_) => false,
    }
}

// ---------------------------------------------------------------- 逐章提料缓存

pub fn material_cache_key(prompt: &str) -> String {
    hex(digest(&SHA256, prompt.as_bytes()).as_ref())
}

pub fn load_material_cache(key: &str) -> Option<String> {
    read_cache("material", key)
}

pub fn save_material_cache(key: &str, raw: &str) -> bool {
    write_cache("material", key, raw)
}

// ---------------------------------------------------------------- 文笔文风缓存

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

pub fn save_style_cache(key: &str, data: &Value) -> bool {
    let v = json!({"version": 1, "data": data});
    match serde_json::to_string(&v) {
        Ok(s) => write_cache("style", &key, &s),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 临时缓存根：只用进程号+标签命名，结束删掉，绝不碰真实用户缓存目录。
    fn tmp_root(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-impcache-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn put_dat(root: &Path, kind: &str, key: &str, body: &str) -> u64 {
        let dir = root.join(kind);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(format!("{key}.dat"));
        std::fs::write(&p, body).unwrap();
        std::fs::metadata(&p).unwrap().len()
    }

    /// 读开关是进程级全局，用例之间必须串行碰它（守卫 Drop 会恢复原值，持有锁即可看到干净状态）。
    static SWITCH_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn switch_lock() -> std::sync::MutexGuard<'static, ()> {
        SWITCH_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn 登记后清单能列出归属与字节() {
        let root = tmp_root("owned");
        let size = put_dat(&root, "split", "k1", "占位内容");
        note_owner_in(&root, "split", "k1", "测试书甲", "/tmp/测试书甲.txt");
        let info = info_in(&root);
        assert_eq!(info["total"].as_u64(), Some(1));
        let row = &info["rows"][0];
        assert_eq!(row["kind"].as_str(), Some("split"));
        assert_eq!(row["key"].as_str(), Some("k1"));
        assert_eq!(row["book"].as_str(), Some("测试书甲"));
        assert_eq!(row["src"].as_str(), Some("/tmp/测试书甲.txt"));
        assert_eq!(row["bytes"].as_u64(), Some(size));
        assert_eq!(row["known"].as_bool(), Some(true));
        assert!(row["ts"].as_u64().unwrap_or(0) > 0);
        // 清单只含元数据，正文不许出现在返回里
        assert!(!info.to_string().contains("占位内容"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 未登记的旧缓存标未知归属且书名为空() {
        let root = tmp_root("unknown");
        put_dat(&root, "style", "k9", "占位内容");
        put_dat(&root, "style", "k1", "占位内容二");
        note_owner_in(&root, "style", "k1", "测试书甲", "");
        // .dat 不在盘上的登记是空操作（只在写盘成功后登记）
        note_owner_in(&root, "style", "ghost", "测试书甲", "");
        let info = info_in(&root);
        assert_eq!(info["total"].as_u64(), Some(2));
        assert_eq!(info["unknown"].as_u64(), Some(1));
        assert_eq!(load_index_in(&root).len(), 1);
        let u = info["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["key"] == json!("k9"))
            .unwrap();
        assert_eq!(u["known"].as_bool(), Some(false));
        assert_eq!(u["book"].as_str(), Some(""));
        assert_eq!(u["src"].as_str(), Some(""));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 按书清只删这本书不碰别本与未知归属() {
        let root = tmp_root("purge");
        let a = put_dat(&root, "split", "ka", "aa");
        let s = put_dat(&root, "material", "ks", "sss");
        put_dat(&root, "style", "kb", "bbbb");
        put_dat(&root, "style", "ku", "u");
        note_owner_in(&root, "split", "ka", "测试书甲", "/tmp/甲.txt");
        note_owner_in(&root, "material", "ks", "测试书甲", "/tmp/甲.txt");
        note_owner_in(&root, "style", "kb", "测试书乙", "/tmp/乙.txt");
        let (n, bytes) = purge_for_in(&root, "测试书甲", "/tmp/甲.txt");
        assert_eq!(n, 2);
        assert_eq!(bytes, a + s);
        assert!(!root.join("split/ka.dat").exists());
        assert!(!root.join("material/ks.dat").exists());
        assert!(root.join("style/kb.dat").is_file());
        assert!(root.join("style/ku.dat").is_file());
        // 索引里这本书的两条同步删掉，别本那条还在（ku 从没登记过，不在索引里）
        let entries = load_index_in(&root);
        assert_eq!(entries.len(), 1);
        assert!(
            entries
                .iter()
                .all(|e| e["book"].as_str() != Some("测试书甲"))
        );
        // 再清一次没有匹配：不报错也不重复计数
        assert_eq!(purge_for_in(&root, "测试书甲", "/tmp/甲.txt"), (0, 0));
        // 空书名空路径不误伤未知归属
        assert_eq!(purge_for_in(&root, "", ""), (0, 0));
        assert!(root.join("style/ku.dat").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 彻底删书两段全清且别本保留() {
        let root = tmp_root("total");
        let a = put_dat(&root, "split", "ka", "aa");
        let s = put_dat(&root, "material", "ks", "sss");
        let u = put_dat(&root, "style", "ku", "uuuu");
        put_dat(&root, "style", "kb", "bbbb");
        note_owner_in(&root, "split", "ka", "测试书甲", "/tmp/甲.txt");
        note_owner_in(&root, "material", "ks", "测试书甲", "/tmp/甲.txt");
        note_owner_in(&root, "style", "kb", "测试书乙", "/tmp/乙.txt");
        let (n, bytes, unk, unk_bytes) = purge_book_total_in(&root, "测试书甲", "/tmp/甲.txt");
        assert_eq!((n, bytes), (2, a + s));
        assert_eq!((unk, unk_bytes), (1, u));
        assert!(!root.join("split/ka.dat").exists());
        assert!(!root.join("material/ks.dat").exists());
        assert!(!root.join("style/ku.dat").exists());
        // 别的书在索引里的条目与它的 .dat 一律保留
        assert!(root.join("style/kb.dat").is_file());
        let entries = load_index_in(&root);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["book"].as_str(), Some("测试书乙"));
        // 再清一次：没得清就是四个 0，不报错
        assert_eq!(
            purge_book_total_in(&root, "测试书甲", "/tmp/甲.txt"),
            (0, 0, 0, 0)
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 彻底删的空归属兜底不碰任何缓存() {
        let root = tmp_root("totalempty");
        put_dat(&root, "style", "ku", "uuuu");
        put_dat(&root, "style", "kb", "bbbb");
        note_owner_in(&root, "style", "kb", "测试书甲", "");
        let index_before = std::fs::read(index_path_in(&root)).unwrap();
        assert_eq!(purge_book_total_in(&root, "", ""), (0, 0, 0, 0));
        assert!(root.join("style/ku.dat").is_file());
        assert!(root.join("style/kb.dat").is_file());
        assert_eq!(std::fs::read(index_path_in(&root)).unwrap(), index_before);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 三种清理范围各自口径() {
        let root = tmp_root("scope");
        put_dat(&root, "split", "ka", "aa");
        put_dat(&root, "style", "kb", "bbbb");
        put_dat(&root, "material", "ku", "unknownbody");
        note_owner_in(&root, "split", "ka", "测试书甲", "");
        note_owner_in(&root, "style", "kb", "测试书乙", "");
        let (n, _b, msg) = clear_in(&root, "unknown", "", "");
        assert_eq!(n, 1);
        assert!(root.join("split/ka.dat").is_file());
        assert!(root.join("style/kb.dat").is_file());
        assert!(!root.join("material/ku.dat").exists());
        assert!(msg.contains("未知归属"));
        // 留一条没登记的旧缓存，按书清时要提示它没动
        put_dat(&root, "material", "kx", "x");
        let (n, b, msg) = clear_in(&root, "book", "测试书甲", "");
        assert_eq!((n, b), (1, 2));
        assert!(!root.join("split/ka.dat").exists());
        assert!(root.join("style/kb.dat").is_file());
        assert!(root.join("material/kx.dat").is_file());
        assert!(msg.contains("设置页"));
        let (n, _, _) = clear_in(&root, "all", "", "");
        assert_eq!(n, 2);
        assert!(!root.join("style/kb.dat").exists());
        assert!(!root.join("material/kx.dat").exists());
        assert!(load_index_in(&root).is_empty());
        assert!(!index_path_in(&root).exists());
        // 范围不认识：不动盘，只回一句
        let (n, b, msg) = clear_in(&root, "nope", "", "");
        assert_eq!((n, b), (0, 0));
        assert!(msg.contains("nope"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 索引损坏或缺失时清单照常且不panic() {
        let root = tmp_root("corrupt");
        put_dat(&root, "split", "kd", "body");
        std::fs::write(index_path_in(&root), b"{ this is not json").unwrap();
        let info = info_in(&root);
        assert_eq!(info["ok"].as_bool(), Some(true));
        assert_eq!(info["total"].as_u64(), Some(1));
        assert_eq!(info["unknown"].as_u64(), Some(1));
        assert_eq!(info["rows"][0]["book"].as_str(), Some(""));
        // 损坏的索引照常登记：覆盖后清单恢复归属
        note_owner_in(&root, "split", "kd", "测试书甲", "");
        assert_eq!(info_in(&root)["rows"][0]["known"].as_bool(), Some(true));
        // 索引文件缺失
        std::fs::remove_file(index_path_in(&root)).unwrap();
        assert!(load_index_in(&root).is_empty());
        assert_eq!(info_in(&root)["unknown"].as_u64(), Some(1));
        assert_eq!(purge_for_in(&root, "测试书甲", ""), (0, 0));
        // 非 .dat 文件不进清单
        std::fs::write(root.join("split/stray.txt"), b"x").unwrap();
        assert_eq!(info_in(&root)["total"].as_u64(), Some(1));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 同键重复登记只留一条() {
        let root = tmp_root("upsert");
        put_dat(&root, "style", "k1", "a");
        note_owner_in(&root, "style", "k1", "测试书甲", "/tmp/甲.txt");
        std::fs::write(root.join("style/k1.dat"), "aaaa").unwrap();
        note_owner_in(&root, "style", "k1", "测试书甲", "/tmp/甲.txt");
        let entries = load_index_in(&root);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["bytes"].as_u64(), Some(4));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 守卫置位期间读不到缓存且drop后恢复() {
        let _lock = switch_lock();
        let root = tmp_root("off");
        put_dat(&root, "split", "k1", "占位内容");
        assert!(!cache_reads_off());
        assert_eq!(
            read_cache_in(&root, "split", "k1").as_deref(),
            Some("占位内容")
        );
        {
            let guard = ignore_cache_guard();
            assert!(cache_reads_off());
            assert_eq!(read_cache_in(&root, "split", "k1"), None);
            drop(guard);
        }
        assert!(!cache_reads_off());
        assert_eq!(
            read_cache_in(&root, "split", "k1").as_deref(),
            Some("占位内容")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 嵌套守卫drop后恢复原值而不是无脑置假() {
        let _lock = switch_lock();
        let root = tmp_root("nest");
        put_dat(&root, "material", "k1", "占位内容");
        let outer = ignore_cache_guard();
        assert!(cache_reads_off());
        {
            // 进入时原值已为真：内层守卫退出必须恢复成真，不能把外层关掉
            let inner = ignore_cache_guard();
            assert!(cache_reads_off());
            drop(inner);
        }
        assert!(cache_reads_off());
        assert_eq!(read_cache_in(&root, "material", "k1"), None);
        drop(outer);
        assert!(!cache_reads_off());
        assert_eq!(
            read_cache_in(&root, "material", "k1").as_deref(),
            Some("占位内容")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 读开关默认为假且缺文件照常未命中() {
        let _lock = switch_lock();
        let root = tmp_root("default");
        put_dat(&root, "style", "k1", "占位内容");
        assert!(!cache_reads_off());
        assert_eq!(
            read_cache_in(&root, "style", "k1").as_deref(),
            Some("占位内容")
        );
        assert_eq!(read_cache_in(&root, "style", "ghost"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn 读开关只挡读不挡写() {
        let _lock = switch_lock();
        let root = tmp_root("wunblocked");
        let guard = ignore_cache_guard();
        assert!(write_cache_in(&root, "split", "k1", "新写的占位内容"));
        assert!(root.join("split/k1.dat").is_file());
        assert!(!root.join("split/k1.tmp").exists());
        assert_eq!(read_cache_in(&root, "split", "k1"), None);
        drop(guard);
        assert_eq!(
            read_cache_in(&root, "split", "k1").as_deref(),
            Some("新写的占位内容")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
