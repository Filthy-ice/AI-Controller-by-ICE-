//! 模型元信息与显存预估。口径逐条对齐旧版 `~/llama-console.py`，括号里是它的行号，
//! 对不上就以旧版为准改这里（两边同数字才算迁移没跑偏）。

use crate::gguf::{GgufHeader, Value};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 计算缓冲 + 采样 + CUDA graph（llama-console.py:120 写的 `int(1.3 * 1024**3)` = 1395864371）
pub const OVERHEAD_BYTES: u64 = 1_395_864_371;
/// 每 token 的附加开销；llama-3.2-3b 与 qwen35 实测都刚好比 KV 本体多 1024 字节（:521）
pub const KV_EXTRA_BYTES: u64 = 1024;
/// 没设默认也没实测过时填的数（:121）
pub const DEFAULT_CTX: u64 = 8192;

/// 挑不出作者要的那一档时，按这个顺序退回质量最高的那一版（:571-572）
pub const QUANT_RANK: &[&str] = &[
    "Q8_0", "Q7_K", "IQ4_XS", "Q6_K", "Q5_K_M", "Q5_K_S", "Q5_0", "IQ4_NL", "Q4_K_M", "Q4_K_S",
    "Q4_0", "Q3_K_L", "Q3_K_M", "Q3_K_S", "Q2_K",
];

#[derive(Debug, Clone, Serialize)]
pub struct Meta {
    pub arch: String,
    pub name: String,
    pub layers: u64,
    pub head_dim: u64,
    pub kvh: u64,
    pub train_ctx: u64,
    pub key_length: u64,
    pub value_length: u64,
    pub kv_layers: u64,
    pub multimodal: bool,
    pub tensors: u64,
    /// 架构键 `<arch>.expert_count` >0 才是 MoE（35B-A3B 是 256）。
    pub expert_count: u64,
}

impl Meta {
    /// 架构读不出来就当没有元信息（旧版 `if not arch: return None`，:328）。
    pub fn from_header(h: &GgufHeader) -> Option<Meta> {
        let arch = h
            .field("general.architecture")
            .map(|v| s(v))
            .unwrap_or_default();
        if arch.is_empty() {
            return None;
        }
        let k = |tail: &str| format!("{arch}.{tail}");
        let heads = num(h.field(&k("attention.head_count"))).unwrap_or(1).max(1);
        let embd = num(h.field(&k("embedding_length"))).unwrap_or(0);
        let layers = num(h.field(&k("block_count"))).unwrap_or(0);
        let kvh = num(h.field(&k("attention.head_count_kv")))
            .unwrap_or(heads)
            .max(1);
        Some(Meta {
            name: h
                .field("general.name")
                .map(|v| s(v))
                .unwrap_or_else(|| arch.clone()),
            kv_layers: kv_layers(
                layers,
                num(h.field(&k("full_attention_interval"))).unwrap_or(0),
            ),
            head_dim: (embd / heads).max(1),
            multimodal: h
                .fields
                .iter()
                .any(|(key, _)| key.starts_with("mmproj.") || key.starts_with("general.vision.")),
            arch: arch.clone(),
            layers,
            train_ctx: num(h.field(&k("context_length"))).unwrap_or(0),
            key_length: num(h.field(&k("attention.key_length"))).unwrap_or(0),
            value_length: num(h.field(&k("attention.value_length"))).unwrap_or(0),
            kvh,
            tensors: h.n_tensors,
            expert_count: num(h.field(&k("expert_count"))).unwrap_or(0),
        })
    }

    /// 每 token 的 KV 字节数 = 有 KV 的层数 × KV 头数 × (K 长 + V 长) × 2 字节(f16) + 附加（:524-530）
    pub fn kv_per_token(&self) -> u64 {
        let layers = if self.kv_layers > 0 {
            self.kv_layers
        } else {
            self.layers
        };
        let k = if self.key_length > 0 {
            self.key_length
        } else {
            self.head_dim
        };
        let v = if self.value_length > 0 {
            self.value_length
        } else {
            k
        };
        layers * self.kvh * (k + v) * 2 + KV_EXTRA_BYTES
    }

    pub fn is_embed(&self) -> bool {
        self.arch == "bert"
    }
}

/// 混合注意力模型（如 qwen35）只有每 N 层里的一层才有真 KV，按全部层数算会把 KV 抬高 N 倍（:266-270）
pub fn kv_layers(layers: u64, full_attn_interval: u64) -> u64 {
    if full_attn_interval > 1 {
        (layers / full_attn_interval).max(1)
    } else {
        layers
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Predict {
    pub weights: u64,
    pub kv: u64,
    pub overhead: u64,
    pub total: u64,
}

impl Predict {
    pub fn mib(&self) -> Vec<u64> {
        [self.weights, self.kv, self.overhead, self.total]
            .iter()
            .map(|b| b / (1024 * 1024))
            .collect()
    }
}

/// 显存预估（:533-536）。判定不够就是不够，这里不参与放宽。
pub fn predict(weights: u64, meta: &Meta, ctx: u64) -> Predict {
    let kv = meta.kv_per_token() * ctx;
    Predict {
        weights,
        kv,
        overhead: OVERHEAD_BYTES,
        total: weights + kv + OVERHEAD_BYTES,
    }
}

/// KV 精度折算表，与旧版 `KV_TYPES` 一致（llama-console.py:97）。
pub const KV_TYPES: [(&str, f64); 3] = [("f16", 1.0), ("q8_0", 0.65), ("q4_0", 0.42)];

pub fn kv_scale(cache: &str) -> f64 {
    KV_TYPES
        .iter()
        .find(|(k, _)| *k == cache)
        .map(|(_, v)| *v)
        .unwrap_or(1.0)
}

/// 一档实测点。旧档里没写 cache 的按 f16 算（`o.get("cache") or "f16"`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CtxPoint {
    pub ctx: u64,
    pub vram_mib: u64,
    #[serde(default)]
    pub load_s: f64,
    #[serde(default)]
    pub free_after_mib: u64,
    #[serde(default)]
    pub out: String,
    #[serde(default)]
    pub cache: Option<String>,
}

impl CtxPoint {
    pub fn cache_of(&self) -> &str {
        self.cache.as_deref().unwrap_or("f16")
    }
}

#[derive(Debug, Clone)]
pub struct Est {
    pub bytes: u64,
    /// 数字来自实测还是公式——界面要标出来，不能把估算说成实测。
    pub measured: bool,
}

/// 启动前的显存判定，等价旧版 `vram_estimate`（llama-console.py:146-166）。
/// 有同 ctx 的实测就必须用实测：公式按整个文件大小算，有些模型的张量根本不加载
/// （qwen3.8-9b 的 blk.32 那批），一律多算约 1.5 GiB，会把跑得起的 ctx 判成装不下。
/// 实测值是 f16 KV 下测的，换 KV 精度时只折算 KV 那部分。
pub fn vram_estimate(
    weights: u64,
    meta: &Meta,
    ctx: u64,
    cache: &str,
    ok: &[CtxPoint],
    moe: Option<bool>,
    moe_cache_mib: u64,
) -> Est {
    let scale = kv_scale(cache);
    let kv = meta.kv_per_token() * ctx;
    for want in [cache, "f16"] {
        if let Some(hit) = ok
            .iter()
            .find(|o| o.ctx == ctx && o.cache_of() == want && o.vram_mib > 0)
        {
            let v = hit.vram_mib * 1024 * 1024;
            return Est {
                bytes: if want == cache {
                    v
                } else {
                    (v as f64 - kv as f64 * (1.0 - scale)) as u64
                },
                measured: true,
            };
        }
    }
    let pr = predict(weights, meta, ctx);
    if moe.unwrap_or(true) && meta.expert_count > 0 {
        // 专家层留内存（--cpu-moe）：专家不进显存，保守按「文件 × 12%」估
        return Est {
            bytes: (pr.weights as f64 * 0.12) as u64
                + moe_cache_mib * 1024 * 1024
                + (kv as f64 * scale) as u64,
            measured: false,
        };
    }
    Est {
        bytes: pr.weights + (kv as f64 * scale) as u64 + pr.overhead,
        measured: false,
    }
}

/// 文件名拆成（家族名, 量化名）：一家几个量化档靠这个认（:582-590）。/// `MistralRP-Noromaid-NSFW-7B-Q5_K_M.gguf` → (`MistralRP-Noromaid-NSFW-7B`, `Q5_K_M`)；
/// 认不出后缀（f16 中间件、改过名的）返回 空家族 + 去后缀文件名，不参与合并。
pub fn model_quant(file: &Path) -> (String, String) {
    // 照 Python os.path.splitext 的语义：只剥「最后一个 / 之后的最后一个 .」起的扩展名，
    // 目录部分原样保留（嵌套文件如 `qwen4-basalt/X.basalt` 的家族名/量化名要带目录前缀）。
    let s = file.to_string_lossy();
    let start = s.rfind('/').map(|i| i + 1).unwrap_or(0);
    let base = match s[start..].rfind('.').map(|i| start + i) {
        Some(dot) if dot > start => s[..dot].to_string(),
        _ => s.into_owned(),
    };
    // 分片名不算家族名的一部分：`X-00001-of-00002` → `X`
    let base = strip_shard(&base);
    let Some((idx, quant)) = split_quant_suffix(&base) else {
        return (String::new(), base);
    };
    (base[..idx.saturating_sub(1)].to_string(), quant)
}

/// 去掉分片尾缀 `-00001-of-00002`（大小写不敏感；只有数字，不受大小写影响）。
fn strip_shard(base: &str) -> String {
    let b = base.as_bytes();
    if b.len() < 15 {
        return base.to_string();
    }
    let n = b.len();
    let t = &b[n - 15..];
    let ok = t[0] == b'-'
        && t[1..6].iter().all(|x| x.is_ascii_digit())
        && &t[6..10] == b"-of-"
        && t[10..15].iter().all(|x| x.is_ascii_digit());
    if ok {
        base[..n - 15].to_string()
    } else {
        base.to_string()
    }
}

/// 尾缀形如 `-Q4_K_M` / `_IQ4_XS` / ` Q5_0`：`[-_ ]((IQ|Q)\d+(_[0-9A-Z]{1,3})*)$`。
/// 返回分隔符之后那个量化段的起始字节偏移（分隔符本身是 ASCII，减 1 一定是字符边界，中文文件名也不会 panic）。
fn split_quant_suffix(base: &str) -> Option<(usize, String)> {
    for (pos, c) in base.char_indices().rev() {
        if !matches!(c, '-' | '_' | ' ') {
            continue;
        }
        let tail = &base[pos + c.len_utf8()..];
        if is_quant_tag(tail) {
            return Some((pos + c.len_utf8(), tail.to_uppercase()));
        }
    }
    None
}

/// 等价于旧版 `[-_ ]((?:IQ|Q)\d+(?:_[0-9A-Z]{1,3})*)$`（llama-console.py:569）
fn is_quant_tag(t: &str) -> bool {
    let c: Vec<char> = t.to_uppercase().chars().collect();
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
        let start = i;
        while i < c.len() && i - start < 3 && c[i].is_ascii_alphanumeric() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    true
}

pub fn quant_rank(q: &str) -> usize {
    QUANT_RANK
        .iter()
        .position(|x| *x == q.to_uppercase())
        .unwrap_or(QUANT_RANK.len())
}

/// 旧版清单的取名口径（llama-console.py:635）：认不出量化后缀的那些行，
/// 家族退回"文件名去扩展名"、量化留空，于是它不参与同一家多档合并，单独占一行。
pub fn list_names(file: &Path) -> (String, String) {
    let (fam, q) = model_quant(file);
    if fam.is_empty() {
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        return (stem, String::new());
    }
    (fam, q)
}

/// 转换留下的半成品（`*-f16.gguf`）：单独一行，不合并掉，不然他看不见也不好删（:626、:563）
pub fn is_intermediate(file: &Path) -> bool {
    file.file_name()
        .map(|s| s.to_string_lossy().ends_with("-f16.gguf"))
        .unwrap_or(false)
}

pub fn s(v: &Value) -> String {
    match v {
        Value::Str(x) => x.clone(),
        other => format!("{other:?}"),
    }
}

fn num(v: Option<&Value>) -> Option<u64> {
    match v? {
        Value::U8(n) => Some(*n as u64),
        Value::U16(n) => Some(*n as u64),
        Value::U32(n) => Some(*n as u64),
        Value::U64(n) => Some(*n),
        Value::I8(n) => Some((*n).max(0) as u64),
        Value::I16(n) => Some((*n).max(0) as u64),
        Value::I32(n) => Some((*n).max(0) as u64),
        Value::I64(n) => Some((*n).max(0) as u64),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn 家族与量化按旧版口径拆() {
        let (fam, q) = model_quant(&PathBuf::from("MistralRP-Noromaid-NSFW-7B-Q5_K_M.gguf"));
        assert_eq!(
            (fam.as_str(), q.as_str()),
            ("MistralRP-Noromaid-NSFW-7B", "Q5_K_M")
        );
        let (fam, q) = model_quant(&PathBuf::from("qwen3.8-9b-uncensored-Q4_K_M.gguf"));
        assert_eq!(
            (fam.as_str(), q.as_str()),
            ("qwen3.8-9b-uncensored", "Q4_K_M")
        );
        let (fam, q) = model_quant(&PathBuf::from("llama-3.2-3b-uncensored-f16.gguf"));
        assert_eq!(
            (fam.as_str(), q.as_str()),
            ("", "llama-3.2-3b-uncensored-f16")
        );
        let (fam, q) = model_quant(&PathBuf::from(
            "Qwen3.5-text-9B-NSFW-RP-RolePlay.i1-Q6_K.gguf",
        ));
        assert_eq!(
            (fam.as_str(), q.as_str()),
            ("Qwen3.5-text-9B-NSFW-RP-RolePlay.i1", "Q6_K")
        );
        let (fam, q) = model_quant(&PathBuf::from("Qwen4-35B-A3B-Q4_K_M-00001-of-00002.gguf"));
        assert_eq!((fam.as_str(), q.as_str()), ("Qwen4-35B-A3B", "Q4_K_M"));
        let (fam, q) = model_quant(&PathBuf::from("Qwen4-35B-A3B-00001-of-00002.gguf"));
        assert_eq!((fam.as_str(), q.as_str()), ("", "Qwen4-35B-A3B"));
    }

    #[test]
    fn 混合注意力只数有kv的层() {
        assert_eq!(kv_layers(64, 4), 16);
        assert_eq!(kv_layers(28, 0), 28);
        assert_eq!(kv_layers(1, 4), 1);
    }

    #[test]
    fn 量化退回顺序与旧表一致() {
        assert!(quant_rank("Q8_0") < quant_rank("Q4_K_M"));
        assert!(quant_rank("Q4_K_M") < quant_rank("Q2_K"));
        assert_eq!(quant_rank("不认识"), QUANT_RANK.len());
    }

    #[test]
    fn 实测点优先公式并且换精度只折kv() {
        let h = crate::gguf::GgufHeader::parse(Path::new("/dev/null"));
        assert!(h.is_err(), "空文件不该被当成 GGUF");
        let m = Meta {
            arch: "qwen2".into(),
            name: "t".into(),
            layers: 1,
            head_dim: 4,
            kvh: 1,
            train_ctx: 8,
            key_length: 4,
            value_length: 4,
            kv_layers: 1,
            multimodal: false,
            tensors: 0,
            expert_count: 0,
        };
        // 每 token KV = 1×1×(4+4)×2 + 1024 = 1040 字节
        let pt = |ctx: u64, vram: u64, cache: Option<String>| CtxPoint {
            ctx,
            vram_mib: vram,
            load_s: 0.0,
            free_after_mib: 0,
            out: String::new(),
            cache,
        };
        let ok = vec![pt(8, 1000, None)];
        let e = vram_estimate(1040, &m, 8, "f16", &ok, None, 4096);
        assert_eq!((e.bytes / (1024 * 1024), e.measured), (1000, true));
        // 只有 f16 的实测时，q8_0 折算：1000 MiB − kv×(1−0.65)
        let e2 = vram_estimate(1040, &m, 8, "q8_0", &ok, None, 4096);
        let kv = m.kv_per_token() * 8;
        let want = (1000f64 * 1024.0 * 1024.0 - kv as f64 * 0.35) as u64;
        assert_eq!(e2.bytes, want, "{e2:?}");
        assert!(e2.measured);
        // 没实测就走公式：权重 + kv×折算 + 固定开销
        let e3 = vram_estimate(1040, &m, 8, "q8_0", &[], None, 4096);
        assert_eq!(e3.bytes, 1040 + (kv as f64 * 0.65) as u64 + OVERHEAD_BYTES);
        assert!(!e3.measured);
    }

    #[test]
    fn 专家进内存时按文件百分之十二加缓存估() {
        let mut m = Meta {
            arch: "qwen4".into(),
            name: "t".into(),
            layers: 1,
            head_dim: 4,
            kvh: 1,
            train_ctx: 8,
            key_length: 4,
            value_length: 4,
            kv_layers: 1,
            multimodal: false,
            tensors: 0,
            expert_count: 256,
        };
        let e = vram_estimate(1_000_000, &m, 8, "f16", &[], None, 4096);
        assert_eq!(e.bytes, 120_000 + 4096 * 1024 * 1024 + m.kv_per_token() * 8);
        assert!(!e.measured);
        // 明确关掉 MoE 才按整个文件算
        let off = vram_estimate(1_000_000, &m, 8, "f16", &[], Some(false), 4096);
        assert_eq!(off.bytes, 1_000_000 + m.kv_per_token() * 8 + OVERHEAD_BYTES);
        m.expert_count = 0;
        let dense = vram_estimate(1_000_000, &m, 8, "f16", &[], None, 4096);
        assert_eq!(dense.bytes, off.bytes);
    }

    #[test]
    fn kv精度表与旧版一致() {
        assert_eq!(kv_scale("f16"), 1.0);
        assert_eq!(kv_scale("q8_0"), 0.65);
        assert_eq!(kv_scale("q4_0"), 0.42);
        assert_eq!(kv_scale("没这个精度"), 1.0);
    }
}
