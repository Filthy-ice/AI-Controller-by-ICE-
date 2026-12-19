//! GGUF 头解析：只读文件开头的元数据区，带硬上限，绝不为解析而 mmap 整个文件。
//!
//! 约束（本机历史上一个不设上限的解析器把桌面卡死过）：所有长度都先跟上限比，
//! 比不过就报错返回；字符串数组用 seek 跳过不需要的元素。

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MAX_KV: u64 = 8192;
const MAX_STR_LEN: u64 = 1 << 22;
const MAX_ARR_LEN: u64 = 1 << 22;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    Arr(ElementType, Vec<Value>),
    U64(u64),
    I64(i64),
    F64(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElementType {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    F32,
    Bool,
    Str,
    U64,
    I64,
    F64,
}

impl ElementType {
    fn fixed_size(self) -> Option<u64> {
        Some(match self {
            ElementType::U8 | ElementType::I8 | ElementType::Bool => 1,
            ElementType::U16 | ElementType::I16 => 2,
            ElementType::U32 | ElementType::I32 | ElementType::F32 => 4,
            ElementType::U64 | ElementType::I64 | ElementType::F64 => 8,
            ElementType::Str => return None,
        })
    }

    fn from_u32(v: u32) -> Result<Self, Error> {
        // 类型编号来自本机 llama.cpp 源码 ggml/include/gguf.h:53-68（9 是数组，不是标量）
        Ok(match v {
            0 => ElementType::U8,
            1 => ElementType::I8,
            2 => ElementType::U16,
            3 => ElementType::I16,
            4 => ElementType::U32,
            5 => ElementType::I32,
            6 => ElementType::F32,
            7 => ElementType::Bool,
            8 => ElementType::Str,
            10 => ElementType::U64,
            11 => ElementType::I64,
            12 => ElementType::F64,
            other => return Err(Error::BadElementType(other)),
        })
    }
}

#[derive(Debug)]
pub enum Error {
    Io(PathBuf, io::Error),
    NotGguf(PathBuf, [u8; 4]),
    TooNew(PathBuf, u32),
    Truncated(PathBuf),
    TooManyKv(PathBuf, u64),
    TooLong(PathBuf, &'static str, u64),
    BadElementType(u32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(p, e) => write!(f, "读不了 {}：{e}", p.display()),
            Error::NotGguf(p, m) => write!(
                f,
                "{} 开头不是 GGUF（读到 {:?}），可能是别的格式或下载没完",
                p.display(),
                m
            ),
            Error::TooNew(p, v) => write!(f, "{} 是 GGUF v{v}，本程序只认 v2/v3", p.display()),
            Error::Truncated(p) => write!(f, "{} 元数据区读到一半就断了：文件没下全", p.display()),
            Error::TooManyKv(p, n) => write!(
                f,
                "{} 声明了 {n} 条元数据，超过 {MAX_KV} 条上限，不敢继续读",
                p.display()
            ),
            Error::TooLong(p, what, n) => {
                write!(f, "{} 的{what}长度 {n} 超过上限，不敢继续读", p.display())
            }
            Error::BadElementType(v) => write!(f, "元数据数组元素类型编号 {v} 不认识"),
        }
    }
}

impl std::error::Error for Error {}

/// 头里读出来的、控制流程真正要用的几项。
#[derive(Debug, Clone)]
pub struct GgufHeader {
    pub path: PathBuf,
    pub version: u32,
    pub n_tensors: u64,
    pub file_bytes: u64,
    pub architecture: String,
    pub name: String,
    pub train_ctx: u64,
    pub quant: String,
    pub embedding: bool,
    pub has_chat_template: bool,
    pub fields: Vec<(String, Value)>,
}

impl GgufHeader {
    pub fn parse(path: &Path) -> Result<Self, Error> {
        let mut r = Reader::open(path)?;
        let magic = r.take4()?;
        if &magic != b"GGUF" {
            return Err(Error::NotGguf(path.to_path_buf(), magic));
        }
        let version = r.u32()?;
        if !(2..=3).contains(&version) {
            return Err(Error::TooNew(path.to_path_buf(), version));
        }
        let n_tensors = r.u64()?;
        let n_kv = r.u64()?;
        if n_kv > MAX_KV {
            return Err(Error::TooManyKv(path.to_path_buf(), n_kv));
        }
        let mut fields = Vec::with_capacity(n_kv.min(256) as usize);
        for _ in 0..n_kv {
            let key = r.string()?;
            let value = r.value()?;
            fields.push((key, value));
        }

        let mut h = GgufHeader {
            path: path.to_path_buf(),
            version,
            n_tensors,
            file_bytes: r.file_bytes,
            architecture: String::new(),
            name: String::new(),
            train_ctx: 0,
            quant: String::new(),
            embedding: false,
            has_chat_template: false,
            fields,
        };
        h.resolve();
        Ok(h)
    }

    fn resolve(&mut self) {
        for (k, v) in &self.fields {
            match k.as_str() {
                "general.architecture" => self.architecture = as_str(v),
                "general.name" => self.name = as_str(v),
                "tokenizer.chat_template" => self.has_chat_template = true,
                "general.file_type" => {
                    if let Value::U32(n) = v {
                        self.quant = quant_name(*n).to_string();
                    }
                }
                other => {
                    if let Some(tail) = other.strip_suffix(".context_length") {
                        if tail == self.architecture || self.train_ctx == 0 {
                            self.train_ctx = as_u64(v);
                        }
                    }
                }
            }
        }
        // 旧版就是靠架构名认编码器（bert 强制 -ngl 0、端口写死 8089），这里沿用同一判据
        self.embedding = self.architecture == "bert";
        if self.name.is_empty() {
            self.name = self
                .path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
    }

    /// 家族名：一档量化对应的 GGUF 里 `general.name` 是共用的，换档不用重设默认值。
    pub fn family(&self) -> String {
        self.name.clone()
    }

    pub fn gib(&self) -> f64 {
        self.file_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }

    pub fn field(&self, key: &str) -> Option<&Value> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

fn as_str(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        other => format!("{other:?}"),
    }
}

fn as_u64(v: &Value) -> u64 {
    match v {
        Value::U32(n) => *n as u64,
        Value::I32(n) => (*n).max(0) as u64,
        Value::U64(n) => *n,
        Value::I64(n) => (*n).max(0) as u64,
        _ => 0,
    }
}

/// 量化档名。编号表逐条抄自本机源码 `~/llama.cpp/llama.cpp-b11840/include/llama.h:119-158`
/// （`general.file_type` 存的就是这个 LLAMA_FTYPE_*），4/5/6/33/34/35 在源码里已注释掉，落到"未知"。
fn quant_name(n: u32) -> &'static str {
    match n {
        0 => "f32",
        1 => "f16",
        2 => "q4_0",
        3 => "q4_1",
        7 => "q8_0",
        8 => "q5_0",
        9 => "q5_1",
        10 => "q2_k",
        11 => "q3_k_s",
        12 => "q3_k_m",
        13 => "q3_k_l",
        14 => "q4_k_s",
        15 => "q4_k_m",
        16 => "q5_k_s",
        17 => "q5_k_m",
        18 => "q6_k",
        19 => "iq2_xxs",
        20 => "iq2_xs",
        21 => "q2_k_s",
        22 => "iq3_xs",
        23 => "iq3_xxs",
        24 => "iq1_s",
        25 => "iq4_nl",
        26 => "iq3_s",
        27 => "iq3_m",
        28 => "iq2_s",
        29 => "iq2_m",
        30 => "iq4_xs",
        31 => "iq1_m",
        32 => "bf16",
        36 => "tq1_0",
        37 => "tq2_0",
        38 => "mxfp4_moe",
        39 => "nvfp4",
        _ => "未知量化",
    }
}

struct Reader {
    f: BufReader<File>,
    at: u64,
    path: PathBuf,
    file_bytes: u64,
}

impl Reader {
    fn open(path: &Path) -> Result<Self, Error> {
        let file = File::open(path).map_err(|e| Error::Io(path.to_path_buf(), e))?;
        let file_bytes = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(Reader {
            f: BufReader::with_capacity(1 << 16, file),
            at: 0,
            path: path.to_path_buf(),
            file_bytes,
        })
    }

    fn take(&mut self, n: usize) -> Result<Vec<u8>, Error> {
        if self.at + n as u64 > self.file_bytes {
            return Err(Error::Truncated(self.path.clone()));
        }
        let mut buf = vec![0u8; n];
        self.f
            .read_exact(&mut buf)
            .map_err(|e| Error::Io(self.path.clone(), e))?;
        self.at += n as u64;
        Ok(buf)
    }

    fn leap(&mut self, n: u64) -> Result<(), Error> {
        if self.at + n > self.file_bytes {
            return Err(Error::Truncated(self.path.clone()));
        }
        self.f
            .seek(SeekFrom::Current(n as i64))
            .map_err(|e| Error::Io(self.path.clone(), e))?;
        self.at += n;
        Ok(())
    }

    fn take4(&mut self) -> Result<[u8; 4], Error> {
        let b = self.take(4)?;
        Ok([b[0], b[1], b[2], b[3]])
    }

    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, Error> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Result<i32, Error> {
        Ok(self.u32()? as i32)
    }

    fn f32(&mut self) -> Result<f32, Error> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn u64(&mut self) -> Result<u64, Error> {
        let mut b = [0u8; 8];
        b.copy_from_slice(&self.take(8)?);
        Ok(u64::from_le_bytes(b))
    }

    fn i64(&mut self) -> Result<i64, Error> {
        Ok(self.u64()? as i64)
    }

    fn f64(&mut self) -> Result<f64, Error> {
        let mut b = [0u8; 8];
        b.copy_from_slice(&self.take(8)?);
        Ok(f64::from_le_bytes(b))
    }

    fn string(&mut self) -> Result<String, Error> {
        let n = self.u64()?;
        if n > MAX_STR_LEN {
            return Err(Error::TooLong(self.path.clone(), "字符串长度", n));
        }
        let b = self.take(n as usize)?;
        Ok(String::from_utf8_lossy(&b).into_owned())
    }

    fn scalar(&mut self, t: ElementType) -> Result<Value, Error> {
        Ok(match t {
            ElementType::U8 => Value::U8(self.u8()?),
            ElementType::I8 => Value::I8(self.u8()? as i8),
            ElementType::U16 => Value::U16(self.u16()?),
            ElementType::I16 => Value::I16(self.u16()? as i16),
            ElementType::U32 => Value::U32(self.u32()?),
            ElementType::I32 => Value::I32(self.i32()?),
            ElementType::F32 => Value::F32(self.f32()?),
            ElementType::Bool => Value::Bool(self.u8()? != 0),
            ElementType::Str => Value::Str(self.string()?),
            ElementType::U64 => Value::U64(self.u64()?),
            ElementType::I64 => Value::I64(self.i64()?),
            ElementType::F64 => Value::F64(self.f64()?),
        })
    }

    fn value(&mut self) -> Result<Value, Error> {
        let t = self.u32()?;
        if t != 9 {
            return self.scalar(ElementType::from_u32(t)?);
        }
        let elem = ElementType::from_u32(self.u32()?)?;
        let n = self.u64()?;
        if n > MAX_ARR_LEN {
            return Err(Error::TooLong(self.path.clone(), "数组元素数", n));
        }
        // 数值数组直接跳过：控制流程只用到标量和字符串，没必要把 15 万个词表 id 搬进内存
        if let Some(sz) = elem.fixed_size() {
            self.leap(sz * n)?;
            return Ok(Value::Arr(elem, Vec::new()));
        }
        let mut items = Vec::new();
        for _ in 0..n {
            items.push(Value::Str(self.string()?));
        }
        Ok(Value::Arr(elem, items))
    }
}

/// 旧版 `gguf_integrity`：「＋ 添加模型」用的完整性检查（只读文件头，永不抛错）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct Integrity {
    pub ok: bool,
    pub why: String,
    pub size: u64,
    pub tensors: u64,
    pub is_mmproj: bool,
    pub arch: String,
    pub file: String,
}

pub fn gguf_integrity(path: &Path) -> Integrity {
    let mut out = Integrity {
        ok: false,
        why: String::new(),
        size: 0,
        tensors: 0,
        is_mmproj: false,
        arch: String::new(),
        file: String::new(),
    };
    match std::fs::metadata(path) {
        Ok(m) => out.size = m.len(),
        Err(_) => {
            out.why = "文件读不到".into();
            return out;
        }
    }
    let h = match GgufHeader::parse(path) {
        Ok(h) => h,
        Err(e) => {
            out.why = format!("不是可识别的 GGUF（{e}）");
            return out;
        }
    };
    out.tensors = h.n_tensors;
    out.arch = h.architecture.clone();
    out.file = path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lname = out.file.to_lowercase();
    out.is_mmproj = lname.contains("mmproj")
        || h.fields.iter().any(|(k, _)| k.starts_with("clip."))
        || h.architecture.to_lowercase().contains("clip");
    if h.n_tensors == 0 {
        out.why = "文件头里没有张量（不是完整模型）".into();
        return out;
    }
    out.ok = true;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 非gguf开头要说清不是它() {
        let dir = std::env::temp_dir().join("saobing-gguf-test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("junk.gguf");
        std::fs::write(&p, b"NOTGGUFDATA").unwrap();
        let e = GgufHeader::parse(&p).unwrap_err();
        assert!(e.to_string().contains("不是 GGUF"), "{e}");
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn 数组超长要拒绝而不是硬读() {
        // 手工拼一个「元素数远超上限」的数组头，解析必须报错返回
        let dir = std::env::temp_dir().join("saobing-gguf-test2");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("evil.gguf");
        let mut bytes: Vec<u8> = b"GGUF".to_vec();
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&1u64.to_le_bytes());
        bytes.extend_from_slice(&4u64.to_le_bytes());
        bytes.extend_from_slice(b"key!");
        bytes.extend_from_slice(&9u32.to_le_bytes()); // 值类型：数组
        bytes.extend_from_slice(&8u32.to_le_bytes()); // 元素类型：字符串
        bytes.extend_from_slice(&(MAX_ARR_LEN + 1).to_le_bytes());
        bytes.extend_from_slice(&[0u8; 64]);
        std::fs::write(&p, &bytes).unwrap();
        let e = GgufHeader::parse(&p).unwrap_err();
        assert!(e.to_string().contains("数组元素数"), "{e}");
        std::fs::remove_file(&p).unwrap();
    }
}
