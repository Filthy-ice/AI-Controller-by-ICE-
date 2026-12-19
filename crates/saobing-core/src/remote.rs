//! 远程模型厂商配置与调用（OpenAI 兼容 / Anthropic / Gemini）。
//! 远程模型不占本地显存，用虚拟端口 59000+ 接入现有服务选择与聊天链路；传输走系统 curl。

use crate::novel::{self, Chat, ChatOpts};
use crate::paths::Paths;
use crate::store;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::Write;
use std::process::Command;
use std::time::Instant;

fn default_think() -> String {
    "auto".to_string()
}

fn default_max_out() -> u64 {
    16384
}

pub fn normalize_think(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "off" | "low" | "medium" | "high" => s.trim().to_ascii_lowercase(),
        _ => "auto".to_string(),
    }
}

pub fn think_name(s: &str) -> &'static str {
    match normalize_think(s).as_str() {
        "off" => "关闭",
        "low" => "低",
        "medium" => "中",
        "high" => "高",
        _ => "自动",
    }
}

pub fn normalize_think_level(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "auto" | "low" | "medium" | "high" => s.trim().to_ascii_lowercase(),
        _ => "medium".to_string(),
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RemoteModel {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default, skip_serializing)]
    pub api_key: String,
    #[serde(default)]
    pub api_key_enc: String,
    #[serde(default)]
    pub ctx: u64,
    #[serde(default = "default_think")]
    pub think: String,
    #[serde(default)]
    pub think_level: String,
    #[serde(default = "default_max_out")]
    pub max_out: u64,
    #[serde(default)]
    pub port: u16,
}

pub fn providers() -> Vec<Value> {
    vec![
        json!({"id":"openai","name":"OpenAI","protocol":"openai","base":"https://api.openai.com/v1","ctx_default":128000,"ctx_options":[128000,200000,400000,1000000],"models":["gpt-4.1","gpt-5.5","gpt-5.4"]}),
        json!({"id":"anthropic","name":"Anthropic Claude","protocol":"anthropic","base":"https://api.anthropic.com","ctx_default":200000,"ctx_options":[200000,400000,1000000],"models":["claude-sonnet-4-6","claude-haiku-4-5","claude-sonnet-5"]}),
        json!({"id":"google","name":"Google Gemini","protocol":"gemini","base":"https://generativelanguage.googleapis.com","ctx_default":1000000,"ctx_options":[200000,400000,1000000],"models":["gemini-2.5-flash","gemini-2.5-pro","gemini-4-hydrogen"]}),
        json!({"id":"deepseek","name":"DeepSeek 深度求索","protocol":"openai","base":"https://api.deepseek.com/v1","ctx_default":1000000,"ctx_options":[128000,200000,400000,1000000],"models":["deepseek-v4-pro","deepseek-v4-flash","deepseek-v4-flash-vision-exp"]}),
        json!({"id":"qwen","name":"阿里云百炼 / 通义千问","protocol":"openai","base":"https://dashscope.aliyuncs.com/compatible-mode/v1","ctx_default":128000,"ctx_options":[128000,200000,256000,400000,1000000],"models":["qwen3.5-plus","qwen3.5-27b","qwen3.6-35b-a3b"]}),
        json!({"id":"moonshot","name":"月之暗面 Kimi","protocol":"openai","base":"https://api.moonshot.cn/v1","ctx_default":256000,"ctx_options":[128000,200000,256000,1000000],"models":["kimi-k3","kimi-k2.6","kimi-k3.1-pro"]}),
        json!({"id":"zhipu","name":"智谱 GLM","protocol":"openai","base":"https://open.bigmodel.cn/api/paas/v4","ctx_default":200000,"ctx_options":[128000,200000,400000,1000000],"models":["glm-5","glm-5.3","glm-4.7"]}),
        json!({"id":"minimax","name":"MiniMax","protocol":"openai","base":"https://api.minimax.chat/v1","ctx_default":200000,"ctx_options":[200000,400000,1000000],"models":["MiniMax-M3","MiniMax-M2.5","MiniMax-M2"]}),
        json!({"id":"siliconflow","name":"硅基流动 SiliconFlow","protocol":"openai","base":"https://api.siliconflow.cn/v1","ctx_default":128000,"ctx_options":[128000,200000,256000,400000,1000000],"models":["deepseek-ai/DeepSeek-V3","Qwen/Qwen3.5-122B-A10B"]}),
        json!({"id":"openrouter","name":"OpenRouter","protocol":"openai","base":"https://openrouter.ai/api/v1","ctx_default":200000,"ctx_options":[128000,200000,400000,1000000],"models":["openai/gpt-4.1","anthropic/claude-sonnet-4.6","qwen/qwen3.5-plus"]}),
        json!({"id":"xai","name":"xAI Grok","protocol":"openai","base":"https://api.x.ai/v1","ctx_default":200000,"ctx_options":[128000,200000,400000,500000,1000000],"models":["grok-4.3","grok-4.5","grok-4.20-0309-reasoning"]}),
        json!({"id":"groq","name":"Groq","protocol":"openai","base":"https://api.groq.com/openai/v1","ctx_default":128000,"ctx_options":[32000,128000],"models":["llama-3.3-70b-versatile","llama-3.1-8b-instant"]}),
        json!({"id":"custom","name":"自定义（OpenAI 兼容）","protocol":"openai","base":"","ctx_default":128000,"ctx_options":[32000,64000,128000,200000,400000,1000000],"models":[]}),
    ]
}

fn provider_def(id: &str) -> Option<Value> {
    providers()
        .into_iter()
        .find(|p| p["id"].as_str() == Some(id))
}

pub fn provider_name(id: &str) -> String {
    provider_def(id)
        .and_then(|p| p["name"].as_str().map(|s| s.to_string()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| id.to_string())
}

const CATALOG_PROVIDERS: &[(&str, &str)] = &[
    ("openai", "openai"),
    ("anthropic", "anthropic"),
    ("google", "google"),
    ("deepseek", "deepseek"),
    ("qwen", "alibaba-cn"),
    ("moonshot", "moonshotai-cn"),
    ("zhipu", "zhipuai"),
    ("minimax", "minimax-cn"),
    ("siliconflow", "siliconflow-cn"),
    ("openrouter", "openrouter"),
    ("xai", "xai"),
    ("groq", "groq"),
];

fn catalog_md_key(provider: &str) -> Option<&'static str> {
    CATALOG_PROVIDERS
        .iter()
        .find(|(k, _)| *k == provider.trim())
        .map(|(_, v)| *v)
}

fn extract_catalog_rows(full: &Value, md_key: &str) -> Vec<Value> {
    let models = match full
        .get(md_key)
        .and_then(|p| p.get("models"))
        .and_then(Value::as_object)
    {
        Some(m) => m,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    for (id, m) in models {
        let modal = m.get("modalities");
        let input_text = modal
            .and_then(|x| x.get("input"))
            .and_then(Value::as_array)
            .map(|a| a.iter().any(|s| s.as_str() == Some("text")))
            .unwrap_or(true);
        let output_text = modal
            .and_then(|x| x.get("output"))
            .and_then(Value::as_array)
            .map(|a| a.iter().any(|s| s.as_str() == Some("text")))
            .unwrap_or(true);
        if !input_text || !output_text {
            continue;
        }
        let name = m.get("name").and_then(Value::as_str).unwrap_or("").trim();
        let label = if name.is_empty() {
            id.clone()
        } else {
            name.to_string()
        };
        let mut row = json!({"id": id, "label": label, "catalog": true});
        if let Some(ctx) = m
            .get("limit")
            .and_then(|x| x.get("context"))
            .and_then(Value::as_u64)
        {
            if ctx > 0 {
                row["ctx"] = json!(ctx);
            }
        }
        if m.get("reasoning").and_then(Value::as_bool).unwrap_or(false) {
            row["reasoning"] = json!(true);
        }
        out.push(row);
    }
    out.sort_by(|a, b| {
        a["label"]
            .as_str()
            .unwrap_or("")
            .to_lowercase()
            .cmp(&b["label"].as_str().unwrap_or("").to_lowercase())
    });
    out
}

const CATALOG_FALLBACK_JSON: &str = include_str!("models_catalog_fallback.json");
static CATALOG_FETCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn fallback_catalog(provider: &str) -> Vec<Value> {
    let v: Value = serde_json::from_str(CATALOG_FALLBACK_JSON).unwrap_or_else(|_| json!({}));
    v.get(provider)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn fetch_catalog_all() -> Result<serde_json::Map<String, Value>, String> {
    let raw = curl_get("https://models.dev/api.json", &[], 60)?;
    let full: Value = serde_json::from_str(&raw).map_err(|e| format!("模型目录不是 JSON：{e}"))?;
    let mut map = serde_json::Map::new();
    for (our, md) in CATALOG_PROVIDERS {
        let rows = extract_catalog_rows(&full, md);
        if !rows.is_empty() {
            map.insert((*our).to_string(), Value::Array(rows));
        }
    }
    if map.is_empty() {
        return Err("公共模型目录里没有匹配到厂商模型".to_string());
    }
    Ok(map)
}

/// 公共模型目录（models.dev，免认证）：带可读模型名和上下文长度；本地缓存 24 小时。
/// 缓存缺失/过期时先立即返回内置目录快照，并在后台刷新实时目录。
pub fn catalog_models(paths: &Paths, provider: &str) -> Result<Vec<Value>, String> {
    let our = provider.trim();
    if catalog_md_key(our).is_none() {
        return Ok(Vec::new());
    }
    let cache = paths.config_dir.join("models_catalog.json");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut stale: Option<Vec<Value>> = None;
    if let Ok(raw) = std::fs::read_to_string(&cache) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            let fetched = v["fetched_at"].as_u64().unwrap_or(0);
            if let Some(arr) = v["providers"].get(our).and_then(Value::as_array) {
                if !arr.is_empty() {
                    if now.saturating_sub(fetched) < 86400 {
                        return Ok(arr.clone());
                    }
                    stale = Some(arr.clone());
                }
            }
        }
    }
    let out = stale.unwrap_or_else(|| fallback_catalog(our));
    if !CATALOG_FETCHING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let cache_path = cache.clone();
        std::thread::spawn(move || {
            if let Ok(map) = fetch_catalog_all() {
                let providers = Value::Object(map);
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let _ = store::write_json(
                    &cache_path,
                    &json!({"fetched_at": now, "providers": providers}),
                );
            }
            CATALOG_FETCHING.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }
    Ok(out)
}

pub fn builtin_models(provider: &str) -> Vec<Value> {
    let def = match provider_def(provider.trim()) {
        Some(d) => d,
        None => return Vec::new(),
    };
    def["models"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(|id| json!({"id": id, "label": id, "builtin": true}))
                .collect()
        })
        .unwrap_or_default()
}

const KEY_FILE: &str = "remote_models.key";
const ENC_PREFIX: &str = "enc:v1:";

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("密文长度不对".to_string());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char)
            .to_digit(16)
            .ok_or_else(|| "密文含非法字符".to_string())?;
        let lo = (bytes[i + 1] as char)
            .to_digit(16)
            .ok_or_else(|| "密文含非法字符".to_string())?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

fn key_path(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join(KEY_FILE)
}

fn load_or_create_key(paths: &Paths) -> Result<[u8; 32], String> {
    let kp = key_path(paths);
    if let Ok(raw) = std::fs::read(&kp) {
        if raw.len() == 32 {
            let mut k = [0u8; 32];
            k.copy_from_slice(&raw);
            return Ok(k);
        }
        return Err("密钥文件损坏（长度不是 32 字节）".to_string());
    }
    let _ = std::fs::create_dir_all(&paths.config_dir);
    let rng = SystemRandom::new();
    let mut key = [0u8; 32];
    rng.fill(&mut key)
        .map_err(|_| "生成随机密钥失败".to_string())?;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    match opts.open(&kp) {
        Ok(mut f) => {
            f.write_all(&key)
                .map_err(|e| format!("写密钥文件失败：{e}"))?;
            Ok(key)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let raw = std::fs::read(&kp).map_err(|e| format!("读密钥文件失败：{e}"))?;
            if raw.len() != 32 {
                return Err("密钥文件损坏（长度不是 32 字节）".to_string());
            }
            let mut k = [0u8; 32];
            k.copy_from_slice(&raw);
            Ok(k)
        }
        Err(e) => Err(format!("建密钥文件失败：{e}")),
    }
}

fn seal_with_key(key_bytes: &[u8; 32], plain: &str) -> Result<String, String> {
    let unbound =
        UnboundKey::new(&AES_256_GCM, key_bytes).map_err(|_| "初始化加密失败".to_string())?;
    let key = LessSafeKey::new(unbound);
    let rng = SystemRandom::new();
    let mut nonce_bytes = [0u8; 12];
    rng.fill(&mut nonce_bytes)
        .map_err(|_| "生成随机数失败".to_string())?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let mut buf = plain.as_bytes().to_vec();
    key.seal_in_place_append_tag(nonce, Aad::empty(), &mut buf)
        .map_err(|_| "加密失败".to_string())?;
    let mut out = Vec::with_capacity(12 + buf.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&buf);
    Ok(format!("{}{}", ENC_PREFIX, hex_encode(&out)))
}

fn open_with_key(key_bytes: &[u8; 32], enc: &str) -> Result<String, String> {
    let body = enc
        .strip_prefix(ENC_PREFIX)
        .ok_or_else(|| "不是 v1 加密格式".to_string())?;
    let raw = hex_decode(body)?;
    if raw.len() < 12 + 16 {
        return Err("密文长度不对".to_string());
    }
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&raw[..12]);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let mut buf = raw[12..].to_vec();
    let unbound =
        UnboundKey::new(&AES_256_GCM, key_bytes).map_err(|_| "初始化解密失败".to_string())?;
    let key = LessSafeKey::new(unbound);
    let plain = key
        .open_in_place(nonce, Aad::empty(), &mut buf)
        .map_err(|_| "API Key 解密失败（密钥文件可能不匹配）".to_string())?;
    String::from_utf8(plain.to_vec()).map_err(|_| "解密结果不是有效文本".to_string())
}

pub fn protect_key(paths: &Paths, plain: &str) -> Result<String, String> {
    let key = load_or_create_key(paths)?;
    seal_with_key(&key, plain)
}

pub fn reveal_key(paths: &Paths, enc: &str) -> Result<String, String> {
    let key = load_or_create_key(paths)?;
    open_with_key(&key, enc)
}

pub fn mask_key(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    if chars.len() <= 8 {
        return "*".repeat(chars.len().max(6));
    }
    let prefix: String = chars.iter().take(3).collect();
    let suffix: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{}****{}", prefix, suffix)
}

fn effective_think_level(m: &RemoteModel) -> String {
    let raw = m.think_level.trim();
    if !raw.is_empty() {
        return normalize_think_level(raw);
    }
    let t = normalize_think(&m.think);
    if matches!(t.as_str(), "auto" | "low" | "medium" | "high") {
        t
    } else {
        "medium".to_string()
    }
}

pub fn remote_path(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join("remote_models.json")
}

pub fn list(paths: &Paths) -> Vec<RemoteModel> {
    let raw = std::fs::read_to_string(remote_path(paths)).unwrap_or_default();
    if raw.trim().is_empty() {
        return Vec::new();
    }
    let v: Value = serde_json::from_str(&raw).unwrap_or_else(|_| json!([]));
    let arr = if let Some(a) = v.as_array() {
        a.clone()
    } else if let Some(a) = v.get("models").and_then(Value::as_array) {
        a.clone()
    } else {
        return Vec::new();
    };
    let mut rows: Vec<RemoteModel> = arr
        .into_iter()
        .filter_map(|x| serde_json::from_value::<RemoteModel>(x).ok())
        .filter(|m| !m.model.trim().is_empty() && m.port > 0)
        .collect();
    let mut need_migrate = false;
    for m in &mut rows {
        m.think_level = effective_think_level(m);
        if !m.api_key_enc.is_empty() {
            if let Ok(k) = reveal_key(paths, &m.api_key_enc) {
                m.api_key = k;
            } else {
                m.api_key.clear();
            }
        } else if !m.api_key.is_empty() {
            need_migrate = true;
        }
    }
    if need_migrate {
        let _ = save(paths, &rows);
    }
    rows
}

fn save(paths: &Paths, rows: &[RemoteModel]) -> Result<(), String> {
    let mut out: Vec<RemoteModel> = Vec::with_capacity(rows.len());
    for m in rows {
        let mut c = m.clone();
        if c.api_key_enc.is_empty() && !c.api_key.is_empty() {
            c.api_key_enc = protect_key(paths, &c.api_key)?;
        }
        c.api_key.clear();
        out.push(c);
    }
    let v = serde_json::to_value(&out).map_err(|e| format!("序列化远程模型失败：{e}"))?;
    store::write_json(&remote_path(paths), &v)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ =
            std::fs::set_permissions(remote_path(paths), std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn find_by_port(paths: &Paths, port: u16) -> Option<RemoteModel> {
    list(paths).into_iter().find(|m| m.port == port)
}

pub fn list_ui(paths: &Paths) -> Vec<Value> {
    list(paths)
        .into_iter()
        .map(|m| {
            json!({
                "id": m.id,
                "label": m.label,
                "provider": m.provider,
                "provider_name": provider_name(&m.provider),
                "protocol": m.protocol,
                "base_url": m.base_url,
                "model": m.model,
                "ctx": m.ctx,
                "think": normalize_think(&m.think),
                "think_name": think_name(&m.think),
                "think_on": normalize_think(&m.think) != "off",
                "think_level": effective_think_level(&m),
                "think_level_name": think_name(&effective_think_level(&m)),
                "max_out": if m.max_out == 0 { default_max_out() } else { m.max_out },
                "port": m.port,
                "has_key": !m.api_key_enc.trim().is_empty() || !m.api_key.trim().is_empty(),
                "key_masked": if !m.api_key.trim().is_empty() { mask_key(&m.api_key) } else if !m.api_key_enc.trim().is_empty() { "（解密失败）".to_string() } else { String::new() },
            })
        })
        .collect()
}

fn alloc_port(paths: &Paths, existing: &[RemoteModel]) -> u16 {
    let mut used: std::collections::HashSet<u16> =
        existing.iter().map(|m| m.port).filter(|p| *p > 0).collect();
    let (st, _) = store::load_state(&paths.state());
    for k in st.servers.keys() {
        if let Ok(p) = k.parse::<u16>() {
            used.insert(p);
        }
    }
    for p in 59000u16..=59999u16 {
        if !used.contains(&p) {
            return p;
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
pub fn add(
    paths: &Paths,
    provider: &str,
    model: &str,
    base_url: &str,
    api_key: &str,
    label: &str,
    ctx: u64,
    think: &str,
    think_level: &str,
    max_out: u64,
) -> Result<RemoteModel, String> {
    let provider = provider.trim();
    let model = model.trim();
    if model.is_empty() {
        return Err("模型 ID 不能为空".to_string());
    }
    let def = provider_def(provider).ok_or_else(|| format!("不认识的厂商：{provider}"))?;
    let default_base = def["base"].as_str().unwrap_or("").trim();
    let base = if base_url.trim().is_empty() {
        default_base.to_string()
    } else {
        base_url.trim().trim_end_matches('/').to_string()
    };
    if base.is_empty() {
        return Err("这个厂商没有默认接口地址，请填写 Base URL（OpenAI 兼容地址，例如 http://127.0.0.1:8000/v1）".to_string());
    }
    let protocol = def["protocol"].as_str().unwrap_or("openai").to_string();
    let mut rows = list(paths);
    let port = alloc_port(paths, &rows);
    if port == 0 {
        return Err("远程模型端口 59000-59999 已满".to_string());
    }
    let pname = def["name"].as_str().unwrap_or(provider).to_string();
    let label = if label.trim().is_empty() {
        format!("{} · {}", pname, model)
    } else {
        label.trim().to_string()
    };
    let id = format!("remote-{}", port);
    let rm = RemoteModel {
        id,
        label: label.clone(),
        provider: provider.to_string(),
        protocol,
        base_url: base.clone(),
        model: model.to_string(),
        api_key: api_key.trim().to_string(),
        api_key_enc: String::new(),
        ctx: if ctx == 0 { 64000 } else { ctx },
        think: normalize_think(think),
        think_level: if think_level.trim().is_empty() {
            let t = normalize_think(think);
            if matches!(t.as_str(), "auto" | "low" | "medium" | "high") {
                t
            } else {
                "medium".to_string()
            }
        } else {
            normalize_think_level(think_level)
        },
        max_out: if max_out == 0 {
            default_max_out()
        } else {
            max_out.clamp(1024, 1_000_000)
        },
        port,
    };
    rows.push(rm.clone());
    save(paths, &rows)?;
    Ok(rm)
}

pub fn remove(paths: &Paths, id_or_port: &str) -> Result<String, String> {
    let mut rows = list(paths);
    let before = rows.len();
    let port = id_or_port.parse::<u16>().ok();
    rows.retain(|m| m.id != id_or_port && Some(m.port) != port);
    if rows.len() == before {
        return Err("没有找到这个远程模型".to_string());
    }
    save(paths, &rows)?;
    Ok(format!("已删除 {} 个远程模型", before - rows.len()))
}

pub fn key_get(paths: &Paths, id_or_port: &str) -> Result<String, String> {
    let port = id_or_port.parse::<u16>().ok();
    let rows = list(paths);
    let m = rows
        .iter()
        .find(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    if m.api_key.trim().is_empty() && !m.api_key_enc.trim().is_empty() {
        return Err("API Key 解密失败（密钥文件可能不匹配）".to_string());
    }
    Ok(m.api_key.clone())
}

pub fn think_set(
    paths: &Paths,
    id_or_port: &str,
    on: Option<bool>,
    level: Option<&str>,
) -> Result<(String, String, String, bool), String> {
    let mut rows = list(paths);
    let port = id_or_port.parse::<u16>().ok();
    let idx = rows
        .iter()
        .position(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    {
        let m = &mut rows[idx];
        if let Some(lv) = level {
            let nl = normalize_think_level(lv);
            m.think_level = nl.clone();
            if normalize_think(&m.think) != "off" {
                m.think = nl;
            }
        }
        if let Some(onv) = on {
            if onv {
                let lvl = effective_think_level(m);
                m.think = lvl;
            } else {
                m.think = "off".to_string();
            }
        }
        m.think_level = effective_think_level(m);
        let on_now = normalize_think(&m.think) != "off";
        let think = normalize_think(&m.think);
        let lvl = effective_think_level(m);
        let name = think_name(if on_now { &lvl } else { "off" }).to_string();
        save(paths, &rows)?;
        return Ok((think, lvl, name, on_now));
    }
}

pub fn ctx_set(paths: &Paths, id_or_port: &str, ctx: u64) -> Result<u64, String> {
    let mut rows = list(paths);
    let port = id_or_port.parse::<u16>().ok();
    let m = rows
        .iter_mut()
        .find(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    m.ctx = ctx.max(512);
    let out = m.ctx;
    save(paths, &rows)?;
    Ok(out)
}

pub fn max_out_set(paths: &Paths, id_or_port: &str, max_out: u64) -> Result<u64, String> {
    let mut rows = list(paths);
    let port = id_or_port.parse::<u16>().ok();
    let m = rows
        .iter_mut()
        .find(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    m.max_out = max_out.clamp(1024, 1_000_000);
    let out = m.max_out;
    save(paths, &rows)?;
    Ok(out)
}

pub fn test_draft(
    provider: &str,
    model: &str,
    base_url: &str,
    api_key: &str,
) -> Result<String, String> {
    let provider = provider.trim();
    let model = model.trim();
    if model.is_empty() {
        return Err("请先选择或填写模型 ID".to_string());
    }
    let def = provider_def(provider).ok_or_else(|| format!("不认识的厂商：{provider}"))?;
    let protocol = def["protocol"].as_str().unwrap_or("openai").to_string();
    let base = if base_url.trim().is_empty() {
        def["base"].as_str().unwrap_or("").trim().to_string()
    } else {
        base_url.trim().trim_end_matches('/').to_string()
    };
    if base.is_empty() {
        return Err("请先填写接口地址".to_string());
    }
    let rm = RemoteModel {
        id: "draft".into(),
        label: "draft".into(),
        provider: provider.to_string(),
        protocol,
        base_url: base,
        model: model.to_string(),
        api_key: api_key.trim().to_string(),
        api_key_enc: String::new(),
        ctx: 0,
        think: "off".into(),
        think_level: "medium".into(),
        max_out: 128,
        port: 0,
    };
    test_connection(&rm)
}

pub fn test_connection(rm: &RemoteModel) -> Result<String, String> {
    let mut t = rm.clone();
    t.think = "off".to_string();
    t.max_out = 128;
    let opts = ChatOpts {
        think: Some(false),
        ..Default::default()
    };
    let t0 = Instant::now();
    let r = chat(
        &t,
        "只回复 OK",
        "你是连通性测试助手，只回复 OK。",
        64,
        0.0,
        &rm.model,
        &opts,
    )?;
    let text = r.text.trim();
    if text.is_empty() {
        return Err(format!("连接成功但模型没有返回文字（finish={}）", r.finish));
    }
    let sample: String = text.chars().take(24).collect();
    Ok(format!(
        "连接成功（{:.1} 秒）：{}",
        t0.elapsed().as_secs_f64(),
        sample.replace('\n', " ")
    ))
}

pub fn test_by_id(paths: &Paths, id_or_port: &str) -> Result<String, String> {
    let port = id_or_port.parse::<u16>().ok();
    let rows = list(paths);
    let m = rows
        .iter()
        .find(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    if m.api_key.trim().is_empty() && !m.api_key_enc.trim().is_empty() {
        return Err("API Key 解密失败".to_string());
    }
    test_connection(m)
}

pub fn key_set(paths: &Paths, id_or_port: &str, new_key: &str) -> Result<String, String> {
    let mut rows = list(paths);
    let port = id_or_port.parse::<u16>().ok();
    let m = rows
        .iter_mut()
        .find(|m| m.id == id_or_port || Some(m.port) == port)
        .ok_or_else(|| "没有找到这个远程模型".to_string())?;
    let key = new_key.trim();
    m.api_key = key.to_string();
    m.api_key_enc.clear();
    save(paths, &rows)?;
    if key.is_empty() {
        Ok("API Key 已清空".to_string())
    } else {
        Ok(format!("API Key 已更新（{}）", mask_key(key)))
    }
}

fn curl_quote(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\n', '\r'], " ")
}

#[cfg(unix)]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(text.as_bytes())
}

#[cfg(not(unix))]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, text)
}

fn curl_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout_secs: u64,
) -> Result<String, String> {
    let nonce = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let body_p =
        body.map(|_| std::env::temp_dir().join(format!("saobing-remote-body-{nonce}.json")));
    let cfg_p = std::env::temp_dir().join(format!("saobing-remote-cfg-{nonce}.txt"));
    if let (Some(b), Some(p)) = (body, body_p.as_ref()) {
        write_private(p, b).map_err(|e| format!("写远程请求体失败：{e}"))?;
    }
    let mut cfg = String::new();
    cfg.push_str("location\ncompressed\nsilent\nshow-error\nfail-with-body\n");
    cfg.push_str("user-agent = \"AiController/0.1\"\n");
    cfg.push_str(&format!(
        "request = \"{}\"\nmax-time = {}\nconnect-timeout = 20\n",
        method,
        timeout_secs.max(30)
    ));
    cfg.push_str(&format!("url = \"{}\"\n", curl_quote(url)));
    cfg.push_str("header = \"Accept: application/json\"\n");
    if body.is_some() {
        cfg.push_str("header = \"Content-Type: application/json\"\n");
    }
    for (k, v) in headers {
        cfg.push_str(&format!(
            "header = \"{}: {}\"\n",
            curl_quote(k),
            curl_quote(v)
        ));
    }
    if let Some(p) = body_p.as_ref() {
        cfg.push_str(&format!("data-binary = \"@{}\"\n", p.display()));
    }
    write_private(&cfg_p, &cfg).map_err(|e| format!("写远程请求配置失败：{e}"))?;
    let out = Command::new("curl").arg("--config").arg(&cfg_p).output();
    if let Some(p) = body_p.as_ref() {
        let _ = std::fs::remove_file(p);
    }
    let _ = std::fs::remove_file(&cfg_p);
    match out {
        Err(e) => Err(format!("调用 curl 失败：{e}")),
        Ok(o) => {
            if o.status.success() {
                Ok(String::from_utf8_lossy(&o.stdout).into_owned())
            } else {
                let code = o.status.code().unwrap_or(-1);
                let body_s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                let err_s = String::from_utf8_lossy(&o.stderr).trim().to_string();
                let mut detail = if !body_s.is_empty() { body_s } else { err_s };
                if let Ok(j) = serde_json::from_str::<Value>(&detail) {
                    if let Some(m) = j
                        .get("error")
                        .and_then(|e| e.get("message"))
                        .and_then(Value::as_str)
                    {
                        detail = m.to_string();
                    } else if let Some(m) = j.get("message").and_then(Value::as_str) {
                        detail = m.to_string();
                    }
                }
                let detail: String = detail.chars().take(260).collect();
                let lower = detail.to_lowercase();
                if code == 28 {
                    Err(format!("远程模型超时（curl 28）：{detail}"))
                } else if lower.contains("authentication")
                    || lower.contains("unauthorized")
                    || lower.contains("invalid api key")
                    || lower.contains("invalid_api_key")
                    || lower.contains("api key")
                {
                    Err(format!(
                        "厂商认证失败（API Key 无效、填错或粘贴不完整）：{}",
                        detail.trim()
                    ))
                } else {
                    Err(format!(
                        "远程模型请求失败（curl {code}）：{}",
                        detail.trim()
                    ))
                }
            }
        }
    }
}

fn curl_post(
    url: &str,
    headers: &[(String, String)],
    body: &str,
    timeout_secs: u64,
) -> Result<String, String> {
    curl_request("POST", url, headers, Some(body), timeout_secs)
}

fn curl_get(url: &str, headers: &[(String, String)], timeout_secs: u64) -> Result<String, String> {
    curl_request("GET", url, headers, None, timeout_secs)
}

fn openai_base_versioned(b: &str) -> bool {
    let last_seg = b.rsplit('/').next().unwrap_or("");
    last_seg.len() > 1
        && last_seg.starts_with('v')
        && last_seg[1..].chars().all(|c| c.is_ascii_digit())
}

fn parse_model_array(v: &Value, label_keys: &[&str]) -> Vec<Value> {
    let arr = v
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| v.get("models").and_then(Value::as_array))
        .or_else(|| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for it in arr {
        let id = if let Some(s) = it.as_str() {
            s.trim().to_string()
        } else {
            it.get("id")
                .and_then(Value::as_str)
                .or_else(|| it.get("name").and_then(Value::as_str))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let id = id.strip_prefix("models/").unwrap_or(&id).to_string();
        if id.is_empty() {
            continue;
        }
        let mut label = String::new();
        for k in label_keys {
            if let Some(s) = it.get(*k).and_then(Value::as_str) {
                if !s.trim().is_empty() {
                    label = s.trim().to_string();
                    break;
                }
            }
        }
        if label.is_empty() {
            label = id.clone();
        }
        let mut ctx = 0u64;
        for k in [
            "context_length",
            "ctx",
            "context_window",
            "max_input_tokens",
            "inputTokenLimit",
            "max_context_length",
            "max_model_len",
        ] {
            if let Some(n) = it.get(k).and_then(Value::as_u64) {
                if n > 0 {
                    ctx = n;
                    break;
                }
            }
        }
        if ctx == 0 {
            ctx = it
                .get("top_provider")
                .and_then(|x| x.get("context_length"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
        }
        if ctx > 0 {
            out.push(json!({"id": id, "label": label, "ctx": ctx}));
        } else {
            out.push(json!({"id": id, "label": label}));
        }
    }
    out
}

/// 从厂商接口拉取当前可用模型列表（OpenAI 兼容 / Anthropic / Gemini）。
pub fn fetch_models(provider: &str, base_url: &str, api_key: &str) -> Result<Vec<Value>, String> {
    let provider = provider.trim();
    let def = provider_def(provider).ok_or_else(|| format!("不认识的厂商：{provider}"))?;
    let protocol = def["protocol"].as_str().unwrap_or("openai");
    let base = if base_url.trim().is_empty() {
        def["base"].as_str().unwrap_or("").trim().to_string()
    } else {
        base_url.trim().trim_end_matches('/').to_string()
    };
    if base.is_empty() {
        return Err("请先填写接口地址（Base URL）".to_string());
    }
    match protocol {
        "anthropic" => {
            let url = if base.ends_with("/models") {
                base.clone()
            } else if base.ends_with("/v1") {
                format!("{}/models?limit=1000", base)
            } else {
                format!("{}/v1/models?limit=1000", base)
            };
            let mut headers = vec![("anthropic-version".to_string(), "2023-06-01".to_string())];
            if !api_key.trim().is_empty() {
                headers.push(("x-api-key".to_string(), api_key.trim().to_string()));
            }
            let raw = curl_get(&url, &headers, 60)?;
            let v: Value = serde_json::from_str(&raw)
                .map_err(|e| format!("获取模型列表失败：返回不是 JSON（{e}）"))?;
            Ok(parse_model_array(&v, &["display_name", "name"]))
        }
        "gemini" => {
            let mut url = if base.ends_with("/models") {
                base.clone()
            } else if base.ends_with("/v1beta") || base.ends_with("/v1") {
                format!("{}/models", base)
            } else {
                format!("{}/v1beta/models", base)
            };
            if !api_key.trim().is_empty() {
                let sep = if url.contains('?') { '&' } else { '?' };
                url.push(sep);
                url.push_str("key=");
                url.push_str(&url_encode_key(api_key.trim()));
            }
            let raw = curl_get(&url, &[], 60)?;
            let v: Value = serde_json::from_str(&raw)
                .map_err(|e| format!("获取模型列表失败：返回不是 JSON（{e}）"))?;
            let mut arr = v
                .get("models")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            arr.retain(|it| {
                match it
                    .get("supportedGenerationMethods")
                    .and_then(Value::as_array)
                {
                    Some(ms) if !ms.is_empty() => {
                        ms.iter().any(|m| m.as_str() == Some("generateContent"))
                    }
                    _ => true,
                }
            });
            let mut out = parse_model_array(&json!({"models": arr}), &["displayName", "name"]);
            out.sort_by(|a, b| {
                a["id"]
                    .as_str()
                    .unwrap_or("")
                    .cmp(b["id"].as_str().unwrap_or(""))
            });
            Ok(out)
        }
        _ => {
            let url = if base.ends_with("/models") {
                base.clone()
            } else if openai_base_versioned(&base) {
                format!("{}/models", base)
            } else {
                format!("{}/v1/models", base)
            };
            let mut headers = vec![];
            if !api_key.trim().is_empty() {
                headers.push((
                    "Authorization".to_string(),
                    format!("Bearer {}", api_key.trim()),
                ));
            }
            let raw = curl_get(&url, &headers, 60)?;
            let v: Value = serde_json::from_str(&raw)
                .map_err(|e| format!("获取模型列表失败：返回不是 JSON（{e}）"))?;
            Ok(parse_model_array(&v, &["display_name", "name", "id"]))
        }
    }
}

fn effective_think(_rm: &RemoteModel, opts: &ChatOpts) -> String {
    // 远程按本次调用的思考意图：调用方可用 remote_think 单独指定远程语义任务是否开思考，否则跟随 think；默认关闭。
    let on = opts
        .remote_think
        .or(opts.think)
        .unwrap_or(crate::novel::THINK_DEFAULT);
    if on {
        "high".to_string()
    } else {
        "off".to_string()
    }
}

fn think_headroom(effort: &str) -> u64 {
    match effort {
        "low" => 4096,
        "medium" => 8192,
        "high" => 16384,
        _ => 0,
    }
}

fn content_text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| {
                if let Some(s) = x.as_str() {
                    s.to_string()
                } else {
                    x.get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn apply_provider_think(p: &mut Value, rm: &RemoteModel, effort: &str) {
    let prov = rm.provider.trim().to_ascii_lowercase();
    let model = rm.model.trim().to_ascii_lowercase();
    let on = effort != "off";
    match prov.as_str() {
        "deepseek" => {
            p["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
            if on {
                p["reasoning_effort"] = json!("high");
            }
        }
        "qwen" => {
            p["enable_thinking"] = json!(on);
        }
        "moonshot" => {
            p["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
        }
        "zhipu" => {
            if model.contains("glm-5.3") || model.contains("glm-5.2") {
                // GLM-5.2/5.3 不支持 thinking.disabled，只能开启后用低强度降低思考。
                p["thinking"] = json!({"type": "enabled"});
                p["reasoning_effort"] = json!(if on { "high" } else { "low" });
            } else {
                p["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
            }
        }
        "minimax" => {
            if model.contains("m4") || model.contains("internal") {
                // 这些型号思考常开，不支持 disabled；只能尽量压低强度。
                p["reasoning_effort"] = json!(if on { "high" } else { "low" });
            } else {
                p["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
            }
        }
        "openrouter" => {
            if on {
                p["reasoning"] = json!({"effort": "high"});
            } else {
                p["reasoning"] = json!({"enabled": false});
            }
        }
        "siliconflow" => {
            if model.contains("qwen") {
                p["enable_thinking"] = json!(on);
            } else if model.contains("deepseek")
                || model.contains("glm")
                || model.contains("kimi")
                || model.contains("moonshot")
            {
                p["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
            } else {
                p["reasoning_effort"] = json!(if on { "high" } else { "none" });
            }
        }
        "openai" => {
            if model.starts_with("gpt-5") || model.starts_with('o') {
                p["reasoning_effort"] = json!(if on { "high" } else { "none" });
            }
        }
        "xai" => {
            if model.contains("reasoning") || model.starts_with("grok-4") {
                p["reasoning_effort"] = json!(if on { "high" } else { "none" });
            }
        }
        "groq" => {}
        _ => {
            p["reasoning_effort"] = json!(if on { "high" } else { "none" });
        }
    }
}

fn chat_openai(
    rm: &RemoteModel,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    opts: &ChatOpts,
) -> Result<Chat, String> {
    let b = rm.base_url.trim().trim_end_matches('/');
    let last_seg = b.rsplit('/').next().unwrap_or("");
    let versioned = last_seg.len() > 1
        && last_seg.starts_with('v')
        && last_seg[1..].chars().all(|c| c.is_ascii_digit());
    let url = if b.ends_with("/chat/completions") {
        b.to_string()
    } else if versioned {
        format!("{}/chat/completions", b)
    } else {
        format!("{}/v1/chat/completions", b)
    };
    let effort = effective_think(rm, opts);
    let out_cap = if rm.max_out > 0 {
        rm.max_out
    } else {
        max_tokens
    };
    let max_out = out_cap.saturating_add(think_headroom(&effort));
    let mut p = json!({
        "model": rm.model,
        "stream": false,
        "temperature": temperature,
        "max_tokens": max_out,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });
    if let Some(v) = opts.top_p {
        p["top_p"] = json!(v);
    }
    if let Some(v) = opts.presence_penalty {
        p["presence_penalty"] = json!(v);
        p["frequency_penalty"] = json!(v);
    }
    apply_provider_think(&mut p, rm, &effort);
    let body = serde_json::to_string(&p).map_err(|e| format!("拼远程请求失败：{e}"))?;
    let mut headers = vec![];
    if !rm.api_key.trim().is_empty() {
        headers.push((
            "Authorization".to_string(),
            format!("Bearer {}", rm.api_key.trim()),
        ));
    }
    let t0 = Instant::now();
    let raw = curl_post(&url, &headers, &body, 3600)?;
    let v: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "远程模型回的不是 JSON：{e}；{}",
            raw.chars().take(160).collect::<String>()
        )
    })?;
    if let Some(e) = v.get("error") {
        let msg = e
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !msg.is_empty() {
            return Err(format!(
                "远程模型报错：{}",
                msg.chars().take(240).collect::<String>()
            ));
        }
    }
    let ch = v.get("choices").and_then(|c| c.get(0)).ok_or_else(|| {
        format!(
            "远程模型回答里没有 choices：{}",
            raw.chars().take(200).collect::<String>()
        )
    })?;
    let msg = ch.get("message").cloned().unwrap_or_else(|| json!({}));
    let content = content_text(&msg, "content");
    let reasoning = msg
        .get("reasoning_content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (text, think, leak) = novel::clean(&content);
    let usage = v.get("usage").cloned().unwrap_or_else(|| json!({}));
    Ok(Chat {
        think_only: think && text.is_empty(),
        text,
        finish: ch
            .get("finish_reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        secs: t0.elapsed().as_secs_f64(),
        tokens: usage
            .get("completion_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        prompt_tokens: usage
            .get("prompt_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        reasoning_len: reasoning.chars().count(),
        role_leak: leak,
    })
}

fn chat_anthropic(
    rm: &RemoteModel,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    opts: &ChatOpts,
) -> Result<Chat, String> {
    let b = rm.base_url.trim().trim_end_matches('/');
    let url = if b.ends_with("/messages") {
        b.to_string()
    } else if b.ends_with("/v1") {
        format!("{}/messages", b)
    } else {
        format!("{}/v1/messages", b)
    };
    let think = effective_think(rm, opts);
    let out_cap = if rm.max_out > 0 {
        rm.max_out
    } else {
        max_tokens
    };
    let max_out = out_cap.saturating_add(think_headroom(&think));
    let mut p = json!({
        "model": rm.model,
        "max_tokens": max_out,
        "temperature": temperature,
        "system": system,
        "messages": [{"role": "user", "content": user}]
    });
    if matches!(think.as_str(), "low" | "medium" | "high") {
        let target = match think.as_str() {
            "low" => 1024u64,
            "medium" => 4096u64,
            _ => 8192u64,
        };
        let budget = target.min((max_out / 2).max(1024));
        if max_out > 1024 && budget < max_out {
            p["thinking"] = json!({"type": "enabled", "budget_tokens": budget});
            p["temperature"] = json!(1.0);
        }
    }
    let body = serde_json::to_string(&p).map_err(|e| format!("拼远程请求失败：{e}"))?;
    let headers = vec![
        ("x-api-key".to_string(), rm.api_key.trim().to_string()),
        ("anthropic-version".to_string(), "2023-06-01".to_string()),
    ];
    let t0 = Instant::now();
    let raw = curl_post(&url, &headers, &body, 3600)?;
    let v: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "远程模型回的不是 JSON：{e}；{}",
            raw.chars().take(160).collect::<String>()
        )
    })?;
    let mut text_parts: Vec<String> = Vec::new();
    let mut reasoning_chars = 0usize;
    if let Some(arr) = v.get("content").and_then(Value::as_array) {
        for it in arr {
            match it.get("type").and_then(Value::as_str).unwrap_or("") {
                "text" => text_parts.push(
                    it.get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                ),
                "thinking" => {
                    reasoning_chars += it
                        .get("thinking")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .chars()
                        .count()
                }
                _ => {}
            }
        }
    }
    let content = text_parts.join("");
    let (text, think, leak) = novel::clean(&content);
    let usage = v.get("usage").cloned().unwrap_or_else(|| json!({}));
    Ok(Chat {
        think_only: think && text.is_empty(),
        text,
        finish: v
            .get("stop_reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        secs: t0.elapsed().as_secs_f64(),
        tokens: usage
            .get("output_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        prompt_tokens: usage
            .get("input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        reasoning_len: reasoning_chars,
        role_leak: leak,
    })
}

fn url_encode_key(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn chat_gemini(
    rm: &RemoteModel,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    opts: &ChatOpts,
) -> Result<Chat, String> {
    let b = rm.base_url.trim().trim_end_matches('/');
    let mut url = if b.contains("/models/") {
        if b.ends_with(":generateContent") {
            b.to_string()
        } else {
            format!("{}:generateContent", b)
        }
    } else {
        format!("{}/v1beta/models/{}:generateContent", b, rm.model)
    };
    if !rm.api_key.trim().is_empty() {
        let sep = if url.contains('?') { '&' } else { '?' };
        url.push(sep);
        url.push_str("key=");
        url.push_str(&url_encode_key(rm.api_key.trim()));
    }
    let out_cap = if rm.max_out > 0 {
        rm.max_out
    } else {
        max_tokens
    };
    let mut gen_cfg = json!({"maxOutputTokens": out_cap, "temperature": temperature});
    match effective_think(rm, opts).as_str() {
        "off" => gen_cfg["thinkingConfig"] = json!({"thinkingBudget": 0}),
        "low" => gen_cfg["thinkingConfig"] = json!({"thinkingBudget": 1024}),
        "medium" => gen_cfg["thinkingConfig"] = json!({"thinkingBudget": 8192}),
        "high" => gen_cfg["thinkingConfig"] = json!({"thinkingBudget": 24576}),
        _ => {}
    }
    let p = json!({
        "systemInstruction": {"parts": [{"text": system}]},
        "contents": [{"role": "user", "parts": [{"text": user}]}],
        "generationConfig": gen_cfg
    });
    let body = serde_json::to_string(&p).map_err(|e| format!("拼远程请求失败：{e}"))?;
    let t0 = Instant::now();
    let raw = curl_post(&url, &[], &body, 3600)?;
    let v: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "远程模型回的不是 JSON：{e}；{}",
            raw.chars().take(160).collect::<String>()
        )
    })?;
    let cand = v.get("candidates").and_then(|c| c.get(0)).ok_or_else(|| {
        format!(
            "Gemini 回答里没有 candidates：{}",
            raw.chars().take(200).collect::<String>()
        )
    })?;
    let mut text_parts: Vec<String> = Vec::new();
    if let Some(parts) = cand
        .get("content")
        .and_then(|c| c.get("parts"))
        .and_then(Value::as_array)
    {
        for it in parts {
            if it.get("thought").and_then(Value::as_bool).unwrap_or(false) {
                continue;
            }
            if let Some(t) = it.get("text").and_then(Value::as_str) {
                text_parts.push(t.to_string());
            }
        }
    }
    let content = text_parts.join("");
    let (text, think, leak) = novel::clean(&content);
    let usage = v.get("usageMetadata").cloned().unwrap_or_else(|| json!({}));
    Ok(Chat {
        think_only: think && text.is_empty(),
        text,
        finish: cand
            .get("finishReason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        secs: t0.elapsed().as_secs_f64(),
        tokens: usage
            .get("candidatesTokenCount")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        prompt_tokens: usage
            .get("promptTokenCount")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        reasoning_len: 0,
        role_leak: leak,
    })
}

pub fn chat(
    rm: &RemoteModel,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    _model: &str,
    opts: &ChatOpts,
) -> Result<Chat, String> {
    match rm.protocol.as_str() {
        "anthropic" => chat_anthropic(rm, user, system, max_tokens, temperature, opts),
        "gemini" => chat_gemini(rm, user, system, max_tokens, temperature, opts),
        _ => chat_openai(rm, user, system, max_tokens, temperature, opts),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_chat_openai_mock() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            for expect in ["none", "high"] {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 16384];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                assert!(
                    req.contains(&format!("\"reasoning_effort\":\"{expect}\"")),
                    "expect {expect}, got: {req}"
                );
                let body = json!({
                    "choices": [{"message": {"content": "远程OK"}, "finish_reason": "stop"}],
                    "usage": {"completion_tokens": 3, "prompt_tokens": 5}
                })
                .to_string();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.as_bytes().len(),
                    body
                );
                let _ = s.write_all(resp.as_bytes());
            }
        });
        let rm = RemoteModel {
            id: "test".into(),
            label: "测试".into(),
            provider: "custom".into(),
            protocol: "openai".into(),
            base_url: format!("http://{}/v1", addr),
            model: "mock-model".into(),
            api_key: "test-key".into(),
            api_key_enc: String::new(),
            ctx: 4096,
            think: "high".into(),
            think_level: "high".into(),
            max_out: 16384,
            port: 59001,
        };
        let r = chat(
            &rm,
            "你好",
            "系统",
            64,
            0.1,
            "mock-model",
            &ChatOpts::default(),
        )
        .unwrap();
        assert_eq!(r.text, "远程OK");
        assert_eq!(r.tokens, 3);
        let r2 = chat(
            &rm,
            "你好",
            "系统",
            64,
            0.1,
            "mock-model",
            &ChatOpts {
                think: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(r2.text, "远程OK");
        assert!(t.join().is_ok());
    }

    #[test]
    fn provider_specific_think_fields() {
        let mk = |provider: &str, model: &str| RemoteModel {
            provider: provider.into(),
            model: model.into(),
            ..RemoteModel::default()
        };
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("deepseek", "deepseek-flash"), "off");
        assert_eq!(p["thinking"]["type"], "disabled");
        assert!(p.get("reasoning_effort").is_none());
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("deepseek", "deepseek-flash"), "high");
        assert_eq!(p["thinking"]["type"], "enabled");
        assert_eq!(p["reasoning_effort"], "high");
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("qwen", "qwen3.5-plus"), "off");
        assert_eq!(p["enable_thinking"], false);
        assert!(p.get("reasoning_effort").is_none());
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("moonshot", "kimi-k2.6"), "off");
        assert_eq!(p["thinking"]["type"], "disabled");
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("zhipu", "glm-5.3"), "off");
        assert_eq!(p["thinking"]["type"], "enabled");
        assert_eq!(p["reasoning_effort"], "low");
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("openrouter", "openai/gpt-4.1"), "off");
        assert_eq!(p["reasoning"]["enabled"], false);
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("minimax", "MiniMax-M4"), "off");
        assert_eq!(p["reasoning_effort"], "low");
        assert!(p.get("thinking").is_none());
        let mut p = json!({});
        apply_provider_think(&mut p, &mk("openai", "gpt-4.1"), "off");
        assert!(p.get("reasoning_effort").is_none());
        let rm = RemoteModel::default();
        let on = ChatOpts {
            think: Some(false),
            remote_think: Some(true),
            ..Default::default()
        };
        assert_eq!(effective_think(&rm, &on), "high");
        let off = ChatOpts {
            think: Some(true),
            remote_think: Some(false),
            ..Default::default()
        };
        assert_eq!(effective_think(&rm, &off), "off");
    }

    #[test]
    fn crypto_roundtrip_and_mask() {
        let rng = SystemRandom::new();
        let mut key = [0u8; 32];
        rng.fill(&mut key).unwrap();
        let plain = concat!("sk-", "test-only-fixture-not-a-real-key-0000");
        let enc = seal_with_key(&key, plain).unwrap();
        assert!(enc.starts_with(ENC_PREFIX));
        assert!(!enc.contains(plain));
        assert_eq!(open_with_key(&key, &enc).unwrap(), plain);
        assert_ne!(mask_key(plain), plain);
        assert!(mask_key(plain).contains("****"));
        let mut bad = enc.into_bytes();
        let last = bad.len() - 1;
        bad[last] = if bad[last] == b'0' { b'1' } else { b'0' };
        assert!(open_with_key(&key, std::str::from_utf8(&bad).unwrap()).is_err());
    }

    #[test]
    fn think_levels_normalize_and_name() {
        assert_eq!(normalize_think("HIGH"), "high");
        assert_eq!(normalize_think("unknown"), "auto");
        assert_eq!(think_name("off"), "关闭");
        assert_eq!(think_name("medium"), "中");
    }

    #[test]
    fn fetch_models_openai_mock() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 16384];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.contains("GET /v1/models "), "request was: {req}");
            assert!(
                req.to_lowercase()
                    .contains("authorization: bearer test-key"),
                "request was: {req}"
            );
            let body = json!({"data": [{"id": "mock-b"}, {"id": "mock-a"}]}).to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.as_bytes().len(),
                body
            );
            let _ = s.write_all(resp.as_bytes());
        });
        let list = fetch_models("custom", &format!("http://{}/v1", addr), "test-key").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["id"], "mock-b");
        assert!(t.join().is_ok());
    }

    #[test]
    fn provider_list_has_custom_and_major_vendors() {
        let ids: Vec<String> = providers()
            .iter()
            .filter_map(|p| p["id"].as_str().map(|s| s.to_string()))
            .collect();
        for want in [
            "openai",
            "anthropic",
            "google",
            "deepseek",
            "qwen",
            "custom",
        ] {
            assert!(ids.contains(&want.to_string()), "missing {want}");
        }
    }
}
