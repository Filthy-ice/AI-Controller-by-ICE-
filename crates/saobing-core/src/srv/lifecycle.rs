//! lifecycle（由 srv.rs 拆出）
use super::*;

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
            path: path.into(),
            port,
            ctx,
            ngl,
            alias: String::new(),
            force: false,
            cache: None,
            engine: None,
            moe: None,
            moe_cache: 4096,
            expert_vram: None,
            vram_reserve_mib: None,
            expert_cache: None,
            basalt_ram_reserve_mib: None,
        }
    }
}

#[derive(Debug)]
pub struct StartOut {
    pub record: ServiceRecord,
    pub msg: String,
}

pub(super) fn basename(p: &Path) -> String {
    p.file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(super) fn stem_of(p: &Path) -> String {
    p.file_stem()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(super) fn prune_and_save(paths: &Paths, state: &mut store::State) -> Result<(), String> {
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
    paths
        .ensure()
        .map_err(|e| format!("建本软件目录失败：{e}"))?;
    let home = paths.home.clone();
    let path = &spec.path;
    let port = spec.port;
    let ctx = spec.ctx;
    let mut ngl = spec.ngl;
    let (prefs, _note) = store::load_prefs(&paths.prefs());
    let mut cache = spec
        .cache
        .clone()
        .or_else(|| prefs.kv_cache.clone())
        .unwrap_or_else(|| "f16".into());
    if !matches!(cache.as_str(), "f16" | "q8_0" | "q4_0") {
        cache = "f16".into();
    }
    let mut engine_s = spec
        .engine
        .clone()
        .or_else(|| prefs.engine.clone())
        .unwrap_or_else(|| "llama".into());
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
            arch: "qwen4".into(),
            name: stem_of(path),
            layers: 0,
            head_dim: 0,
            kvh: 0,
            train_ctx: 1048576,
            key_length: 0,
            value_length: 0,
            kv_layers: 0,
            multimodal: false,
            tensors: 0,
            expert_count: 0,
        };
    } else if is_basalt {
        meta_m = meta::Meta {
            arch: "qwen4".into(),
            name: stem_of(path),
            layers: 0,
            head_dim: 0,
            kvh: 0,
            train_ctx: 262144,
            key_length: 0,
            value_length: 0,
            kv_layers: 0,
            multimodal: false,
            tensors: 0,
            expert_count: 0,
        };
    } else {
        meta_m =
            scan::meta_cached(path).ok_or_else(|| "不是可被 llama.cpp 读取的 GGUF".to_string())?;
    }
    let q4gguf = !is_pack && engine == Engine::Llama && meta_m.arch.starts_with("qwen4");
    if q4gguf && cache == "f16" {
        cache = "q8_0".into();
    }
    let kb = if engine == Engine::Kobold {
        Some(kobold_state_at(&home))
    } else {
        None
    };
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
            return Err(
                "没找到编译好的 KoboldCpp：需要 koboldcpp.py 和 koboldcpp_*.so（只有源码不算）"
                    .into(),
            );
        }
    }
    if engine == Engine::Strata && !strata_state_at(&home).installed {
        return Err(
            "没找到 Strata：可执行文件不存在或跑不起来（strata --version 探测失败）".into(),
        );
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
            return Err(format!(
                "Basalt 口径装不下：{}（勾'强行启动'可忽略）",
                fe.why
            ));
        }
    } else if engine == Engine::Strata && !is_pack {
        let fe = engine_feasible(paths, "strata", path, ctx, &cache, None, moe_cache);
        if !fe.ok && !spec.force {
            return Err(format!(
                "Strata 口径装不下：{}（勾'强行启动'可忽略）",
                fe.why
            ));
        }
    } else if q4gguf {
        let fe = engine_feasible(paths, "llama", path, ctx, &cache, None, moe_cache);
        if !fe.ok && !spec.force {
            return Err(format!(
                "Qwen4 GGUF 口径装不下：{}（勾'强行启动'可忽略）",
                fe.why
            ));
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
            return Err(
                "编码器（bge-m3）请用 llama.cpp 引擎运行：Strata 是给大模型留内存用的，不是给它的"
                    .into(),
            );
        }
        let (alive, qn) = comfy_queue();
        if alive && qn > 0 {
            return Err(format!(
                "ComfyUI 正在出图（队列 {qn}），等它跑完或到 ComfyUI 页手动停，再启动 Strata"
            ));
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
        .or_else(|| {
            std::env::var("BASALT_RAM_RESERVE_MIB")
                .ok()
                .and_then(|s| s.trim().parse::<i64>().ok())
        })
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
                    prefs
                        .rest
                        .get("strata_vram_reserve_mib")
                        .and_then(|v| v.as_i64())
                        .filter(|v| *v >= 0)
                        .unwrap_or(2048) as u64,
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
                    "--engine".into(),
                    "strata".into(),
                    "--config".into(),
                    cfg,
                    "--port".into(),
                    port.to_string(),
                ];
                cwd = Some(ctrl);
            } else {
                cmd = vec![
                    strata_bin_at(&home).display().to_string(),
                    "launch".into(),
                    "--model-path".into(),
                    path.display().to_string(),
                    "--port".into(),
                    port.to_string(),
                    "--access".into(),
                    "local".into(),
                    "--context".into(),
                    ctx.to_string(),
                    "--kv".into(),
                    match cache.as_str() {
                        "q8_0" => "int8",
                        "q4_0" => "q4_0",
                        "f16" => "fp16",
                        _ => "int8",
                    }
                    .into(),
                    "--mtp".into(),
                    "off".into(),
                    "--yes".into(),
                    "--no-tui".into(),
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
            let vision = std::env::var("BASALT_VISION")
                .unwrap_or_else(|_| "cpu".into())
                .trim()
                .to_lowercase();
            if !vision.is_empty() && vision != "off" {
                cmd.extend(["--vision".into(), vision]);
            }
            cwd = Some(home.clone());
        }
        Engine::Kobold => {
            let kb = kb.clone().unwrap_or_default();
            cmd = vec![
                kobold_python(),
                kb.py.clone(),
                "--model".into(),
                path.display().to_string(),
                "--port".into(),
                port.to_string(),
                "--host".into(),
                "127.0.0.1".into(),
                "--contextsize".into(),
                ctx.to_string(),
                "--gpulayers".into(),
                ngl.to_string(),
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
            let lbin = if q4gguf {
                llama_bin_qwen4_at(&home)
            } else {
                llama_bin_at(&home)
            };
            q4_ncmoe = if ctx <= 32768 {
                16
            } else if ctx <= 131072 {
                18
            } else {
                20
            };
            cmd = vec![
                lbin.join("llama-server").display().to_string(),
                "-m".into(),
                path.display().to_string(),
                "--alias".into(),
                alias_val.clone(),
                "-ngl".into(),
                ngl.to_string(),
                "-c".into(),
                ctx.to_string(),
                "--host".into(),
                "127.0.0.1".into(),
                "--port".into(),
                port.to_string(),
            ];
            if embed {
                cmd.extend([
                    "--embedding".into(),
                    "--pooling".into(),
                    "mean".into(),
                    "-b".into(),
                    "2048".into(),
                    "-ub".into(),
                    "2048".into(),
                ]);
            }
            if cache != "f16" {
                cmd.extend([
                    "--cache-type-k".into(),
                    cache.clone(),
                    "--cache-type-v".into(),
                    cache.clone(),
                ]);
            }
            if q4gguf {
                cmd.extend([
                    "-ncmoe".into(),
                    q4_ncmoe.to_string(),
                    "-ot".into(),
                    "per_layer_token_embd=CPU".into(),
                    "--jinja".into(),
                ]);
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
    drop(lf);
    let mut c = Command::new(&cmd[0]);
    c.args(&cmd[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = &cwd {
        c.current_dir(d);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    let mut child = c.spawn().map_err(|e| format!("启动失败：{e}"))?;
    let pid = child.id();
    if let Some(out) = child.stdout.take() {
        crate::logs::spawn_pump(out, log.clone());
    }
    if let Some(err) = child.stderr.take() {
        crate::logs::spawn_pump(err, log.clone());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut record = ServiceRecord {
        path: path.display().to_string(),
        file: basename(path),
        alias: if spec.alias.is_empty() {
            meta_m.name.clone()
        } else {
            spec.alias.clone()
        },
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
        vram_reserve_mib: if engine == Engine::Strata {
            vram_reserve
        } else {
            spec.vram_reserve_mib
        },
        stopped_apps: if engine == Engine::Strata {
            Some(stopped_apps.clone())
        } else {
            None
        },
        predict: total_bytes,
        multimodal: meta_m.multimodal,
        model_id: if q4gguf {
            let a = if spec.alias.is_empty() {
                meta_m.name.clone()
            } else {
                spec.alias.clone()
            };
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
                waited as i64,
                log.display()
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
            return Err(format!(
                "Basalt {} 秒没就绪（看日志 {}），已把它停掉",
                waited as i64,
                log.display()
            ));
        }
    }
    let mut extra = if cache == "f16" {
        String::new()
    } else {
        format!("，KV {cache}")
    };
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
            match cache.as_str() {
                "q8_0" => "int8",
                "q4_0" => "q4_0",
                "f16" => "fp16",
                _ => "int8",
            }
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
        let vision = std::env::var("BASALT_VISION")
            .unwrap_or_else(|_| "cpu".into())
            .trim()
            .to_lowercase();
        if !vision.is_empty() && vision != "off" {
            extra += "，视觉 CPU 模式（不占显存）";
        }
    }
    let msg = if embed {
        format!(
            "编码器 {} 已启动 :{port}（权重在 CPU，-ngl 0；会占用少量 CUDA 上下文；日志 {}）",
            basename(path),
            log.display()
        )
    } else {
        format!(
            "已启动 {} :{port}{extra}（日志 {}）",
            basename(path),
            log.display()
        )
    };
    let _ = scale;
    Ok(StartOut { record, msg })
}

// ---------------------------------------------------------------- 停止

pub(super) fn wait_dead(pid: u32) -> bool {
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
        return (
            true,
            "远程模型不是本地进程，不需要停止；可在「本地模型」页的远程模型列表里删除".into(),
        );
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
            extra += &format!(
                "（端口 {} 还没释放，去日志页看 srv-{}.log）",
                s.port, s.port
            );
        }
    }
    if is_strata {
        let apps = s.stopped_apps.clone().unwrap_or_default();
        let others_alive = {
            let _g = svc_state_lock().lock().unwrap_or_else(|e| e.into_inner());
            let st = store::load_state(&paths.state()).0;
            st.servers
                .values()
                .any(|x| x.engine == "strata" && pid_alive(x.pid))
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
        let Some(mut s) = st.servers.get(&k).cloned() else {
            continue;
        };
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
                ready = got
                    .and_then(Value::as_array)
                    .map(|a| !a.is_empty())
                    .unwrap_or(false);
            }
        }
        let (mut busy, mut used, mut nctx) = (false, 0u64, 0u64);
        if ready {
            if let Ok((200, body)) = http_get(s.port, "/slots", 1500) {
                if let Ok(Value::Array(slots)) = serde_json::from_str::<Value>(&body) {
                    for sl in &slots {
                        if sl
                            .get("is_processing")
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                            || sl.get("state").and_then(Value::as_str) == Some("processing")
                        {
                            busy = true;
                        }
                        let u = sl
                            .get("n_prompt_tokens")
                            .and_then(Value::as_i64)
                            .or_else(|| sl.get("prompt_tokens").and_then(Value::as_i64))
                            .or_else(|| sl.get("ctx_used").and_then(Value::as_i64))
                            .unwrap_or(0)
                            .max(0) as u64;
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
            proc_tree_pids(s.pid)
                .iter()
                .map(|p| mem.get(p).copied().unwrap_or(0))
                .sum()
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
