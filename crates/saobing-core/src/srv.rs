//! 起停模型服务。口径照当前 `llama-console.py:796-1685`：
//! llama-server／KoboldCpp／Strata／Basalt 四种引擎、引擎可行性闸门、壁纸与 ComfyUI 让路、
//! 服务表巡检。这里只碰本应用自己的目录；旧版的 state 文件依旧只读。

use crate::meta::{self, CtxPoint};
use crate::paths::{self, Paths};
use crate::scan;
use crate::store::{self, ServiceRecord};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const RESERVE_BYTES: u64 = 1_717_986_918; // int(1.6 * 1024**3)
pub const NGL_ALL: i64 = 99;
pub const WALLPAPER_MARK: &str = "linux-wallpaper";
pub const KOBOLD_VER_PLACEHOLDER: &str = "";

/// 旧版 `ENGINES`
fn svc_state_lock() -> &'static std::sync::Mutex<()> {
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

fn ver_key(name: &str) -> Vec<u64> {
    let re = Regex::new(r"(\d+(?:\.\d+)+)\s*$").unwrap();
    re.captures(name)
        .map(|c| c[1].split('.').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![0])
}

fn has_so(dir: &Path) -> bool {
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
        let ka = ver_key(&a.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default());
        let kb = ver_key(&b.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default());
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
    let dir = Path::new(&py).parent().map(|p| p.to_path_buf()).unwrap_or_default();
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
            ver = re.captures(&out).map(|c| c[1].to_string()).unwrap_or_default();
        }
    }
    let st = StrataState { installed: !ver.is_empty(), ver };
    *cache.lock().unwrap() = Some((Instant::now(), st.clone()));
    st
}

/// 跑一个命令、抓 stdout+stderr，超时就 kill。返回 None 表示起不来。
fn run_capture_timeout(bin: &Path, args: &[&str], timeout_secs: u64) -> Option<String> {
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

// ---------------------------------------------------------------- 进程与 /proc

pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(txt) => {
            // stat: pid (comm) state ...；comm 里可能有 ')'，从最后一个 ')' 之后取 state
            if let Some(rest) = txt.rsplit_once(')').map(|(_, r)| r) {
                if rest.split_whitespace().next() == Some("Z") {
                    return false;
                }
            }
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => false,
    }
}

fn proc_cmdline(pid: u32) -> Option<String> {
    let b = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(String::from_utf8_lossy(&b).replace('\0', " "))
}

fn proc_numeric_pids() -> Vec<u32> {
    let Ok(rd) = std::fs::read_dir("/proc") else { return Vec::new() };
    let mut out: Vec<u32> = rd
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().parse::<u32>().ok())
        .collect();
    out.sort();
    out
}

fn ppid_of(pid: u32) -> Option<u32> {
    let txt = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    for ln in txt.lines() {
        if let Some(rest) = ln.strip_prefix("PPid:") {
            return rest.trim().parse().ok();
        }
    }
    None
}

fn send_sig(pid: u32, hard: bool) {
    let sig = if hard { "-KILL" } else { "-TERM" };
    let _ = Command::new("kill").arg(sig).arg(pid.to_string()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// 旧版 `wallpaper_pids`：cmdline 含 linux-wallpaper 的进程（排除自己与父进程）。
pub fn wallpaper_pids() -> Vec<u32> {
    let mine = [std::process::id(), ppid_of(std::process::id()).unwrap_or(0)];
    let mut out = Vec::new();
    for pid in proc_numeric_pids() {
        if mine.contains(&pid) {
            continue;
        }
        if let Some(cmd) = proc_cmdline(pid) {
            if cmd.contains(WALLPAPER_MARK) {
                out.push(pid);
            }
        }
    }
    out
}

/// 旧版 `wallpaper_desktop`：自启项里 Exec 含 linux-wallpaper 的第一个。
pub fn wallpaper_desktop(home: &Path) -> Option<(PathBuf, String)> {
    let dir = home.join(".config/autostart");
    let rd = std::fs::read_dir(&dir).ok()?;
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().map(|n| n.to_string_lossy().ends_with(".desktop")).unwrap_or(false))
        .collect();
    files.sort();
    for p in files {
        let Ok(txt) = std::fs::read_to_string(&p) else { continue };
        for line in txt.lines() {
            if line.starts_with("Exec=") && line.contains(WALLPAPER_MARK) {
                return Some((p, line[5..].trim().to_string()));
            }
        }
    }
    None
}

/// 旧版 `wallpaper_stop`：SIGTERM 等 8 秒，还赖着 SIGKILL 再等 2 秒。
pub fn wallpaper_stop() -> bool {
    let pids = wallpaper_pids();
    if pids.is_empty() {
        return false;
    }
    for pid in &pids {
        send_sig(*pid, false);
    }
    for _ in 0..16 {
        if wallpaper_pids().is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    for pid in wallpaper_pids() {
        send_sig(pid, true);
    }
    for _ in 0..4 {
        if wallpaper_pids().is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    wallpaper_pids().is_empty()
}

/// 旧版 `wallpaper_restore`：按自启项 Exec 原文 setsid nohup 拉起，等 3 秒确认进程在。
pub fn wallpaper_restore(home: &Path) -> (bool, String) {
    let Some((path, exec_line)) = wallpaper_desktop(home) else {
        return (
            false,
            "自启项里没有 Exec 含 linux-wallpaper 的 .desktop，没法自动恢复壁纸（要壁纸请手动起）".to_string(),
        );
    };
    let mut c = Command::new("setsid");
    c.args(["nohup", "sh", "-c", &exec_line])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir(home);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    let _ = c.spawn();
    let base = path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(500));
        if !wallpaper_pids().is_empty() {
            return (true, format!("壁纸已恢复（{base}）"));
        }
    }
    (false, format!("壁纸恢复命令跑了但 3 秒内没见到进程（{base}），要壁纸请手动起"))
}

// ---------------------------------------------------------------- ComfyUI 让路

/// 旧版 `comfy_queue`：(活着?, 队列任务数)。
pub fn comfy_queue() -> (bool, usize) {
    match http_get(8188, "/queue", 3000) {
        Ok((200, body)) => match serde_json::from_str::<Value>(&body) {
            Ok(v) => {
                let n = v.get("queue_running").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0)
                    + v.get("queue_pending").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                (true, n)
            }
            Err(_) => (false, 0),
        },
        _ => (false, 0),
    }
}

/// 旧版 `comfy_pid`：优先 ~/comfy.pid（核对 cmdline＋cwd），失效就扫 /proc 兜底。
pub fn comfy_pid(home: &Path) -> Option<u32> {
    let want_cwd = std::fs::canonicalize(home.join("ComfyUI")).unwrap_or_else(|_| home.join("ComfyUI"));
    if let Ok(txt) = std::fs::read_to_string(home.join("comfy.pid")) {
        if let Ok(pid) = txt.trim().parse::<u32>() {
            if let Some(cl) = proc_cmdline(pid) {
                if cl.contains("main.py") {
                    let cwd = std::fs::read_link(format!("/proc/{pid}/cwd"))
                        .ok()
                        .and_then(|p| std::fs::canonicalize(p).ok());
                    if cl.contains("ComfyUI") || cwd.as_deref() == Some(want_cwd.as_path()) {
                        return Some(pid);
                    }
                }
            }
        }
    }
    let me = std::process::id();
    for pid in proc_numeric_pids() {
        if pid == me {
            continue;
        }
        let Some(cl) = proc_cmdline(pid) else { continue };
        if !cl.contains("main.py") || !cl.contains("ComfyUI") {
            continue;
        }
        let cwd = std::fs::read_link(format!("/proc/{pid}/cwd"))
            .ok()
            .and_then(|p| std::fs::canonicalize(p).ok());
        if cwd.as_deref() == Some(want_cwd.as_path()) {
            return Some(pid);
        }
    }
    None
}

/// 旧版 `comfy_stop`：先中断＋清队列＋卸模型，再按核过 cmdline 的 PID TERM→6 秒→KILL。
pub fn comfy_stop(home: &Path) -> bool {
    let (alive, _n) = comfy_queue();
    if !alive && comfy_pid(home).is_none() {
        return false;
    }
    for (ep, payload) in [
        ("/interrupt", json!({})),
        ("/queue", json!({"clear": true})),
        ("/free", json!({"unload_models": true, "empty_cache": true})),
    ] {
        let _ = http_post(8188, ep, &payload, 20000);
    }
    if let Some(pid) = comfy_pid(home) {
        send_sig(pid, false);
        let mut killed = false;
        for _ in 0..20 {
            if comfy_pid(home) != Some(pid) {
                killed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        if !killed {
            send_sig(pid, true);
        }
    }
    for _ in 0..20 {
        if !comfy_queue().0 && comfy_pid(home).is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let gone = !comfy_queue().0 && comfy_pid(home).is_none();
    if gone {
        let _ = std::fs::remove_file(home.join("comfy.pid"));
    }
    gone
}

// ---------------------------------------------------------------- Strata 进程与显存

/// 旧版 `strata_wait_ready`：轮询 `/v1/models`（2 秒一次），返回 (第一个模型 id, 耗时秒)。
pub fn strata_wait_ready(port: u16, timeout_secs: u64) -> (String, f64) {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < timeout_secs as f64 {
        if let Ok((200, body)) = http_get(port, "/v1/models", 3000) {
            if let Ok(j) = serde_json::from_str::<Value>(&body) {
                let got = j.get("data").or_else(|| j.get("models"));
                if let Some(arr) = got.and_then(Value::as_array) {
                    if !arr.is_empty() {
                        let mid = arr[0].get("id").and_then(Value::as_str).unwrap_or("").to_string();
                        return (mid, t0.elapsed().as_secs_f64());
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    (String::new(), t0.elapsed().as_secs_f64())
}

/// 旧版 `_mem_available_mib`：/proc/meminfo 的 MemAvailable（MiB）。
pub fn mem_available_mib() -> f64 {
    let Ok(txt) = std::fs::read_to_string("/proc/meminfo") else { return 0.0 };
    let re = Regex::new(r"MemAvailable:\s+(\d+)").unwrap();
    re.captures(&txt).and_then(|c| c[1].parse::<f64>().ok()).map(|n| n / 1024.0).unwrap_or(0.0)
}

/// 旧版 `strata_server_pid`：cmdline 含 serve.server（或 serve/server.py）且带 `--port N` 的那颗。
pub fn strata_server_pid(port: u16) -> Option<u32> {
    let want = format!("--port {port}");
    for pid in proc_numeric_pids() {
        let Some(cmd) = proc_cmdline(pid) else { continue };
        if (cmd.contains("serve.server") || cmd.contains("serve/server.py")) && cmd.contains(&want) {
            return Some(pid);
        }
    }
    None
}

/// 旧版 `proc_tree_pids`：root 及其全部子孙的 PID（按 /proc 的 PPid 建父子链）。
pub fn proc_tree_pids(root: u32) -> Vec<u32> {
    let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
    for pid in proc_numeric_pids() {
        if let Some(pp) = ppid_of(pid) {
            kids.entry(pp).or_default().push(pid);
        }
    }
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(p) = stack.pop() {
        out.push(p);
        if let Some(ks) = kids.get(&p) {
            stack.extend(ks.iter().copied());
        }
    }
    out
}

pub fn strata_vram_mib(port: u16, mem: &HashMap<u32, u64>) -> u64 {
    let Some(root) = strata_server_pid(port) else { return 0 };
    proc_tree_pids(root).iter().map(|p| mem.get(p).copied().unwrap_or(0)).sum()
}

/// 旧版 `compute_apps`：一次 nvidia-smi 拿 pid → MiB。
pub fn compute_apps() -> HashMap<u32, u64> {
    let exe = if cfg!(windows) { "nvidia-smi.exe" } else { "nvidia-smi" };
    let Ok(out) = Command::new(exe)
        .args(["--query-compute-apps=pid,used_memory", "--format=csv,noheader,nounits"])
        .output()
    else {
        return HashMap::new();
    };
    if !out.status.success() {
        return HashMap::new();
    }
    let mut m = HashMap::new();
    for ln in String::from_utf8_lossy(&out.stdout).lines() {
        let parts: Vec<&str> = ln.split(',').collect();
        if parts.len() == 2 {
            if let (Ok(pid), Ok(mib)) = (parts[0].trim().parse::<u32>(), parts[1].trim().parse::<u64>()) {
                m.insert(pid, mib);
            }
        }
    }
    m
}

/// 端口上有人在服务（connect 得通）。
pub fn tcp_open(port: u16) -> bool {
    scan::port_busy(port)
}

pub fn gpu_free_mib() -> u64 {
    crate::gpu::probe_quick().primary().map(|g| g.free_mib()).unwrap_or(0)
}

// ---------------------------------------------------------------- 引擎可行性闸门

#[derive(Debug, Clone, Serialize)]
pub struct Feasible {
    pub vram_mib: u64,
    pub ram_mib: u64,
    pub ok: bool,
    pub why: String,
    pub basis: String,
}

fn ok_points(paths: &Paths, model: &Path) -> Vec<CtxPoint> {
    let base = model.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let own = store::import_ctx_profiles(&paths.ctx_profiles());
    let profiles = match own {
        Ok((rows, _)) if !rows.is_empty() => rows,
        _ => store::import_ctx_profiles(&paths::legacy().ctx_profiles).map(|x| x.0).unwrap_or_default(),
    };
    profiles
        .iter()
        .find(|p| p.key == base || p.file == format!("{base}.gguf"))
        .map(|p| p.ok.clone())
        .unwrap_or_default()
}

/// 旧版 `engine_feasible`：按引擎口径算显存/内存是否够（两个引擎同一副尺子）。
pub fn engine_feasible(
    paths: &Paths,
    engine: &str,
    path: &Path,
    ctx: u64,
    cache: &str,
    moe: Option<bool>,
    moe_cache: u64,
) -> Feasible {
    let mut free_mib = gpu_free_mib() as f64;
    let mut avail_mib = mem_available_mib();
    let size_mib = std::fs::metadata(path).map(|m| m.len() as f64).unwrap_or(0.0) / (1024.0 * 1024.0);
    let low = path.to_string_lossy().to_lowercase();
    if low.ends_with(".strata") {
        let kb = 10560.0;
        let vram = size_mib + kb * (ctx.max(1) as f64) / (1024.0 * 1024.0) + 500.0;
        return Feasible {
            vram_mib: vram.round() as u64,
            ram_mib: 0,
            ok: true,
            why: "原生 Strata 包（PLE 查表走文件缓存）".into(),
            basis: "strata-pack-200k".into(),
        };
    }
    if engine == "basalt" || low.ends_with(".basalt") {
        let vram_mib = 13800.0;
        let ok = vram_mib <= free_mib - 700.0;
        return Feasible {
            vram_mib: vram_mib as u64,
            ram_mib: 0,
            ok,
            why: format!("显存 {:.0} MiB / 空闲 {:.0} MiB，{}", vram_mib, free_mib, if ok { "够" } else { "不够" }),
            basis: "Basalt 专用口径（按模型与显卡估算，专家自适应）".into(),
        };
    }
    if engine == "llama" && low.ends_with(".gguf") {
        if let Some(m) = scan::meta_cached(path) {
            if m.arch.starts_with("qwen4") {
                let extra = (ctx as i64 - 32768).max(0) as f64 * (10560.0 / (1024.0 * 1024.0));
                let vram_mib = 13000.0 + extra;
                let ok = vram_mib <= free_mib - 700.0;
                return Feasible {
                    vram_mib: vram_mib.round() as u64,
                    ram_mib: 0,
                    ok,
                    why: format!("显存 {:.0} MiB / 空闲 {:.0} MiB，{}", vram_mib, free_mib, if ok { "够" } else { "不够" }),
                    basis: "Qwen4 GGUF 口径（按模型规模、ctx 与 -ncmoe 估算）".into(),
                };
            }
        }
    }
    let mut comfy_alive = false;
    let mut wp_on = false;
    let (vram_mib, ram_mib, basis);
    if engine == "strata" {
        vram_mib = size_mib * 0.775 + 700.0 * (ctx.max(1) as f64 / 65536.0) + 600.0;
        ram_mib = size_mib * 0.35;
        basis = "估算（按模型规模与运行时开销）".to_string();
        comfy_alive = comfy_queue().0;
        if comfy_alive {
            free_mib += 1100.0;
        }
        wp_on = !wallpaper_pids().is_empty();
        if wp_on {
            avail_mib += 4100.0;
        }
    } else {
        let meta_m = scan::meta_cached(path);
        let empty = meta::Meta {
            arch: String::new(), name: String::new(), layers: 0, head_dim: 0, kvh: 0,
            train_ctx: 0, key_length: 0, value_length: 0, kv_layers: 0,
            multimodal: false, tensors: 0, expert_count: 0,
        };
        let weights = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let ok = ok_points(paths, path);
        let est = meta::vram_estimate(weights, meta_m.as_ref().unwrap_or(&empty), ctx, cache, &ok, moe, moe_cache);
        vram_mib = est.bytes as f64 / (1024.0 * 1024.0);
        ram_mib = if moe.unwrap_or(true) && scan::is_moe_model(path) { size_mib * 0.88 } else { 0.0 };
        basis = if est.measured {
            "vram_estimate 实测档案（这个 ctx 实测过）".to_string()
        } else {
            "vram_estimate 公式估算（这个 ctx 没实测过）".to_string()
        };
    }
    let mut why: Vec<String> = Vec::new();
    if vram_mib <= free_mib - 700.0 {
        why.push(format!("显存 {:.0} MiB / 空闲 {:.0} MiB，够", vram_mib, free_mib));
    } else {
        why.push(format!(
            "显存还差 {} MiB（需 {:.0}，空闲只剩 {:.0}）",
            (vram_mib - (free_mib - 700.0)) as i64, vram_mib, free_mib
        ));
    }
    if ram_mib > 0.0 {
        if ram_mib <= avail_mib - 3072.0 {
            why.push(format!("内存 {:.0} MiB / 可用 {:.0} MiB，够", ram_mib, avail_mib));
        } else {
            why.push(format!(
                "内存还差 {} MiB（需 {:.0}，可用只剩 {:.0}）",
                (ram_mib - (avail_mib - 3072.0)) as i64, ram_mib, avail_mib
            ));
        }
    }
    if engine == "strata" && (comfy_alive || wp_on) {
        let mut names: Vec<&str> = Vec::new();
        if comfy_alive {
            names.push("ComfyUI");
        }
        if wp_on {
            names.push("壁纸");
        }
        why.push(format!("含自动停 {} 后", names.join("、")));
    }
    let ok = vram_mib <= free_mib - 700.0 && (ram_mib <= 0.0 || ram_mib <= avail_mib - 3072.0);
    Feasible {
        vram_mib: vram_mib.round() as u64,
        ram_mib: ram_mib.round() as u64,
        ok,
        why: why.join("；"),
        basis,
    }
}

// ---------------------------------------------------------------- 运行配置

/// 旧版 `_strata_pack_config`：给原生 .strata 包找 Strata 安装配置，生成本次运行的临时 config。
pub fn strata_pack_config(home: &Path, path: &Path, port: u16, ctx: u64) -> (String, String) {
    let base = home.join(".local/share/strata/install");
    let Ok(rd) = std::fs::read_dir(&base) else { return (String::new(), String::new()) };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
            n.ends_with(".json") && !n.ends_with(".bak")
        })
        .collect();
    files.sort();
    let want = crate::store::abspath_str(path);
    for fn_path in files {
        let Ok(txt) = std::fs::read_to_string(&fn_path) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&txt) else { continue };
        let Some(mut d) = v.as_object().cloned() else { continue };
        let cs = d.get("custom_source").and_then(Value::as_str).unwrap_or("");
        if cs.is_empty() || crate::store::abspath_str(Path::new(cs)) != want {
            continue;
        }
        for lst in ["args", "args_written"] {
            if let Some(Value::Array(a)) = d.get_mut(lst) {
                if let Some(i) = a.iter().position(|x| x.as_str() == Some("--max-ctx")) {
                    if i + 1 < a.len() {
                        a[i + 1] = json!(ctx.to_string());
                    }
                }
            }
        }
        d.insert("port".into(), json!(port));
        let out = home.join(format!(".local/state/strata/qwen4-run-{port}.json"));
        if let Some(p) = out.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&out, serde_json::to_string_pretty(&Value::Object(d.clone())).unwrap_or_default());
        let cwd = d.get("cwd").and_then(Value::as_str).filter(|s| !s.is_empty()).map(|s| s.to_string())
            .unwrap_or_else(|| home.display().to_string());
        return (out.display().to_string(), cwd);
    }
    (String::new(), String::new())
}

/// 旧版 `_basalt_run_config`：统一起配置文件（RAM 预留默认 6000、int8 KV、fit-max-tokens）。
pub fn basalt_run_config(home: &Path, path: &Path, port: u16, ctx: u64) -> String {
    let ram: i64 = std::env::var("BASALT_RAM_RESERVE_MIB")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(6000);
    basalt_run_config_with(home, path, port, ctx, ram)
}

pub fn basalt_run_config_with(home: &Path, path: &Path, port: u16, ctx: u64, ram: i64) -> String {
    let cfg = json!({
        "version": 2,
        "models": [{"model": crate::store::abspath_str(path), "kv": "int8", "max-running": 1}],
        "engine": {
            "ple-io": "direct",
            "max-context": ctx,
            "fit-max-tokens": true,
            "ram-reserve-mib": ram,
            "vram-reserve-mib": 700,
        },
        "server": {"host": "127.0.0.1", "port": port},
    });
    let out = home.join(format!(".local/state/basalt/run-{port}.json"));
    if let Some(p) = out.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(&out, serde_json::to_string_pretty(&cfg).unwrap_or_default());
    out.display().to_string()
}

// ---------------------------------------------------------------- HTTP 小工具

pub fn http_get(port: u16, path: &str, timeout_ms: u64) -> Result<(u16, String), String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.min(5000).max(1)))
        .map_err(|e| format!("连 127.0.0.1:{port} 失败：{e}"))?;
    let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nAccept: */*\r\n\r\n");
    s.write_all(req.as_bytes()).map_err(|e| format!("发请求失败：{e}"))?;
    let mut buf = Vec::new();
    s.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(1)))).map_err(|e| format!("设超时失败：{e}"))?;
    let _ = s.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse::<u16>().ok())
        .ok_or_else(|| format!("127.0.0.1:{port}{path} 回的东西不像 HTTP：{}", text.chars().take(80).collect::<String>()))?;
    let body = text.rsplit_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    Ok((status, body))
}

pub fn http_post(port: u16, path: &str, body: &Value, timeout_ms: u64) -> Result<(u16, String), String> {
    let text = serde_json::to_string(body).map_err(|e| format!("请求体序列化失败：{e}"))?;
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.min(5000).max(1)))
        .map_err(|e| format!("连 127.0.0.1:{port} 失败：{e}"))?;
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
Content-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    s.write_all(req.as_bytes()).map_err(|e| format!("发请求失败：{e}"))?;
    s.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(1)))).map_err(|e| format!("设超时失败：{e}"))?;
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse::<u16>().ok())
        .ok_or_else(|| format!("127.0.0.1:{port}{path} 回的东西不像 HTTP：{}", text.chars().take(80).collect::<String>()))?;
    let body = text.rsplit_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    Ok((status, body))
}

// ---------------------------------------------------------------- 启动

#[derive(Debug, Clone)]
pub struct StartSpec {
    pub path: PathBuf,
    pub port: u16,
    pub ctx: u64,
    pub ngl: i64,
    pub alias: String,
    pub force: bool,
    pub cache: Option<String>,
    pub engine: Option<String>,
    pub moe: Option<bool>,
    pub moe_cache: i64,
    pub expert_vram: Option<u64>,
    pub vram_reserve_mib: Option<u64>,
    pub expert_cache: Option<u64>,
    /// Basalt 专用：RAM 预留 MiB（None=读环境变量/默认6000；0=允许吃满内存约90%）
    pub basalt_ram_reserve_mib: Option<i64>,
}

impl StartSpec {
    pub fn new(path: impl Into<PathBuf>, port: u16, ctx: u64, ngl: i64) -> StartSpec {
        StartSpec {
            path: path.into(), port, ctx, ngl, alias: String::new(), force: false,
            cache: None, engine: None, moe: None, moe_cache: 4096, expert_vram: None,
            vram_reserve_mib: None, expert_cache: None, basalt_ram_reserve_mib: None,
        }
    }
}

#[derive(Debug)]
pub struct StartOut {
    pub record: ServiceRecord,
    pub msg: String,
}

fn basename(p: &Path) -> String {
    p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()
}

fn stem_of(p: &Path) -> String {
    p.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()
}

fn prune_and_save(paths: &Paths, state: &mut store::State) -> Result<(), String> {
    state.servers.retain(|_, r| {
        if pid_alive(r.pid) {
            return true;
        }
        if r.engine == "strata" && strata_server_pid(r.port).is_some() {
            return true;
        }
        false
    });
    for r in state.servers.values_mut() {
        if !pid_alive(r.pid) && r.engine == "strata" {
            if let Some(np) = strata_server_pid(r.port) {
                r.pid = np;
            }
        }
    }
    store::save_state(&paths.state(), state)
}

/// 旧版 `start`（257 行版）：四种引擎的启动、可行性闸门、Strata 让路 ComfyUI/壁纸、就绪等待。
pub fn start(paths: &Paths, spec: &StartSpec) -> Result<StartOut, String> {
    paths.ensure().map_err(|e| format!("建本软件目录失败：{e}"))?;
    let home = paths.home.clone();
    let path = &spec.path;
    let port = spec.port;
    let ctx = spec.ctx;
    let mut ngl = spec.ngl;
    let (prefs, _note) = store::load_prefs(&paths.prefs());
    let mut cache = spec.cache.clone().or_else(|| prefs.kv_cache.clone()).unwrap_or_else(|| "f16".into());
    if !matches!(cache.as_str(), "f16" | "q8_0" | "q4_0") {
        cache = "f16".into();
    }
    let mut engine_s = spec.engine.clone().or_else(|| prefs.engine.clone()).unwrap_or_else(|| "llama".into());
    if !ENGINES.iter().any(|(k, _)| *k == engine_s) {
        engine_s = "llama".into();
    }
    let moe_cache = spec.moe_cache.max(0) as u64;
    let moe = spec.moe.unwrap_or(true);
    let low_path = path.to_string_lossy().to_lowercase();
    let is_pack = low_path.ends_with(".strata");
    let is_basalt = low_path.ends_with(".basalt");
    if is_basalt {
        engine_s = "basalt".to_string();
    }
    let engine = Engine::parse(&engine_s);
    let meta_m: meta::Meta;
    if is_pack {
        if engine != Engine::Strata {
            return Err("原生 .strata 包只能用 Strata 引擎启动".into());
        }
        meta_m = meta::Meta {
            arch: "qwen4".into(), name: stem_of(path), layers: 0, head_dim: 0, kvh: 0,
            train_ctx: 1048576, key_length: 0, value_length: 0, kv_layers: 0,
            multimodal: false, tensors: 0, expert_count: 0,
        };
    } else if is_basalt {
        meta_m = meta::Meta {
            arch: "qwen4".into(), name: stem_of(path), layers: 0, head_dim: 0, kvh: 0,
            train_ctx: 262144, key_length: 0, value_length: 0, kv_layers: 0,
            multimodal: false, tensors: 0, expert_count: 0,
        };
    } else {
        meta_m = scan::meta_cached(path).ok_or_else(|| "不是可被 llama.cpp 读取的 GGUF".to_string())?;
    }
    let q4gguf = !is_pack && engine == Engine::Llama && meta_m.arch.starts_with("qwen4");
    if q4gguf && cache == "f16" {
        cache = "q8_0".into();
    }
    let kb = if engine == Engine::Kobold { Some(kobold_state_at(&home)) } else { None };
    let embed = meta_m.arch == "bert";
    if embed {
        ngl = 0;
        if engine == Engine::Kobold {
            return Err("编码器（bge-m3 这类 bert）只支持 llama-server，引擎选 llama".into());
        }
        if port != scan::EMBED_PORT {
            return Err(format!(
                "编码器的端口写死是 {}（文笔库检索地址指的就是它）。换端口服务照样能起，\
但文笔检索那边对不上号，只会报「编码服务没起来」，白跑。",
                scan::EMBED_PORT
            ));
        }
    }
    if let Some(k) = &kb {
        if !k.installed {
            return Err("没找到编译好的 KoboldCpp：需要 koboldcpp.py 和 koboldcpp_*.so（只有源码不算）".into());
        }
    }
    if engine == Engine::Strata && !strata_state_at(&home).installed {
        return Err("没找到 Strata：可执行文件不存在或跑不起来（strata --version 探测失败）".into());
    }
    let scale = meta::kv_scale(&cache);
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let free_mib = gpu_free_mib();
    let free_bytes = free_mib * 1024 * 1024;
    let total_bytes: u64;
    let _measured: bool;
    if is_pack || is_basalt {
        total_bytes = size_bytes;
        _measured = false;
    } else {
        let ok = ok_points(paths, path);
        let est = meta::vram_estimate(size_bytes, &meta_m, ctx, &cache, &ok, spec.moe, moe_cache);
        total_bytes = est.bytes;
        _measured = est.measured;
    }
    if engine == Engine::Basalt {
        let fe = engine_feasible(paths, "basalt", path, ctx, &cache, None, moe_cache);
        if !fe.ok && !spec.force {
            return Err(format!("Basalt 口径装不下：{}（勾'强行启动'可忽略）", fe.why));
        }
    } else if engine == Engine::Strata && !is_pack {
        let fe = engine_feasible(paths, "strata", path, ctx, &cache, None, moe_cache);
        if !fe.ok && !spec.force {
            return Err(format!("Strata 口径装不下：{}（勾'强行启动'可忽略）", fe.why));
        }
    } else if q4gguf {
        let fe = engine_feasible(paths, "llama", path, ctx, &cache, None, moe_cache);
        if !fe.ok && !spec.force {
            return Err(format!("Qwen4 GGUF 口径装不下：{}（勾'强行启动'可忽略）", fe.why));
        }
    } else if !embed && total_bytes + RESERVE_BYTES > free_bytes && !spec.force {
        let need = (total_bytes + RESERVE_BYTES - free_bytes) / (1024 * 1024);
        return Err(format!("显存不足：还需约 {need} MiB（勾'强行启动'可忽略）"));
    }
    if scan::port_busy(port) {
        return Err(format!("端口 {port} 已被占用"));
    }
    let mut vram_reserve = spec.vram_reserve_mib;
    let mut stopped_apps: Vec<String> = Vec::new();
    if engine == Engine::Strata {
        if embed {
            return Err("编码器（bge-m3）请用 llama.cpp 引擎运行：Strata 是给大模型留内存用的，不是给它的".into());
        }
        let (alive, qn) = comfy_queue();
        if alive && qn > 0 {
            return Err(format!("ComfyUI 正在出图（队列 {qn}），等它跑完或到 ComfyUI 页手动停，再启动 Strata"));
        }
        if alive && comfy_stop(&home) {
            stopped_apps.push("comfyui".to_string());
        }
        if wallpaper_stop() {
            stopped_apps.push("wallpaper".to_string());
        }
    }
    let basalt_ram_used: i64 = spec
        .basalt_ram_reserve_mib
        .or_else(|| std::env::var("BASALT_RAM_RESERVE_MIB").ok().and_then(|s| s.trim().parse::<i64>().ok()))
        .unwrap_or(6000);
    let log = paths.logs().join(format!("srv-{port}.log"));
    let mut cwd: Option<PathBuf> = None;
    let mut cmd: Vec<String>;
    let mut moe_on = false;
    let mut q4_ncmoe = 0;
    let alias_val = if !spec.alias.trim().is_empty() {
        spec.alias.clone()
    } else if embed {
        stem_of(path)
    } else {
        meta_m.name.clone()
    };
    match engine {
        Engine::Strata => {
            if vram_reserve.is_none() {
                vram_reserve = Some(
                    prefs.rest.get("strata_vram_reserve_mib").and_then(|v| v.as_i64()).filter(|v| *v >= 0).unwrap_or(2048) as u64,
                );
            }
            if is_pack {
                let (cfg, pcwd) = strata_pack_config(&home, path, port, ctx);
                if cfg.is_empty() {
                    return Err("找不到这个 .strata 包的 Strata 运行配置（install/*.json）".into());
                }
                let ctrl = PathBuf::from(&pcwd);
                cmd = vec![
                    ctrl.join("python/bin/python3.12").display().to_string(),
                    ctrl.join("serve/server.py").display().to_string(),
                    "--engine".into(), "strata".into(),
                    "--config".into(), cfg,
                    "--port".into(), port.to_string(),
                ];
                cwd = Some(ctrl);
            } else {
                cmd = vec![
                    strata_bin_at(&home).display().to_string(),
                    "launch".into(), "--model-path".into(), path.display().to_string(),
                    "--port".into(), port.to_string(), "--access".into(), "local".into(),
                    "--context".into(), ctx.to_string(),
                    "--kv".into(),
                    match cache.as_str() { "q8_0" => "int8", "q4_0" => "q4_0", "f16" => "fp16", _ => "int8" }.into(),
                    "--mtp".into(), "off".into(), "--yes".into(), "--no-tui".into(),
                ];
                if let Some(ec) = spec.expert_cache {
                    if ec > 0 {
                        cmd.extend(["--set".into(), format!("expert-cache={ec}")]);
                    }
                }
                cwd = Some(home.clone());
            }
        }
        Engine::Basalt => {
            let bin = basalt_bin_at(&home);
            if bin.is_empty() {
                return Err("没找到 Basalt 可执行文件".into());
            }
            let cfg = basalt_run_config_with(&home, path, port, ctx, basalt_ram_used);
            cmd = vec![bin, "serve".into(), "--config".into(), cfg];
            let vision = std::env::var("BASALT_VISION").unwrap_or_else(|_| "cpu".into()).trim().to_lowercase();
            if !vision.is_empty() && vision != "off" {
                cmd.extend(["--vision".into(), vision]);
            }
            cwd = Some(home.clone());
        }
        Engine::Kobold => {
            let kb = kb.clone().unwrap_or_default();
            cmd = vec![
                kobold_python(), kb.py.clone(), "--model".into(), path.display().to_string(),
                "--port".into(), port.to_string(), "--host".into(), "127.0.0.1".into(),
                "--contextsize".into(), ctx.to_string(), "--gpulayers".into(), ngl.to_string(),
                "--quiet".into(),
            ];
            if kb.cuda {
                cmd.push("--usecuda".into());
            }
            if cache != "f16" {
                cmd.extend(["--quantkv".into(), cache.clone()]);
            }
            cwd = Path::new(&kb.py).parent().map(|p| p.to_path_buf());
        }
        Engine::Llama => {
            let lbin = if q4gguf { llama_bin_qwen4_at(&home) } else { llama_bin_at(&home) };
            q4_ncmoe = if ctx <= 32768 { 16 } else if ctx <= 131072 { 18 } else { 20 };
            cmd = vec![
                lbin.join("llama-server").display().to_string(),
                "-m".into(), path.display().to_string(),
                "--alias".into(), alias_val.clone(),
                "-ngl".into(), ngl.to_string(), "-c".into(), ctx.to_string(),
                "--host".into(), "127.0.0.1".into(), "--port".into(), port.to_string(),
            ];
            if embed {
                cmd.extend(["--embedding".into(), "--pooling".into(), "mean".into(), "-b".into(), "2048".into(), "-ub".into(), "2048".into()]);
            }
            if cache != "f16" {
                cmd.extend(["--cache-type-k".into(), cache.clone(), "--cache-type-v".into(), cache.clone()]);
            }
            if q4gguf {
                cmd.extend(["-ncmoe".into(), q4_ncmoe.to_string(), "-ot".into(), "per_layer_token_embd=CPU".into(), "--jinja".into()]);
            } else if moe && scan::is_moe_model(path) {
                cmd.push("--cpu-moe".into());
                if moe_cache > 0 {
                    cmd.extend(["--moe-cache-mib".into(), moe_cache.to_string()]);
                }
                moe_on = true;
            }
        }
    }
    let lf = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map_err(|e| format!("开日志 {} 失败：{e}", log.display()))?;
    let mut c = Command::new(&cmd[0]);
    let lf_err = lf.try_clone().map_err(|e| format!("复制日志句柄失败：{e}"))?;
    c.args(&cmd[1..]).stdin(Stdio::null()).stdout(Stdio::from(lf)).stderr(Stdio::from(lf_err));
    if let Some(d) = &cwd {
        c.current_dir(d);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    let pid = c.spawn().map_err(|e| format!("启动失败：{e}"))?.id();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut record = ServiceRecord {
        path: path.display().to_string(),
        file: basename(path),
        alias: if spec.alias.is_empty() { meta_m.name.clone() } else { spec.alias.clone() },
        port,
        ctx,
        ngl,
        pid,
        started: now,
        log: log.display().to_string(),
        cache: cache.clone(),
        engine: engine.key().to_string(),
        embed,
        moe: moe_on,
        moe_cache: if moe_on { moe_cache } else { 0 },
        expert_vram: spec.expert_vram,
        vram_reserve_mib: if engine == Engine::Strata { vram_reserve } else { spec.vram_reserve_mib },
        stopped_apps: if engine == Engine::Strata { Some(stopped_apps.clone()) } else { None },
        predict: total_bytes,
        multimodal: meta_m.multimodal,
        model_id: if q4gguf {
            let a = if spec.alias.is_empty() { meta_m.name.clone() } else { spec.alias.clone() };
            Some(a)
        } else {
            None
        },
    };
    {
        let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
        let mut st = store::load_state(&paths.state()).0;
        st.servers.insert(port.to_string(), record.clone());
        prune_and_save(paths, &mut st)?;
    }
    if engine == Engine::Strata {
        let (mid, waited) = strata_wait_ready(port, 420);
        if !mid.is_empty() {
            record.model_id = Some(mid);
            if let Some(live) = strata_server_pid(port) {
                record.pid = live;
            }
            let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
            let mut st = store::load_state(&paths.state()).0;
            st.servers.insert(port.to_string(), record.clone());
            prune_and_save(paths, &mut st)?;
        } else {
            let _ = stop(paths, port);
            return Err(format!(
                "Strata {} 秒没就绪（首次启动要下载引擎，网络慢会超时；日志 {}），已把它停掉",
                waited as i64, log.display()
            ));
        }
    } else if engine == Engine::Basalt {
        let (mid, waited) = strata_wait_ready(port, 300);
        if !mid.is_empty() {
            record.model_id = Some(mid);
            let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
            let mut st = store::load_state(&paths.state()).0;
            st.servers.insert(port.to_string(), record.clone());
            prune_and_save(paths, &mut st)?;
        } else {
            let _ = stop(paths, port);
            return Err(format!("Basalt {} 秒没就绪（看日志 {}），已把它停掉", waited as i64, log.display()));
        }
    }
    let mut extra = if cache == "f16" { String::new() } else { format!("，KV {cache}") };
    if moe_on {
        extra += &format!("，专家层留内存（专家缓存 {moe_cache} MiB）");
    }
    if q4gguf {
        extra += &format!(
            "，Qwen4 GGUF：-ncmoe {q4_ncmoe}、PLE 钉 CPU、llama.cpp {}",
            basename(&llama_bin_qwen4_at(&home))
        );
    }
    if engine == Engine::Strata {
        extra = format!(
            "，KV {}",
            match cache.as_str() { "q8_0" => "int8", "q4_0" => "q4_0", "f16" => "fp16", _ => "int8" }
        );
        if !stopped_apps.is_empty() {
            extra += &format!("；启动时自动停了 {}", stopped_apps.join("、"));
        }
    } else if engine == Engine::Basalt {
        extra = "，KV int8，PLE 走盘（--ple-io direct），DFlash 2 默认开".into();
        let ram = basalt_ram_used;
        if ram > 0 {
            extra += &format!("，RAM 预留 {ram} MiB（目标约 70% 占用）");
        } else {
            extra += "，RAM 预留 0 MiB（目标约 90% 占用）";
        }
        let vision = std::env::var("BASALT_VISION").unwrap_or_else(|_| "cpu".into()).trim().to_lowercase();
        if !vision.is_empty() && vision != "off" {
            extra += "，视觉 CPU 模式（不占显存）";
        }
    }
    let msg = if embed {
        format!(
            "编码器 {} 已启动 :{port}（权重在 CPU，-ngl 0；会占用少量 CUDA 上下文；日志 {}）",
            basename(path), log.display()
        )
    } else {
        format!("已启动 {} :{port}{extra}（日志 {}）", basename(path), log.display())
    };
    let _ = scale;
    Ok(StartOut { record, msg })
}

// ---------------------------------------------------------------- 停止

fn wait_dead(pid: u32) -> bool {
    for _ in 0..20 {
        if !pid_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    send_sig(pid, true);
    std::thread::sleep(Duration::from_millis(300));
    !pid_alive(pid)
}

/// 旧版 `stop`：Strata 先 `strata launch --stop`；TERM 等 6 秒→KILL；Strata/Basalt 再等端口释放；
/// Strata 停了壁纸就恢复，ComfyUI 不自动起。
pub fn stop(paths: &Paths, port: u16) -> (bool, String) {
    if crate::remote::find_by_port(paths, port).is_some() {
        return (true, "远程模型不是本地进程，不需要停止；可在「本地模型」页的远程模型列表里删除".into());
    }
    let home = paths.home.clone();
    let s = {
        let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
        let mut st = store::load_state(&paths.state()).0;
        let Some(s) = st.servers.get(&port.to_string()).cloned() else {
            return (false, "没有这个服务".into());
        };
        st.servers.remove(&port.to_string());
        let _ = prune_and_save(paths, &mut st);
        s
    };
    let mut extra = String::new();
    let is_strata = s.engine == "strata";
    if is_strata {
        let bin = strata_bin_at(&home);
        if run_capture_timeout(&bin, &["launch", "--stop"], 20).is_none() {
            extra = "（strata --stop 没跑成）".into();
        }
    }
    if pid_alive(s.pid) {
        send_sig(s.pid, false);
        let _ = wait_dead(s.pid);
    }
    if is_strata || s.engine == "basalt" {
        let mut released = false;
        for _ in 0..20 {
            if !scan::port_busy(s.port) {
                released = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        if !released {
            extra += &format!("（端口 {} 还没释放，去日志页看 srv-{}.log）", s.port, s.port);
        }
    }
    if is_strata {
        let apps = s.stopped_apps.clone().unwrap_or_default();
        let others_alive = {
            let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
            let st = store::load_state(&paths.state()).0;
            st.servers.values().any(|x| x.engine == "strata" && pid_alive(x.pid))
        };
        if apps.iter().any(|x| x == "wallpaper") && !others_alive {
            let (_ok2, msg2) = wallpaper_restore(&home);
            extra += &format!("；{msg2}");
        }
        if apps.iter().any(|x| x == "comfyui") {
            extra += "；ComfyUI 已停（启动 Strata 时停的），要出图去 ComfyUI 页点启动";
        }
    }
    (true, format!("已停止 :{}{extra}", s.port))
}

// ---------------------------------------------------------------- 服务表巡检

#[derive(Debug, Clone, Serialize)]
pub struct ServerRow {
    #[serde(flatten)]
    pub rec: ServiceRecord,
    pub ready: bool,
    pub busy: bool,
    pub ctx_used: u64,
    pub ctx_slots: u64,
    pub vram_mib: u64,
    pub uptime: u64,
    pub url: String,
}

/// 旧版 `server_status`：清死进程、探 `/v1/models` 与 `/slots`、按引擎算真实显存。
pub fn server_status(paths: &Paths) -> Vec<ServerRow> {
    let mem = compute_apps();
    let mut st = {
        let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
        store::load_state(&paths.state()).0
    };
    let mut dirty = false;
    let keys: Vec<String> = st.servers.keys().cloned().collect();
    let mut rows: Vec<ServerRow> = Vec::new();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    for k in keys {
        let Some(mut s) = st.servers.get(&k).cloned() else { continue };
        if !pid_alive(s.pid) {
            let mut rescued = false;
            if s.engine == "strata" {
                if let Some(np) = strata_server_pid(s.port) {
                    s.pid = np;
                    if let Some(rec) = st.servers.get_mut(&k) {
                        rec.pid = np;
                    }
                    dirty = true;
                    rescued = true;
                }
            }
            if !rescued {
                st.servers.remove(&k);
                dirty = true;
                continue;
            }
        }
        let mut ready = false;
        if let Ok((200, body)) = http_get(s.port, "/v1/models", 1500) {
            if let Ok(j) = serde_json::from_str::<Value>(&body) {
                let got = j.get("data").or_else(|| j.get("models"));
                ready = got.and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false);
            }
        }
        let (mut busy, mut used, mut nctx) = (false, 0u64, 0u64);
        if ready {
            if let Ok((200, body)) = http_get(s.port, "/slots", 1500) {
                if let Ok(Value::Array(slots)) = serde_json::from_str::<Value>(&body) {
                    for sl in &slots {
                        if sl.get("is_processing").and_then(Value::as_bool).unwrap_or(false)
                            || sl.get("state").and_then(Value::as_str) == Some("processing")
                        {
                            busy = true;
                        }
                        let u = sl.get("n_prompt_tokens").and_then(Value::as_i64)
                            .or_else(|| sl.get("prompt_tokens").and_then(Value::as_i64))
                            .or_else(|| sl.get("ctx_used").and_then(Value::as_i64))
                            .unwrap_or(0).max(0) as u64;
                        used = used.max(u);
                        let nc = sl.get("n_ctx").and_then(Value::as_u64).unwrap_or(0);
                        nctx = nctx.max(nc);
                    }
                }
            }
        }
        let vm = if s.engine == "strata" {
            strata_vram_mib(s.port, &mem)
        } else if s.engine == "basalt" {
            proc_tree_pids(s.pid).iter().map(|p| mem.get(p).copied().unwrap_or(0)).sum()
        } else {
            mem.get(&s.pid).copied().unwrap_or(0)
        };
        rows.push(ServerRow {
            url: format!("http://127.0.0.1:{}", s.port),
            ready,
            busy,
            ctx_used: used,
            ctx_slots: if nctx > 0 { nctx } else { s.ctx },
            vram_mib: vm,
            uptime: now.saturating_sub(s.started),
            rec: s,
        });
    }
    if dirty {
        let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
        let mut fresh = store::load_state(&paths.state()).0;
        let _ = prune_and_save(paths, &mut fresh);
    }
    for rm in crate::remote::list(paths) {
        let pname = crate::remote::provider_name(&rm.provider);
        rows.push(ServerRow {
            url: rm.base_url.clone(),
            ready: true,
            busy: false,
            ctx_used: 0,
            ctx_slots: rm.ctx,
            vram_mib: 0,
            uptime: 0,
            rec: ServiceRecord {
                file: rm.model.clone(),
                alias: pname,
                port: rm.port,
                ctx: rm.ctx,
                engine: "remote".to_string(),
                model_id: Some(rm.model.clone()),
                started: now,
                ..Default::default()
            },
        });
    }
    rows.sort_by_key(|r| r.rec.port);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-srv-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn paths_at(home: &Path) -> Paths {
        Paths {
            config_dir: home.join(".config/modelcontrollerrs"),
            data_dir: home.join(".local/share/modelcontrollerrs"),
            cache_dir: home.join(".cache/modelcontrollerrs"),
            download_dir: home.join("下载"),
            home: home.to_path_buf(),
        }
    }

    #[test]
    fn 四种引擎名两头都对得上() {
        assert_eq!(Engine::parse("kobold").key(), "kobold");
        assert_eq!(Engine::parse("strata").key(), "strata");
        assert_eq!(Engine::parse("basalt").key(), "basalt");
        assert_eq!(Engine::parse("").key(), "llama");
        assert_eq!(Engine::parse("strata").label(), "Strata");
    }

    #[test]
    fn 进程活着判定_僵尸算死_零号算死() {
        assert!(!pid_alive(0));
        assert!(!pid_alive(999_999));
        assert!(pid_alive(std::process::id()));
    }

    #[test]
    fn kobold按版本号排序_且cuda只认cublas() {
        let home = tmp("kobold");
        let old = home.join("koboldcpp/koboldcpp-1.9");
        let new = home.join("koboldcpp/koboldcpp-1.123");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("koboldcpp.py"), b"").unwrap();
        std::fs::write(old.join("koboldcpp_cublas.so"), b"").unwrap();
        std::fs::write(new.join("koboldcpp.py"), b"").unwrap();
        std::fs::write(new.join("koboldcpp_default.so"), b"").unwrap();
        let st = kobold_state_at(&home);
        assert!(st.installed);
        assert_eq!(st.ver, "1.123", "1.123 要排在 1.9 前面，且新目录没有 cublas 就报无");
        assert!(!st.cuda);
        // 只有源码（没有 .so）不算装好
        let src_only = tmp("kobold-src");
        let d = src_only.join("koboldcpp/koboldcpp-2.0");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("koboldcpp.py"), b"").unwrap();
        assert!(!kobold_state_at(&src_only).installed);
    }

    #[test]
    fn llama运行包按最新版本号和qwen4分支找() {
        let home = tmp("llama");
        let b118 = home.join("llama.cpp/llama-b11840");
        let b130 = home.join("llama.cpp/llama-b13098");
        std::fs::create_dir_all(&b118).unwrap();
        std::fs::create_dir_all(&b130).unwrap();
        std::fs::write(b118.join("llama-server"), b"").unwrap();
        std::fs::write(b130.join("llama-server"), b"").unwrap();
        assert_eq!(llama_bin_at(&home), b118, "默认分支按旧版优先 b11840");
        assert_eq!(llama_bin_qwen4_at(&home), b130);
        let empty = tmp("llama-empty");
        assert_eq!(llama_bin_at(&empty), empty.join("llama.cpp/llama-b11840"));
        assert!(basalt_bin_at(&empty).is_empty());
        let b = empty.join("tools/basalt-v9/bin/basalt");
        std::fs::create_dir_all(b.parent().unwrap()).unwrap();
        std::fs::write(&b, b"").unwrap();
        assert_eq!(basalt_bin_at(&empty), b.display().to_string());
    }

    #[test]
    fn 壁纸自启项能读出exec行() {
        let home = tmp("wp");
        let ad = home.join(".config/autostart");
        std::fs::create_dir_all(&ad).unwrap();
        std::fs::write(ad.join("a.desktop"), "[Desktop Entry]\nExec=other\n").unwrap();
        std::fs::write(ad.join("b.desktop"), "[Desktop Entry]\nExec=/usr/bin/linux-wallpaper -f x\n").unwrap();
        let (p, exec) = wallpaper_desktop(&home).unwrap();
        assert!(p.ends_with("b.desktop"));
        assert_eq!(exec, "/usr/bin/linux-wallpaper -f x");
        assert!(wallpaper_desktop(&tmp("wp-empty")).is_none());
    }

    #[test]
    fn 没人的端口探不出活_服务状态表为空() {
        let home = tmp("status");
        let p = paths_at(&home);
        assert!(matches!(http_get(1, "/v1/models", 300), Err(_)));
        assert!(server_status(&p).is_empty());
        let (ok, msg) = stop(&p, 8099);
        assert!(!ok);
        assert_eq!(msg, "没有这个服务");
    }

    #[test]
    fn basalt配置按默认预留6000兆写盘() {
        let home = tmp("basalt");
        let model = home.join("模型.basalt");
        std::fs::write(&model, b"x").unwrap();
        let out = basalt_run_config(&home, &model, 8086, 32768);
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(v["version"], 2);
        assert_eq!(v["models"][0]["kv"], "int8");
        assert_eq!(v["engine"]["max-context"], 32768);
        assert_eq!(v["engine"]["ram-reserve-mib"], 6000);
        assert_eq!(v["engine"]["vram-reserve-mib"], 700);
        assert_eq!(v["server"]["port"], 8086);
    }

    #[test]
    fn strata配置按custom_source匹配并改ctx和端口() {
        let home = tmp("strata-cfg");
        let model = home.join("x.strata");
        std::fs::write(&model, b"x").unwrap();
        let inst = home.join(".local/share/strata/install");
        std::fs::create_dir_all(&inst).unwrap();
        let other = json!({"custom_source": home.join("other.strata").display().to_string(), "port": 1});
        std::fs::write(inst.join("a.json"), other.to_string()).unwrap();
        let mine = json!({
            "custom_source": model.display().to_string(),
            "port": 1,
            "cwd": home.join("ctrl").display().to_string(),
            "args": ["serve", "--max-ctx", "4096"],
            "args_written": ["--max-ctx", "4096"]
        });
        std::fs::write(inst.join("b.json"), mine.to_string()).unwrap();
        let (cfg, cwd) = strata_pack_config(&home, &model, 8087, 65536);
        assert!(!cfg.is_empty());
        assert_eq!(cwd, home.join("ctrl").display().to_string());
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&cfg).unwrap()).unwrap();
        assert_eq!(v["port"], 8087);
        assert_eq!(v["args"][2], "65536");
        assert_eq!(v["args_written"][1], "65536");
        // 找不到匹配的安装配置就如实空返回
        let (cfg2, _) = strata_pack_config(&tmp("strata-none"), &model, 8087, 65536);
        assert!(cfg2.is_empty());
    }

    #[test]
    fn 原生strata包可行性按文件大小加kv算() {
        let home = tmp("feas");
        let p = paths_at(&home);
        let f = home.join("m.strata");
        std::fs::write(&f, vec![0u8; 1024 * 1024]).unwrap();
        let fe = engine_feasible(&p, "llama", &f, 65536, "f16", None, 4096);
        assert!(fe.ok);
        assert_eq!(fe.basis, "strata-pack-200k");
        assert_eq!(fe.ram_mib, 0);
        // 1 MiB + 10560*65536/1024^2 + 500 = 1 + 660 + 500 = 1161
        assert_eq!(fe.vram_mib, 1161, "{}", fe.why);
        assert!(fe.why.contains("原生 Strata 包"));
        // basalt 固定 13800 兆口径，与 ctx 无关
        let fb = home.join("m.basalt");
        std::fs::write(&fb, b"x").unwrap();
        let fe2 = engine_feasible(&p, "basalt", &fb, 65536, "f16", None, 4096);
        assert_eq!(fe2.vram_mib, 13800);
        assert_eq!(fe2.ram_mib, 0);
        assert!(fe2.basis.contains("Basalt"));
    }

    #[test]
    fn 启动时原生strata包引擎不选strata要回绝() {
        let home = tmp("start-reject");
        let p = paths_at(&home);
        let f = home.join("m.strata");
        std::fs::write(&f, b"x").unwrap();
        let mut spec = StartSpec::new(&f, 8085, 8192, NGL_ALL);
        spec.engine = Some("llama".into());
        let err = start(&p, &spec).unwrap_err();
        assert!(err.contains("只能用 Strata 引擎启动"), "{err}");
    }
}

/// 一个进程实际占了多少显存（nvidia-smi compute-apps 视角）。
#[derive(Debug, Clone)]
pub struct Tenant {
    pub pid: u32,
    pub name: String,
    pub mib: u64,
}

pub fn gpu_tenants() -> Vec<Tenant> {
    let exe = if cfg!(windows) { "nvidia-smi.exe" } else { "nvidia-smi" };
    let Ok(o) = Command::new(exe)
        .args(["--query-compute-apps=pid,process_name,used_memory", "--format=csv,noheader,nounits"])
        .output()
    else {
        return Vec::new();
    };
    if !o.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut it = l.split(',');
            let pid: u32 = it.next()?.trim().parse().ok()?;
            let name = it.next()?.trim().to_string();
            let mib: u64 = it.next()?.trim().parse().ok()?;
            Some(Tenant { pid, name, mib })
        })
        .collect()
}

pub fn process_vram_mib(pid: u32) -> u64 {
    gpu_tenants().iter().filter(|t| t.pid == pid).map(|t| t.mib).sum()
}

// ---------------------------------------------------------------- 兼容入口（fetch/install 用）

/// 兼容旧 `srv::llama_server_bin()`：返回 llama-server 可执行文件路径。
pub fn llama_server_bin() -> Option<std::path::PathBuf> {
    let home = crate::paths::home();
    let p = llama_bin_at(&home).join("llama-server");
    if p.is_file() { Some(p) } else { None }
}

pub struct KoboldInfo {
    pub ver: String,
    pub dir: std::path::PathBuf,
    pub cuda: bool,
    pub py: String,
}

/// 兼容旧 `srv::kobold()`：编译好的 KoboldCpp 信息。
pub fn kobold() -> Option<KoboldInfo> {
    let home = crate::paths::home();
    let py = kobold_bin_at(&home);
    if py.is_empty() {
        return None;
    }
    let dir = std::path::Path::new(&py).parent()?.to_path_buf();
    let ver = dir
        .file_name()
        .map(|n| n.to_string_lossy().replace("koboldcpp-", ""))
        .unwrap_or_default();
    Some(KoboldInfo { ver, cuda: dir.join("koboldcpp_cublas.so").is_file(), dir, py })
}

/// 兼容旧 `srv::stop_graceful(pid)`：SIGTERM → 最多 6 秒 → SIGKILL。
pub fn stop_graceful(pid: u32) -> Result<String, String> {
    if !pid_alive(pid) {
        return Ok(format!("进程 {pid} 已经不在了"));
    }
    send_sig(pid, false);
    for _ in 0..20 {
        if !pid_alive(pid) {
            return Ok(format!("已停止进程 {pid}"));
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    send_sig(pid, true);
    std::thread::sleep(std::time::Duration::from_millis(300));
    if !pid_alive(pid) {
        Ok(format!("进程 {pid} 没响应终止信号，已强杀"))
    } else {
        Err(format!("进程 {pid} 停不掉（强杀后还在）"))
    }
}
