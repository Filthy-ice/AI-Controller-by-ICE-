//! process（由 srv.rs 拆出）
use super::*;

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

pub(super) fn proc_cmdline(pid: u32) -> Option<String> {
    let b = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(String::from_utf8_lossy(&b).replace('\0', " "))
}

pub(super) fn proc_numeric_pids() -> Vec<u32> {
    let Ok(rd) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut out: Vec<u32> = rd
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().parse::<u32>().ok())
        .collect();
    out.sort();
    out
}

pub(super) fn ppid_of(pid: u32) -> Option<u32> {
    let txt = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    for ln in txt.lines() {
        if let Some(rest) = ln.strip_prefix("PPid:") {
            return rest.trim().parse().ok();
        }
    }
    None
}

pub(super) fn send_sig(pid: u32, hard: bool) {
    let sig = if hard { "-KILL" } else { "-TERM" };
    let _ = Command::new("kill")
        .arg(sig)
        .arg(pid.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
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
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().ends_with(".desktop"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    for p in files {
        let Ok(txt) = std::fs::read_to_string(&p) else {
            continue;
        };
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
            "自启项里没有 Exec 含 linux-wallpaper 的 .desktop，没法自动恢复壁纸（要壁纸请手动起）"
                .to_string(),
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
    let base = path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(500));
        if !wallpaper_pids().is_empty() {
            return (true, format!("壁纸已恢复（{base}）"));
        }
    }
    (
        false,
        format!("壁纸恢复命令跑了但 3 秒内没见到进程（{base}），要壁纸请手动起"),
    )
}

// ---------------------------------------------------------------- ComfyUI 让路

/// 旧版 `comfy_queue`：(活着?, 队列任务数)。
pub fn comfy_queue() -> (bool, usize) {
    match http_get(8188, "/queue", 3000) {
        Ok((200, body)) => match serde_json::from_str::<Value>(&body) {
            Ok(v) => {
                let n = v
                    .get("queue_running")
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0)
                    + v.get("queue_pending")
                        .and_then(Value::as_array)
                        .map(|a| a.len())
                        .unwrap_or(0);
                (true, n)
            }
            Err(_) => (false, 0),
        },
        _ => (false, 0),
    }
}

/// 旧版 `comfy_pid`：优先 ~/comfy.pid（核对 cmdline＋cwd），失效就扫 /proc 兜底。
pub fn comfy_pid(home: &Path) -> Option<u32> {
    let want_cwd =
        std::fs::canonicalize(home.join("ComfyUI")).unwrap_or_else(|_| home.join("ComfyUI"));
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
        let Some(cl) = proc_cmdline(pid) else {
            continue;
        };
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
                        let mid = arr[0]
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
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
    let Ok(txt) = std::fs::read_to_string("/proc/meminfo") else {
        return 0.0;
    };
    let re = Regex::new(r"MemAvailable:\s+(\d+)").unwrap();
    re.captures(&txt)
        .and_then(|c| c[1].parse::<f64>().ok())
        .map(|n| n / 1024.0)
        .unwrap_or(0.0)
}

/// 旧版 `strata_server_pid`：cmdline 含 serve.server（或 serve/server.py）且带 `--port N` 的那颗。
pub fn strata_server_pid(port: u16) -> Option<u32> {
    let want = format!("--port {port}");
    for pid in proc_numeric_pids() {
        let Some(cmd) = proc_cmdline(pid) else {
            continue;
        };
        if (cmd.contains("serve.server") || cmd.contains("serve/server.py")) && cmd.contains(&want)
        {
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
    let Some(root) = strata_server_pid(port) else {
        return 0;
    };
    proc_tree_pids(root)
        .iter()
        .map(|p| mem.get(p).copied().unwrap_or(0))
        .sum()
}

/// 旧版 `compute_apps`：一次 nvidia-smi 拿 pid → MiB。
pub fn compute_apps() -> HashMap<u32, u64> {
    let exe = if cfg!(windows) {
        "nvidia-smi.exe"
    } else {
        "nvidia-smi"
    };
    let Ok(out) = Command::new(exe)
        .args([
            "--query-compute-apps=pid,used_memory",
            "--format=csv,noheader,nounits",
        ])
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
            if let (Ok(pid), Ok(mib)) = (
                parts[0].trim().parse::<u32>(),
                parts[1].trim().parse::<u64>(),
            ) {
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
    crate::gpu::probe_quick()
        .primary()
        .map(|g| g.free_mib())
        .unwrap_or(0)
}
