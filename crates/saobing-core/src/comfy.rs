//! ComfyUI 页的判据与四个动作。口径照旧版（行号按改后的现文件核对过）：
//! `comfy_pid` llama-gui.py:70、`comfy_detail` :58、`sync_comfy_ops` :5186、
//! 四个动作 :5198–5290、`comfy_state` llama-console.py:231。
//!
//! 两条硬口径：
//! - **关的时候只认 `~/comfy.pid` 里的数字，而且先核对**（cmdline 里有 `main.py`，
//!   且 cmdline 带 ComfyUI 或 cwd 就是 `~/ComfyUI`）。进程号会被复用，核对不过就一个都不杀。
//! - 判活看 8188 的 `/queue`，显存数字看 `/system_stats`；没在跑就安静地报"没在跑"。

use crate::paths::Paths;
use crate::srv::{http_get, http_post};
use serde::Serialize;
use serde_json::json;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const PORT: u16 = 8188;
pub const URL: &str = "http://127.0.0.1:8188";

/// 启动脚本自己最多等 120 秒；旧版给 200 秒上限，这里照旧。
const START_TIMEOUT_SECS: u64 = 200;

#[derive(Serialize, Clone, Debug, Default)]
pub struct State {
    pub alive: bool,
    pub running: usize,
    pub pending: usize,
    pub vram_used_mib: u64,
    pub vram_total_mib: u64,
    /// `~/comfy.pid` 里那个号，**核对过是 ComfyUI** 才给；否则 None。
    pub pid: Option<u32>,
    /// pid 文件有问题时的原话（号被复用／不是进程号／进程已经没了），界面要看见。
    pub pid_note: String,
    pub url: String,
}

pub fn state(p: &Paths) -> State {
    state_port(PORT, p)
}

fn state_port(port: u16, p: &Paths) -> State {
    let mut out = State {
        url: format!("http://127.0.0.1:{port}"),
        ..State::default()
    };
    // 旧版 comfy_detail 用 /queue 判活；顺带把队列长度也读出来。
    if let Ok((200, body)) = http_get(port, "/queue", 1200) {
        out.alive = true;
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            // ComfyUI 实际键名是 queue_running／queue_pending；旧版读的是 running／pending，
            // 永远读不到（界面一直显示 0）。两个都认，旧键名留着以防它又改回去。
            let count = |a: &str, b: &str| {
                v[a].as_array()
                    .map(|x| x.len())
                    .or_else(|| v[b].as_array().map(|x| x.len()))
                    .unwrap_or(0)
            };
            out.running = count("queue_running", "running");
            out.pending = count("queue_pending", "pending");
        }
        if let Ok((200, b)) = http_get(port, "/system_stats", 1200) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&b) {
                if let Some(d) = v["devices"].as_array().and_then(|a| a.first()) {
                    out.vram_used_mib = d["vram_used"].as_u64().unwrap_or(0) / 1024 / 1024;
                    out.vram_total_mib = d["vram_total"].as_u64().unwrap_or(0) / 1024 / 1024;
                }
            }
        }
    }
    let (pid, note) = pid_of(p);
    out.pid = pid;
    out.pid_note = note;
    out
}

/// `~/comfy.pid` 里的号 → 核对过的 pid；pid 文件缺/失效就退回扫 /proc（12-04 实测：ComfyUI 在跑而 pid 文件不存在，光认 pid 文件会漏）。
/// 返回的 note 只在"文件在但不敢用、且 /proc 里也没找到"时非空。
pub fn pid_of(p: &Paths) -> (Option<u32>, String) {
    if let Some(pid) = crate::srv::comfy_pid(&p.home) {
        return (Some(pid), String::new());
    }
    let file = p.home.join("comfy.pid");
    let Ok(raw) = std::fs::read_to_string(&file) else {
        return (None, String::new());
    };
    let t = raw.trim();
    match t.parse::<u32>() {
        Ok(pid) => {
            if !crate::srv::pid_alive(pid) {
                (
                    None,
                    format!("{} 里的进程 {pid} 已经不在跑了。", file.display()),
                )
            } else {
                (
                    None,
                    format!(
                        "{} 里的进程号 {pid} 已经不是 ComfyUI（号可能被别的程序复用了），不敢停它。",
                        file.display()
                    ),
                )
            }
        }
        Err(_) => (None, format!("{} 里不是进程号：{}", file.display(), t)),
    }
}

#[derive(PartialEq, Debug)]
pub enum Verify {
    Yes,
    No,
    Gone,
    Unsupported,
}

#[cfg(target_os = "linux")]
fn verify(pid: u32, root: &Path) -> Verify {
    let Ok(raw) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return Verify::Gone;
    };
    let cl = String::from_utf8_lossy(&raw).replace('\0', " ");
    // comfy-start.sh 用 ./venv/bin/python main.py 启动，光看 cmdline 认不出 ComfyUI，再核对 cwd。
    if !cl.contains("main.py") {
        return Verify::No;
    }
    if cl.contains("ComfyUI") {
        return Verify::Yes;
    }
    match std::fs::read_link(format!("/proc/{pid}/cwd")) {
        Ok(cwd) => {
            if cwd.canonicalize().ok() == root.canonicalize().ok() {
                Verify::Yes
            } else {
                Verify::No
            }
        }
        Err(_) => Verify::Gone,
    }
}

#[cfg(not(target_os = "linux"))]
fn verify(_pid: u32, _root: &Path) -> Verify {
    Verify::Unsupported
}

/// 启动：优先 Rust 直接拉起 ComfyUI 的 venv python（不依赖 ~/comfy-start.sh）；
/// 找不到 venv/main.py 时才回退到旧脚本。
pub fn start(p: &Paths) -> Result<String, String> {
    if state(p).alive {
        return Ok(format!("ComfyUI 已经在跑了，直接打开页面：{URL}"));
    }
    let comfy_dir = p.home.join("ComfyUI");
    let py = comfy_dir.join("venv/bin/python");
    if py.is_file() && comfy_dir.join("main.py").is_file() {
        let log_path = p.home.join("comfy.log");
        let log = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&log_path)
            .map_err(|e| format!("打开 {} 失败：{e}", log_path.display()))?;
        drop(log);
        let mut child = Command::new("setsid")
            .arg(&py)
            .arg("main.py")
            .args([
                "--listen",
                "127.0.0.1",
                "--port",
                "8188",
                "--vram-headroom",
                "0.5",
            ])
            .current_dir(&comfy_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("起 ComfyUI 的 python 失败：{e}"))?;
        if let Some(out) = child.stdout.take() {
            crate::logs::spawn_pump(out, log_path.clone());
        }
        if let Some(err) = child.stderr.take() {
            crate::logs::spawn_pump(err, log_path.clone());
        }
        let _ = std::fs::write(p.home.join("comfy.pid"), child.id().to_string());
        let t0 = Instant::now();
        loop {
            if state(p).alive {
                return Ok(format!("ComfyUI 已就绪：{URL}（已自动打开浏览器）"));
            }
            if let Ok(Some(st)) = child.try_wait() {
                let tail = log_tail(p, 400);
                return Err(format!(
                    "ComfyUI 没起来（退出码 {}）。ComfyUI 日志末尾：{tail}",
                    st.code()
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "被信号结束".into())
                ));
            }
            if t0.elapsed() > Duration::from_secs(START_TIMEOUT_SECS) {
                let _ = child.kill();
                let tail = log_tail(p, 400);
                return Err(format!(
                    "ComfyUI 跑了 {START_TIMEOUT_SECS} 秒还没就绪，已停掉它。ComfyUI 日志末尾：{tail}"
                ));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    let script = p.home.join("comfy-start.sh");
    if !script.is_file() {
        return Err(format!(
            "找不到 {}，也没找到 {}/venv/bin/python + main.py，没法启动 ComfyUI",
            script.display(),
            comfy_dir.display()
        ));
    }
    let mut child = Command::new("bash")
        .arg(&script)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("起 bash 失败：{e}"))?;
    let t0 = Instant::now();
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(e) => return Err(format!("等 {} 时出错：{e}", script.display())),
        }
        if t0.elapsed() > Duration::from_secs(START_TIMEOUT_SECS) {
            let _ = child.kill();
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("收 {} 的输出失败：{e}", script.display()))?;
    let mut text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&out.stderr);
    if !err.trim().is_empty() {
        text.push_str("｜stderr: ");
        text.push_str(err.trim());
    }
    for _ in 0..30 {
        if state(p).alive {
            return Ok(format!("ComfyUI 已就绪：{URL}（已自动打开浏览器）"));
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    let tail = log_tail(p, 400);
    if timed_out {
        return Err(format!(
            "{} 跑了 {START_TIMEOUT_SECS} 秒还没结束，已停掉它。ComfyUI 日志末尾：{tail}",
            script.display()
        ));
    }
    Err(format!(
        "ComfyUI 没起来（退出码 {}）。脚本说：{}｜ComfyUI 日志末尾：{tail}",
        out.status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "被信号结束".into()),
        if text.is_empty() { "无输出" } else { &text }
    ))
}

/// 释放显存：只卸载模型、清缓存，不关进程。
pub fn free() -> Result<String, String> {
    match http_post(
        PORT,
        "/free",
        &json!({"unload_models": true, "empty_cache": true}),
        40_000,
    ) {
        Ok((200, _)) => Ok("ComfyUI 模型已卸载，显存缓存已清空".into()),
        Ok((code, body)) => Err(format!("/free 回 {code}：{}", first_line(&body))),
        Err(e) => Err(format!("释放失败：ComfyUI 没在跑（{e}）")),
    }
}

/// 关闭：①中断 ②清队列 ③卸载并清缓存 ④按核对过的数字 PID 结束 ⑤等端口真的关掉。
pub fn close(p: &Paths) -> Result<String, String> {
    if !state(p).alive {
        return Err("ComfyUI 没在跑，没什么可关的。".into());
    }
    let mut done = Vec::new();
    let mut failed = Vec::new();
    for (path, body) in [
        ("/interrupt", json!({})),
        ("/queue", json!({"clear": true})),
        ("/free", json!({"unload_models": true, "empty_cache": true})),
    ] {
        match http_post(PORT, path, &body, 20_000) {
            Ok((code, _)) if (200..300).contains(&code) => done.push(path),
            Ok((code, body)) => failed.push(format!("{path} 回 {code}：{}", first_line(&body))),
            Err(e) => failed.push(format!("{path} 调不通：{e}")),
        }
    }
    let did = if done.is_empty() {
        "一个都没成功".to_string()
    } else {
        done.join("、")
    };
    let (pid, note) = pid_of(p);
    let Some(pid) = pid else {
        return Err(format!(
            "已做：{did}；但没有可安全结束的 ComfyUI 进程号，它可能不是通过本软件启动的。{note}"
        ));
    };
    signal_term(pid)?;
    for _ in 0..25 {
        if verify(pid, &p.home.join("ComfyUI")) != Verify::Yes {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    for _ in 0..30 {
        if !state(p).alive {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    if state(p).alive {
        return Err(format!(
            "ComfyUI 收到停止信号但仍在响应，请看 ComfyUI 日志。已做：{did}{}",
            if failed.is_empty() {
                String::new()
            } else {
                format!("；没成功：{}", failed.join("；"))
            }
        ));
    }
    let _ = std::fs::remove_file(p.home.join("comfy.pid"));
    let tail = log_tail(p, 200);
    Ok(format!(
        "ComfyUI 已关闭（已做：{did}；显存已清理）{}",
        if failed.is_empty() {
            String::new()
        } else {
            format!("；没成功：{}（日志末尾：{tail}）", failed.join("；"))
        }
    ))
}

/// 打开画图页面。没在跑就原话回绝，不偷偷替它启动。
pub fn open(p: &Paths) -> Result<String, String> {
    if !state(p).alive {
        return Err("ComfyUI 没在跑，先点「启动 ComfyUI」".into());
    }
    let r = open_url(URL);
    r.map(|_| format!("已交给浏览器打开 {URL}"))
}

#[cfg(target_os = "linux")]
fn open_url(url: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("起 xdg-open 失败：{e}"))
}

#[cfg(target_os = "macos")]
fn open_url(url: &str) -> Result<(), String> {
    Command::new("open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("起 open 失败：{e}"))
}

#[cfg(target_os = "windows")]
fn open_url(url: &str) -> Result<(), String> {
    Command::new("cmd")
        .args(["/c", "start", "", url])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("起 start 失败：{e}"))
}

#[cfg(target_os = "linux")]
fn signal_term(pid: u32) -> Result<(), String> {
    Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map_err(|e| format!("发 TERM 给 {pid} 失败：{e}"))
        .and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                Err(format!("kill -TERM {pid} 退出码 {:?}", s.code()))
            }
        })
}

#[cfg(not(target_os = "linux"))]
fn signal_term(_pid: u32) -> Result<(), String> {
    Err("这个平台的停止方式还没接（三平台待补）；ComfyUI 还在跑，显存没释放。".into())
}

/// `~/comfy.log` 末尾（旧版报错时给 160 字，这里可调）。
pub fn log_tail(p: &Paths, max_chars: usize) -> String {
    let raw = std::fs::read(p.home.join("comfy.log")).unwrap_or_default();
    let text = String::from_utf8_lossy(&raw);
    let chars: Vec<char> = text.chars().collect();
    let start = chars.len().saturating_sub(max_chars);
    let t: String = chars[start..].iter().collect();
    if t.trim().is_empty() {
        "无".into()
    } else {
        t.trim().replace('\n', "⏎")
    }
}

fn first_line(s: &str) -> String {
    let t = s.split('\n').next().unwrap_or("").trim();
    t.chars().take(120).collect()
}

/// 旧界面（llama-gui.py）写死的 ComfyUI 底模目录：任务、名字、相对 models 的路径、类型、说明。
/// 这里照搬同一张表，只列盘上真有的文件（与旧版 comfy_catalog_refresh 一致）。
pub const CATALOG: &[(&str, &str, &str, &str, &str)] = &[
    (
        "文生图",
        "Qwen-Image 2.1 Turbo",
        "diffusion_models/qwen_image_2.1-Turbo-Q6_K.gguf",
        "有审核",
        "当前默认；官方 Qwen3-VL-8B 编码器，本地无平台过滤器",
    ),
    (
        "图生图",
        "Qwen-Image 2.1 Turbo",
        "diffusion_models/qwen_image_2.1-Turbo-Q6_K.gguf",
        "有审核",
        "8 步 Turbo，适合保内容/文字/亚洲脸",
    ),
    (
        "文生图",
        "Qwen-Image 2512",
        "diffusion_models/qwen-image-2512-Q3_K_M.gguf",
        "有审核",
        "上一代 20B；本地 Q3，需配 2512 的编码器/VAE",
    ),
    (
        "图生图",
        "Qwen-Image 2512",
        "diffusion_models/qwen-image-2512-Q3_K_M.gguf",
        "有审核",
        "上一代 20B；比 2.1 慢，细节上限更高",
    ),
    (
        "文生图",
        "Flux.2 Klein 9B",
        "diffusion_models/flux-2-klein-base-9b-Q6_K.gguf",
        "无审核",
        "需加载 Flux-Klein-NSFW-v2 LoRA；风格偏西方",
    ),
    (
        "图生图",
        "Flux.2 Klein 9B",
        "diffusion_models/flux-2-klein-base-9b-Q6_K.gguf",
        "无审核",
        "需加载 Flux-Klein-NSFW-v2 LoRA；图生图工作流已跑通",
    ),
    (
        "文生图",
        "CyberRealisticPony V18",
        "checkpoints/CyberRealisticPony_V18.0_F16.safetensors",
        "无审核",
        "NSFW 写实 SDXL/Pony；配 3D LoRA 0.2–0.35",
    ),
    (
        "图生图",
        "CyberRealisticPony V18",
        "checkpoints/CyberRealisticPony_V18.0_F16.safetensors",
        "无审核",
        "NSFW 写实 SDXL/Pony；东亚脸需提示词拉",
    ),
    (
        "文生视频",
        "WAN 2.2 TI2V 5B Anime",
        "diffusion_models/wan2.2-ti2v-5b-anime-3.0Pro.safetensors",
        "无审核",
        "Wan 图/文生视频；safetensors 走 UNETLoader",
    ),
    (
        "图生视频",
        "WAN 2.2 TI2V 5B Anime",
        "diffusion_models/wan2.2-ti2v-5b-anime-3.0Pro.safetensors",
        "无审核",
        "Wan 图/文生视频；safetensors 走 UNETLoader",
    ),
    (
        "图生视频",
        "MiniMax H3 FL2VA",
        "diffusion_models/minimax_h3_fl2va_pruned-Q4_K.gguf",
        "无审核",
        "首尾帧/参考帧转视频，GGUF 走 HyperFlowLoader",
    ),
    (
        "图生视频",
        "MiniMax H3 Ref2VA 14B",
        "diffusion_models/minimax_h3_ref2va_hyperflow_flash_14b-Q4_K_M.gguf",
        "无审核",
        "参考图转视频，GGUF 走 HyperFlowLoader",
    ),
];
pub const TASK_ORDER: &[&str] = &["文生图", "图生图", "文生视频", "图生视频"];
pub const TYPE_ORDER: &[&str] = &["无审核", "有审核"];

#[derive(Debug, Clone, Serialize)]
pub struct CatalogRow {
    pub task: String,
    pub name: String,
    pub typ: String,
    pub note: String,
}

/// 扫描 `~/ComfyUI/models` 下盘上真有的底模，按旧界面同一顺序返回。
pub fn catalog(p: &Paths) -> Vec<CatalogRow> {
    let root = p.home.join("ComfyUI").join("models");
    let mut rows: Vec<CatalogRow> = CATALOG
        .iter()
        .filter(|(_, _, rel, _, _)| root.join(rel).is_file())
        .map(|(task, name, _, typ, note)| CatalogRow {
            task: task.to_string(),
            name: name.to_string(),
            typ: typ.to_string(),
            note: note.to_string(),
        })
        .collect();
    let ti = |s: &str| TASK_ORDER.iter().position(|x| *x == s).unwrap_or(99);
    let yi = |s: &str| TYPE_ORDER.iter().position(|x| *x == s).unwrap_or(99);
    rows.sort_by_key(|r| (ti(&r.task), yi(&r.typ), r.name.clone()));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(Paths);

    impl std::ops::Deref for Tmp {
        type Target = Paths;
        fn deref(&self) -> &Paths {
            &self.0
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0.home);
        }
    }

    fn tmp_paths(tag: &str) -> Tmp {
        let home = std::env::temp_dir().join(format!("sb-comfy-{tag}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&home);
        Tmp(Paths {
            config_dir: home.join("cfg"),
            data_dir: home.join("data"),
            cache_dir: home.join("cache"),
            download_dir: home.join("dl"),
            home: home.clone(),
        })
    }

    #[test]
    fn 没在跑就是死的_不报错也不猜() {
        // 端口 1 上没有服务：conn refused，比 8188 稳定（他机器上 ComfyUI 随时可能开）。
        let p = tmp_paths("dead");
        let s = state_port(1, &p);
        assert!(!s.alive);
        assert_eq!(s.running, 0);
        assert_eq!(s.vram_used_mib, 0);
        assert!(s.url.ends_with(":1"));
    }

    #[test]
    fn pid文件里不是数字要说清() {
        let p = tmp_paths("badpid");
        std::fs::write(p.home.join("comfy.pid"), "not-a-pid\n").unwrap();
        let (pid, note) = pid_of(&p);
        assert!(pid.is_none());
        assert!(note.contains("不是进程号"), "{note}");
    }

    #[test]
    fn pid文件里的号是别的进程就拒_绝不误杀() {
        let p = tmp_paths("otherpid");
        // 本测试进程自己一定是活的，但 cmdline 里没有 main.py。
        std::fs::write(
            p.home.join("comfy.pid"),
            format!("{}\n", std::process::id()),
        )
        .unwrap();
        let (pid, note) = pid_of(&p);
        assert!(pid.is_none());
        assert!(note.contains("已经不是 ComfyUI"), "{note}");
    }

    #[test]
    fn 已经退出的进程号要说明它不在了() {
        let p = tmp_paths("gonepid");
        std::fs::write(p.home.join("comfy.pid"), "999999\n").unwrap();
        let (pid, note) = pid_of(&p);
        assert!(pid.is_none());
        assert!(
            note.contains("已经不在跑了") || note.contains("已经不是 ComfyUI"),
            "{note}"
        );
    }

    #[test]
    fn 没有pid文件时安静返回不报错() {
        let p = tmp_paths("nopid");
        let (pid, note) = pid_of(&p);
        assert!(pid.is_none());
        assert!(note.is_empty(), "没有 pid 文件不该有怨言：{note}");
    }

    #[test]
    fn 日志尾巴只留最后几个字且折行不撑界面() {
        let p = tmp_paths("tail");
        std::fs::write(p.home.join("comfy.log"), "第一行\n第二行\n第三行").unwrap();
        let t = log_tail(&p, 5);
        assert!(t.ends_with("第三行"), "{t}");
        assert!(t.contains('⏎'), "{t}");
        assert_eq!(t.chars().count(), 5, "{t}");
        std::fs::write(p.home.join("comfy.log"), "").unwrap();
        assert_eq!(log_tail(&p, 50), "无");
    }
}
