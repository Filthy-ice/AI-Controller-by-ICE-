//! SillyTavern（第 4 页）：启停、把在跑的模型服务接成它的后端、开浏览器、看日志。
//! 口径逐条照旧版现文件核对：`llama-console.py:1296-1525`（ST_HOME／st_node／st_port／
//! st_http_ready／st_pid／st_state／st_start／st_stop／st_server_model／st_set_backend／st_open），
//! 界面按钮与提示 `llama-gui.py:565-711`。
//!
//! 三条硬口径：
//! - 认进程只翻 `/proc`：argv[0] 的 basename 以 `node` 开头、参数里有以 `server.js` 结尾的、
//!   且 cwd 的 realpath 就是 `~/SillyTavern`。不用 pgrep/pkill 匹配命令行（会匹配到自己）。
//! - 改后端必须先停 ST：服务端每次请求重读文件，但浏览器里开着的页面一有动作就把整份
//!   settings 写回来，会盖掉刚写的；并且两份文件都写（settings.json 与 Default 预设，
//!   预设绑定开着时切预设会拿它盖 settings）。
//! - 停 ST 只发 SIGTERM 等它自己收尾，不强杀——数据目录里都是用户的角色卡。

use crate::paths::Paths;
use crate::srv::{http_get, tcp_open};
use crate::store;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// 冷启动实测 3～6 秒，40 秒足够；超时就报日志路径让人自己看。
pub const BOOT_WAIT_SECS: u64 = 40;
pub const STOP_WAIT_SECS: u64 = 20;
pub const DEFAULT_PORT: u16 = 8000;
pub const LOG_TAIL_BYTES: usize = 8000;

#[derive(Serialize, Clone, Debug, Default)]
pub struct State {
    pub installed: bool,
    pub node: Option<String>,
    pub pid: Option<u32>,
    pub port: u16,
    pub url: String,
    pub ready: bool,
    pub main_api: String,
    pub source: String,
    pub model: String,
    pub backend_url: String,
    pub backend_port: Option<u16>,
    pub backend_alive: bool,
    pub backend_managed: bool,
    pub ctx: u64,
    pub max_tokens: u64,
    pub log: String,
}

pub fn home(p: &Paths) -> PathBuf {
    p.home.join("SillyTavern")
}

pub fn config_path(p: &Paths) -> PathBuf {
    home(p).join("config.yaml")
}

pub fn settings_path(p: &Paths) -> PathBuf {
    home(p).join("data/default-user/settings.json")
}

pub fn preset_path(p: &Paths) -> PathBuf {
    home(p).join("data/default-user/OpenAI Settings/Default.json")
}

pub fn worlds_dir(p: &Paths) -> PathBuf {
    home(p).join("data/default-user/worlds")
}

pub fn log_path(p: &Paths) -> PathBuf {
    p.home.join("llama-console-logs/sillytavern.log")
}

/// ST 用的 node：PATH 优先，再扫 nvm 目录取最新，最后退回发行版自带的 `/usr/bin/node`。
pub fn node_bin(p: &Paths) -> Option<PathBuf> {
    if let Some(n) = which("node") {
        return Some(n);
    }
    let nvm = p.home.join(".nvm/versions/node");
    let mut cands: Vec<PathBuf> = std::fs::read_dir(&nvm)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path().join("bin/node"))
                .filter(|c| c.is_file())
                .collect()
        })
        .unwrap_or_default();
    cands.sort();
    if let Some(c) = cands.pop() {
        return Some(c);
    }
    let sys = PathBuf::from("/usr/bin/node");
    sys.is_file().then_some(sys)
}

/// 端口从 `config.yaml` 读，界面上显示的才是它真在听的那个。
pub fn port_of(p: &Paths) -> u16 {
    let Ok(text) = std::fs::read_to_string(config_path(p)) else {
        return DEFAULT_PORT;
    };
    for line in text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("port:") else {
            continue;
        };
        let digits: String = rest
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits.is_empty() && digits.len() == rest.trim().len() {
            return digits.parse().unwrap_or(DEFAULT_PORT);
        }
    }
    DEFAULT_PORT
}

pub fn http_ready(port: u16) -> bool {
    matches!(http_get(port, "/", 2000), Ok((200, _)))
}

/// ST 的进程号；`None`＝没在跑。只认 `~/SillyTavern` 下跑的 `node server.js`。
#[cfg(target_os = "linux")]
pub fn pid(p: &Paths) -> Option<u32> {
    let want = std::fs::canonicalize(home(p)).ok()?;
    let rd = std::fs::read_dir("/proc").ok()?;
    for e in rd.flatten() {
        let Some(name) = e.file_name().to_str().map(|s| s.to_string()) else {
            continue;
        };
        let Ok(n) = name.parse::<u32>() else { continue };
        let Ok(raw) = std::fs::read(format!("/proc/{n}/cmdline")) else {
            continue;
        };
        let argv: Vec<String> = raw
            .split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        if argv.len() < 2 || !argv.iter().any(|a| a.ends_with("server.js")) {
            continue;
        }
        let base = Path::new(&argv[0])
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !base.starts_with("node") {
            continue;
        }
        let Ok(cwd) = std::fs::read_link(format!("/proc/{n}/cwd")) else {
            continue;
        };
        if cwd != want {
            continue;
        }
        return Some(n);
    }
    None
}

#[cfg(not(target_os = "linux"))]
pub fn pid(_p: &Paths) -> Option<u32> {
    None
}

/// 界面一行状态要的都在这里。`managed_ports`＝本软件 state 里记着的端口，用来区分
/// "这个后端是不是本软件起的"（不是也照用，只是界面上要说清）。
pub fn state(p: &Paths, managed_ports: &[u16]) -> State {
    let port = port_of(p);
    let pid = pid(p);
    let mut out = State {
        installed: home(p).is_dir(),
        node: node_bin(p).map(|b| b.display().to_string()),
        pid,
        port,
        url: format!("http://127.0.0.1:{port}"),
        ready: pid.is_some() && http_ready(port),
        log: log_path(p).display().to_string(),
        ..Default::default()
    };
    if let Ok(raw) = std::fs::read(settings_path(p)) {
        if let Ok(d) = serde_json::from_slice::<Value>(&raw) {
            out.main_api = d
                .get("main_api")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if let Some(o) = d.get("oai_settings").and_then(Value::as_object) {
                out.source = o
                    .get("chat_completion_source")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                out.model = o
                    .get("custom_model")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                out.backend_url = o
                    .get("custom_url")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                out.ctx = o
                    .get("openai_max_context")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                out.max_tokens = o
                    .get("openai_max_tokens")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
            }
        }
    }
    out.backend_port = port_in_url(&out.backend_url);
    // 探的是"那个端口有没有人听"，不是"是不是本软件起的服务"：后端也可能是 KoboldCpp。
    out.backend_alive = out.backend_port.map(tcp_open).unwrap_or(false);
    out.backend_managed = out
        .backend_port
        .map(|bp| managed_ports.contains(&bp))
        .unwrap_or(false);
    out
}

/// `http://127.0.0.1:8083/v1` 里的 8083。只认回环地址，别的写法当没说。
pub fn port_in_url(url: &str) -> Option<u16> {
    let i = url.find("127.0.0.1:")?;
    let rest = &url[i + "127.0.0.1:".len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub fn start(p: &Paths) -> Result<String, String> {
    start_wait(p, BOOT_WAIT_SECS)
}

pub fn start_wait(p: &Paths, wait_secs: u64) -> Result<String, String> {
    if let Some(pid) = pid(p) {
        return Ok(format!("本来就在跑（pid {pid}）"));
    }
    let node = node_bin(p).ok_or_else(|| "找不到 node，先装 Node.js".to_string())?;
    let home = home(p);
    if !home.join("server.js").is_file() {
        return Err(format!(
            "{} 里没有 server.js，SillyTavern 是不是没装在这",
            home.display()
        ));
    }
    let log = log_path(p);
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let port = port_of(p);
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map_err(|e| format!("开日志 {} 失败：{e}", log.display()))?;
    use std::io::Write;
    let _ = writeln!(
        f,
        "\n===== {} 启动 SillyTavern（:{port}）=====",
        now_human()
    );
    let err_log = f.try_clone().map_err(|e| format!("复日志句柄失败：{e}"))?;
    let mut cmd = Command::new(&node);
    cmd.arg("server.js")
        .current_dir(&home)
        .stdin(Stdio::null())
        .stdout(Stdio::from(f))
        .stderr(Stdio::from(err_log));
    // 脱离界面：关了本软件它照跑。
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("起 {} server.js 失败：{e}", node.display()))?;
    for _ in 0..wait_secs * 2 {
        if http_ready(port) {
            return Ok(format!(
                "起来了：http://127.0.0.1:{port}（pid {}）",
                child.id()
            ));
        }
        if let Ok(Some(st)) = child.try_wait() {
            return Err(format!(
                "进程自己退了（码 {:?}），日志：{}",
                st.code(),
                log.display()
            ));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!(
        "{wait_secs} 秒还没听 {port} 端口，日志：{}",
        log.display()
    ))
}

pub fn stop(p: &Paths) -> Result<String, String> {
    stop_wait(p, STOP_WAIT_SECS)
}

pub fn stop_wait(p: &Paths, timeout_s: u64) -> Result<String, String> {
    let Some(pid) = pid(p) else {
        return Ok("本来就没在跑".into());
    };
    signal_term(pid)?;
    for _ in 0..timeout_s * 4 {
        if !pid_alive(pid) {
            return Ok(format!("已停止（pid {pid}）"));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!("{timeout_s} 秒还没退，pid {pid} 仍活着"))
}

/// 服务自报的模型名（由启动时的 --alias 决定），ST 的模型下拉框列的就是它。
/// 问 `/v1/models`，别拿文件名猜——猜错了 ST 发请求时带的 model 字段就对不上。
pub fn server_model(port: u16) -> String {
    let Ok((200, body)) = http_get(port, "/v1/models", 3000) else {
        return String::new();
    };
    let Ok(v) = serde_json::from_str::<Value>(&body) else {
        return String::new();
    };
    v.get("data")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|d| d.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// 单次输出上限跟 ctx 走：4095 的默认值写一章必然半句截断。
/// 实测 2.4 token/汉字，16384 ≈ 6800 汉字够一章；再往上单次生成十几分钟，人和客户端都等不住。
pub fn max_tokens_for(ctx: u64) -> u64 {
    (ctx / 4).clamp(2048, 16384)
}

pub fn set_backend(p: &Paths, model_id: &str, port: u16, ctx: u64) -> Result<String, String> {
    set_backend_opt(p, model_id, port, ctx, true)
}

/// 顺序是"停 ST → 改两份 json → 起 ST"，理由见文件头。`restart=false` 只给测试用。
pub fn set_backend_opt(
    p: &Paths,
    model_id: &str,
    port: u16,
    ctx: u64,
    restart: bool,
) -> Result<String, String> {
    let ctx = ctx.max(512);
    let asked = model_id.trim().to_string();
    let model_id = {
        let m = server_model(port);
        if m.is_empty() { asked } else { m }
    };
    let max_tokens = max_tokens_for(ctx);
    let settings = settings_path(p);
    let preset = preset_path(p);
    for f in [&settings, &preset] {
        if !f.is_file() {
            return Err(format!("缺文件：{}", f.display()));
        }
    }
    let was = pid(p);
    if was.is_some() {
        stop(p).map_err(|e| format!("ST 停不下来，配置没动：{e}"))?;
    }
    let mut d = read_obj(&settings)?;
    d.insert("main_api".into(), json!("openai")); // custom 是 OpenAI API 下的一种源
    let mut o = match d.remove("oai_settings") {
        Some(Value::Object(o)) => o,
        Some(_) => return Err("写配置失败：settings.json 里的 oai_settings 不是对象".into()),
        None => Map::new(),
    };
    apply_patch(&mut o, &model_id, port, ctx, max_tokens);
    d.insert("oai_settings".into(), Value::Object(o));
    store::write_json(&settings, &Value::Object(d))?;
    let mut pre = read_obj(&preset)?;
    apply_patch(&mut pre, &model_id, port, ctx, max_tokens);
    store::write_json(&preset, &Value::Object(pre))?;
    let back = read_obj(&settings)?;
    let got = back.get("oai_settings").and_then(Value::as_object);
    let ok_model = got
        .and_then(|o| o.get("custom_model"))
        .and_then(Value::as_str)
        == Some(model_id.as_str());
    let ok_ctx = got
        .and_then(|o| o.get("openai_max_context"))
        .and_then(Value::as_u64)
        == Some(ctx);
    if !ok_model || !ok_ctx {
        return Err("写完回读对不上，可能被别的页面盖掉了".into());
    }
    if restart || was.is_some() {
        start(p).map_err(|e| format!("配置写好了，但 ST 没起来：{e}"))?;
    }
    // custom 源是免密钥的（服务端跳过 key 检查），不用往 secrets.json 里塞东西。
    Ok(format!(
        "ST 后端 → :{port} 的 {model_id}，ctx {ctx}、单次上限 {max_tokens} token{}",
        if restart || was.is_some() {
            ""
        } else {
            "（ST 没在跑，下次启动生效）"
        }
    ))
}

fn apply_patch(o: &mut Map<String, Value>, model_id: &str, port: u16, ctx: u64, max_tokens: u64) {
    o.insert("chat_completion_source".into(), json!("custom"));
    o.insert(
        "custom_url".into(),
        json!(format!("http://127.0.0.1:{port}/v1")),
    );
    o.insert("custom_model".into(), json!(model_id));
    o.insert("openai_max_context".into(), json!(ctx));
    o.insert("openai_max_tokens".into(), json!(max_tokens));
    o.insert("max_context_unlocked".into(), json!(true));
}

fn read_obj(p: &Path) -> Result<Map<String, Value>, String> {
    let raw = std::fs::read(p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
    match serde_json::from_slice::<Value>(&raw) {
        Ok(Value::Object(m)) => Ok(m),
        Ok(_) => Err(format!("写配置失败：{} 不是 JSON 对象", p.display())),
        Err(e) => Err(format!("写配置失败：{} 解析不了：{e}", p.display())),
    }
}

/// 开浏览器进 ST。没起就先起，否则 xdg-open 只会给一个连不上的页面。
pub fn open(p: &Paths) -> Result<String, String> {
    if pid(p).is_none() {
        start(p)?;
    }
    let url = format!("http://127.0.0.1:{}", port_of(p));
    open_url(&url)?;
    Ok(url)
}

/// ST 自己的启动/报错输出，界面日志那块显示最后 8000 字节。
pub fn log_tail(p: &Paths, max_bytes: usize) -> String {
    let path = log_path(p);
    let Ok(mut f) = std::fs::File::open(&path) else {
        return format!("读不到 {}（可能是还没起过）", path.display());
    };
    let Ok(size) = f.metadata().map(|m| m.len()) else {
        return format!("读不到 {}", path.display());
    };
    use std::io::Seek;
    let from = size.saturating_sub(max_bytes as u64);
    if from > 0 && f.seek(std::io::SeekFrom::Start(from)).is_err() {
        return format!("读 {} 失败", path.display());
    }
    let mut buf = Vec::new();
    let _ = f.read_to_end(&mut buf);
    // 从字节中间切开会把一个汉字劈成两半，退到字符边界再解码。
    let mut start = 0;
    while start < buf.len() && (buf[start] & 0xC0) == 0x80 {
        start += 1;
    }
    String::from_utf8_lossy(&buf[start..]).into_owned()
}

fn is_exec(p: &Path) -> bool {
    let Ok(m) = p.metadata() else { return false };
    if !m.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        m.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for d in std::env::split_paths(&path) {
        if d.as_os_str().is_empty() {
            continue;
        }
        let cand = d.join(name);
        if is_exec(&cand) {
            return Some(cand);
        }
        #[cfg(windows)]
        {
            let exe = d.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn pid_alive(pid: u32) -> bool {
    crate::srv::pid_alive(pid)
}

#[cfg(not(target_os = "linux"))]
fn pid_alive(_pid: u32) -> bool {
    false
}

#[cfg(target_os = "linux")]
fn signal_term(pid: u32) -> Result<(), String> {
    Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map_err(|e| format!("发停止信号失败：{e}"))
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
    Err("这个平台的停止方式还没接（三平台待补）；SillyTavern 还在跑。".into())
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

fn now_human() -> String {
    // 只给日志分隔行用，不追求时区精确：本地时间由系统 `date` 给。
    Command::new("date")
        .arg("+%F %T")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "?".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fake_home() -> (Tmp, Paths) {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "sb-st-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = Paths {
            config_dir: dir.join("config"),
            data_dir: dir.join("data"),
            cache_dir: dir.join("cache"),
            download_dir: dir.join("Downloads"),
            home: dir.clone(),
        };
        (Tmp(dir), p)
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn 端口从config里读_读不到就8000() {
        let (_t, p) = fake_home();
        assert_eq!(port_of(&p), DEFAULT_PORT, "没 config.yaml 时照旧 8000");
        write(
            &config_path(&p),
            "listen: false\n  port: 8123\nport: 8001\n",
        );
        assert_eq!(port_of(&p), 8123, "缩进照旧版正则放行，取第一条");
        write(&config_path(&p), "port: 8123\n");
        assert_eq!(port_of(&p), 8123);
        write(&config_path(&p), "port: abc\n");
        assert_eq!(port_of(&p), DEFAULT_PORT);
    }

    #[test]
    fn settings里的后端会被读出来() {
        let (_t, p) = fake_home();
        write(
            &settings_path(&p),
            r#"{"main_api":"openai","oai_settings":{"chat_completion_source":"custom",
               "custom_url":"http://127.0.0.1:8083/v1","custom_model":"m1",
               "openai_max_context":32768,"openai_max_tokens":8192}}"#,
        );
        let st = state(&p, &[8083]);
        assert_eq!(st.main_api, "openai");
        assert_eq!(st.source, "custom");
        assert_eq!(st.model, "m1");
        assert_eq!(st.ctx, 32768);
        assert_eq!(st.max_tokens, 8192);
        assert_eq!(st.backend_port, Some(8083));
        assert!(st.backend_managed, "8083 在本软件 state 里 → 算自己起的");
        assert_eq!(st.port, 8000);
        assert_eq!(st.url, "http://127.0.0.1:8000");
        assert!(st.installed, "旧版只看 ~/SillyTavern 这个目录在不在");
        assert_eq!(state(&p, &[]).backend_managed, false, "state 里没有就不算");
    }

    #[test]
    fn 没装就说没装() {
        let (_t, p) = fake_home();
        let st = state(&p, &[]);
        assert!(!st.installed);
        assert_eq!(st.pid, None);
        assert!(!st.ready, "没进程不算就绪");
        assert_eq!(st.model, "");
        assert!(st.log.ends_with("llama-console-logs/sillytavern.log"));
        assert_eq!(pid(&p), None);
    }

    #[test]
    fn 认得出自己起在_sillytavern_目录里的_node_server_js() {
        let (_t, p) = fake_home();
        let home = home(&p);
        std::fs::create_dir_all(&home).unwrap();
        write(&home.join("server.js"), "// fake\n");
        // 进程的 argv[0] 得真的叫 node（脚本的 shebang 会把 argv[0] 换成 /bin/sh，
        // 那样旧版的口径也认不出来），所以用 exec -a 摆一个。
        let mut child = Command::new("bash")
            .args(["-c", "exec -a node sh -c 'sleep 30' server.js"])
            .current_dir(&home)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let want = child.id();
        let mut got = None;
        for _ in 0..40 {
            got = pid(&p);
            if got.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = Command::new("kill")
            .args(["-TERM", &want.to_string()])
            .status();
        let _ = child.wait();
        assert_eq!(got, Some(want), "/proc 里按 cwd＋server.js 认出它");
        assert_eq!(pid(&p), None, "退了就不算了");
    }

    #[test]
    fn 接后端会先查缺文件() {
        let (_t, p) = fake_home();
        let e = set_backend_opt(&p, "fallback", 1, 16384, false).unwrap_err();
        assert!(
            e.contains("缺文件") && e.ends_with("settings.json"),
            "原话要说清缺哪份：{e}"
        );
    }

    #[test]
    fn 接后端只改两处_其它键原样留() {
        let (_t, p) = fake_home();
        write(
            &settings_path(&p),
            r#"{"main_api":"koboldhorde","theme":"dark",
               "oai_settings":{"chat_completion_source":"openai","custom_model":"old",
                               "custom_url":"http://127.0.0.1:9999/v1","preset_settings_openai":"x",
                               "openai_max_context":4095,"openai_max_tokens":4095}}"#,
        );
        write(
            &preset_path(&p),
            r#"{"chat_completion_source":"openai","temp":0.9,"custom_model":"old"}"#,
        );
        // 端口 1 上没人：server_model 问不到就给兜底名，跟旧版 st_set_backend(model_id) 一样
        let msg = set_backend_opt(&p, "fallback-name", 1, 16384, false).unwrap();
        assert!(
            msg.contains("ctx 16384") && msg.contains("单次上限 4096 token"),
            "{msg}"
        );
        assert!(
            msg.ends_with("（ST 没在跑，下次启动生效）"),
            "没重启也没在跑就要说清：{msg}"
        );
        let s: Value = serde_json::from_slice(&std::fs::read(settings_path(&p)).unwrap()).unwrap();
        assert_eq!(s["main_api"], "openai");
        assert_eq!(s["theme"], "dark", "别的顶层键不许动");
        assert_eq!(s["oai_settings"]["chat_completion_source"], "custom");
        assert_eq!(s["oai_settings"]["custom_url"], "http://127.0.0.1:1/v1");
        assert_eq!(s["oai_settings"]["custom_model"], "fallback-name");
        assert_eq!(s["oai_settings"]["openai_max_context"], 16384);
        assert_eq!(s["oai_settings"]["openai_max_tokens"], 4096);
        assert_eq!(s["oai_settings"]["max_context_unlocked"], true);
        assert_eq!(
            s["oai_settings"]["preset_settings_openai"], "x",
            "预设名等别的键不许动"
        );
        let pre: Value = serde_json::from_slice(&std::fs::read(preset_path(&p)).unwrap()).unwrap();
        assert_eq!(pre["custom_model"], "fallback-name", "预设那份也要写");
        assert_eq!(pre["temp"], 0.9, "预设里别的键不许动");
        // 键顺序也得保住：整份重排会让人觉得"是不是被别的程序动过"。
        let raw = std::fs::read_to_string(settings_path(&p)).unwrap();
        let (theme, main_api) = (
            raw.find("\"theme\"").unwrap(),
            raw.find("\"main_api\"").unwrap(),
        );
        assert!(
            main_api < theme,
            "原来 main_api 在前，写完还得在前（键顺序不许整份重排）"
        );
    }

    #[test]
    fn 单次上限按ctx四分之一钳在2048到16384() {
        assert_eq!(max_tokens_for(16384), 4096);
        assert_eq!(max_tokens_for(65536), 16384);
        assert_eq!(max_tokens_for(6000), 2048, "1500 抬到 2048");
        assert_eq!(max_tokens_for(8192), 2048);
        assert_eq!(max_tokens_for(512), 2048);
    }

    #[test]
    fn 缺server_js就原话拒() {
        let (_t, p) = fake_home();
        let home = home(&p);
        std::fs::create_dir_all(&home).unwrap();
        let e = start_wait(&p, 1).unwrap_err();
        assert!(e.contains("里没有 server.js"), "{e}");
        assert!(e.contains("SillyTavern 是不是没装在这"), "原话要带上：{e}");
    }

    #[test]
    fn 日志尾部按字节截断不切半个字() {
        let (_t, p) = fake_home();
        let mut s = String::from("头");
        s.push_str(&"a".repeat(9000));
        s.push_str("尾");
        write(&log_path(&p), &s);
        let t = log_tail(&p, 8000);
        assert_eq!(t.len(), 8000, "按字节取满 8000");
        assert!(t.ends_with('尾'));
        assert!(!t.starts_with('\u{fffd}'), "不能从汉字中间切");
        let none = log_tail(&fake_home().1, 100);
        assert!(none.contains("读不到"), "{none}");
    }
}
