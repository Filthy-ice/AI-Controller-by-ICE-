//! 显卡与内存探测。Linux/Windows 走 nvidia-smi，macOS 走 system_profiler；
//! 探不到必须把「为什么探不到」说出来，不能报空列表当成功。

use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Backend {
    Cuda,
    Metal,
    Unknown,
}

impl Backend {
    pub fn label(self) -> &'static str {
        match self {
            Backend::Cuda => "CUDA",
            Backend::Metal => "Metal",
            Backend::Unknown => "探不到加速后端",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Gpu {
    pub index: u32,
    pub name: String,
    pub total_mib: u64,
    pub used_mib: u64,
    pub driver: String,
    pub backend: Backend,
}

impl Gpu {
    pub fn free_mib(&self) -> u64 {
        self.total_mib.saturating_sub(self.used_mib)
    }
}

#[derive(Debug, Clone)]
pub struct Probe {
    pub os: &'static str,
    pub arch: &'static str,
    pub gpus: Vec<Gpu>,
    pub ram_total_mib: u64,
    /// 探不到的原因，或探测口径说明。界面顶栏那行要原样带上，不许吞掉。
    pub note: Option<String>,
}

impl Probe {
    pub fn primary(&self) -> Option<&Gpu> {
        self.gpus.first()
    }

    pub fn backend(&self) -> Backend {
        self.primary()
            .map(|g| g.backend)
            .unwrap_or(Backend::Unknown)
    }
}

pub fn probe() -> Probe {
    let mut p = Probe {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        gpus: Vec::new(),
        ram_total_mib: ram_total_mib(),
        note: None,
    };
    if cfg!(target_os = "macos") {
        p.gpus = apple_gpus();
        if p.gpus.is_empty() {
            p.note = Some(
                "system_profiler 没吐出显卡信息，显存按不可用来算（只会拒绝启动，不会误放行）"
                    .into(),
            );
        } else {
            p.note = Some(
                "macOS 是 Apple 芯片统一内存，没有独立显存：能给的 ctx 由内存余量算，且 llama.cpp 要走 Metal 版而非 CUDA 版"
                    .into(),
            );
        }
        return p;
    }
    match nvidia_smi() {
        Ok(gpus) => p.gpus = gpus,
        Err(why) => {
            p.note = Some(if cfg!(target_os = "windows") {
                format!(
                    "nvidia-smi 跑不通（{why}）。Windows 上要装 NVIDIA 驱动；没驱动就只能用 CPU 推理"
                )
            } else {
                format!(
                    "nvidia-smi 跑不通（{why}）。没装 CUDA 驱动或卡不是 NVIDIA，只能用 CPU 推理"
                )
            });
        }
    }
    p
}

static PROBE_CACHE: OnceLock<Mutex<Option<(Instant, Probe)>>> = OnceLock::new();

/// 2 秒内复用同一次探测结果（snapshot 里逐模型算可行性时不用反复起 nvidia-smi）。
pub fn probe_quick() -> Probe {
    let m = PROBE_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(g) = m.lock() {
        if let Some((t, p)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(2) {
                return p.clone();
            }
        }
    }
    let p = probe();
    if let Ok(mut g) = m.lock() {
        *g = Some((Instant::now(), p.clone()));
    }
    p
}

fn nvidia_smi() -> Result<Vec<Gpu>, String> {
    let exe = if cfg!(target_os = "windows") {
        "nvidia-smi.exe"
    } else {
        "nvidia-smi"
    };
    let out = Command::new(exe)
        .args([
            "--query-gpu=index,name,memory.total,memory.used,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .map_err(|e| format!("{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "退出码 {:?}：{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut gpus = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let f: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if f.len() < 5 {
            continue;
        }
        gpus.push(Gpu {
            index: f[0].parse().unwrap_or(0),
            name: f[1].to_string(),
            total_mib: f[2].parse().unwrap_or(0),
            used_mib: f[3].parse().unwrap_or(0),
            driver: f[4].to_string(),
            backend: Backend::Cuda,
        });
    }
    if gpus.is_empty() {
        return Err("nvidia-smi 输出了空表".into());
    }
    Ok(gpus)
}

/// Apple 芯片没有"显存"这个数，统一内存按整机内存报，口径写进 note。
fn apple_gpus() -> Vec<Gpu> {
    let out = match Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let v: serde_json::Value = match serde_json::from_slice(&out.stdout) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut gpus = Vec::new();
    if let Some(list) = v.get("SPDisplaysDataType").and_then(|x| x.as_array()) {
        for g in list {
            let name = g
                .get("sppci_model")
                .or_else(|| g.get("mpsoci_model"))
                .and_then(|x| x.as_str())
                .unwrap_or("Apple 芯片")
                .to_string();
            gpus.push(Gpu {
                index: gpus.len() as u32,
                name,
                total_mib: ram_total_mib(),
                used_mib: 0,
                driver: "Metal".into(),
                backend: Backend::Metal,
            });
        }
    }
    gpus
}

fn ram_total_mib() -> u64 {
    let mut sys = match sysinfo::System::new() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    sys.refresh_memory();
    sys.total_memory() / (1024 * 1024)
}
