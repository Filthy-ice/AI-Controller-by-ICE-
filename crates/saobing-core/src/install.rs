//! 安装向导的核心一：组件装没装、缺了给哪句话、软件能自己装的那一项怎么装。
//!
//! 口径来源逐条注行号：
//! - 运行包发现：`llama-console.py:33-43`（`$LLAMA_BIN` → `~/llama.cpp/llama-b*` 取最新 → `build/bin`），已落在 `srv::llama_server_bin`；
//! - KoboldCpp「只有源码不算装」：`llama-console.py:736-763`；未装原话：`llama-console.py:795-797`；
//! - opencode：`llama-console.py:46-58`（版本首行）、未装原话 `llama-gui.py:4127-4134`；
//! - SillyTavern：`llama-console.py:1382`（目录在就算装）＋ 坏的两句 `:1416-1419`；
//! - ComfyUI：本体 `~/ComfyUI`（`install.sh:168-169`）与入口 `~/comfy-start.sh`（`llama-gui.py:4437-4439`）分开判；
//! - 下载/解包/落地/自检：`install.sh:188-294` 逐字照搬（镜像表 `:209-211`、资产名两步法 `:214-239`、
//!   已有即不动 `:197-198`、`.old-$TS` 不覆盖 `:261`、`chmod +x llama-* ggml-*` `:263`）。
//!
//! **老程序没有的能力**（这里是新增，界面必须写清，别当成旧版行为）：软件自己下载组件、
//! 按显存推荐模型档位、权重多路下载。前两项在本模块，第三项在 `fetch.rs`。

use crate::bench::{civil, now};
use crate::fetch::{
    self, API_MAX_TIME_SECS, DEFAULT_MAX_TIME_SECS, HEAD_MAX_TIME_SECS, Opt as FetchOpt, Progress,
};
use crate::paths::home;
use crate::{Paths, srv};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

/// `install.sh:16` `VER="${LLAMA_VER:-b11840}"`，环境变量可覆盖。
pub const LLAMA_VER_DEFAULT: &str = "b11840";
/// `install.sh:211` 的仓库，写死 llama.cpp 官方。
pub const LLAMA_REPO: &str = "ggml-org/llama.cpp";
/// `install.sh:209-210` 的镜像表，**顺序照原样**；空串代表 GitHub 直连，留作最后一条路。
pub const MIRRORS: &[&str] = &[
    "https://mirror.ghproxy.com/",
    "https://mirror.ghproxy.net/",
    "https://ghproxy.net/",
    "https://ghfast.top/",
    "",
];

pub fn llama_ver() -> String {
    std::env::var("LLAMA_VER").unwrap_or_else(|_| LLAMA_VER_DEFAULT.to_string())
}

/// `install.sh:231-232` 的四个常见命名，顺序即尝试顺序。
pub fn asset_fallbacks(ver: &str) -> Vec<String> {
    [
        format!("llama-{ver}-bin-ubuntu-cuda-13.4-x64.zip"),
        format!("llama-{ver}-bin-ubuntu-cuda-13.2-x64.zip"),
        format!("llama-{ver}-bin-ubuntu-cuda-12.4-x64.zip"),
        format!("llama-{ver}-bin-ubuntu-cuda-13.4-x64.tar.gz"),
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

/// `install.sh:224-227`：先筛 cuda＋x64＋ubuntu，再排序——名字里带 "13" 的优先，其次选非 zip（tar.gz）。
/// 与旧实现同一判据，写成纯函数才能不连网也验得到。
pub fn pick_asset(names: &[String]) -> Option<String> {
    let mut p: Vec<&String> = names
        .iter()
        .filter(|x| x.contains("cuda") && x.contains("x64") && x.contains("ubuntu"))
        .collect();
    p.sort_by_key(|x| (!x.contains("13"), x.ends_with(".zip")));
    p.first().map(|s| s.to_string())
}

/// 从 release API 的 JSON 里取 `assets[].name`（`install.sh:224` 读的就是这个字段）。
pub fn release_asset_names(json: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| {
            Some(
                v.get("assets")?
                    .as_array()?
                    .iter()
                    .filter_map(|a| a.get("name")?.as_str())
                    .map(|s| s.to_string())
                    .collect(),
            )
        })
        .unwrap_or_default()
}

pub fn download_url(mirror: &str, ver: &str, asset: &str) -> String {
    format!("{mirror}https://github.com/{LLAMA_REPO}/releases/download/{ver}/{asset}")
}

fn release_api(mirror: &str, ver: &str) -> String {
    format!("{mirror}https://api.github.com/repos/{LLAMA_REPO}/releases/tags/{ver}")
}

/// 选中结果：`(镜像, 资产名)`；镜像为空串是 GitHub 直连，界面必须把这两个都显示出来。
pub fn resolve_asset(ver: &str) -> Result<(String, String), String> {
    for m in MIRRORS {
        if let Ok(json) = fetch::get_text(&release_api(m, ver), API_MAX_TIME_SECS) {
            if let Some(a) = pick_asset(&release_asset_names(&json)) {
                return Ok((m.to_string(), a));
            }
        }
    }
    // 第二步：按常见命名挨个 HEAD（install.sh:230-238 的外层是「名字」内层是「镜像」，顺序照旧）
    for n in asset_fallbacks(ver) {
        for m in MIRRORS {
            let (total, err) = fetch::head_total(&download_url(m, ver, &n), HEAD_MAX_TIME_SECS);
            if err.is_none() && total.is_some() {
                return Ok((m.to_string(), n));
            }
        }
    }
    Err(format!(
        "没找到 {ver} 的下载名，也没连上镜像。手动办法见安装说明第 4 节（或用 --tar 指一个本地包）"
    ))
}

#[derive(Debug, Clone, Serialize)]
pub struct Component {
    pub key: &'static str,
    pub label: &'static str,
    /// 老程序认不认它＝能不能拿来启动。注意这与"有没有可执行位"是两件事，见 llama 那条。
    pub installed: bool,
    /// 装在哪、什么版本、有没有 CUDA——一句话读数。
    pub detail: String,
    /// 没装或装了但坏掉的原因（尽量用旧版原话）。
    pub reason: String,
    /// 用户下一步做什么。要 sudo 的一律只给命令，软件不代跑。
    pub fix: String,
    /// 本软件能自己装的项目 → 界面才给【安装】按钮。老安装器只装了 llama.cpp，所以只有它是 true。
    pub installable: bool,
    /// 三平台里这一支有没有在本机验过（`99` D1：本机只能产 Linux 二进制，不许声称另外两平台已验）。
    pub verified_here: bool,
}

fn c(
    key: &'static str,
    label: &'static str,
    installed: bool,
    detail: String,
    reason: String,
    fix: String,
    installable: bool,
) -> Component {
    Component {
        key,
        label,
        installed,
        detail,
        reason,
        fix,
        installable,
        verified_here: cfg!(target_os = "linux"),
    }
}

pub fn status() -> Vec<Component> {
    let mut out = vec![
        llama_component(),
        kobold_component(),
        st_component(),
        comfy_component(),
        opencode_component(),
    ];
    for (key, label, name, fix) in [
        (
            "python3",
            "python3",
            "python3",
            "sudo apt install -y python3（install.sh:38 原话，软件不代跑）",
        ),
        (
            "curl",
            "curl（下载通道）",
            "curl",
            "sudo apt install -y curl",
        ),
        (
            "unzip",
            "unzip（解 zip 包）",
            "unzip",
            "sudo apt install -y unzip（install.sh:250 原话）",
        ),
    ] {
        let found = which(name);
        out.push(c(
            key,
            label,
            found.is_some(),
            found
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            if found.is_none() {
                format!("PATH 里没有 {name}")
            } else {
                String::new()
            },
            if found.is_none() {
                fix.to_string()
            } else {
                String::new()
            },
            false,
        ));
    }
    out
}

/// 界面上"去哪下"那张表：本软件要用的每样东西都给国内镜像＋国外主站＋一句说明。
/// 地址 2026-10-31 在本机实测过；连不上的照实写，不拿死链糊弄人。
#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub key: &'static str,
    pub label: &'static str,
    pub domestic: Vec<&'static str>,
    pub foreign: Vec<&'static str>,
    pub note: &'static str,
}

fn src(
    key: &'static str,
    label: &'static str,
    domestic: &[&'static str],
    foreign: &[&'static str],
    note: &'static str,
) -> Source {
    Source {
        key,
        label,
        domestic: domestic.to_vec(),
        foreign: foreign.to_vec(),
        note,
    }
}

pub fn sources() -> Vec<Source> {
    vec![
        src(
            "llama",
            "llama.cpp 运行包（本软件代装）",
            &[
                "https://gh-proxy.com/https://github.com/ggml-org/llama.cpp/releases",
                "https://mirror.ghproxy.com/https://github.com/ggml-org/llama.cpp/releases",
            ],
            &["https://github.com/ggml-org/llama.cpp/releases"],
            "旧安装器的镜像前缀（mirror.ghproxy.com／ghproxy.net／ghfast.top）本机此刻都连不上，\
             gh-proxy.com 实测能通；GitHub 直连能通但按 IP 限速。代装时按镜像表顺序自动试，\
             版本取 LLAMA_VER（默认 b11840）。",
        ),
        src(
            "comfy",
            "ComfyUI",
            &["https://gh-proxy.com/https://github.com/comfyanonymous/ComfyUI"],
            &["https://github.com/comfyanonymous/ComfyUI"],
            "官方只发 GitHub，国内用 gh-proxy 前缀访问；装好后在本软件第 2 页起停。",
        ),
        src(
            "sillytavern",
            "SillyTavern",
            &["https://gh-proxy.com/https://github.com/SillyTavern/SillyTavern"],
            &["https://github.com/SillyTavern/SillyTavern"],
            "官方 GitHub 发 release；装好后把它起的 node 服务交给第 4 页接管。",
        ),
        src(
            "kobold",
            "KoboldCpp",
            &["https://gh-proxy.com/https://github.com/LostRuins/koboldcpp/releases"],
            &["https://github.com/LostRuins/koboldcpp/releases"],
            "官方 GitHub 发 release；本地已有旧包时优先用本地包，不重下。",
        ),
        src(
            "opencode",
            "opencode",
            &["https://registry.npmmirror.com/"],
            &[
                "https://github.com/sst/opencode",
                "https://www.npmjs.com/package/opencode-ai",
            ],
            "npm 装：npm install -g opencode-ai；把 registry 换成 https://registry.npmmirror.com 就是国内源。",
        ),
        src(
            "node",
            "Node.js（SillyTavern／opencode 的运行底座）",
            &["https://npmmirror.com/mirrors/node/"],
            &["https://nodejs.org/dist/"],
            "nvm 装的话先 export NVM_NODEJS_ORG_MIRROR=https://npmmirror.com/mirrors/node；\
             本机实测两个地址都能通。",
        ),
        src(
            "models",
            "模型权重（GGUF，以 bge-m3 编码器为例）",
            &["https://hf-mirror.com/BAAI/bge-m3"],
            &["https://huggingface.co/BAAI/bge-m3"],
            "本软件默认 HF_ENDPOINT=https://hf-mirror.com；本机直连 huggingface.co 不通、hf-mirror 能通。\
             大文件一封一封下（别并发），地址粘进左边队列即可。",
        ),
        src(
            "apt",
            "python3／curl／unzip（系统包）",
            &[
                "https://mirrors.tuna.tsinghua.edu.cn/help/ubuntu/",
                "https://mirrors.ustc.edu.cn/repogen/",
            ],
            &["https://packages.ubuntu.com/"],
            "apt 装，本软件不弹 sudo；换源页面在上面两个（清华／中科大），本机实测都通。",
        ),
    ]
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::var("PATH").ok().and_then(|p| {
        p.split(if cfg!(windows) { ';' } else { ':' })
            .map(PathBuf::from)
            .map(|d| {
                d.join(if cfg!(windows) {
                    format!("{name}.exe")
                } else {
                    name.to_string()
                })
            })
            .find(|p| p.is_file())
    })
}

/// `~/.nvm/versions/node/*/bin/<name>`：两处都按字符串排序后**取最后一个**当最新——
/// opencode 是 `reverse=True` 后取 `[0]`（`llama-console.py:57`），node 是排序后取 `[-1]`（`:1319`），
/// 写法不同、结果同一把尺，所以这里合成一个函数。桌面图标起进程时 PATH 里没有 nvm，这段才是主力（`:47-49` 原注释）。
fn nvm_bin(name: &str) -> Option<PathBuf> {
    let root = home().join(".nvm/versions/node");
    let mut v: Vec<PathBuf> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path().join("bin").join(name))
                .filter(|p| p.is_file())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.last().cloned()
}

/// llama.cpp：判定跟 `srv::llama_server_bin()` 同一把尺（`llama-console.py:33-43` 只看文件在不在）。
/// 差异登记：安装器 `install.sh:193` 看的是可执行位。文件在但不可执行时，旧版要到点【运行】才炸，
/// 这里把这句话提前说出来，判定值不改。
fn llama_component() -> Component {
    match srv::llama_server_bin() {
        Some(bin) => {
            let dir = bin.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            #[cfg(unix)]
            let ex = std::fs::metadata(&bin)
                .map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0)
                .unwrap_or(false);
            // Windows 没有可执行位这一说，别拿 Linux 的判据去误报
            #[cfg(not(unix))]
            let ex = true;
            let reason = if !ex {
                "文件在但没有可执行位，点「运行」会失败：chmod +x 这个目录下的 llama-* 与 ggml-*"
                    .to_string()
            } else {
                String::new()
            };
            c(
                "llama",
                "llama.cpp 运行包",
                true,
                format!(
                    "目录 {dir}，可执行文件 {bin}",
                    dir = dir.display(),
                    bin = bin.display()
                ),
                reason,
                if !ex {
                    "sudo 不需要，普通用户就能改：chmod +x 该目录的 llama-* ggml-*".to_string()
                } else {
                    String::new()
                },
                true,
            )
        }
        None => c(
            "llama",
            "llama.cpp 运行包",
            false,
            String::new(),
            format!(
                "$LLAMA_BIN、~/llama.cpp/llama-b*、~/llama.cpp/build/bin 三处都没找到 llama-server（没有它点「运行」必失败）"
            ),
            format!(
                "点【安装】由本软件下 {ver}：按 install.sh 的镜像表逐个试，全不通会给原因",
                ver = llama_ver()
            ),
            true,
        ),
    }
}

fn kobold_component() -> Component {
    match srv::kobold() {
        Some(k) => c(
            "kobold",
            "KoboldCpp",
            true,
            format!("{}（{}）· CUDA {}", k.ver, k.dir.display(), if k.cuda { "有" } else { "没有（会退回 CPU，很慢）" }),
            String::new(),
            String::new(),
            false,
        ),
        None => c(
            "kobold",
            "KoboldCpp",
            false,
            String::new(),
            // llama-console.py:795-797 原话
            "没找到编译好的 KoboldCpp：~/koboldcpp/koboldcpp-*/ 下要有 koboldcpp.py 和 koboldcpp_*.so（只有源码不算）".to_string(),
            "老安装器也没装它（install.sh 全程没提 KoboldCpp），所以本软件不代装：解到那个目录为止，装完点【重新检测】".to_string(),
            false,
        ),
    }
}

fn st_component() -> Component {
    let dir = home().join("SillyTavern");
    let installed = dir.is_dir();
    let server_js = dir.join("server.js");
    let node = which("node").or_else(|| nvm_bin("node")).or_else(|| {
        let p = PathBuf::from("/usr/bin/node");
        if p.is_file() { Some(p) } else { None }
    });
    let (detail, reason) = if !installed {
        (
            String::new(),
            "没找到 ~/SillyTavern，先把 SillyTavern 装到这个目录".to_string(),
        ) // llama-gui.py:606-607 原话
    } else if node.is_none() {
        (
            format!("{}", dir.display()),
            "找不到 node，先装 Node.js".to_string(),
        ) // llama-console.py:1416-1417 原话
    } else if !server_js.is_file() {
        (
            format!("{}", dir.display()),
            format!(
                "{} 里没有 server.js，SillyTavern 是不是没装在这",
                dir.display()
            ),
        ) // :1418-1419 原话
    } else {
        (
            format!("{}（node：{}）", dir.display(), node.unwrap().display()),
            String::new(),
        )
    };
    let fix = if reason.is_empty() {
        String::new()
    } else {
        "本软件不代装：装到 ~/SillyTavern 后点【重新检测】".to_string()
    };
    c(
        "st",
        "SillyTavern",
        installed && reason.is_empty(),
        detail,
        reason,
        fix,
        false,
    )
}

fn comfy_component() -> Component {
    let body = home().join("ComfyUI");
    let entry = home().join("comfy-start.sh");
    let reason = if !body.is_dir() {
        "ComfyUI 入口已装，但没找到本体 ~/ComfyUI（61 GB，不在这个包里）".to_string() // install.sh:168-169 原话
    } else if !entry.is_file() {
        "找不到 ~/comfy-start.sh，没法启动 ComfyUI".to_string() // llama-gui.py:4437-4439 原话
    } else {
        String::new()
    };
    let fix = if reason.is_empty() {
        String::new()
    } else {
        "本体 61 GB，不在安装包里也不由本软件下：装好后点【重新检测】".to_string()
    };
    c(
        "comfy",
        "ComfyUI",
        reason.is_empty(),
        format!(
            "本体 {}，入口 {}",
            yesno(body.is_dir()),
            yesno(entry.is_file())
        ),
        reason,
        fix,
        false,
    )
}

fn yesno(b: bool) -> &'static str {
    if b { "在" } else { "没有" }
}

fn opencode_component() -> Component {
    let bin = std::env::var("OPENCODE_BIN")
        .map(PathBuf::from)
        .ok()
        .filter(|p| p.is_file())
        .or_else(|| which("opencode"))
        .or_else(|| nvm_bin("opencode"));
    match bin {
        Some(b) => {
            let ver = first_line(
                Command::new(&b)
                    .arg("--version")
                    .output()
                    .ok()
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .unwrap_or_default(),
            );
            // 旧版把版本缓存 60 秒（llama-console.py:932-948）；这里是命令行一次性读数，不做缓存。
            c(
                "opencode",
                "opencode",
                true,
                format!("{}（{ver}）", b.display()),
                String::new(),
                String::new(),
                false,
            )
        }
        None => c(
            "opencode",
            "opencode",
            false,
            String::new(),
            "没装：npm install -g opencode-ai".to_string(), // llama-gui.py:4127-4134 原话
            "控制器本身不受影响，只是「opencode」页的按钮会灰着（同一句旧版原话）".to_string(),
            false,
        ),
    }
}

fn first_line(s: String) -> String {
    s.lines().next().unwrap_or("").trim().to_string()
}

#[derive(Debug, Clone)]
pub struct LlamaOpt {
    /// 落地根目录，默认 `~/llama.cpp`（`install.sh:260`）。测试指到临时目录，绝不碰真机那份。
    pub root: PathBuf,
    pub ver: String,
    /// `--llama-tar`（`install.sh:25-26`）；不给则自动认 `root/llama.tar.gz`（`:202`）。
    pub tar: Option<PathBuf>,
    /// 只探测、只报计划，不落盘不下载。
    pub dry_run: bool,
    pub status: PathBuf,
    pub max_time_secs: u64,
}

impl LlamaOpt {
    pub fn from(p: &Paths) -> LlamaOpt {
        LlamaOpt {
            root: home().join("llama.cpp"),
            ver: llama_ver(),
            tar: None,
            dry_run: false,
            status: p.cache().join("install-llama.json"),
            max_time_secs: DEFAULT_MAX_TIME_SECS,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LlamaReport {
    /// 已存在不动｜用本地包｜下载
    pub action: String,
    pub dest: String,
    pub mirror: String,
    pub asset: String,
    pub url: String,
    pub dry_run: bool,
    /// 每一步说了什么，界面按顺序显示。
    pub steps: Vec<String>,
    /// 自检结果（`install.sh:273-286`：版本首行 ＋ libggml-cuda.so 的 not found）。
    pub version_line: String,
    pub cuda_note: String,
}

impl LlamaReport {
    fn new(action: &str) -> LlamaReport {
        LlamaReport {
            action: action.to_string(),
            dest: String::new(),
            mirror: String::new(),
            asset: String::new(),
            url: String::new(),
            dry_run: false,
            steps: Vec::new(),
            version_line: String::new(),
            cuda_note: String::new(),
        }
    }
}

fn ts() -> String {
    let (y, mo, d, h, mi, s) = civil(now() as i64);
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

fn step(r: &mut LlamaReport, o: &LlamaOpt, msg: &str) -> Result<(), String> {
    r.steps.push(msg.to_string());
    let p = Progress {
        state: "installing".into(),
        msg: msg.to_string(),
        dest: r.dest.clone(),
        ..snapshot_of(o)
    };
    fetch::save_status(&o.status, &p).map_err(|e| format!("进度写不下去：{e}"))
}

fn snapshot_of(o: &LlamaOpt) -> Progress {
    Progress {
        url: format!("llama.cpp {}", o.ver),
        dest: o
            .root
            .join(format!("llama-{}", o.ver))
            .display()
            .to_string(),
        ..Default::default()
    }
}

/// "已有即不动"该看哪里：先看要落地的这个根目录，只有根目录就是本机默认的 `~/llama.cpp` 时
/// 才再问一次全局发现（`$LLAMA_BIN`／别处的 llama-b*）。否则向导指到干净目录也会被本机已有的包短路，
/// E3「空环境一键装」就永远验不到真链路。
fn already_there(o: &LlamaOpt, dest: &Path) -> Option<String> {
    let bin = dest.join(if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    });
    if bin.is_file() {
        return Some(dest.display().to_string());
    }
    if o.root == home().join("llama.cpp") {
        return srv::llama_server_bin().and_then(|b| b.parent().map(|p| p.display().to_string()));
    }
    None
}

/// 装 llama.cpp：已有即不动 → 本地包 → 按镜像表下载 → 解包 → 落地 → chmod → 自检。
/// 每一步都往 `o.status` 写进度；失败一律带原因返回，不静默降级。
pub fn install_llama(o: &LlamaOpt) -> Result<LlamaReport, String> {
    let dest = o.root.join(format!("llama-{}", o.ver));
    if let Some(dir) = already_there(o, &dest) {
        let mut r = LlamaReport::new("已存在不动");
        r.dest = dir.clone();
        r.steps
            .push(format!("已存在：{dir}（不动它，要换版本就先删掉这个目录）"));
        let _ = fetch::save_status(
            &o.status,
            &Progress {
                state: "exists".into(),
                msg: r.steps[0].clone(),
                ..snapshot_of(o)
            },
        );
        return Ok(r);
    }
    let local_tar = o.tar.clone().or_else(|| {
        let t = o.root.join("llama.tar.gz");
        if t.is_file() { Some(t) } else { None }
    });
    let mut r = LlamaReport::new(if local_tar.is_some() {
        "用本地包"
    } else {
        "下载"
    });
    r.dest = dest.display().to_string();
    r.dry_run = o.dry_run;

    // 下载与解包一律关在这个临时目录里，装完删掉。本地包那条路径尤其不能就地解包——
    // 它的母目录常常就是 ~/llama.cpp 本身。
    let work = o.root.join(".install-tmp");
    let pkg = work.join("pkg");
    let x = work.join("x");
    if !o.dry_run {
        std::fs::create_dir_all(&work)
            .map_err(|e| format!("建临时目录 {} 失败：{e}", work.display()))?;
    }
    if let Some(t) = &local_tar {
        if !t.is_file() {
            return Err(format!("找不到 {}", t.display())); // install.sh:205 原话
        }
        step(&mut r, o, &format!("用本地包 {}", t.display()))?; // :206
        if !o.dry_run {
            std::fs::copy(t, &pkg).map_err(|e| format!("把 {} 取过来失败：{e}", t.display()))?; // :207
        }
    } else {
        let (mirror, asset) = resolve_asset(&o.ver)?;
        let url = download_url(&mirror, &o.ver, &asset);
        let mlabel = if mirror.is_empty() {
            "GitHub 直连".to_string()
        } else {
            mirror.clone()
        };
        r.mirror = mlabel.clone();
        r.asset = asset.clone();
        r.url = url.clone();
        step(&mut r, o, &format!("下载 {asset}\n走镜像 {mlabel}"))?; // :240
        if o.dry_run {
            step(
                &mut r,
                o,
                &format!(
                    "（只探测）将下到 {} 再解到 {}",
                    pkg.display(),
                    dest.display()
                ),
            )?;
            let _ = fetch::save_status(
                &o.status,
                &Progress {
                    state: "planned".into(),
                    msg: "只探测，未下载".into(),
                    ..snapshot_of(o)
                },
            );
            return Ok(r);
        }
        let f = fetch::fetch(&FetchOpt {
            url,
            dest: pkg.clone(),
            status: o.status.clone(),
            max_time_secs: o.max_time_secs,
            overwrite: true,
        })?;
        step(&mut r, o, &format!("下载完成 {} 字节", f.got_bytes))?; // :246（安装器只报 du -h，这里给准确字节）
        // install.sh:244-245 会 cp -a 覆盖 ~/llama.cpp/llama.tar.gz；这里守 E4「不改已有文件」：
        // 已存在就沿用不覆盖，并说明。属明确批准的差异，登记在 99 G 组。
        let keep = o.root.join("llama.tar.gz");
        step(
            &mut r,
            o,
            &if keep.is_file() {
                format!("已有本地包 {}（沿用，不覆盖）", keep.display())
            } else {
                match std::fs::copy(&pkg, &keep) {
                    Ok(_) => format!("已留一份在 {}（下次可离线装）", keep.display()),
                    Err(e) => format!("留包失败（不影响安装）：{e}"),
                }
            },
        )?;
    }

    if o.dry_run {
        let _ = fetch::save_status(
            &o.status,
            &Progress {
                state: "planned".into(),
                msg: "只探测，未落盘".into(),
                ..snapshot_of(o)
            },
        );
        return Ok(r);
    }

    unpack(&pkg, &x, &mut r, o)?;
    let srv_src =
        find_first(&x, "llama-server").ok_or_else(|| "包里没找到 llama-server".to_string())?; // install.sh:256-257
    let src = srv_src
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or(x.clone());
    std::fs::create_dir_all(&o.root).map_err(|e| format!("建 {} 失败：{e}", o.root.display()))?;
    if dest.exists() {
        let aside = format!("{}.old-{}", dest.display(), ts()); // install.sh:261
        std::fs::rename(&dest, Path::new(&aside))
            .map_err(|e| format!("把旧的挪到 {aside} 失败：{e}"))?;
        step(&mut r, o, &format!("原有目录不覆盖，挪去 {aside}"))?;
    }
    std::fs::rename(&src, &dest).map_err(|e| format!("移动到 {} 失败：{e}", dest.display()))?; // :262
    let chomked = chmod_exec(&dest); // :263
    step(
        &mut r,
        o,
        &format!(
            "llama.cpp 装到 {}（抬起可执行位 {} 个文件）",
            dest.display(),
            chomked
        ),
    )?;
    std::fs::remove_dir_all(&work).ok(); // install.sh:264 rm -rf "$TMP"：只删自己建的临时目录

    let bin = dest.join(if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    });
    // install.sh:274 取的是 `--version` 的 2>&1 首行，所以 stdout 空时退回 stderr
    r.version_line = match Command::new(&bin).arg("--version").output() {
        Ok(o) => {
            let out = first_line(String::from_utf8_lossy(&o.stdout).into_owned());
            if out.is_empty() {
                first_line(String::from_utf8_lossy(&o.stderr).into_owned())
            } else {
                out
            }
        }
        Err(_) => String::new(),
    };
    // install.sh:277-283：libggml-cuda.so 有 not found 就是要装同版本 CUDA Toolkit
    let libcuda = dest.join(if cfg!(target_os = "macos") {
        "libggml-cuda.dylib"
    } else {
        "libggml-cuda.so"
    });
    r.cuda_note = match Command::new("ldd").arg(&libcuda).output() {
        Ok(o) => {
            let miss: Vec<String> = String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| l.contains("not found"))
                .map(|l| l.trim().to_string())
                .collect();
            if miss.is_empty() {
                "CUDA 库依赖齐全".into()
            } else {
                format!(
                    "libggml-cuda 有依赖没找到（多半是 CUDA 运行库）：{}；新机要先装同版本 CUDA Toolkit，否则只能跑 CPU",
                    miss.join("；")
                )
            }
        }
        Err(_) => "没跑成 ldd，CUDA 依赖没查".into(),
    };
    let _ = fetch::save_status(
        &o.status,
        &Progress {
            state: "done".into(),
            msg: format!("装好：{}", r.version_line),
            ..snapshot_of(o)
        },
    );
    Ok(r)
}

/// `install.sh:249-254`：开头两个字节是 `PK` 就按 zip 走 unzip，否则 tar；都不是就报原话。
fn unpack(pkg: &Path, into: &Path, r: &mut LlamaReport, o: &LlamaOpt) -> Result<(), String> {
    std::fs::create_dir_all(into).map_err(|e| format!("建 {} 失败：{e}", into.display()))?;
    let mut head = [0u8; 2];
    let is_zip = std::fs::File::open(pkg)
        .and_then(|mut f| {
            use std::io::Read;
            f.read_exact(&mut head).map(|_| head == *b"PK")
        })
        .unwrap_or(false);
    let (cmd, args) = if is_zip {
        if which("unzip").is_none() {
            return Err("需要 unzip 解开：sudo apt install -y unzip".to_string());
        }
        (
            "unzip",
            vec![
                "-q".to_string(),
                pkg.display().to_string(),
                "-d".to_string(),
                into.display().to_string(),
            ],
        )
    } else {
        (
            "tar",
            vec![
                "xf".to_string(),
                pkg.display().to_string(),
                "-C".to_string(),
                into.display().to_string(),
            ],
        )
    };
    let ok = Command::new(cmd)
        .args(&args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return Err(if is_zip {
            "解压失败".into()
        } else {
            "解压失败（既不是 tar 也不是 zip）".into()
        }); // :251/:254 原话
    }
    step(
        r,
        o,
        &format!(
            "解开 {}（{}）",
            if is_zip { "zip" } else { "tar" },
            pkg.display()
        ),
    )?;
    Ok(())
}

fn find_first(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let rd = match std::fs::read_dir(&d) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_file() && p.file_name().map(|n| n == name).unwrap_or(false) {
                return Some(p);
            }
            if p.is_dir() {
                stack.push(p);
            }
        }
    }
    None
}

/// `install.sh:263` 的 `chmod +x llama-* ggml-*`（Windows 没有这个位，返回 0 并说明）。
fn chmod_exec(dir: &Path) -> usize {
    if cfg!(windows) {
        return 0;
    }
    use std::os::unix::fs::PermissionsExt;
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            let name = p
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if (name.starts_with("llama-") || name.starts_with("ggml-")) && p.is_file() {
                if let Ok(m) = std::fs::metadata(&p) {
                    let mut mode = m.permissions().mode();
                    mode |= 0o111;
                    if std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).is_ok() {
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 镜像表与安装器逐字相同_顺序也不能变() {
        assert_eq!(
            MIRRORS,
            &[
                "https://mirror.ghproxy.com/",
                "https://mirror.ghproxy.net/",
                "https://ghproxy.net/",
                "https://ghfast.top/",
                ""
            ]
        );
        assert_eq!(LLAMA_REPO, "ggml-org/llama.cpp");
        assert_eq!(LLAMA_VER_DEFAULT, "b11840");
    }

    #[test]
    fn 下载来源表_每样东西都有国内和国外两条路() {
        let ss = sources();
        assert_eq!(ss.len(), 8, "八类东西一类不能少");
        for k in [
            "llama",
            "comfy",
            "sillytavern",
            "kobold",
            "opencode",
            "node",
            "models",
            "apt",
        ] {
            assert!(ss.iter().any(|s| s.key == k), "缺 {k} 的来源");
        }
        for s in &ss {
            assert!(
                !s.domestic.is_empty() && !s.foreign.is_empty(),
                "{} 得国内、国外都给",
                s.label
            );
            assert!(!s.note.is_empty(), "{} 得有一句说明", s.label);
            for u in s.domestic.iter().chain(s.foreign.iter()) {
                assert!(
                    u.starts_with("https://"),
                    "{} 的地址不是 https：{u}",
                    s.label
                );
            }
        }
        let llama = ss.iter().find(|s| s.key == "llama").unwrap();
        assert!(
            llama.domestic.iter().any(|u| u.contains("gh-proxy.com")),
            "本机实测能通的那个加速前缀要写进表里"
        );
    }

    #[test]
    fn 兜底命名四个_顺序照安装器() {
        let v = asset_fallbacks("b11840");
        assert_eq!(
            v,
            vec![
                "llama-b11840-bin-ubuntu-cuda-13.4-x64.zip",
                "llama-b11840-bin-ubuntu-cuda-13.2-x64.zip",
                "llama-b11840-bin-ubuntu-cuda-12.4-x64.zip",
                "llama-b11840-bin-ubuntu-cuda-13.4-x64.tar.gz"
            ]
        );
    }

    #[test]
    fn 资产名挑选_同安装器的排序() {
        let names = vec![
            "llama-b11840-bin-ubuntu-cuda-12.4-x64.zip".to_string(),
            "llama-b11840-bin-ubuntu-cuda-13.4-x64.zip".to_string(),
            "llama-b11840-bin-ubuntu-cuda-13.4-x64.tar.gz".to_string(),
            "llama-b11840-bin-ubuntu-hcpu-x64.tar.gz".to_string(),
            "llama-b11840-bin-win-cuda-x64.zip".to_string(),
        ];
        // 带 13 的优先，其次非 zip（安装器 p.sort 的第二个键就是 endswith .zip）
        assert_eq!(
            pick_asset(&names).unwrap(),
            "llama-b11840-bin-ubuntu-cuda-13.4-x64.tar.gz"
        );
        // 一个都不合口径时必须给空，不许瞎挑一个 Windows 包
        assert_eq!(pick_asset(&["llama-b1-win-x64.zip".to_string()]), None);
    }

    #[test]
    fn 从真实结构的_release_json_取名() {
        let json = r#"{"tag_name":"b11840","assets":[{"name":"a.zip"},{"name":"llama-b11840-bin-ubuntu-cuda-13.4-x64.tar.gz"}]}"#;
        assert_eq!(release_asset_names(json).len(), 2);
        assert_eq!(
            pick_asset(&release_asset_names(json)).unwrap(),
            "llama-b11840-bin-ubuntu-cuda-13.4-x64.tar.gz"
        );
        assert!(
            release_asset_names("不是 json").is_empty(),
            "坏 JSON 要空着走第二步，不能报错说没有组件"
        );
    }

    #[test]
    fn 下载地址拼接_含直连空镜像() {
        assert_eq!(
            download_url("https://ghfast.top/", "b11840", "x.tar.gz"),
            "https://ghfast.top/https://github.com/ggml-org/llama.cpp/releases/download/b11840/x.tar.gz"
        );
        assert_eq!(
            download_url("", "b11840", "x.tar.gz"),
            "https://github.com/ggml-org/llama.cpp/releases/download/b11840/x.tar.gz"
        );
    }

    #[test]
    fn 已存在时不动它_连只探测也不下载() {
        // 这条测的是"绝不覆盖已有运行包"——真机有 llama.cpp，判定必须走 short-circuit 分支
        if srv::llama_server_bin().is_none() {
            return; // 空环境的机器上跳过，改由下面那条测计划分支
        }
        let dir = std::env::temp_dir().join(format!("sb-install-keep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let r = install_llama(&LlamaOpt {
            root: home().join("llama.cpp"),
            ver: llama_ver(),
            tar: None,
            dry_run: true,
            status: dir.join("st.json"),
            max_time_secs: 1,
        })
        .unwrap();
        assert_eq!(r.action, "已存在不动");
        assert!(r.steps[0].contains("不动它"), "要给原话：{}", r.steps[0]);
        assert!(r.url.is_empty(), "已有包时不许出现下载地址");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn 只探测不落盘() {
        let dir = std::env::temp_dir().join(format!("sb-install-dry-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let st = dir.join("st.json");
        // 指定一个不存在的根目录当空环境；tar 给一个真在的假包，测"用本地包"这条计划
        let fake = dir.join("llama.tar.gz");
        std::fs::write(&fake, b"not a real package").unwrap();
        let r = install_llama(&LlamaOpt {
            root: dir.join("empty-root"),
            ver: "b99999".into(),
            tar: Some(fake.clone()),
            dry_run: true,
            status: st.clone(),
            max_time_secs: 1,
        })
        .map(|r| (r.action, r.steps));
        match r {
            Ok((action, steps)) => {
                assert_eq!(action, "用本地包");
                assert!(steps.iter().any(|s| s.contains("用本地包")));
                assert!(
                    !dir.join("empty-root/llama-b99999").exists(),
                    "只探测不许建出目标目录"
                );
            }
            Err(e) => panic!("本地包这条计划不该连网：{e}"),
        }
        let p = fetch::load_status(&st).unwrap();
        assert!(
            matches!(p.state.as_str(), "planned" | "installing"),
            "状态得是计划态：{}",
            p.state
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn 组件表七项齐_且只有运行包能自己装() {
        let s = status();
        let keys: Vec<&str> = s.iter().map(|x| x.key).collect();
        for k in [
            "llama", "kobold", "st", "comfy", "opencode", "python3", "curl",
        ] {
            assert!(keys.contains(&k), "缺组件 {k}：{keys:?}");
        }
        assert_eq!(
            s.iter().filter(|x| x.installable).count(),
            1,
            "老安装器只装了 llama.cpp，别的都不许给【安装】按钮"
        );
        assert!(
            s.iter()
                .all(|x| x.verified_here == cfg!(target_os = "linux"))
        );
    }

    #[test]
    fn 缺件必须有原因_不许静默() {
        for x in status() {
            if !x.installed {
                assert!(!x.reason.is_empty(), "{} 没装却没给原因", x.label);
                assert!(!x.fix.is_empty(), "{} 没装却没说下一步做什么", x.label);
            }
        }
    }

    #[test]
    fn 空目录里找不到_llama_server() {
        let dir = std::env::temp_dir().join(format!("sb-install-find-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(find_first(&dir, "llama-server").is_none());
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/b/llama-server"), b"x").unwrap();
        assert!(
            find_first(&dir, "llama-server").is_some(),
            "安装包的 llama-server 在两层深目录里也要找到"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
