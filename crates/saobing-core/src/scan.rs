//! 模型目录扫描与清单（旧版 `scan_models` / `model_list` / `model_quant_choices` / `is_moe_model`）。
//! 口径照当前 `llama-console.py:584-793`。

use std::collections::{HashMap, HashSet};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use regex::Regex;
use serde::Serialize;

use crate::meta::{self, Meta};
use crate::paths::Paths;

pub const EMBED_PORT: u16 = 8089;

/// 旧的 `MODEL_DIRS`：组名＋目录（写死这两个，模型目录里再往下走一层找 .basalt/.strata/分片）。
pub fn model_dirs(home: &Path) -> Vec<(String, PathBuf)> {
    vec![
        ("文本/视觉 GGUF".to_string(), home.join("llama.cpp/models")),
        (
            "扩散 GGUF（ComfyUI 用，不能进 llama-server）".to_string(),
            home.join("ComfyUI/models/diffusion_models"),
        ),
    ]
}

#[derive(Debug, Clone)]
pub struct ScanItem {
    pub path: String,
    pub file: String,
    pub group: String,
    pub size: u64,
    pub meta: Option<Meta>,
    pub usable: bool,
    pub intermediate: bool,
    pub basalt_pack: bool,
    pub strata_pack: bool,
}

static META_CACHE: OnceLock<Mutex<HashMap<String, (u64, u64, Option<Meta>)>>> = OnceLock::new();

/// 旧版 `meta_cached`：GGUF 头按（mtime 秒, 大小）缓存，轮询不重读。
pub fn meta_cached(path: &Path) -> Option<Meta> {
    let st = std::fs::metadata(path).ok()?;
    let mtime = st
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let size = st.len();
    let key = path.to_string_lossy().into_owned();
    let cache = META_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some((m, sz, meta)) = cache.lock().unwrap().get(&key) {
        if *m == mtime && *sz == size {
            return meta.clone();
        }
    }
    let meta = crate::gguf::GgufHeader::parse(path)
        .ok()
        .and_then(|h| Meta::from_header(&h));
    cache
        .lock()
        .unwrap()
        .insert(key, (mtime, size, meta.clone()));
    meta
}

fn synth_qwen4_meta(stem: &str, train_ctx: u64) -> Meta {
    Meta {
        arch: "qwen4".into(),
        name: stem.to_string(),
        layers: 0,
        head_dim: 0,
        kvh: 0,
        train_ctx,
        key_length: 0,
        value_length: 0,
        kv_layers: 0,
        multimodal: false,
        tensors: 0,
        expert_count: 0,
    }
}

/// 等价 os.walk 的遍历顺序：当前目录的文件（按名排序）先出，再按目录项自然顺序递归子目录。
fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        // file_type 不跟随符号链接：指向父目录/自身的软链目录不再递归（等价 os.walk followlinks=False）
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            dirs.push(p);
        } else {
            files.push(p);
        }
    }
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    out.extend(files);
    for d in dirs {
        walk_files(&d, out);
    }
}

fn relpath(p: &Path, base: &Path) -> String {
    p.strip_prefix(base)
        .unwrap_or(p)
        .to_string_lossy()
        .into_owned()
}

/// 旧版 `scan_models`：顶层只认 .gguf；子目录认 .basalt／分片首片 .gguf／.strata。
pub fn scan_models(dirs: &[(String, PathBuf)]) -> Vec<ScanItem> {
    let shard_re = Regex::new(r"-(\d{5})-of-(\d{5})\.gguf$").unwrap();
    let aux_re = Regex::new(r"(?i)(mmproj|mtp|vision|loop|ple)").unwrap();
    let strata_aux_re = Regex::new(r"(?i)(mtp|vision|loop|ple)").unwrap();
    let mut items: Vec<ScanItem> = Vec::new();
    for (label, d) in dirs {
        if !d.is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(d) else {
            continue;
        };
        let mut top: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        top.sort();
        for p in top {
            if p.is_dir() {
                continue;
            }
            let fn_ = p
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !fn_.ends_with(".gguf") {
                continue;
            }
            let Ok(md) = std::fs::metadata(&p) else {
                continue;
            };
            let meta = meta_cached(&p);
            let usable = label.starts_with("文本") && meta.is_some();
            items.push(ScanItem {
                path: p.display().to_string(),
                file: fn_.clone(),
                group: label.clone(),
                size: md.len(),
                meta,
                usable,
                intermediate: fn_.ends_with("-f16.gguf"),
                basalt_pack: false,
                strata_pack: false,
            });
        }
        // 子目录：.basalt 与 .gguf（分片只收第一片；mmproj/mtp/vision/loop/ple 跳过）
        let mut all = Vec::new();
        walk_files(d, &mut all);
        let all: Vec<PathBuf> = all.into_iter().filter(|p| p.parent() != Some(d)).collect();
        for p in &all {
            let fn_ = p
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            if fn_.ends_with(".basalt") {
                if p.to_string_lossy().contains(".parts") || fn_.starts_with('.') {
                    continue;
                }
                let Ok(md) = std::fs::metadata(p) else {
                    continue;
                };
                let stem = p
                    .file_stem()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_default();
                items.push(ScanItem {
                    path: p.display().to_string(),
                    file: relpath(p, d),
                    group: label.clone(),
                    size: md.len(),
                    meta: Some(synth_qwen4_meta(&stem, 262144)),
                    usable: label.starts_with("文本"),
                    intermediate: false,
                    basalt_pack: true,
                    strata_pack: false,
                });
                continue;
            }
            if !fn_.ends_with(".gguf") {
                continue;
            }
            if let Some(c) = shard_re.captures(&fn_) {
                if &c[1] != "00001" {
                    continue;
                }
            }
            if aux_re.is_match(&fn_) {
                continue;
            }
            let Ok(md) = std::fs::metadata(p) else {
                continue;
            };
            let meta = meta_cached(p);
            let usable = label.starts_with("文本") && meta.is_some();
            let lower = fn_.to_lowercase();
            items.push(ScanItem {
                path: p.display().to_string(),
                file: relpath(p, d),
                group: label.clone(),
                size: md.len(),
                meta,
                usable,
                intermediate: lower.ends_with("-f16.gguf"),
                basalt_pack: false,
                strata_pack: false,
            });
        }
        // 原生 Strata 包（.strata）
        for p in &all {
            let fn_ = p
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !fn_.ends_with(".strata") {
                continue;
            }
            if strata_aux_re.is_match(&fn_) {
                continue;
            }
            let Ok(md) = std::fs::metadata(p) else {
                continue;
            };
            let stem = p
                .file_stem()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            items.push(ScanItem {
                path: p.display().to_string(),
                file: relpath(p, d),
                group: label.clone(),
                size: md.len(),
                meta: Some(synth_qwen4_meta(&stem, 1048576)),
                usable: label.starts_with("文本"),
                intermediate: false,
                basalt_pack: false,
                strata_pack: true,
            });
        }
    }
    items
}

pub fn is_embed_model(meta: Option<&Meta>) -> bool {
    meta.map(|m| m.arch == "bert").unwrap_or(false)
}

/// 旧版 `is_moe_model`：读 GGUF 头 `<arch>.expert_count` >0 才算。
pub fn is_moe_model(path: &Path) -> bool {
    meta_cached(path)
        .map(|m| m.expert_count > 0)
        .unwrap_or(false)
}

/// 旧版 `port_busy`：connect_ex 0.4 秒，能连上就是被占。
pub fn port_busy(port: u16) -> bool {
    TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        Duration::from_millis(400),
    )
    .is_ok()
}

pub fn suggest_port(start: u16, running: &HashSet<u16>) -> u16 {
    let mut p = start;
    while running.contains(&p) || port_busy(p) {
        p = p.saturating_add(1);
    }
    p
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ModelRow {
    pub path: String,
    pub file: String,
    pub group: String,
    pub usable: bool,
    pub intermediate: bool,
    pub size: u64,
    pub arch: String,
    pub family: String,
    pub quant: String,
    pub grouped: bool,
    pub train_ctx: u64,
    pub embed: bool,
    pub vl: bool,
    pub kvt: u64,
    pub suggest: Option<u16>,
}

fn is_quant_like(t: &str) -> bool {
    if matches!(
        t,
        "NVFP4"
            | "NVFP8"
            | "FP16"
            | "FP8"
            | "BF16"
            | "F16"
            | "F32"
            | "INT8"
            | "INT4"
            | "UD"
            | "PTQ"
    ) {
        return true;
    }
    let c: Vec<char> = t.chars().collect();
    let mut i = if c.len() >= 3 && c[0] == 'I' && c[1] == 'Q' && c[2].is_ascii_digit() {
        2
    } else if c.len() >= 2 && c[0] == 'Q' && c[1].is_ascii_digit() {
        1
    } else {
        return false;
    };
    let mut digits = 0usize;
    while i < c.len() && c[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        return false;
    }
    while i < c.len() {
        if c[i] != '_' {
            return false;
        }
        i += 1;
        let st = i;
        while i < c.len() && i - st < 3 && c[i].is_ascii_alphanumeric() {
            i += 1;
        }
        if i == st {
            return false;
        }
    }
    true
}

/// 模型 ID：只留模型名本身——去目录、去扩展名、去分片号，反复剥掉尾部量化/精度标记
/// （Q4_K_M、IQ4_XS、NVFP4、FP16、UD 等）。不含量化档与文件路径。
pub fn clean_model_id(name: &str) -> String {
    let base = name.rsplit('/').next().unwrap_or(name);
    let mut s = base.trim().to_string();
    if let Some(dot) = s.rfind('.') {
        if dot > 0 {
            let ext = s[dot + 1..].to_ascii_lowercase();
            if matches!(ext.as_str(), "gguf" | "strata" | "basalt" | "safetensors") {
                s.truncate(dot);
            }
        }
    }
    if let Ok(re) = Regex::new(r"(?i)-\d{5}-of-\d{5}$") {
        s = re.replace(&s, "").into_owned();
    }
    loop {
        let Some(pos) = s.rfind(|c| c == '-' || c == '_' || c == ' ') else {
            break;
        };
        let tail = &s[pos + 1..];
        if tail.is_empty() || pos == 0 || !is_quant_like(&tail.to_ascii_uppercase()) {
            break;
        }
        s.truncate(pos);
    }
    s
}

fn strip_shard_in_name(name: &str) -> String {
    if !name.contains("-of-") {
        return name.to_string();
    }
    let re = Regex::new(r"(?i)-\d{5}-of-\d{5}(\.gguf)$").unwrap();
    re.replace(name, "$1").into_owned()
}

fn stem_of(p: &str) -> String {
    Path::new(p)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string())
}

/// 旧版 `model_list`：同家族多量化合并成一行（挑 quant_pref 那档，没有就挑质量最高），
/// 给每个可用行算建议端口（编码器写死 8089，其余从 8080 起挑空闲）。
pub fn model_list(
    items: &[ScanItem],
    running: &HashSet<u16>,
    quant_pref: Option<&str>,
) -> Vec<ModelRow> {
    let mut rows: Vec<ModelRow> = Vec::new();
    for m in items {
        let meta = m.meta.as_ref();
        let (mut fam, q) = meta::model_quant(Path::new(&m.file));
        if !m.strata_pack {
            if let Some(mt) = meta {
                if mt.arch.starts_with("qwen4") && !mt.name.is_empty() {
                    fam = mt.name.clone();
                }
            }
        }
        let base_name = Path::new(&m.file)
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_else(|| m.file.clone());
        let family = if m.strata_pack {
            stem_of(&base_name)
        } else if !fam.is_empty() {
            fam.clone()
        } else {
            stem_of(&base_name)
        };
        let quant = if fam.is_empty() { String::new() } else { q };
        let arch = meta
            .map(|x| x.arch.clone())
            .unwrap_or_else(|| "—".to_string());
        let train_ctx = meta.map(|x| x.train_ctx).unwrap_or(0);
        let embed = is_embed_model(meta);
        let vl = meta.map(|x| x.multimodal).unwrap_or(false);
        let kvt = if m.usable {
            meta.map(|x| x.kv_per_token()).unwrap_or(0)
        } else {
            0
        };
        let file = if m.file.contains("-of-") {
            strip_shard_in_name(&base_name)
        } else {
            m.file.clone()
        };
        rows.push(ModelRow {
            path: m.path.clone(),
            file,
            group: m.group.clone(),
            usable: m.usable,
            intermediate: m.intermediate,
            size: m.size,
            arch,
            family,
            quant,
            grouped: false,
            train_ctx,
            embed,
            vl,
            kvt,
            suggest: None,
        });
    }
    // 同家族分组：只把可用、非 f16 中间件、认得出量化的行并起来
    let mut fams: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, e) in rows.iter().enumerate() {
        if e.usable && !e.intermediate && !e.quant.is_empty() {
            if let Some((_, list)) = fams.iter_mut().find(|(f, _)| *f == e.family) {
                list.push(i);
            } else {
                fams.push((e.family.clone(), vec![i]));
            }
        }
    }
    let pref = quant_pref.unwrap_or("").to_uppercase();
    let mut hidden: HashSet<usize> = HashSet::new();
    for (_, lst) in &fams {
        if lst.len() < 2 {
            continue;
        }
        for &i in lst {
            rows[i].grouped = true;
        }
        let pick = lst
            .iter()
            .copied()
            .find(|&i| rows[i].quant == pref)
            .unwrap_or_else(|| {
                let mut best = lst[0];
                for &i in lst.iter().skip(1) {
                    if meta::quant_rank(&rows[i].quant) < meta::quant_rank(&rows[best].quant) {
                        best = i;
                    }
                }
                best
            });
        for &i in lst {
            if i != pick {
                hidden.insert(i);
            }
        }
    }
    let mut out: Vec<ModelRow> = rows
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !hidden.contains(i))
        .map(|(_, r)| r)
        .collect();
    let mut cursor: u16 = 8080;
    for e in out.iter_mut() {
        if e.usable {
            if e.embed {
                e.suggest = Some(EMBED_PORT);
                continue;
            }
            let sug = suggest_port(cursor, running);
            e.suggest = Some(sug);
            cursor = sug.saturating_add(1);
        }
    }
    out
}

/// 旧版 `model_quant_choices`：量化选择框里的档位，按质量从高到低。
pub fn quant_choices(items: &[ScanItem]) -> Vec<String> {
    let mut qs: Vec<String> = Vec::new();
    for m in items {
        if !m.usable || m.intermediate {
            continue;
        }
        let (fam, q) = meta::model_quant(Path::new(&m.file));
        if !fam.is_empty() && !qs.contains(&q) {
            qs.push(q);
        }
    }
    qs.sort_by_key(|q| meta::quant_rank(q));
    qs
}

/// 便捷入口：按 Paths 里的主目录扫。
pub fn scan_home(paths: &Paths) -> Vec<ScanItem> {
    scan_models(&model_dirs(&paths.home))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-scan-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn gguf_bytes(arch: &str, name: &str, ctx: u64, expert: u64) -> Vec<u8> {
        let mut kv: Vec<(String, u32, Vec<u8>)> = Vec::new();
        let mut push_str = |k: &str, v: &str| {
            let mut b = Vec::new();
            b.extend_from_slice(&(v.len() as u64).to_le_bytes());
            b.extend_from_slice(v.as_bytes());
            kv.push((k.to_string(), 8, b));
        };
        push_str("general.architecture", arch);
        push_str("general.name", name);
        let k = format!("{arch}.context_length");
        kv.push((k, 4, (ctx as u32).to_le_bytes().to_vec()));
        let ke = format!("{arch}.expert_count");
        kv.push((ke, 4, (expert as u32).to_le_bytes().to_vec()));
        kv.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out: Vec<u8> = b"GGUF".to_vec();
        out.extend_from_slice(&3u32.to_le_bytes());
        out.extend_from_slice(&0u64.to_le_bytes());
        out.extend_from_slice(&(kv.len() as u64).to_le_bytes());
        for (k, t, v) in kv {
            out.extend_from_slice(&(k.len() as u64).to_le_bytes());
            out.extend_from_slice(k.as_bytes());
            out.extend_from_slice(&t.to_le_bytes());
            out.extend_from_slice(&v);
        }
        out
    }

    fn make_home(tag: &str) -> PathBuf {
        let home = tmp(tag);
        let text = home.join("llama.cpp/models");
        std::fs::create_dir_all(text.join("qwen4").join("x.parts")).unwrap();
        std::fs::write(
            text.join("a-Q4_K_M.gguf"),
            gguf_bytes("llama", "a", 32768, 0),
        )
        .unwrap();
        std::fs::write(text.join("a-Q8_0.gguf"), gguf_bytes("llama", "a", 32768, 0)).unwrap();
        std::fs::write(text.join("a-f16.gguf"), gguf_bytes("llama", "a", 32768, 0)).unwrap();
        std::fs::write(
            text.join("emb-Q8_0.gguf"),
            gguf_bytes("bert", "bge-m3", 8192, 0),
        )
        .unwrap();
        std::fs::write(
            text.join("qwen4/Qwen4-35B-A3B-Q4_K_M-00001-of-00002.gguf"),
            gguf_bytes("qwen4", "Qwen4-35B-A3B", 262144, 256),
        )
        .unwrap();
        std::fs::write(
            text.join("qwen4/Qwen4-35B-A3B-Q4_K_M-00002-of-00002.gguf"),
            gguf_bytes("qwen4", "Qwen4-35B-A3B", 262144, 256),
        )
        .unwrap();
        std::fs::write(
            text.join("qwen4/Qwen4-mmproj.gguf"),
            gguf_bytes("qwen4", "mmproj", 262144, 0),
        )
        .unwrap();
        std::fs::write(text.join("qwen4/pack.basalt"), b"basalt").unwrap();
        std::fs::write(text.join("qwen4/x.parts/part.basalt"), b"basalt").unwrap();
        std::fs::write(text.join("qwen4/pack.strata"), b"strata").unwrap();
        std::fs::write(text.join("qwen4/pack-mtp.strata"), b"strata").unwrap();
        home
    }

    #[test]
    fn 扫描认得顶层gguf_分片首片_basalt_strata并跳过辅助件() {
        let home = make_home("scan");
        let p = Paths::detect();
        let dirs = model_dirs(&home);
        let _ = p;
        let items = scan_models(&dirs);
        let files: Vec<String> = items.iter().map(|x| x.file.clone()).collect();
        assert!(files.contains(&"a-Q4_K_M.gguf".to_string()));
        assert!(files.contains(&"a-f16.gguf".to_string()));
        assert!(items.iter().any(|x| x.intermediate), "a-f16 中间件要标出来");
        let shard: Vec<_> = items.iter().filter(|x| x.file.contains("of-")).collect();
        assert_eq!(shard.len(), 1, "分片只收第一片：{files:?}");
        assert!(
            shard[0].file.ends_with("00001-of-00002.gguf"),
            "{:?}",
            shard[0].file
        );
        assert_eq!(shard[0].meta.as_ref().unwrap().expert_count, 256);
        assert!(
            !files.iter().any(|f| f.contains("mmproj")),
            "辅助文件跳过：{files:?}"
        );
        assert!(
            items
                .iter()
                .any(|x| x.basalt_pack && x.file == "qwen4/pack.basalt")
        );
        assert!(
            !files.iter().any(|f| f.contains("parts")),
            ".parts 里的不要：{files:?}"
        );
        let strata: Vec<_> = items.iter().filter(|x| x.strata_pack).collect();
        assert_eq!(strata.len(), 1);
        assert_eq!(strata[0].meta.as_ref().unwrap().train_ctx, 1048576);
        assert!(is_moe_model(Path::new(&shard[0].path)));
        assert!(!is_moe_model(Path::new(
            &items
                .iter()
                .find(|x| x.file == "a-Q4_K_M.gguf")
                .unwrap()
                .path
        )));
    }

    #[test]
    fn 清单把同家族多量化并一行并给出建议端口() {
        let home = make_home("list");
        let items = scan_models(&model_dirs(&home));
        let rows = model_list(&items, &HashSet::new(), None);
        let q4: Vec<_> = rows.iter().filter(|r| r.file == "a-Q4_K_M.gguf").collect();
        let q8: Vec<_> = rows.iter().filter(|r| r.file == "a-Q8_0.gguf").collect();
        assert!(q4.is_empty(), "没指定偏好时留质量最高的 Q8_0：{rows:?}");
        assert_eq!(q8.len(), 1);
        assert!(q8[0].grouped);
        assert!(q8[0].suggest.unwrap() >= 8080);
        let rows2 = model_list(&items, &HashSet::new(), Some("q4_k_m"));
        assert!(rows2.iter().any(|r| r.file == "a-Q4_K_M.gguf"));
        assert!(!rows2.iter().any(|r| r.file == "a-Q8_0.gguf"));
        // 编码器端口写死 8089
        let emb = rows2.iter().find(|r| r.file == "emb-Q8_0.gguf").unwrap();
        assert!(emb.embed);
        assert_eq!(emb.suggest, Some(8089));
        // f16 中间件不参与合并
        assert!(rows2.iter().any(|r| r.file == "a-f16.gguf" && !r.grouped));
        // 分片文件名里的 -00001-of-00002 不显示
        let qwen = rows2.iter().find(|r| r.family == "Qwen4-35B-A3B").unwrap();
        assert_eq!(qwen.file, "Qwen4-35B-A3B-Q4_K_M.gguf");
        assert_eq!(qwen.arch, "qwen4");
        // 量化选择框档位按质量从高到低
        let qs = quant_choices(&items);
        assert_eq!(qs.first().map(|s| s.as_str()), Some("Q8_0"));
        assert!(qs.contains(&"Q4_K_M".to_string()));
        // 已有端口被占时建议端口跳过它
        let mut running = HashSet::new();
        running.insert(8080u16);
        let s = suggest_port(8080, &running);
        assert!(s > 8080, "8080 在跑时不能还建议 8080");
    }
}
