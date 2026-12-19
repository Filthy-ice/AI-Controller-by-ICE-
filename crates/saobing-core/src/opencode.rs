//! opencode 页的判据与动作。口径照旧版现文件核对：
//! 常量 `llama-console.py:922-929`、`opencode_version` :932、`opencode_state` :951、
//! `opencode_set` :987、`opencode_terminal` :1034、serve 起停 :1057-1174、
//! 清理 :1177-1287；界面四按钮 `llama-gui.py:491-562`。
//!
//! 三条硬口径：
//! - 配置 `opencode.jsonc` 官方允许写 `//` 注释，本软件只认纯 JSON；解析不了就**拒写**，
//!   把"去注释或先备份再删"的原话带回去，绝不整段抹掉人家的注释。
//! - 接后端只动 `provider.local` 和 `model` 两处，其它键原样保留，原子替换。
//! - 停 serve 只按 `/proc` 里 argv 含 `serve` 的 opencode 取到的**数字 PID** 发 SIGTERM，
//!   不用 pgrep/pkill 匹配命令行。

use crate::paths::Paths;
use crate::srv::{http_get, tcp_open};
use serde::Serialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const PORT: u16 = 4097;
pub const PROVIDER: &str = "local";
/// 实测 1.19.4：一轮最简对话 input＝7398 token，ctx 下限照旧 16384。
pub const MIN_CTX: u64 = 16384;
const BOOT_WAIT_SECS: u64 = 25;
const URL: &str = "http://127.0.0.1:4097";

#[derive(Serialize, Clone, Debug, Default)]
pub struct WebState {
    pub pid: Option<u32>,
    pub port: u16,
    pub url: String,
    pub ready: bool,
    pub health_version: String,
    /// 网页里已有的会话数；没起/问不到是 None（旧版给 -1）。
    pub sessions: Option<usize>,
    pub log: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct State {
    pub installed: bool,
    pub bin: String,
    pub version: String,
    pub config: bool,
    /// false = 文件在但解析不了（jsonc 带注释），这时接后端会拒绝硬写。
    pub readable: bool,
    pub model: Option<String>,
    pub base_url: Option<String>,
    pub port: Option<u16>,
    pub ctx: Option<u64>,
    pub data: bool,
    pub web: WebState,
}

pub fn config_path(p: &Paths) -> PathBuf {
    p.home.join(".config/opencode/opencode.jsonc")
}

pub fn data_dir(p: &Paths) -> PathBuf {
    p.home.join(".local/share/opencode")
}

pub fn web_log(p: &Paths) -> PathBuf {
    p.home.join("llama-console-logs/opencode-web.log")
}

pub fn trash_dir(p: &Paths) -> PathBuf {
    p.home.join("opencode回收站")
}

pub fn debug_log(p: &Paths) -> PathBuf {
    data_dir(p).join("log/opencode.log")
}

/// 桌面图标起进程时 PATH 里没有 nvm，所以 PATH 之后还要翻 nvm。
pub fn discover(p: &Paths) -> Option<PathBuf> {
    if let Ok(v) = std::env::var("OPENCODE_BIN") {
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }
    if let Some(w) = which("opencode") {
        return Some(w);
    }
    let root = p.home.join(".nvm/versions/node");
    let mut hits: Vec<PathBuf> = match std::fs::read_dir(&root) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path().join("bin/opencode"))
            .filter(|c| is_exec(c))
            .collect(),
        Err(_) => Vec::new(),
    };
    hits.sort();
    hits.pop()
}

/// `opencode --version` 冷跑 0.3～0.4 秒，界面每秒刷一次太浪费，缓存 60 秒。
static VER_CACHE: Mutex<Option<(String, Instant, String)>> = Mutex::new(None);

pub fn version_of(bin: &Path) -> String {
    let key = bin.display().to_string();
    {
        let g = VER_CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((k, t, v)) = g.as_ref() {
            if *k == key && t.elapsed() < Duration::from_secs(60) {
                return v.clone();
            }
        }
    }
    let mut ver = String::new();
    if is_exec(bin) {
        let (rc, out) = run_with_timeout(bin, &["--version"], Duration::from_secs(30));
        if rc == 0 {
            ver = out.trim().lines().next().unwrap_or("").trim().to_string();
        }
    }
    let mut g = VER_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    *g = Some((key, Instant::now(), ver.clone()));
    ver
}

/// 翻 /proc 找 argv 里带 serve 的 opencode。不用 pgrep/pkill 匹配命令行：
/// 那会把我自己敲的这条命令一起匹配上（踩过）。
#[cfg(target_os = "linux")]
pub fn web_pid() -> Option<u32> {
    let rd = std::fs::read_dir("/proc").ok()?;
    for e in rd.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let Ok(raw) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        let argv: Vec<String> = raw
            .split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        if argv.len() < 2 {
            continue;
        }
        let base = Path::new(&argv[0])
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if base != "opencode" && base != "opencode.exe" {
            continue;
        }
        if argv[1..].iter().any(|a| a == "serve") {
            return Some(pid);
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
pub fn web_pid() -> Option<u32> {
    None
}

/// `/global/health` 返回 {"healthy":true,"version":"1.19.4"}，比跑一次 --version 快。
pub fn health(port: u16) -> (bool, String) {
    match http_get(port, "/global/health", 2000) {
        Ok((200, body)) => match serde_json::from_str::<Value>(&body) {
            Ok(v) => (
                v["healthy"].as_bool().unwrap_or(false),
                v["version"].as_str().unwrap_or("").to_string(),
            ),
            Err(_) => (false, String::new()),
        },
        _ => (false, String::new()),
    }
}

/// GET /api/session → {"data": [...]}；问不到返回 None。
pub fn web_sessions(port: u16) -> Option<usize> {
    let (_, body) = http_get(port, "/api/session", 3000).ok()?;
    let v: Value = serde_json::from_str(&body).ok()?;
    let rows = v
        .get("data")
        .and_then(|d| d.as_array())
        .or_else(|| v.as_array());
    Some(rows.map(|a| a.len()).unwrap_or(0))
}

pub fn state(p: &Paths) -> State {
    state_with(p, discover(p).as_deref())
}

pub fn state_with(p: &Paths, bin: Option<&Path>) -> State {
    let pid = web_pid();
    let (ready, health_version) = if pid.is_some() {
        health(PORT)
    } else {
        (false, String::new())
    };
    let sessions = if ready { web_sessions(PORT) } else { None };
    let mut out = State {
        installed: bin.map(is_exec).unwrap_or(false),
        bin: bin.map(|b| b.display().to_string()).unwrap_or_default(),
        version: if health_version.is_empty() {
            bin.map(version_of).unwrap_or_default()
        } else {
            health_version.clone()
        },
        config: false,
        readable: true,
        model: None,
        base_url: None,
        port: None,
        ctx: None,
        data: data_dir(p).is_dir(),
        web: WebState {
            pid,
            port: PORT,
            url: URL.to_string(),
            ready,
            health_version,
            sessions,
            log: web_log(p).display().to_string(),
        },
    };
    let cfg_path = config_path(p);
    if !cfg_path.is_file() {
        return out;
    }
    out.config = true;
    let text = match std::fs::read_to_string(&cfg_path) {
        Ok(t) => t,
        Err(_) => {
            out.readable = false;
            return out;
        }
    };
    let d: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => {
            out.readable = false;
            return out;
        }
    };
    let prov = &d["provider"][PROVIDER];
    out.base_url = prov["options"]["baseURL"].as_str().map(|s| s.to_string());
    let m = d["model"].as_str().unwrap_or("");
    out.model = if m.is_empty() {
        None
    } else if let Some((_, tail)) = m.split_once('/') {
        Some(tail.to_string())
    } else {
        Some(m.to_string())
    };
    if let Some(model) = &out.model {
        out.ctx = prov["models"][model.as_str()]["limit"]["context"].as_u64();
    }
    out.port = out.base_url.as_deref().and_then(|u| {
        let (_, rest) = u.rsplit_once(':')?;
        rest.split('/').next()?.parse::<u16>().ok()
    });
    out
}

/// 起 opencode serve——它就是它自己那个网页界面的后端。日志追加进
/// `~/llama-console-logs/opencode-web.log`；独立进程组，关了本软件它照跑。
pub fn web_start(p: &Paths) -> Result<String, String> {
    web_start_at(p, discover(p).as_deref())
}

pub fn web_start_at(p: &Paths, bin: Option<&Path>) -> Result<String, String> {
    if let Some(pid) = web_pid() {
        return Ok(format!("本来就在跑（pid {pid}）{URL}"));
    }
    let Some(bin) = bin.filter(|b| is_exec(b)) else {
        return Err("没找到 opencode 命令。装它：npm install -g opencode-ai".into());
    };
    if tcp_open(PORT) {
        return Err(format!(
            "{PORT} 端口被别的东西占着，而且不是本软件起的 opencode serve。把那个服务停掉再来。"
        ));
    }
    let log_path = web_log(p);
    if let Some(dir) = log_path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("打开 {} 失败：{e}", log_path.display()))?;
    use std::io::Write;
    let _ = writeln!(
        log,
        "\n===== {} 启动 opencode serve（:{PORT}）=====",
        crate::logs::now_human()
    );
    let _ = log.flush();
    drop(log);
    let mut cmd = Command::new(bin);
    cmd.args([
        "serve",
        "--port",
        &PORT.to_string(),
        "--hostname",
        "127.0.0.1",
    ])
    .current_dir(&p.home)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("起 {} serve 失败：{e}", bin.display()))?;
    if let Some(out) = child.stdout.take() {
        crate::logs::spawn_pump(out, log_path.clone());
    }
    if let Some(err) = child.stderr.take() {
        crate::logs::spawn_pump(err, log_path.clone());
    }
    for _ in 0..BOOT_WAIT_SECS * 2 {
        let (alive, ver) = health(PORT);
        if alive {
            return Ok(format!(
                "起来了：{URL}（pid {}，版本 {}）",
                child.id(),
                if ver.is_empty() { "?" } else { &ver }
            ));
        }
        match child.try_wait() {
            Ok(Some(st)) => {
                return Err(format!(
                    "进程自己退了（码 {}），日志：{}",
                    st.code()
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "被信号结束".into()),
                    log_path.display()
                ));
            }
            Ok(None) => {}
            Err(e) => return Err(format!("等 opencode serve 时出错：{e}")),
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!(
        "{BOOT_WAIT_SECS} 秒还没听 {PORT} 端口，日志：{}",
        log_path.display()
    ))
}

/// SIGTERM 让它自己收尾，不强杀（会话库在 `~/.local/share/opencode` 里）。
pub fn web_stop() -> Result<String, String> {
    let Some(pid) = web_pid() else {
        return Ok("本来就没在跑".into());
    };
    signal_term(pid)?;
    for _ in 0..60 {
        if !pid_alive(pid) {
            return Ok(format!("已停止（pid {pid}）"));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!("15 秒还没退，pid {pid} 仍活着"))
}

/// 开浏览器进它的网页界面。没起就先起，否则只会开一个连不上的页面。
pub fn web_open(p: &Paths) -> Result<String, String> {
    if web_pid().is_none() {
        web_start(p)?;
    } else {
        let (alive, _) = health(PORT);
        if !alive {
            let pid = web_pid().unwrap_or(0);
            return Err(format!(
                "opencode serve 在跑（pid {pid}）但 :{PORT} 没应答。多半是它不是本软件起的、端口不一样，看日志 {}",
                web_log(p).display()
            ));
        }
    }
    open_url(URL)?;
    Ok(URL.to_string())
}

/// serve 日志末尾（界面先在页内显示，第 7 页日志还没移植）。
pub fn log_tail(p: &Paths, max_bytes: usize) -> String {
    let raw = std::fs::read(web_log(p)).unwrap_or_default();
    if raw.is_empty() {
        return "无".into();
    }
    let mut start = raw.len().saturating_sub(max_bytes);
    while start < raw.len() && (raw[start] & 0xC0) == 0x80 {
        start += 1;
    }
    let t = String::from_utf8_lossy(&raw[start..]);
    if t.trim().is_empty() {
        "无".into()
    } else {
        t.into_owned()
    }
}

/// 会话列表（id／标题／更新时间／目录）；取不到时返回原因。
pub fn sessions(p: &Paths) -> Result<Vec<Value>, String> {
    sessions_at(discover(p).as_deref())
}

pub fn sessions_at(bin: Option<&Path>) -> Result<Vec<Value>, String> {
    let Some(bin) = bin.filter(|b| is_exec(b)) else {
        return Err("没找到 opencode 命令，装它：npm install -g opencode-ai".into());
    };
    let (rc, out) = run_with_timeout(
        bin,
        &["session", "list", "--format", "json"],
        Duration::from_secs(90),
    );
    if rc != 0 {
        return Err(format!(
            "opencode session list 返回 {rc}：{}",
            tail_chars(&out, 200)
        ));
    }
    let raw = out.trim();
    // 1.19.4 且没有会话时是 rc=0 + 空输出；旧版会把它当"不是 JSON 数组"报错。
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let Some(idx) = raw.find('[') else {
        return Err(format!(
            "opencode 输出的不是 JSON 数组：{}",
            tail_chars(raw, 160)
        ));
    };
    let mut de = serde_json::Deserializer::from_str(&raw[idx..]).into_iter::<Value>();
    match de.next() {
        Some(Ok(Value::Array(a))) => Ok(a),
        Some(Ok(_)) => Err(format!(
            "opencode 输出的不是 JSON 数组：{}",
            tail_chars(raw, 160)
        )),
        Some(Err(e)) => Err(format!("opencode 输出的不是 JSON 数组：{e}")),
        None => Err("opencode 什么都没输出".into()),
    }
}

/// 先备份（整份库快照＋逐条 export 成 json），再用它自己的 CLI 一条条删。
pub fn sessions_clear(p: &Paths) -> Result<String, String> {
    sessions_clear_at(p, discover(p).as_deref())
}

pub fn sessions_clear_at(p: &Paths, bin: Option<&Path>) -> Result<String, String> {
    let rows = sessions_at(bin)?;
    let bin = bin
        .filter(|b| is_exec(b))
        .ok_or("没找到 opencode 命令，装它：npm install -g opencode-ai")?;
    if rows.is_empty() {
        return Ok("本来就没有会话，没动任何东西".into());
    }
    let d = trash_dir(p).join(format!("清会话.{}", stamp()));
    std::fs::create_dir_all(&d).map_err(|e| format!("建 {} 失败：{e}", d.display()))?;
    for suffix in ["", "-wal", "-shm"] {
        let src = data_dir(p).join(format!("opencode.db{suffix}"));
        if src.is_file() {
            // 快照拿不到不挡删除，逐条 export 那份还在。
            let _ = std::fs::copy(&src, d.join(format!("opencode.db{suffix}")));
        }
    }
    let mut exported = 0usize;
    let mut failed = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let sid = r["id"].as_str().unwrap_or("");
        if sid.is_empty() {
            continue;
        }
        let (rc, out) = run_with_timeout(bin, &["export", sid], Duration::from_secs(180));
        if rc == 0 && !out.trim().is_empty() {
            let body = first_json_value(&out)
                .and_then(|v| {
                    serde_json::to_string_pretty(&v)
                        .ok()
                        .map(|s| format!("{s}\n"))
                })
                .unwrap_or_else(|| out.clone());
            let title: String = r["title"]
                .as_str()
                .unwrap_or(sid)
                .chars()
                .take(40)
                .collect();
            let safe = sanitize(&title);
            let name = if safe.is_empty() {
                sid.to_string()
            } else {
                safe
            };
            let _ = std::fs::write(d.join(format!("{:02}·{name}.json", i + 1)), body);
            exported += 1;
        }
    }
    let mut done = 0usize;
    for r in &rows {
        let sid = r["id"].as_str().unwrap_or("");
        if sid.is_empty() {
            continue;
        }
        let (rc, out) =
            run_with_timeout(bin, &["session", "delete", sid], Duration::from_secs(120));
        if rc == 0 {
            done += 1;
        } else {
            let short: String = sid.chars().take(18).collect();
            failed.push(format!("{short}（{}）", tail_chars(out.trim(), 70)));
        }
    }
    let left = sessions_at(Some(bin)).ok();
    let mut msg = format!(
        "删掉 {done} 条会话{}；{exported} 条已导出留底，连整份库的快照一起在 {}",
        match left.as_ref() {
            Some(l) => format!("，还剩 {} 条", l.len()),
            None => String::new(),
        },
        d.display()
    );
    if !failed.is_empty() {
        let shown: Vec<String> = failed.iter().take(3).cloned().collect();
        msg.push_str(&format!(
            "\n⚠ 这 {} 条没删掉：{}",
            failed.len(),
            shown.join("；")
        ));
    }
    if failed.is_empty() { Ok(msg) } else { Err(msg) }
}

/// 清空它的运行日志（先拷一份再截断）。serve 正在写也安全：截断不打断追加写。
pub fn log_clear(p: &Paths) -> Result<String, String> {
    let file = debug_log(p);
    let size = match std::fs::metadata(&file) {
        Ok(m) => m.len(),
        Err(_) => return Ok("还没有日志文件".into()),
    };
    if size == 0 {
        return Ok("日志本来就是空的".into());
    }
    let d = trash_dir(p).join(format!("清日志.{}", stamp()));
    std::fs::create_dir_all(&d).map_err(|e| format!("建 {} 失败：{e}", d.display()))?;
    std::fs::copy(&file, d.join("opencode.log")).map_err(|e| format!("备份日志失败：{e}"))?;
    std::fs::File::create(&file).map_err(|e| format!("清日志失败：{e}"))?;
    Ok(format!(
        "日志 {} KB 已备份并清空（备份在 {}）",
        size / 1024,
        d.display()
    ))
}

/// 把某个在跑的模型服务写成 opencode 的默认模型。只动 `provider.local` 和 `model` 两处。
pub fn attach(p: &Paths, model_id: &str, port: u16, ctx: u64) -> Result<String, String> {
    attach_at(p, discover(p).as_deref(), model_id, port, ctx)
}

pub fn attach_at(
    p: &Paths,
    bin: Option<&Path>,
    model_id: &str,
    port: u16,
    ctx: u64,
) -> Result<String, String> {
    if !bin.map(is_exec).unwrap_or(false) {
        return Err("没找到 opencode 命令。装它：npm install -g opencode-ai".into());
    }
    let path = config_path(p);
    let mut cfg = if path.is_file() {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
        match serde_json::from_str::<Value>(&text) {
            Ok(v) => v,
            Err(e) => {
                // 官方允许写注释，我们解析不了；硬写会把人家的注释整段抹掉，宁可停手。
                return Err(format!(
                    "{} 解析不了（{e}）。opencode 的配置允许带 // 注释，本软件只认纯 JSON：请把注释去掉，或者把这个文件先备份后删掉，再接后端。",
                    path.display()
                ));
            }
        }
    } else {
        json!({})
    };
    if !cfg.is_object() {
        return Err(format!("{} 最外层不是一个对象，不敢动", path.display()));
    }
    // 单次输出上限取 ctx 四分之一，钳在 2048～16384：9B 一次生成上万 token 要十几分钟。
    let out_limit = (ctx / 4).clamp(2048, 16384);
    let obj = cfg.as_object_mut().expect("上面已判过是对象");
    obj.entry("$schema")
        .or_insert_with(|| json!("https://opencode.ai/config.json"));
    let provider = obj.entry("provider").or_insert_with(|| json!({}));
    let Some(provider) = provider.as_object_mut() else {
        return Err(format!(
            "{} 里的 provider 不是一个对象，不敢动",
            path.display()
        ));
    };
    let mut models = serde_json::Map::new();
    models.insert(
        model_id.to_string(),
        json!({
            "name": model_id,
            "limit": {"context": ctx, "output": out_limit}
        }),
    );
    provider.insert(
        PROVIDER.to_string(),
        json!({
            "npm": "@ai-sdk/openai-compatible",
            "name": "本地 llama.cpp",
            "options": {"baseURL": format!("http://127.0.0.1:{port}/v1")},
            "models": Value::Object(models)
        }),
    );
    let model_ref = format!("{PROVIDER}/{model_id}");
    obj.insert("model".into(), json!(model_ref));
    crate::store::write_json(&path, &cfg)?;
    Ok(format!(
        "写入 {}\nmodel = {model_ref}\nbaseURL = http://127.0.0.1:{port}/v1\n上下文 {ctx}，单次输出上限 {out_limit} token",
        path.display()
    ))
}

/// 在桌面里开一个终端跑 opencode TUI；跑完留一个 shell，免得窗口一闪而过看不清报错。
pub fn terminal(p: &Paths) -> Result<String, String> {
    terminal_at(discover(p).as_deref())
}

pub fn terminal_at(bin: Option<&Path>) -> Result<String, String> {
    let Some(bin) = bin.filter(|b| is_exec(b)) else {
        return Err("没找到 opencode 命令。装它：npm install -g opencode-ai".into());
    };
    // Ptyxis 是 GNOME 新终端，没有 -e，只认 `-- 命令`；xterm 兜底。
    let forms: [(&str, &[&str]); 5] = [
        ("ptyxis", &["--"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-e"]),
        ("xterm", &["-e"]),
    ];
    let inner = format!("{}; exec bash", bin.display());
    for (name, form) in forms {
        let Some(term) = which(name) else { continue };
        let mut cmd = Command::new(&term);
        cmd.args(form)
            .args(["bash", "-lc", &inner])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        match cmd.spawn() {
            Ok(_) => return Ok(format!("已在 {name} 里启动 opencode")),
            Err(e) => return Err(format!("起 {name} 失败：{e}")),
        }
    }
    Err(
        "桌面里没找到终端程序（ptyxis / gnome-terminal / konsole / xfce4-terminal / xterm 都没有）"
            .into(),
    )
}

pub fn trash_open(p: &Paths) -> Result<String, String> {
    let d = trash_dir(p);
    std::fs::create_dir_all(&d).map_err(|e| format!("建 {} 失败：{e}", d.display()))?;
    open_url(&d.display().to_string())?;
    Ok(d.display().to_string())
}

// ---------------------------------------------------------------- 小工具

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
    Err("这个平台的停止方式还没接（三平台待补）；opencode 还在跑。".into())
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

/// 跑一条 opencode 子命令，stdout+stderr 合并；超时按数字 PID 停掉。
fn run_with_timeout(bin: &Path, args: &[&str], timeout: Duration) -> (i32, String) {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (-1, format!("起 {} 失败：{e}", bin.display())),
    };
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let t_out = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = out_pipe.as_mut() {
            let _ = p.read_to_string(&mut s);
        }
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(p) = err_pipe.as_mut() {
            let _ = p.read_to_string(&mut s);
        }
        s
    });
    let t0 = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                let out = t_out.join().unwrap_or_default();
                let err = t_err.join().unwrap_or_default();
                return (st.code().unwrap_or(-1), format!("{out}{err}"));
            }
            Ok(None) => {}
            Err(e) => return (-1, format!("等 {} 时出错：{e}", bin.display())),
        }
        if t0.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return (
                -1,
                format!(
                    "等 {} 超时（{} 秒），已停掉它",
                    bin.display(),
                    timeout.as_secs()
                ),
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn first_json_value(text: &str) -> Option<Value> {
    let idx = text.find('{').or_else(|| text.find('['))?;
    serde_json::Deserializer::from_str(&text[idx..])
        .into_iter::<Value>()
        .next()
        .and_then(|r| r.ok())
}

fn sanitize(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn tail_chars(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    chars[chars.len().saturating_sub(n)..].iter().collect()
}

fn cmd_out(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn stamp() -> String {
    cmd_out("date", &["+%Y%m%d-%H%M%S"]).unwrap_or_else(|| now_epoch().to_string())
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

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
        let home = std::env::temp_dir().join(format!("sb-oc-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        Tmp(Paths {
            config_dir: home.join(".config/saobing"),
            data_dir: home.join(".local/share/saobing"),
            cache_dir: home.join(".cache/saobing"),
            download_dir: home.join("下载"),
            home: home.clone(),
        })
    }

    /// 假 opencode：版本号、会话列表（用脚本同目录的 sessions.json）、导出/删除都按真命令的形状。
    fn fake_bin(p: &Paths) -> PathBuf {
        let dir = p.home.join("fakebin");
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("opencode");
        let script = r#"#!/bin/bash
H="$(cd "$(dirname "$0")" && pwd)"
case "$1" in
  --version) echo "9.9.9";;
  session)
    case "$2" in
      list) cat "$H/sessions.json" 2>/dev/null;;
      delete) echo "[]" > "$H/sessions.json"; echo "deleted $3";;
    esac;;
  export) echo "Exporting session: $2"; cat "$H/export-$2.json" 2>/dev/null;;
esac
"#;
        std::fs::write(&bin, script).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        bin
    }

    fn write_cfg(p: &Paths, text: &str) {
        let path = config_path(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
    }

    #[test]
    fn 带注释的配置拒写而且文件一个字都不动() {
        let p = tmp_paths("comment");
        let bin = fake_bin(&p);
        let text = "// 我自己的注释\n{\n  \"model\": \"local/x\"\n}\n";
        write_cfg(&p, text);
        let before = std::fs::read(config_path(&p)).unwrap();
        let err = attach_at(&p, Some(&bin), "qwen", 8083, 32768).unwrap_err();
        assert!(err.contains("本软件只认纯 JSON"), "{err}");
        assert!(err.contains("备份"), "{err}");
        assert_eq!(std::fs::read(config_path(&p)).unwrap(), before);
    }

    #[test]
    fn 接后端只动两处其它键原样保留() {
        let p = tmp_paths("attach");
        let bin = fake_bin(&p);
        write_cfg(
            &p,
            r#"{"theme":"dark","provider":{"other":{"npm":"x"}},"model":"elsewhere/y","mcp":{"a":1}}"#,
        );
        let msg = attach_at(&p, Some(&bin), "qwen3.8-9b", 8083, 32768).unwrap();
        assert!(msg.contains("model = local/qwen3.8-9b"), "{msg}");
        assert!(msg.contains("单次输出上限 8192"), "{msg}");
        let v: Value =
            serde_json::from_str(&std::fs::read_to_string(config_path(&p)).unwrap()).unwrap();
        assert_eq!(v["theme"], json!("dark"));
        assert_eq!(v["provider"]["other"]["npm"], json!("x"));
        assert_eq!(v["mcp"]["a"], json!(1));
        assert_eq!(v["model"], json!("local/qwen3.8-9b"));
        assert_eq!(
            v["provider"]["local"]["options"]["baseURL"],
            json!("http://127.0.0.1:8083/v1")
        );
        assert_eq!(
            v["provider"]["local"]["models"]["qwen3.8-9b"]["limit"]["context"],
            json!(32768)
        );
        assert_eq!(v["$schema"], json!("https://opencode.ai/config.json"));
    }

    #[test]
    fn 单次输出上限钳在2048到16384() {
        let p = tmp_paths("limit");
        let bin = fake_bin(&p);
        for (ctx, want) in [(16384u64, 4096u64), (65536, 16384), (6000, 2048)] {
            attach_at(&p, Some(&bin), "m", 8083, ctx).unwrap();
            let v: Value =
                serde_json::from_str(&std::fs::read_to_string(config_path(&p)).unwrap()).unwrap();
            assert_eq!(
                v["provider"]["local"]["models"]["m"]["limit"]["output"],
                json!(want),
                "ctx {ctx}"
            );
            assert_eq!(
                v["provider"]["local"]["models"]["m"]["limit"]["context"],
                json!(ctx)
            );
        }
    }

    #[test]
    fn 没装就如实说没装() {
        let p = tmp_paths("absent");
        let st = state_with(&p, None);
        assert!(!st.installed);
        assert!(!st.config);
        assert_eq!(st.model, None);
        assert!(st.version.is_empty());
        let err = web_start_at(&p, None).unwrap_err();
        assert!(err.contains("没找到 opencode 命令"), "{err}");
        let err = sessions_at(None).unwrap_err();
        assert!(err.contains("没找到 opencode 命令"), "{err}");
    }

    #[test]
    fn 状态读出默认模型端口和上下文() {
        let p = tmp_paths("state");
        let bin = fake_bin(&p);
        write_cfg(
            &p,
            r#"{"model":"local/qwen3.8-9b","provider":{"local":{"options":{"baseURL":"http://127.0.0.1:8083/v1"},
                "models":{"qwen3.8-9b":{"limit":{"context":32768}}}}}}"#,
        );
        let st = state_with(&p, Some(&bin));
        assert!(st.installed, "{st:?}");
        assert!(st.config && st.readable);
        assert_eq!(st.version, "9.9.9");
        assert_eq!(st.model.as_deref(), Some("qwen3.8-9b"));
        assert_eq!(st.port, Some(8083));
        assert_eq!(st.ctx, Some(32768));

        write_cfg(&p, "{ 坏掉的 jsonc // x\n");
        let st = state_with(&p, Some(&bin));
        assert!(st.config && !st.readable, "{st:?}");
    }

    #[test]
    fn 空输出和空数组都算零条会话() {
        let p = tmp_paths("empty");
        let bin = fake_bin(&p);
        std::fs::write(p.home.join("fakebin/sessions.json"), "").unwrap();
        assert!(sessions_at(Some(&bin)).unwrap().is_empty());
        std::fs::write(p.home.join("fakebin/sessions.json"), "[]\n").unwrap();
        assert!(sessions_at(Some(&bin)).unwrap().is_empty());
        let msg = sessions_clear_at(&p, Some(&bin)).unwrap();
        assert!(msg.contains("本来就没有会话"), "{msg}");
    }

    #[test]
    fn 清会话先留底再删干净() {
        let p = tmp_paths("clear");
        let bin = fake_bin(&p);
        let fake = p.home.join("fakebin");
        std::fs::write(
            fake.join("sessions.json"),
            r#"[{"id":"ses_a","title":"第一"},{"id":"ses_b","title":"第二"}]"#,
        )
        .unwrap();
        std::fs::write(fake.join("export-ses_a.json"), r#"{"info":{"title":"一"}}"#).unwrap();
        std::fs::write(fake.join("export-ses_b.json"), r#"{"info":{"title":"二"}}"#).unwrap();
        let data = data_dir(&p);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("opencode.db"), b"db-bytes").unwrap();
        std::fs::write(data.join("opencode.db-wal"), b"wal").unwrap();

        let msg = sessions_clear_at(&p, Some(&bin)).unwrap();
        assert!(msg.contains("删掉 2 条会话"), "{msg}");
        assert!(msg.contains("还剩 0 条"), "{msg}");
        assert!(msg.contains("2 条已导出留底"), "{msg}");
        let dirs: Vec<PathBuf> = std::fs::read_dir(trash_dir(&p))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        assert_eq!(dirs.len(), 1, "{dirs:?}");
        let d = &dirs[0];
        assert!(
            d.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("清会话.")
        );
        assert!(d.join("opencode.db").is_file());
        assert!(d.join("opencode.db-wal").is_file());
        let body = std::fs::read_to_string(d.join("01·第一.json")).unwrap();
        assert!(body.contains("\"title\""), "{body}");
        assert!(d.join("02·第二.json").is_file());
        assert!(sessions_at(Some(&bin)).unwrap().is_empty());
    }

    #[test]
    fn 清日志先备份再截断() {
        let p = tmp_paths("log");
        let f = debug_log(&p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"hello debug log").unwrap();
        let msg = log_clear(&p).unwrap();
        assert!(msg.contains("已备份并清空"), "{msg}");
        assert_eq!(std::fs::metadata(&f).unwrap().len(), 0);
        let dirs: Vec<PathBuf> = std::fs::read_dir(trash_dir(&p))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        assert_eq!(dirs.len(), 1);
        assert_eq!(
            std::fs::read_to_string(dirs[0].join("opencode.log")).unwrap(),
            "hello debug log"
        );
        assert!(log_clear(&p).unwrap().contains("本来就是空的"));
    }

    #[test]
    fn 日志末尾按字节截断不切半个字() {
        let p = tmp_paths("tail");
        let f = web_log(&p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, "第一行\n第二行\n第三行\n").unwrap();
        let t = log_tail(&p, 12);
        assert!(t.ends_with("第三行\n") || t.ends_with("第三行"), "{t:?}");
        assert!(!t.contains('\u{fffd}'), "{t:?}");
        assert_eq!(log_tail(&p, 4096), "第一行\n第二行\n第三行\n");
        std::fs::remove_file(&f).unwrap();
        assert_eq!(log_tail(&p, 4096), "无");
    }
}
