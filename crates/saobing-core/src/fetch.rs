//! 下载层：断点续传、按字节进度、可取消、失败必须给原因。
//!
//! 口径来源（`规格/01` 的 grep 结论）：旧版四个 .py 里**没有任何下载代码**，
//! 唯一的先例是离线安装器 `~/打包/骚冰模型控制器-安装包/install.sh:240-243`：
//! `curl -fL --retry 2 --max-time 1800`。所以这里：
//! - 传输交给系统 `curl`（TLS 不自己实现，也不再引 http 库，见 `02` §3）；
//! - 续传用 `curl -C -` ＋ `<目标>.part`（安装器没有，属阶段④新增）；
//! - 校验用 HEAD 的 `Content-Length` 对字节数 ＋ GGUF 头（新增；安装器只做了 `du -h` 播报和 `PK` 魔数）；
//! - 进度与状态写进一个 JSON 状态文件，界面按旧版 ctx 跑分那套轮询（`llama-gui.py:3498-3513` 的 700 ms 轮询；
//!   `poll_probe` 3515 起读状态 JSON＋数字 PID，取消走 `kill_probe`）。旧 GUI 今天 14:02 被另一条活改过，
//!   行号按现文件对过内容，引用前先按函数名 grep 复核。

use crate::gguf::GgufHeader;
use crate::srv;
use crate::store;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 安装器 HEAD 探测的超时（install.sh:231 `curl -fsIL --max-time 20`）。
pub const HEAD_MAX_TIME_SECS: u64 = 20;
/// 安装器问 release API 的超时（install.sh:213 `--max-time 25`）。
pub const API_MAX_TIME_SECS: u64 = 25;
/// 下载总时长上限（install.sh:241 `--max-time 1800`）。
pub const DEFAULT_MAX_TIME_SECS: u64 = 1800;
/// 进度轮询间隔：照旧版实测跑分的 700 ms（llama-gui.py:3495）。
pub const POLL_MILLIS: u64 = 700;

/// 权重下载站。旧版代码里没有，`安装说明.txt` 第五节写的是让用户自己
/// `export HF_ENDPOINT=https://hf-mirror.com`，这里把同一个值作为默认，
/// 并且**界面必须把实际用的地址显示出来、允许改**（`00` §3.7：不许把第三方镜像写死成唯一来源）。
pub const HF_ENDPOINT_DEFAULT: &str = "https://hf-mirror.com";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    /// pending｜downloading｜done｜exists｜failed｜cancelled
    pub state: String,
    pub msg: String,
    pub url: String,
    pub dest: String,
    pub got_bytes: u64,
    /// HEAD 拿到的长度；拿不到为 0，此时界面上百分比只能显示"未知"。
    pub total_bytes: u64,
    /// 正在跑的 curl 的 pid，取消时按这个数字 PID 发信号（不 pkill -f）。
    pub pid: Option<u32>,
    pub updated: u64,
}

impl Progress {
    pub fn pct(&self) -> Option<u64> {
        if self.total_bytes > 0 {
            Some(((self.got_bytes as u128 * 100) / self.total_bytes as u128).min(100) as u64)
        } else {
            None
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// 状态文件写于多少秒前：界面用它说"最后一次更新是 N 秒前"，卡住看得见。
pub fn age_secs(since_updated: u64) -> u64 {
    now_secs().saturating_sub(since_updated)
}

pub fn save_status(path: &Path, p: &Progress) -> Result<(), String> {
    let mut p = p.clone();
    p.updated = now_secs();
    store::write_json(path, &p)
}

pub fn load_status(path: &Path) -> Option<Progress> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

/// `https://<endpoint>/<repo>/resolve/<rev>/<file>` —— HF 的原始文件地址格式。
/// 单独拿出来是为了能做纯逻辑单测（不连网也能验拼法）。
pub fn hf_url(endpoint: &str, repo: &str, file: &str, rev: &str) -> String {
    let ep = endpoint.trim_end_matches('/');
    format!("{}/{}/resolve/{}/{}", ep, repo.trim_matches('/'), rev, file)
}

fn curl_bin() -> String {
    "curl".to_string()
}

/// HEAD 拿 Content-Length。返回 `(长度, 失败原因)`；长度拿不到不等于失败（有的服务器不给）。
pub fn head_total(url: &str, max_time_secs: u64) -> (Option<u64>, Option<String>) {
    let out = Command::new(curl_bin())
        .args(["-fsIL", "--max-time", &max_time_secs.to_string(), url])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();
    match out {
        Err(e) => (
            None,
            Some(format!(
                "调 curl 失败：{e}（curl 是下载的唯一通道，缺它装不了）"
            )),
        ),
        Ok(o) => {
            if !o.status.success() {
                let code = o.status.code().unwrap_or(-1);
                // curl 22 = HTTP >= 400（-f 的作用），其余是连不上/超时
                let why = if code == 22 {
                    "服务器拒绝（地址或文件名不对）"
                } else {
                    "连不上或超时"
                };
                return (
                    None,
                    Some(format!("HEAD {url} 失败：{why}（curl 退出码 {code}）")),
                );
            }
            let body = String::from_utf8_lossy(&o.stdout).to_lowercase();
            let total = body
                .lines()
                .filter_map(|l| l.trim().strip_prefix("content-length:"))
                .last()
                .and_then(|v| v.trim().parse::<u64>().ok());
            (total, None)
        }
    }
}

/// 只读地取一小段文本（安装器问 release API 用的就是 `curl -fsSL --max-time 25`）。
pub fn get_text(url: &str, max_time_secs: u64) -> Result<String, String> {
    let o = Command::new(curl_bin())
        .args(["-fsSL", "--max-time", &max_time_secs.to_string(), url])
        .output()
        .map_err(|e| format!("调 curl 失败：{e}"))?;
    if !o.status.success() {
        return Err(format!(
            "取 {url} 失败（curl 退出码 {}）",
            o.status.code().unwrap_or(-1)
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

#[derive(Debug, Clone)]
pub struct Opt {
    pub url: String,
    pub dest: PathBuf,
    /// 进度状态文件；界面轮询它，取消也靠它里面的 pid。
    pub status: PathBuf,
    pub max_time_secs: u64,
    /// 默认 false：目标已存在就绝不覆盖（`00` §3.7 / E4「绝不改已有文件」）。
    pub overwrite: bool,
}

fn part_path(dest: &Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

fn file_bytes(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or_default()
}

/// 已经下好的同名文件：长度对得上就认，对不上不覆盖也不重下，交回原因。
fn reuse_existing(o: &Opt, total: Option<u64>) -> Option<Result<Progress, String>> {
    if !o.dest.is_file() {
        return None;
    }
    let have = file_bytes(&o.dest);
    match total {
        Some(t) if t == have => Some(Ok(Progress {
            state: "exists".into(),
            msg: format!("已存在且长度对得上（{} 字节），不重下也不覆盖", have),
            got_bytes: have,
            total_bytes: t,
            ..snapshot(o)
        })),
        Some(t) if !o.overwrite => Some(Err(format!(
            "目标已存在但长度不对：应有 {} 字节，实际只有 {} 字节（下载没下完）。不覆盖已有文件，先把这个文件挪走再下",
            t, have
        ))),
        _ if !o.overwrite => Some(Err(format!(
            "目标已存在：{}。要重下请先删掉它，或明确加 --overwrite",
            o.dest.display()
        ))),
        _ => None,
    }
}

fn snapshot(o: &Opt) -> Progress {
    Progress {
        url: o.url.clone(),
        dest: o.dest.display().to_string(),
        ..Default::default()
    }
}

/// 下完之后的校验：字节数必须等于 HEAD 长度，GGUF 还要读一次头。
/// 截断的措辞照旧版 `gguf_integrity`（llama-console.py:455-460），只把"应有"换成 HEAD 给的数。
fn verify(o: &Opt, total: Option<u64>) -> Result<String, String> {
    let got = file_bytes(&o.dest);
    if let Some(t) = total {
        if t != got {
            return Err(format!(
                "文件被截断：应有 {:.2} MiB，实际只有 {:.2} MiB（下载没下完）",
                t as f64 / 1024.0 / 1024.0,
                got as f64 / 1024.0 / 1024.0
            ));
        }
    }
    if o.dest.to_string_lossy().ends_with(".gguf") {
        match GgufHeader::parse(&o.dest) {
            Ok(h) if h.n_tensors == 0 => return Err("张量数为 0，文件是空壳".into()),
            Ok(_) => {}
            Err(e) => return Err(format!("不是可识别的 GGUF（文件头缺失或已损坏）：{e}")),
        }
    }
    Ok(format!("{} 字节，校验通过", got))
}

/// 下载一个文件：先 HEAD，再 `curl -C -` 续传到 `.part`，成功后改名落位。
/// 全程把进度写进 `o.status`，返回最终那份 Progress。
pub fn fetch(o: &Opt) -> Result<Progress, String> {
    let dir = o
        .dest
        .parent()
        .ok_or_else(|| "目标路径没有目录部分".to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录 {} 失败：{e}", dir.display()))?;
    o.status.parent().map(|d| std::fs::create_dir_all(d).ok());

    let (total, head_err) = head_total(&o.url, HEAD_MAX_TIME_SECS);
    if let Some(r) = reuse_existing(o, total) {
        return r;
    }
    // HEAD 不通不等于 GET 不通（有的服务器不接 HEAD），所以不拦，只把原因说出来：
    // 没了长度就没了百分比，也做不了字节校验，这时只剩 GGUF 头一道关。
    let no_len = match &head_err {
        Some(e) => format!("（先探不到长度：{e}；下完只能靠文件头校验）"),
        None if total.is_none() => "（服务器没给长度，下完只能靠文件头校验）".to_string(),
        None => String::new(),
    };
    let part = part_path(&o.dest);
    let log = {
        let mut s = o.status.as_os_str().to_owned();
        s.push(".log");
        PathBuf::from(s)
    };
    let lf = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map_err(|e| format!("开日志 {} 失败：{e}", log.display()))?;

    let mut resuming = file_bytes(&part);
    let mut child = Command::new(curl_bin())
        .args([
            "--fail",
            "--show-error",
            "--location",
            "--silent",
            "--retry",
            "2",
            "--max-time",
            &o.max_time_secs.to_string(),
            "-C",
            "-",
            "--output",
        ])
        .arg(&part)
        .arg(&o.url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(lf))
        .spawn()
        .map_err(|e| format!("启动 curl 失败：{e}"))?;
    let pid = child.id();

    let mut p = Progress {
        state: "downloading".into(),
        msg: if resuming > 0 {
            format!(
                "接着上次已下的 {resuming} 字节继续（共 {} 字节）{no_len}",
                total.unwrap_or(0)
            )
        } else {
            format!("开始下载（共 {} 字节）{no_len}", total.unwrap_or(0))
        },
        got_bytes: resuming,
        total_bytes: total.unwrap_or_default(),
        pid: Some(pid),
        ..snapshot(o)
    };
    let _ = save_status(&o.status, &p);

    loop {
        std::thread::sleep(Duration::from_millis(POLL_MILLIS));
        let got = file_bytes(&part);
        if got != resuming || p.state == "downloading" {
            resuming = got;
            p.got_bytes = got;
            p.pid = Some(pid);
            let _ = save_status(&o.status, &p);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let code = status.code().unwrap_or(-1);
                let got = file_bytes(&part);
                p.got_bytes = got;
                p.total_bytes = total.unwrap_or_default();
                p.pid = None;
                if code == 0 {
                    std::fs::rename(&part, &o.dest).map_err(|e| {
                        format!("把 {} 挪到 {} 失败：{e}", part.display(), o.dest.display())
                    })?;
                    match verify(o, total) {
                        Ok(msg) => {
                            p.state = "done".into();
                            p.msg = msg;
                            let _ = save_status(&o.status, &p);
                            return Ok(p);
                        }
                        Err(why) => {
                            // 校验不过：留在原地的坏文件不删也不认，让用户自己决定
                            p.state = "failed".into();
                            p.msg =
                                format!("下载完了但校验没过：{why}；文件留在 {}", o.dest.display());
                            let _ = save_status(&o.status, &p);
                            return Err(p.msg.clone());
                        }
                    }
                }
                let tail = read_log_tail(&log);
                p.state = if code == -1 || code > 128 {
                    "cancelled"
                } else {
                    "failed"
                }
                .into();
                p.msg = format!(
                    "下载中断（curl 退出码 {code}）；已下到 {} 字节，重跑会接着下。日志尾部：{tail}",
                    got
                );
                let _ = save_status(&o.status, &p);
                return Err(p.msg.clone());
            }
            Ok(None) => {}
            Err(e) => {
                p.state = "failed".into();
                p.msg = format!("看不了下载进程状态：{e}");
                let _ = save_status(&o.status, &p);
                return Err(p.msg.clone());
            }
        }
    }
}

fn read_log_tail(path: &Path) -> String {
    // 旧版读日志尾 64 KiB 判失败原因（llama-ctx-probe.py 的 load_error），这里同一口径、同一上限。
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => return "（日志读不到）".into(),
    };
    let start = bytes.len().saturating_sub(64 * 1024);
    let s = String::from_utf8_lossy(&bytes[start..]);
    s.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// 取消：状态文件里记的是哪个数字 PID 就停哪个，绝不按名字找进程。
pub fn cancel(status_path: &Path) -> Result<String, String> {
    let p = load_status(status_path)
        .ok_or_else(|| format!("读不到状态文件 {}", status_path.display()))?;
    match p.pid {
        None => Ok(format!("下载进程已经不在跑了（状态 {}）", p.state)),
        Some(pid) => {
            let r = srv::stop_graceful(pid)?;
            let p = Progress {
                state: "cancelled".into(),
                msg: format!("手动取消：{r}"),
                pid: None,
                ..p
            };
            save_status(status_path, &p)?;
            Ok(r)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hf_地址拼法与默认镜像() {
        assert_eq!(
            hf_url(
                HF_ENDPOINT_DEFAULT,
                "mtmlxx/Qwen3.5-9B-Uncensored",
                "Qwen3.5-9B-Uncensored-Q4_K_M.gguf",
                "main"
            ),
            "https://hf-mirror.com/mtmlxx/Qwen3.5-9B-Uncensored/resolve/main/Qwen3.5-9B-Uncensored-Q4_K_M.gguf"
        );
        // 末尾斜杠重复、地址带斜杠都不能改变结果
        assert_eq!(
            hf_url("https://huggingface.co/", "/a/b/", "x.gguf", "v1"),
            "https://huggingface.co/a/b/resolve/v1/x.gguf"
        );
    }

    #[test]
    fn part_文件路径不吞扩展名() {
        let p = part_path(Path::new("/x/第二个模型-Q4_K_M.gguf"));
        assert_eq!(p.to_string_lossy(), "/x/第二个模型-Q4_K_M.gguf.part");
    }

    #[test]
    fn 百分比按字节算且封顶一百() {
        let mut p = Progress {
            got_bytes: 500,
            total_bytes: 1000,
            ..Default::default()
        };
        assert_eq!(p.pct(), Some(50));
        p.got_bytes = 1200;
        assert_eq!(p.pct(), Some(100));
        p.total_bytes = 0;
        assert_eq!(p.pct(), None, "长度未知时不许假装知道百分比");
    }

    #[test]
    fn 状态文件往返() {
        let dir = std::env::temp_dir().join(format!("sb-fetch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("st.json");
        let p = Progress {
            state: "downloading".into(),
            msg: "在跑".into(),
            url: "https://hf-mirror.com/a/b".into(),
            dest: "/tmp/x.gguf".into(),
            got_bytes: 7,
            total_bytes: 11,
            pid: Some(4242),
            updated: 0,
        };
        save_status(&f, &p).unwrap();
        let back = load_status(&f).unwrap();
        assert_eq!(
            (
                back.state.as_str(),
                back.got_bytes,
                back.total_bytes,
                back.pid
            ),
            ("downloading", 7, 11, Some(4242))
        );
        assert!(
            back.updated > 0,
            "写状态必须带上时间，界面据此判断是不是卡住了"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
