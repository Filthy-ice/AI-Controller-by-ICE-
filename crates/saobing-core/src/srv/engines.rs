//! engines（由 srv.rs 拆出）
use super::*;

pub const RESERVE_BYTES: u64 = 1_717_986_918; // int(1.6 * 1024**3)
pub const NGL_ALL: i64 = 99;
pub const WALLPAPER_MARK: &str = "linux-wallpaper";
pub const KOBOLD_VER_PLACEHOLDER: &str = "";

/// 旧版 `ENGINES`
pub(super) fn svc_state_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}

pub const ENGINES: [(&str, &str); 4] = [
    ("llama", "llama.cpp（llama-server）"),
    ("kobold", "KoboldCpp"),
    ("strata", "Strata"),
    ("basalt", "Basalt（Blackwell）"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Llama,
    Kobold,
    Strata,
    Basalt,
}

impl Engine {
    pub fn parse(s: &str) -> Engine {
        match s {
            "kobold" => Engine::Kobold,
            "strata" => Engine::Strata,
            "basalt" => Engine::Basalt,
            _ => Engine::Llama,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Engine::Llama => "llama",
            Engine::Kobold => "kobold",
            Engine::Strata => "strata",
            Engine::Basalt => "basalt",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Engine::Llama => "llama.cpp（llama-server）",
            Engine::Kobold => "KoboldCpp",
            Engine::Strata => "Strata",
            Engine::Basalt => "Basalt（Blackwell）",
        }
    }
}

// ---------------------------------------------------------------- 二进制发现

pub fn llama_bin_at(home: &Path) -> PathBuf {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("LLAMA_BIN") {
        if !d.is_empty() {
            cands.push(PathBuf::from(d));
        }
    }
    let root = home.join("llama.cpp");
    cands.push(root.join("llama-b11840"));
    let mut nights: Vec<PathBuf> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .map(|n| n.to_string_lossy().starts_with("llama-b"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    nights.sort();
    nights.reverse();
    cands.extend(nights);
    cands.push(root.join("build/bin"));
    for d in &cands {
        if d.join("llama-server").is_file() {
            return d.clone();
        }
    }
    root.join("llama-b11840")
}

pub fn llama_bin_qwen4_at(home: &Path) -> PathBuf {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("LLAMA_BIN_QWEN4") {
        if !d.is_empty() {
            cands.push(PathBuf::from(d));
        }
    }
    let root = home.join("llama.cpp");
    cands.push(root.join("llama-b13098"));
    let mut b13: Vec<PathBuf> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .map(|n| n.to_string_lossy().starts_with("llama-b13"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    b13.sort();
    b13.reverse();
    cands.extend(b13);
    for d in &cands {
        if d.join("llama-server").is_file() {
            return d.clone();
        }
    }
    llama_bin_at(home)
}

pub fn basalt_bin_at(home: &Path) -> String {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("BASALT_BIN") {
        if !d.is_empty() {
            cands.push(PathBuf::from(d));
        }
    }
    let tools = home.join("tools");
    cands.push(tools.join("basalt-v0.7.2/bin/basalt"));
    let mut rest: Vec<PathBuf> = std::fs::read_dir(&tools)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path().join("bin/basalt"))
                .filter(|p| {
                    p.parent()
                        .and_then(|d| d.parent())
                        .and_then(|d| d.file_name())
                        .map(|n| n.to_string_lossy().starts_with("basalt-"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    rest.sort();
    rest.reverse();
    cands.extend(rest);
    for p in cands {
        if p.is_file() {
            return p.display().to_string();
        }
    }
    String::new()
}

pub(super) fn ver_key(name: &str) -> Vec<u64> {
    let re = Regex::new(r"(\d+(?:\.\d+)+)\s*$").unwrap();
    re.captures(name)
        .map(|c| c[1].split('.').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![0])
}

pub(super) fn has_so(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok()).any(|e| {
                let n = e.file_name();
                let n = n.to_string_lossy();
                n.starts_with("koboldcpp_") && n.ends_with(".so")
            })
        })
        .unwrap_or(false)
}

/// 旧版 `kobold_bin`：编译好的启动器（有 koboldcpp.py 且旁边有 koboldcpp_*.so）。
pub fn kobold_bin_at(home: &Path) -> String {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("KOBOLD_BIN") {
        if !d.is_empty() {
            cands.push(PathBuf::from(d));
        }
    }
    let root = home.join("koboldcpp");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .map(|n| n.to_string_lossy().starts_with("koboldcpp-"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    dirs.sort_by(|a, b| {
        let ka = ver_key(
            &a.file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        let kb = ver_key(
            &b.file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        kb.cmp(&ka)
    });
    cands.extend(dirs);
    for d in cands {
        let py = d.join("koboldcpp.py");
        if py.is_file() && has_so(&d) {
            return py.display().to_string();
        }
    }
    String::new()
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct KoboldState {
    pub installed: bool,
    pub ver: String,
    pub cuda: bool,
    pub py: String,
}

/// 旧版 `kobold_state`：没有 cublas 的是 CPU 版（不能加 --usecuda）。
pub fn kobold_state_at(home: &Path) -> KoboldState {
    let py = kobold_bin_at(home);
    if py.is_empty() {
        return KoboldState::default();
    }
    let dir = Path::new(&py)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let ver = dir
        .file_name()
        .map(|n| n.to_string_lossy().replace("koboldcpp-", ""))
        .unwrap_or_default();
    KoboldState {
        installed: true,
        cuda: dir.join("koboldcpp_cublas.so").exists(),
        ver,
        py,
    }
}

pub fn kobold_python() -> String {
    if let Ok(path) = std::env::var("PATH") {
        for d in path.split(':') {
            let p = Path::new(d).join("python3");
            if p.is_file() {
                return p.display().to_string();
            }
        }
    }
    "/usr/bin/python3".to_string()
}

pub fn strata_bin_at(home: &Path) -> PathBuf {
    home.join(".local/bin/strata")
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct StrataState {
    pub installed: bool,
    pub ver: String,
}

/// 旧版 `strata_state`：`strata --version` 探测（超时 5 秒），60 秒缓存。
pub fn strata_state_at(home: &Path) -> StrataState {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<Option<(Instant, StrataState)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some((t, st)) = cache.lock().unwrap().clone() {
        if t.elapsed().as_secs() < 60 {
            return st;
        }
    }
    let bin = strata_bin_at(home);
    let mut ver = String::new();
    if bin.exists() {
        if let Some(out) = run_capture_timeout(&bin, &["--version"], 5) {
            let re = Regex::new(r"strata\s+(\S+)").unwrap();
            ver = re
                .captures(&out)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
        }
    }
    let st = StrataState {
        installed: !ver.is_empty(),
        ver,
    };
    *cache.lock().unwrap() = Some((Instant::now(), st.clone()));
    st
}

/// 跑一个命令、抓 stdout+stderr，超时就 kill。返回 None 表示起不来。
pub(super) fn run_capture_timeout(bin: &Path, args: &[&str], timeout_secs: u64) -> Option<String> {
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => return None,
        }
    }
    let mut buf = Vec::new();
    if let Some(mut o) = child.stdout.take() {
        let _ = o.read_to_end(&mut buf);
    }
    if let Some(mut e) = child.stderr.take() {
        let _ = e.read_to_end(&mut buf);
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}
