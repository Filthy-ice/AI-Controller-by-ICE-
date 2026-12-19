//! 偏好与旧版档案。口径来自旧版：`llama-console.py:151/169/774/777`。
//! 铁律：旧程序的文件只读，本应用只往自己的目录写（`paths.rs`）。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};

pub const GLOBAL_CTX_KEY: &str = "*";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kv_cache: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quant_pref: Option<String>,
    /// 家族名 → ctx；`"*"` 是没单独设过的模型（含以后新下载的）用的全局值。
    #[serde(default)]
    pub ctx_default: BTreeMap<String, u64>,
    /// 认不出的键原样留着，写回时不丢——不许静默降级。
    #[serde(flatten, default)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

impl Prefs {
    pub fn ctx_for(&self, family: &str) -> Option<u64> {
        self.ctx_default
            .get(family)
            .or_else(|| self.ctx_default.get(GLOBAL_CTX_KEY))
            .copied()
    }

    pub fn set_ctx_for(&mut self, family: &str, ctx: u64) {
        self.ctx_default.insert(family.to_string(), ctx);
    }
}

/// 读不出内容时返回默认值加一句原因，由界面原样显示，不吞掉。
pub fn load_prefs(path: &Path) -> (Prefs, Option<String>) {
    match std::fs::read_to_string(path) {
        Err(e) if path.exists() => (
            Prefs::default(),
            Some(format!("{} 读不了：{e}", path.display())),
        ),
        Err(_) => (Prefs::default(), None),
        Ok(s) if s.trim().is_empty() => (Prefs::default(), None),
        Ok(s) => match serde_json::from_str::<Prefs>(&s) {
            Ok(p) => (p, None),
            Err(e) => (
                Prefs::default(),
                Some(format!("{} 不是预期格式：{e}", path.display())),
            ),
        },
    }
}

pub fn save_prefs(path: &Path, prefs: &Prefs) -> Result<(), String> {
    write_json(path, prefs)
}

/// 先写同目录临时文件再改名，进程中途挂掉不会留下半份配置。
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let dir = path
        .parent()
        .ok_or_else(|| format!("{} 没有父目录", path.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    let tmp = dir.join(format!(
        ".{}.{}.tmp",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    let mut f =
        std::fs::File::create(&tmp).map_err(|e| format!("建 {} 失败：{e}", tmp.display()))?;
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| format!("序列化失败：{e}"))?;
    f.write_all(&bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    drop(f);
    std::fs::rename(&tmp, path).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))
}

/// 实测点复用 meta 里的定义，避免两份字段清单各说各话。
pub use crate::meta::CtxPoint;

/// 一档失败的原因。旧版存的是 {"ctx":…, "why":…}，两边同形才能互读。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailPoint {
    pub ctx: u64,
    pub why: String,
}

/// 测前要停、测后要按原样起回去的那几项：alias/cache/engine 缺一个就会改模型名或 KV 精度
/// （llama-ctx-probe.py:116-119：只按文件名起，ST 那份按名字选的配置当场失效）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreTarget {
    pub path: PathBuf,
    pub port: u16,
    pub ctx: u64,
    pub ngl: i32,
    pub file: String,
    pub alias: String,
    pub cache: String,
    pub engine: String,
}

impl From<&ServiceRecord> for RestoreTarget {
    fn from(r: &ServiceRecord) -> RestoreTarget {
        RestoreTarget {
            path: PathBuf::from(&r.path),
            port: r.port,
            ctx: r.ctx,
            ngl: r.ngl as i32,
            file: r.file.clone(),
            alias: r.alias.clone(),
            cache: r.cache.clone(),
            engine: r.engine.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CtxProfile {
    pub key: String,
    pub file: String,
    pub train_ctx: u64,
    pub size_gib: f64,
    pub ok: Vec<CtxPoint>,
    /// 失败记录原样留着：旧版以后加的字段不该被这边吃掉。
    pub fail: Vec<FailPoint>,
    pub max: u64,
    pub rec: u64,
    pub note: String,
    pub tested: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rec_vram_mib: Option<u64>,
}

#[derive(Deserialize)]
struct RawProfile {
    #[serde(default)]
    file: String,
    #[serde(default)]
    train_ctx: u64,
    #[serde(default)]
    size_gib: f64,
    #[serde(default)]
    ok: Vec<CtxPoint>,
    #[serde(default)]
    fail: Vec<FailPoint>,
    #[serde(default)]
    max: u64,
    #[serde(default)]
    rec: u64,
    #[serde(default)]
    note: String,
    #[serde(default)]
    tested: String,
    #[serde(default)]
    rec_vram_mib: Option<u64>,
}

/// 与 Python `os.path.abspath` 同义的字符串形式（不要求文件存在）。
pub fn abspath_str(p: &Path) -> String {
    std::path::absolute(p)
        .unwrap_or_else(|_| p.to_path_buf())
        .display()
        .to_string()
}

/// 合并写一档实测结果。读旧内容→换掉这一个 key→原子写回，别把其它模型的档案冲掉
/// （旧版 `profile_set`，llama-console.py:151-161）。
pub fn profile_set(path: &Path, name: &str, rec: &CtxProfile) -> Result<(), String> {
    let mut table: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(obj) = v.as_object() {
                table = obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            }
        }
    }
    table.insert(
        name.to_string(),
        serde_json::to_value(rec).map_err(|e| format!("序列化失败：{e}"))?,
    );
    write_json(path, &table)
}

/// 一次性只读导入旧版实测档案。文件不存在不算错，返回空表加一句说明。
pub fn import_ctx_profiles(path: &Path) -> Result<(Vec<CtxProfile>, Option<String>), String> {
    if !path.exists() {
        return Ok((
            Vec::new(),
            Some(format!("{} 不存在，没有旧实测档案可导入", path.display())),
        ));
    }
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    if text.trim().is_empty() {
        return Ok((Vec::new(), Some(format!("{} 是空的", path.display()))));
    }
    let raw: BTreeMap<String, RawProfile> =
        serde_json::from_str(&text).map_err(|e| format!("{} 不是预期格式：{e}", path.display()))?;
    let out = raw
        .into_iter()
        .map(|(key, p)| CtxProfile {
            key,
            file: p.file,
            train_ctx: p.train_ctx,
            size_gib: p.size_gib,
            ok: p.ok,
            fail: p.fail,
            max: p.max,
            rec: p.rec,
            note: p.note,
            tested: p.tested,
            rec_vram_mib: p.rec_vram_mib,
        })
        .collect();
    Ok((out, None))
}

/// 端口能不能用。占用与否要用 bind 探，连一下 localhost 探不出来。
pub fn port_free(port: u16) -> bool {
    TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).is_ok()
}

pub fn first_free_port(from: u16, count: u16) -> Option<u16> {
    (0..count).find_map(|d| {
        let p = from.checked_add(d)?;
        if port_free(p) { Some(p) } else { None }
    })
}

/// 一个在跑的服务，字段照旧版 `servers[port]`（llama-console.py:1514-1524）：
/// 恢复服务时 alias/moe/moe_cache 必须原样传回；Strata 的 pid 会换成长活的 serve.server。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServiceRecord {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub ctx: u64,
    #[serde(default)]
    pub ngl: i64,
    #[serde(default)]
    pub pid: u32,
    #[serde(default)]
    pub started: u64,
    #[serde(default)]
    pub log: String,
    #[serde(default)]
    pub cache: String,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub embed: bool,
    #[serde(default)]
    pub moe: bool,
    #[serde(default)]
    pub moe_cache: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert_vram: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_reserve_mib: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_apps: Option<Vec<String>>,
    /// 启动那一刻的显存预估（字节，照旧版 `predict = pr["total"]`）
    #[serde(default)]
    pub predict: u64,
    #[serde(default)]
    pub multimodal: bool,
    /// Strata/Basalt/Qwen4-GGUF 就绪后从 `/v1/models` 抓到的 id（旧版 `_server_model_id` 只认它）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State {
    /// 键是端口号字符串，与旧版 `{}` 空档兼容。
    #[serde(default)]
    pub servers: BTreeMap<String, ServiceRecord>,
    #[serde(flatten, default)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

pub fn load_state(path: &Path) -> (State, Option<String>) {
    match std::fs::read_to_string(path) {
        Err(e) if path.exists() => (
            State::default(),
            Some(format!("{} 读不了：{e}", path.display())),
        ),
        Err(_) => (State::default(), None),
        Ok(s) if s.trim().is_empty() => (State::default(), None),
        Ok(s) => match serde_json::from_str::<State>(&s) {
            Ok(v) => (v, None),
            Err(e) => (
                State::default(),
                Some(format!("{} 不是预期格式：{e}", path.display())),
            ),
        },
    }
}

pub fn save_state(path: &Path, state: &State) -> Result<(), String> {
    write_json(path, state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmpdir(tag: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("saobing-store-test-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn 认不出的偏好键写回不能丢() {
        let d = tmpdir("rest");
        let p = d.join("prefs.json");
        std::fs::write(&p, r#"{"kv_cache":"q8_0","ctx_default":{"qwen3.8-9b-uncensored":131072},"future_thing":42}"#)
            .unwrap();
        let (prefs, note) = load_prefs(&p);
        assert!(note.is_none(), "{note:?}");
        assert_eq!(prefs.kv_cache.as_deref(), Some("q8_0"));
        assert_eq!(prefs.ctx_for("qwen3.8-9b-uncensored"), Some(131072));
        save_prefs(&p, &prefs).unwrap();
        let back = std::fs::read_to_string(&p).unwrap();
        assert!(back.contains("future_thing"), "{back}");
    }

    #[test]
    fn 全局默认兜住没单独设过的家族() {
        let mut prefs = Prefs::default();
        prefs.set_ctx_for("*", 8192);
        prefs.set_ctx_for("llama", 32768);
        assert_eq!(prefs.ctx_for("llama"), Some(32768));
        assert_eq!(prefs.ctx_for("qwen4-never-set"), Some(8192));
    }

    #[test]
    fn 坏json要说清不许当空配置() {
        let d = tmpdir("bad");
        let p = d.join("prefs.json");
        std::fs::write(&p, "{不是 json").unwrap();
        let (_, note) = load_prefs(&p);
        let n = note.expect("坏文件必须给原因");
        assert!(n.contains("不是预期格式"), "{n}");
    }

    #[test]
    fn 旧档案导入保住实测数字() {
        let d = tmpdir("import");
        let p = d.join("profiles.json");
        std::fs::write(
            &p,
            r#"{"a-Q4_K_M":{"file":"a-Q4_K_M.gguf","train_ctx":131072,"size_gib":2.09,
                "ok":[{"ctx":32768,"vram_mib":5756,"load_s":1.0,"free_after_mib":11440,"out":"hi"}],
                "fail":[],"max":65536,"rec":32768,"note":"实测","tested":"2026-10-25 19:44:42","rec_vram_mib":5800}}"#,
        )
        .unwrap();
        let (rows, note) = import_ctx_profiles(&p).unwrap();
        assert!(note.is_none(), "{note:?}");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].ok[0].vram_mib, 5756);
        assert_eq!(rows[0].rec_vram_mib, Some(5800));
        assert_eq!(rows[0].max, 65536);
    }

    #[test]
    fn 端口探测要说占用() {
        let held = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).unwrap();
        let port = held.local_addr().unwrap().port();
        assert!(!port_free(port));
        assert_eq!(first_free_port(port, 1), None);
        assert!(first_free_port(port, 64).is_some());
    }
}
