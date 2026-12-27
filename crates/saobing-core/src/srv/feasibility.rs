//! feasibility（由 srv.rs 拆出）
use super::*;

// ---------------------------------------------------------------- 引擎可行性闸门

#[derive(Debug, Clone, Serialize)]
pub struct Feasible {
    pub vram_mib: u64,
    pub ram_mib: u64,
    pub ok: bool,
    pub why: String,
    pub basis: String,
}

pub(super) fn ok_points(paths: &Paths, model: &Path) -> Vec<CtxPoint> {
    let base = model
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let own = store::import_ctx_profiles(&paths.ctx_profiles());
    let profiles = match own {
        Ok((rows, _)) if !rows.is_empty() => rows,
        _ => store::import_ctx_profiles(&paths::legacy().ctx_profiles)
            .map(|x| x.0)
            .unwrap_or_default(),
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
    let size_mib = std::fs::metadata(path)
        .map(|m| m.len() as f64)
        .unwrap_or(0.0)
        / (1024.0 * 1024.0);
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
        // QCK-312：Basalt 是自适应引擎（专家可放内存、fit-max-tokens、vram-reserve 700），
        // 13800 只是上界参考，不作硬闸；ok 恒 true，实际装不装得下由引擎自身判定并报错。
        let vram_mib = 13800.0;
        let low_free = free_mib < 700.0;
        return Feasible {
            vram_mib: vram_mib as u64,
            ram_mib: 0,
            ok: true,
            why: format!(
                "Basalt 自适应占用（专家可放内存、fit-max-tokens）：上界参考 {:.0} MiB / 空闲 {:.0} MiB，实际由引擎判定{}",
                vram_mib,
                free_mib,
                if low_free {
                    "；空闲极低，可能启动失败"
                } else {
                    ""
                }
            ),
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
                    why: format!(
                        "显存 {:.0} MiB / 空闲 {:.0} MiB，{}",
                        vram_mib,
                        free_mib,
                        if ok { "够" } else { "不够" }
                    ),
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
            arch: String::new(),
            name: String::new(),
            layers: 0,
            head_dim: 0,
            kvh: 0,
            train_ctx: 0,
            key_length: 0,
            value_length: 0,
            kv_layers: 0,
            multimodal: false,
            tensors: 0,
            expert_count: 0,
        };
        let weights = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let ok = ok_points(paths, path);
        let est = meta::vram_estimate(
            weights,
            meta_m.as_ref().unwrap_or(&empty),
            ctx,
            cache,
            &ok,
            moe,
            moe_cache,
        );
        vram_mib = est.bytes as f64 / (1024.0 * 1024.0);
        ram_mib = if moe.unwrap_or(true) && scan::is_moe_model(path) {
            size_mib * 0.88
        } else {
            0.0
        };
        basis = if est.measured {
            "vram_estimate 实测档案（这个 ctx 实测过）".to_string()
        } else {
            "vram_estimate 公式估算（这个 ctx 没实测过）".to_string()
        };
    }
    let mut why: Vec<String> = Vec::new();
    if vram_mib <= free_mib - 700.0 {
        why.push(format!(
            "显存 {:.0} MiB / 空闲 {:.0} MiB，够",
            vram_mib, free_mib
        ));
    } else {
        why.push(format!(
            "显存还差 {} MiB（需 {:.0}，空闲只剩 {:.0}）",
            (vram_mib - (free_mib - 700.0)) as i64,
            vram_mib,
            free_mib
        ));
    }
    if ram_mib > 0.0 {
        if ram_mib <= avail_mib - 3072.0 {
            why.push(format!(
                "内存 {:.0} MiB / 可用 {:.0} MiB，够",
                ram_mib, avail_mib
            ));
        } else {
            why.push(format!(
                "内存还差 {} MiB（需 {:.0}，可用只剩 {:.0}）",
                (ram_mib - (avail_mib - 3072.0)) as i64,
                ram_mib,
                avail_mib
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
    let Ok(rd) = std::fs::read_dir(&base) else {
        return (String::new(), String::new());
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            n.ends_with(".json") && !n.ends_with(".bak")
        })
        .collect();
    files.sort();
    let want = crate::store::abspath_str(path);
    for fn_path in files {
        let Ok(txt) = std::fs::read_to_string(&fn_path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<Value>(&txt) else {
            continue;
        };
        let Some(mut d) = v.as_object().cloned() else {
            continue;
        };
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
        let _ = std::fs::write(
            &out,
            serde_json::to_string_pretty(&Value::Object(d.clone())).unwrap_or_default(),
        );
        let cwd = d
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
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
    let mut s =
        TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.min(5000).max(1)))
            .map_err(|e| format!("连 127.0.0.1:{port} 失败：{e}"))?;
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nAccept: */*\r\n\r\n"
    );
    s.write_all(req.as_bytes())
        .map_err(|e| format!("发请求失败：{e}"))?;
    let mut buf = Vec::new();
    s.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(1))))
        .map_err(|e| format!("设超时失败：{e}"))?;
    let _ = s.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse::<u16>().ok())
        .ok_or_else(|| {
            format!(
                "127.0.0.1:{port}{path} 回的东西不像 HTTP：{}",
                text.chars().take(80).collect::<String>()
            )
        })?;
    let body = text
        .rsplit_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    Ok((status, body))
}

pub fn http_post(
    port: u16,
    path: &str,
    body: &Value,
    timeout_ms: u64,
) -> Result<(u16, String), String> {
    let text = serde_json::to_string(body).map_err(|e| format!("请求体序列化失败：{e}"))?;
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s =
        TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.min(5000).max(1)))
            .map_err(|e| format!("连 127.0.0.1:{port} 失败：{e}"))?;
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
Content-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    s.write_all(req.as_bytes())
        .map_err(|e| format!("发请求失败：{e}"))?;
    s.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(1))))
        .map_err(|e| format!("设超时失败：{e}"))?;
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse::<u16>().ok())
        .ok_or_else(|| {
            format!(
                "127.0.0.1:{port}{path} 回的东西不像 HTTP：{}",
                text.chars().take(80).collect::<String>()
            )
        })?;
    let body = text
        .rsplit_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    Ok((status, body))
}
