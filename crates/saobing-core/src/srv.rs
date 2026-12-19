//! 起停模型服务。口径照当前 `llama-console.py:796-1685`：
//! llama-server／KoboldCpp／Strata／Basalt 四种引擎、引擎可行性闸门、壁纸与 ComfyUI 让路、
//! 服务表巡检。这里只碰本应用自己的目录；旧版的 state 文件依旧只读。

use crate::meta::{self, CtxPoint};
use crate::paths::{self, Paths};
use crate::scan;
use crate::store::{self, ServiceRecord};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod engines;
mod feasibility;
mod lifecycle;
mod process;
pub use engines::*;
pub use feasibility::*;
pub use lifecycle::*;
pub use process::*;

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
        assert_eq!(
            st.ver, "1.123",
            "1.123 要排在 1.9 前面，且新目录没有 cublas 就报无"
        );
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
        std::fs::write(
            ad.join("b.desktop"),
            "[Desktop Entry]\nExec=/usr/bin/linux-wallpaper -f x\n",
        )
        .unwrap();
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
        let other =
            json!({"custom_source": home.join("other.strata").display().to_string(), "port": 1});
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
    let exe = if cfg!(windows) {
        "nvidia-smi.exe"
    } else {
        "nvidia-smi"
    };
    let Ok(o) = Command::new(exe)
        .args([
            "--query-compute-apps=pid,process_name,used_memory",
            "--format=csv,noheader,nounits",
        ])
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
    gpu_tenants()
        .iter()
        .filter(|t| t.pid == pid)
        .map(|t| t.mib)
        .sum()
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
    Some(KoboldInfo {
        ver,
        cuda: dir.join("koboldcpp_cublas.so").is_file(),
        dir,
        py,
    })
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
