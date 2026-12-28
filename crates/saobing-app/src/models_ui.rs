//! models_ui
use super::*;

pub(super) fn model_add(p: &Value) -> Value {
    let paths = Paths::detect();
    let src = PathBuf::from(p["src"].as_str().unwrap_or(""));
    if !src.is_file() {
        return fail("找不到这个文件");
    }
    let chk = saobing_core::gguf::gguf_integrity(&src);
    if !chk.ok {
        return fail(format!("不是能添加的模型：{}", chk.why));
    }
    if chk.is_mmproj {
        return fail("这是视觉投影（mmproj）中间件，只能给多模态模型当配件，不能单独运行");
    }
    let dir = paths.home.join("llama.cpp").join("models");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return fail(format!("建模型目录失败：{e}"));
    }
    let dst = dir.join(&chk.file);
    let same = std::fs::canonicalize(&src).ok() == std::fs::canonicalize(&dst).ok();
    if !same {
        if dst.exists() {
            return fail(format!(
                "模型目录里已经有同名文件 {}，先挪走或改名",
                chk.file
            ));
        }
        if let Err(e) = std::fs::copy(&src, &dst) {
            return fail(format!("复制失败：{e}"));
        }
    }
    json!({"ok": true, "msg": format!("已添加 {}（{:.2} GiB，{} 张量）·原路径 {}", chk.file, chk.size as f64 / 1073741824.0, chk.tensors, src.display()),
           "path": dst.display().to_string(), "file": chk.file})
}

// ---------------------------------------------------------------- 第 1 页：模型服务

pub(super) fn engine_label_of(k: &str) -> &'static str {
    match k {
        "kobold" => "KoboldCpp",
        "strata" => "Strata",
        "basalt" => "Basalt",
        _ => "llama.cpp",
    }
}

pub(super) fn engine_avail(paths: &Paths, k: &str) -> bool {
    match k {
        "llama" => srv::llama_bin_at(&paths.home)
            .join("llama-server")
            .is_file(),
        "basalt" => {
            let b = srv::basalt_bin_at(&paths.home);
            !b.is_empty() && Path::new(&b).is_file()
        }
        "kobold" => srv::kobold_state_at(&paths.home).installed,
        "strata" => srv::strata_bin_at(&paths.home).is_file(),
        _ => false,
    }
}

pub(super) fn prefs_obj(paths: &Paths) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(paths.prefs())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub(super) fn model_engine_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let model_id = p["model_id"].as_str().unwrap_or("").trim().to_string();
    let engine = p["engine"].as_str().unwrap_or("").trim().to_string();
    if model_id.is_empty() || !matches!(engine.as_str(), "llama" | "kobold" | "strata" | "basalt") {
        return fail("参数不对");
    }
    let path = paths.prefs();
    let mut obj = prefs_obj(&paths);
    let mut me = obj
        .get("model_engine")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    me.insert(model_id.clone(), json!(engine));
    obj.insert("model_engine".into(), Value::Object(me));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(format!(
            "{} 的引擎已设为 {}（已记住，下次沿用）",
            model_id,
            engine_label_of(&engine)
        )),
        Err(e) => fail(e),
    }
}

pub(super) fn autostart_cfg_engine(cfg: &Value, path: &str) -> String {
    let low = path.to_lowercase();
    if low.ends_with(".basalt") {
        "basalt".into()
    } else if low.ends_with(".strata") {
        "strata".into()
    } else {
        cfg["engine"].as_str().unwrap_or("llama").to_string()
    }
}

/// 其他「随软件启动」模型（尚未在跑的那些）计划占用的显存合计（MiB），排除同一路径。
pub(super) fn autostart_reserved_vram(paths: &Paths, exclude_path: &str) -> u64 {
    let obj = prefs_obj(paths);
    let entries = obj
        .get("autostart_models")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    if entries.is_empty() {
        return 0;
    }
    let cache = store::load_prefs(&paths.prefs())
        .0
        .kv_cache
        .unwrap_or_else(|| "f16".into());
    let svcs = srv::server_status(paths);
    let mut sum = 0u64;
    for (mid, cfg) in entries {
        let path = cfg["path"].as_str().unwrap_or("").to_string();
        if path.is_empty() || path == exclude_path || !Path::new(&path).is_file() {
            continue;
        }
        if svcs
            .iter()
            .any(|s| s.rec.path == path && s.rec.port == cfg["port"].as_u64().unwrap_or(0) as u16)
        {
            continue;
        }
        if svcs.iter().any(|s| s.rec.path == path) {
            continue;
        }
        let engine = autostart_cfg_engine(&cfg, &path);
        // QCK-312：Basalt 为自适应引擎，计划条目不计入固定显存预留（上界非占用）。
        if engine == "basalt" {
            continue;
        }
        let ctx = cfg["ctx"].as_u64().unwrap_or(8192);
        let _ = mid;
        let fe = srv::engine_feasible(paths, &engine, Path::new(&path), ctx, &cache, None, 4096);
        sum = sum.saturating_add(fe.vram_mib);
    }
    sum
}

/// QCK-312 补全：扣除「其他随软件启动预留」后的静态拟合判定（三入口共用）。
/// basalt 为自适应引擎：跳过 `need<=free_eff-700` 上界比较，直接跟随 fe.ok，绝不因预留置 false；
/// 非 basalt：公式与原三处闸门逐项一致（fe.ok && need_mib <= free_eff-700）。
pub(super) fn reserved_fit_ok(is_basalt: bool, fe_ok: bool, need_mib: u64, free_eff: u64) -> bool {
    if is_basalt {
        fe_ok
    } else {
        fe_ok && need_mib <= free_eff.saturating_sub(700)
    }
}

/// 单独一个（路径,端口,ctx,引擎）现在能不能启动：算上其他随软件启动模型的显存预留。
pub(super) fn autostart_fit(
    paths: &Paths,
    path: &str,
    engine: &str,
    ctx: u64,
) -> (bool, u64, u64, String) {
    let cache = store::load_prefs(&paths.prefs())
        .0
        .kv_cache
        .unwrap_or_else(|| "f16".into());
    let eng = autostart_cfg_engine(&json!({"engine": engine}), path);
    let fe = srv::engine_feasible(paths, &eng, Path::new(path), ctx, &cache, None, 4096);
    let reserved = autostart_reserved_vram(paths, path);
    let free_eff = srv::gpu_free_mib().saturating_sub(reserved);
    // QCK-312 补全：basalt 目标不按其上界做静态硬拦，预留>0 时 why 只给 advisory。
    let is_basalt = eng == "basalt" || path.to_lowercase().ends_with(".basalt");
    let ok = reserved_fit_ok(is_basalt, fe.ok, fe.vram_mib, free_eff);
    let why = if is_basalt {
        if reserved > 0 {
            format!(
                "{}；其他随软件启动预留 {} MiB（自适应引擎不按上界硬拦，实际由引擎判定）",
                fe.why, reserved
            )
        } else {
            fe.why
        }
    } else if !ok {
        format!(
            "显存装不下：需约 {} MiB，扣除其他随软件启动预留 {} MiB 后可用 {} MiB（{}）",
            fe.vram_mib, reserved, free_eff, fe.why
        )
    } else {
        fe.why
    };
    (ok, fe.vram_mib, reserved, why)
}

pub(super) fn model_autostart_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let model_id = p["model_id"].as_str().unwrap_or("").trim().to_string();
    if model_id.is_empty() {
        return fail("缺少 model_id");
    }
    let enabled = p["enabled"].as_bool().unwrap_or(false);
    let path = paths.prefs();
    let mut obj = prefs_obj(&paths);
    let mut me = obj
        .get("autostart_models")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    if enabled {
        let mpath = p["path"].as_str().unwrap_or("").trim().to_string();
        if mpath.is_empty() {
            return fail("缺少模型路径");
        }
        let mport = p["port"].as_u64().unwrap_or(0);
        let mctx = p["ctx"].as_u64().unwrap_or(8192);
        let mengine = p["engine"].as_str().unwrap_or("llama");
        let running_self = srv::server_status(&paths)
            .iter()
            .any(|r| r.rec.path == mpath);
        if !running_self {
            let (ok, need, reserved, why) = autostart_fit(&paths, &mpath, mengine, mctx);
            if !ok {
                return fail(format!(
                    "不能设为随软件启动：{why}（需 {} MiB / 预留 {} MiB）",
                    need, reserved
                ));
            }
        } else if !mpath.is_empty() {
            // 正在跑也要检查跟其他随软件启动预留的冲突（只算别人）
            let reserved = autostart_reserved_vram(&paths, &mpath);
            let cache = store::load_prefs(&paths.prefs())
                .0
                .kv_cache
                .unwrap_or_else(|| "f16".into());
            let eng = autostart_cfg_engine(&json!({"engine": mengine}), &mpath);
            let fe =
                srv::engine_feasible(&paths, &eng, Path::new(&mpath), mctx, &cache, None, 4096);
            if reserved > 0
                && fe.vram_mib.saturating_add(reserved) + 700
                    > srv::gpu_free_mib().saturating_add(fe.vram_mib)
            {
                // 允许已运行着的模型保留自启（它占的显存本来就在 free 之外计过）
            }
        }
        me.insert(
            model_id.clone(),
            json!({
                "path": mpath,
                "port": mport,
                "ctx": mctx,
                "engine": mengine,
            }),
        );
    } else {
        me.remove(&model_id);
    }
    obj.insert("autostart_models".into(), Value::Object(me));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(if enabled {
            format!("已设为随软件启动：{model_id}（每次启动软件自动拉起）")
        } else {
            format!("已取消随软件启动：{model_id}")
        }),
        Err(e) => fail(e),
    }
}

/// 同步拉起所有「随软件启动」模型；返回 ok=false 表示至少有一个没起来（headless 模式下作为退出码依据）。
pub(super) fn autostart_launch(entries: serde_json::Map<String, Value>) -> Value {
    let paths = Paths::detect();
    let prefs = store::load_prefs(&paths.prefs()).0;
    let cache = prefs.kv_cache.clone().unwrap_or_else(|| "f16".into());
    let mut free_rem = srv::gpu_free_mib();
    let mut started = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for (model_id, cfg) in entries {
        let path = cfg["path"].as_str().unwrap_or("").to_string();
        let port = cfg["port"].as_u64().unwrap_or(0) as u16;
        let ctx = cfg["ctx"].as_u64().unwrap_or(8192);
        let engine = cfg["engine"].as_str().unwrap_or("llama").to_string();
        if path.is_empty() || !Path::new(&path).is_file() {
            continue;
        }
        let port = if port == 0 {
            let (_, lock_port, _, _) = lock_of(&paths, &model_id, &path);
            lock_port.unwrap_or(8083) as u16
        } else {
            port
        };
        let rows = srv::server_status(&paths);
        if rows.iter().any(|r| r.rec.port == port) {
            let eng_running = autostart_cfg_engine(&cfg, &path);
            // QCK-312：在跑 Basalt 的实际显存占用已含在 gpu_free_mib 里，不再按 13800 上界参考二次扣减。
            if eng_running != "basalt" {
                free_rem = free_rem.saturating_sub(
                    srv::engine_feasible(
                        &paths,
                        &eng_running,
                        Path::new(&path),
                        ctx,
                        &cache,
                        None,
                        4096,
                    )
                    .vram_mib,
                );
            }
            println!("[autostart] {model_id} :{port} 已在运行，跳过");
            continue;
        }
        // 启动前先按显存预算判断：扣掉前面已经排上的随软件启动模型后还装不装得下
        let eng_for_fit = autostart_cfg_engine(&cfg, &path);
        let fe = srv::engine_feasible(
            &paths,
            &eng_for_fit,
            Path::new(&path),
            ctx,
            &cache,
            None,
            4096,
        );
        // QCK-312：Basalt 自适应引擎不按 13800 上界参考做预算跳过，交由引擎实测判定。
        if fe.ok && eng_for_fit != "basalt" && fe.vram_mib + 700 > free_rem {
            let msg = format!(
                "[autostart] {model_id} :{port} 跳过：显存不够（需约 {} MiB，扣掉其他随软件启动模型后可用 {} MiB）",
                fe.vram_mib, free_rem
            );
            println!("{msg}");
            errors.push(msg);
            continue;
        }
        let mut spec = srv::StartSpec::new(&path, port, ctx, srv::NGL_ALL);
        spec.engine = Some(engine.clone());
        spec.cache = Some(cache.clone());
        if engine == "basalt" {
            // 自启动的 Basalt Qwen4 默认允许吃满内存（约 90%），对应旧 systemd 单元的 BASALT_RAM_RESERVE_MIB=0
            spec.basalt_ram_reserve_mib = Some(0);
        }
        match srv::start(&paths, &spec) {
            Ok(s) => {
                // QCK-312：Basalt 实际占用由引擎自定（远低于 13800 上界），启动成功后重读实际空闲，不按上界虚扣。
                free_rem = if engine == "basalt" || eng_for_fit == "basalt" {
                    srv::gpu_free_mib()
                } else {
                    free_rem.saturating_sub(fe.vram_mib)
                };
                println!("[autostart] {model_id} :{port} {}", s.msg);
                started += 1;
            }
            Err(e) => {
                let msg = format!("[autostart] {model_id} :{port} 启动失败：{e}");
                println!("{msg}");
                errors.push(msg);
            }
        }
    }
    if errors.is_empty() {
        ok(format!("随软件启动模型已处理（新拉起 {started} 个）"))
    } else {
        json!({"ok": false, "msg": format!("随软件启动模型有 {} 个没起来：{}", errors.len(), errors.join("；"))})
    }
}

pub(super) fn autostart_run() -> Value {
    let paths = Paths::detect();
    let obj = prefs_obj(&paths);
    let entries = obj
        .get("autostart_models")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    if entries.is_empty() {
        return ok("没有设置随软件启动的模型");
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = autostart_launch(entries);
    });
    ok("已触发随软件启动模型")
}

pub(super) fn engines_view() -> Value {
    let paths = Paths::detect();
    let home = &paths.home;
    let llama_bin = srv::llama_bin_at(home);
    let q4_bin = srv::llama_bin_qwen4_at(home);
    let basalt_bin = srv::basalt_bin_at(home);
    let kb = srv::kobold_state_at(home);
    let st = srv::strata_state_at(home);
    let strata_bin = srv::strata_bin_at(home);
    let file_mib = |p: &Path| {
        std::fs::metadata(p)
            .map(|m| m.len() as f64 / 1048576.0)
            .unwrap_or(0.0)
            .round() as u64
    };
    let basalt_ver = Path::new(&basalt_bin)
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().replace("basalt-", ""))
        .unwrap_or_default();
    let llama_server = llama_bin.join("llama-server");
    let rows = vec![
        json!({
            "key": "llama", "name": "llama.cpp",
            "installed": llama_server.is_file(),
            "version": install::llama_ver(),
            "path": llama_bin.display().to_string(),
            "dir": llama_bin.display().to_string(),
            "extra": format!("Qwen4 专用二进制：{}", q4_bin.join("llama-server").display()),
            "size_mib": file_mib(&llama_server),
            "note": "主力推理引擎：文本/视觉 GGUF、编码器、Qwen4 GGUF 都走它；可从更新源安装/升级",
            "can_check": true, "can_install": true, "can_remove": false,
            "remove_reason": "核心引擎且模型目录放着模型，不支持在这里删除"
        }),
        json!({
            "key": "basalt", "name": "Basalt",
            "installed": !basalt_bin.is_empty() && Path::new(&basalt_bin).is_file(),
            "version": basalt_ver,
            "path": basalt_bin,
            "dir": Path::new(&basalt_bin).parent().map(|p| p.display().to_string()).unwrap_or_default(),
            "extra": "",
            "size_mib": if basalt_bin.is_empty() { 0 } else { file_mib(Path::new(&basalt_bin)) },
            "note": "Qwen4 .basalt 专用引擎（NVFP4 等），启动占用按当前模型与显卡实测判定",
            "can_check": true, "can_install": false, "can_remove": true,
            "remove_reason": ""
        }),
        json!({
            "key": "kobold", "name": "KoboldCpp",
            "installed": kb.installed,
            "version": kb.ver,
            "path": kb.py,
            "dir": Path::new(&kb.py).parent().map(|p| p.display().to_string()).unwrap_or_default(),
            "extra": if kb.installed { if kb.cuda { "CUDA" } else { "CPU（没找到 cublas）" } } else { "" },
            "size_mib": 0,
            "note": "带网页界面的 GGUF 引擎",
            "can_check": true, "can_install": false, "can_remove": true,
            "remove_reason": ""
        }),
        json!({
            "key": "strata", "name": "Strata",
            "installed": strata_bin.is_file(),
            "version": st.ver,
            "path": strata_bin.display().to_string(),
            "dir": strata_bin.parent().map(|p| p.display().to_string()).unwrap_or_default(),
            "extra": "",
            "size_mib": file_mib(&strata_bin),
            "note": "无 TUI 起服务；启动时自动停 ComfyUI/壁纸，显存＋内存双口径",
            "can_check": true, "can_install": false, "can_remove": true,
            "remove_reason": ""
        }),
    ];
    let target_ver = install::llama_ver();
    json!({"ok": true, "engines": rows, "llama_target_ver": target_ver, "running": {
        "llama": true,
        "basalt": engine_avail(&paths, "basalt"),
        "kobold": engine_avail(&paths, "kobold"),
        "strata": engine_avail(&paths, "strata"),
    }})
}

pub(super) fn engine_check(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("");
    match key {
        "llama" => {
            let ver = install::llama_ver();
            match install::resolve_asset(&ver) {
                Ok((asset, url)) => ok(format!(
                    "llama.cpp 目标版本 {} 的发布包可用：{}
下载源：{}
点「安装/升级」会自动下载安装",
                    ver, asset, url
                )),
                Err(e) => fail(format!("检查 llama.cpp 更新失败：{e}")),
            }
        }
        "basalt" => {
            let bin = srv::basalt_bin_at(&paths.home);
            if bin.is_empty() || !Path::new(&bin).is_file() {
                ok(
                    "Basalt 未安装（没找到可执行文件）；没有自动下载源，请按安装向导说明放到默认位置后重新检测",
                )
            } else {
                ok(format!(
                    "Basalt 已安装：{}
这个引擎没有自动更新源，需要时手动替换可执行文件",
                    bin
                ))
            }
        }
        "kobold" => {
            let st = srv::kobold_state_at(&paths.home);
            if st.installed {
                ok(format!(
                    "KoboldCpp {}（{}）已安装：{}
这个引擎没有自动更新源，需要时手动替换安装目录",
                    st.ver,
                    if st.cuda { "CUDA" } else { "CPU" },
                    st.py
                ))
            } else {
                ok("KoboldCpp 未安装（需要 koboldcpp.py 和所需动态库）；没有自动下载源")
            }
        }
        "strata" => {
            let bin = srv::strata_bin_at(&paths.home);
            let st = srv::strata_state_at(&paths.home);
            if bin.is_file() {
                ok(format!(
                    "Strata {} 已安装：{}
这个引擎没有自动更新源，需要时手动替换可执行文件",
                    st.ver,
                    bin.display()
                ))
            } else {
                ok("Strata 未安装（没找到可执行文件）；没有自动下载源")
            }
        }
        _ => fail("不认识的引擎"),
    }
}

pub(super) fn engine_remove(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("");
    if key == "llama" {
        return fail("llama.cpp 是核心引擎，不支持在这里删除");
    }
    let stt = store::load_state(&paths.state()).0;
    if stt.servers.values().any(|r| r.engine == key) {
        return fail("还有用这个引擎的服务在跑，先停掉再删");
    }
    let home = &paths.home;
    let target: PathBuf = match key {
        "strata" => srv::strata_bin_at(home),
        "basalt" => {
            let b = srv::basalt_bin_at(home);
            if b.is_empty() {
                return fail("Basalt 没找到，没什么可删");
            }
            let bp = PathBuf::from(&b);
            // ~/tools/basalt-vX/bin/basalt → 整个 basalt-vX 目录
            if bp.file_name().map(|x| x == "basalt").unwrap_or(false)
                && bp
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|x| x == "bin")
                    .unwrap_or(false)
            {
                bp.parent()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
                    .unwrap_or(bp)
            } else {
                bp
            }
        }
        "kobold" => {
            let kb = srv::kobold_state_at(home);
            if !kb.installed {
                return fail("KoboldCpp 没装，没什么可删");
            }
            PathBuf::from(&kb.py)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from(&kb.py))
        }
        _ => return fail("不认识的引擎"),
    };
    if !target.exists() {
        return fail(format!("找不到 {}", target.display()));
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let trash = paths.data_dir.join("回收站").join("引擎");
    if let Err(e) = std::fs::create_dir_all(&trash) {
        return fail(format!("建回收站失败：{e}"));
    }
    let dst = trash.join(format!(
        "{ts}-{key}-{}",
        target
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
    match std::fs::rename(&target, &dst) {
        Ok(_) => ok(format!(
            "已把 {} 挪进回收站：{}（可手动还原）",
            target.display(),
            dst.display()
        )),
        Err(e) => fail(format!("挪进回收站失败（没有动原文件）：{e}")),
    }
}

/// 分片尾缀解析（手写，不引入 regex）："X-00001-of-00002" → Some(("X", "00002"))；不匹配返回 None。
fn shard_parts(stem: &str) -> Option<(String, String)> {
    let toks: Vec<&str> = stem.split('-').collect();
    if toks.len() < 3 {
        return None;
    }
    let total = toks[toks.len() - 1];
    if total.is_empty() || !total.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if toks[toks.len() - 2] != "of" {
        return None;
    }
    let idx = toks[toks.len() - 3];
    if idx.is_empty() || !idx.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((toks[..toks.len() - 3].join("-"), total.to_string()))
}

/// 分片展开（纯函数，可单测）：文件 stem 带 `-<数字>-of-<数字>` 尾缀 →
/// 组＝同目录内 stem 前缀相同且总分片数相同的全部文件（含本文件，按名排序）；
/// 否则组＝[本文件]。只列文件，任何目录不进组。
pub(super) fn model_remove_group(dir: &Path, file: &Path) -> Vec<PathBuf> {
    let single = vec![file.to_path_buf()];
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let Some((prefix, total)) = shard_parts(&stem) else {
        return single;
    };
    let mut group = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if !ft.is_file() {
                continue;
            }
            let p = e.path();
            let Some(s) = p.file_stem().map(|x| x.to_string_lossy().into_owned()) else {
                continue;
            };
            if let Some((sp, st)) = shard_parts(&s) {
                if sp == prefix && st == total {
                    group.push(p);
                }
            }
        }
    }
    if group.is_empty() {
        return single;
    }
    group.sort();
    group
}

/// prefs 清理候选键（纯函数，可单测）：
/// {clean_model_id(主stem)、主stem、clean_model_id(family)、rel_key}，去空去重。
pub(super) fn model_remove_candidate_keys(stem: &str, family: &str, rel_key: &str) -> Vec<String> {
    let mut keys = vec![scan::clean_model_id(stem), stem.to_string()];
    if !family.is_empty() {
        keys.push(scan::clean_model_id(family));
    }
    keys.push(rel_key.to_string());
    let mut uniq: Vec<String> = Vec::new();
    for k in keys {
        if !k.is_empty() && !uniq.contains(&k) {
            uniq.push(k);
        }
    }
    uniq
}

/// 移除模型文件：默认挪 `data_dir/回收站/模型/<ts>-<文件名>`，hard=true 真删释放磁盘。
/// 分片整套一起移除；只动模型目录内的文件、绝不删目录；有服务在用则硬拦（绝不自动停服务）；
/// 文件动作全成功后清 prefs 残留（model_engine / autostart_models / model_locks）。
pub(super) fn model_remove(p: &Value) -> Value {
    let paths = Paths::detect();
    let path_s = p["path"].as_str().unwrap_or("").trim().to_string();
    let hard = p["hard"].as_bool().unwrap_or(false);
    if path_s.is_empty() {
        return fail("参数不对");
    }
    let file = PathBuf::from(&path_s);
    let root = paths.home.join("llama.cpp").join("models");
    let (root_c, file_c) = match (std::fs::canonicalize(&root), std::fs::canonicalize(&file)) {
        (Ok(r), Ok(f)) if f.starts_with(&r) => (r, f),
        _ => return fail("只允许移除模型目录（~/llama.cpp/models）内的文件"),
    };
    if !file_c.is_file() {
        return fail("找不到这个文件");
    }
    let dir = file_c
        .parent()
        .map(|d| d.to_path_buf())
        .unwrap_or_else(|| root_c.clone());
    let group = model_remove_group(&dir, &file_c);
    // 运行守卫：state 里任一服务路径命中组内文件 → 硬拦，绝不自动停服务
    let stt = store::load_state(&paths.state()).0;
    for g in &group {
        let gs = g.to_string_lossy().into_owned();
        for (port_key, rec) in &stt.servers {
            let hit = rec.path == gs
                || std::fs::canonicalize(Path::new(&rec.path)).ok().as_deref() == Some(g.as_path());
            if hit {
                let pn = if rec.port != 0 {
                    rec.port.to_string()
                } else {
                    port_key.clone()
                };
                return fail(format!("还有服务在用它（:{pn}），先停掉再移除"));
            }
        }
    }
    // 清理候选键要在文件动手之前算（彻底删除后 model_quant 读不到头了）
    let stem = file_c
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (fam, _) = saobing_core::meta::model_quant(&file_c);
    let rel_key = model_rel_key(&paths, &path_s);
    let keys = model_remove_candidate_keys(&stem, &fam, &rel_key);
    let name = file_c
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let suffix = if group.len() > 1 {
        format!("（分片共 {} 个文件一起移除）", group.len())
    } else {
        String::new()
    };
    let mut msg = if hard {
        let mut total_bytes = 0u64;
        for g in &group {
            if let Ok(md) = std::fs::metadata(g) {
                total_bytes += md.len();
            }
        }
        let mut done: Vec<String> = Vec::new();
        for g in &group {
            if let Err(e) = std::fs::remove_file(g) {
                let gs = g.to_string_lossy().into_owned();
                let left: Vec<String> = group
                    .iter()
                    .map(|x| x.to_string_lossy().into_owned())
                    .filter(|x| !done.contains(x) && *x != gs)
                    .collect();
                return fail(format!(
                    "删除失败：{e}；已删 {} 个（不会恢复），未删 {} 个：{}",
                    done.len(),
                    left.len(),
                    left.join("、")
                ));
            }
            done.push(g.to_string_lossy().into_owned());
        }
        format!(
            "已彻底删除 {name}（释放约 {:.2} GiB）{suffix}",
            total_bytes as f64 / 1073741824.0
        )
    } else {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let trash = paths.data_dir.join("回收站").join("模型");
        if let Err(e) = std::fs::create_dir_all(&trash) {
            return fail(format!("建回收站失败：{e}"));
        }
        let mut done: Vec<String> = Vec::new();
        for g in &group {
            let fname = g
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dst = trash.join(format!("{ts}-{fname}"));
            if let Err(e) = std::fs::rename(g, &dst) {
                let left: Vec<String> = group
                    .iter()
                    .map(|x| x.to_string_lossy().into_owned())
                    .filter(|x| !done.contains(x))
                    .collect();
                return fail(format!(
                    "挪进回收站失败：{e}；已挪 {} 个（可手动还原），未挪 {} 个：{}",
                    done.len(),
                    left.len(),
                    left.join("、")
                ));
            }
            done.push(g.to_string_lossy().into_owned());
        }
        format!(
            "已移除 {name}（挪进回收站：{}，可手动还原；回收站与模型目录同盘，不释放磁盘空间）{suffix}",
            trash.display()
        )
    };
    // prefs 残留清理（文件动作全部成功之后）
    let mut obj = prefs_obj(&paths);
    let mut n = 0usize;
    for map_key in ["model_engine", "autostart_models", "model_locks"] {
        if let Some(m) = obj.get_mut(map_key).and_then(|v| v.as_object_mut()) {
            for k in &keys {
                if m.remove(k).is_some() {
                    n += 1;
                }
            }
        }
    }
    if n > 0 {
        if let Err(e) = store::write_json(&paths.prefs(), &Value::Object(obj)) {
            msg.push_str(&format!("（配置回写失败：{e}）"));
        }
    }
    let cleanup = if n > 0 {
        format!("已清理配置残留 {n} 处")
    } else {
        "（无配置残留）".to_string()
    };
    msg.push('；');
    msg.push_str(&cleanup);
    ok(msg)
}

pub(super) fn model_rel_key(paths: &Paths, path: &str) -> String {
    let root = paths.home.join("llama.cpp").join("models");
    Path::new(path)
        .strip_prefix(&root)
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string())
}

pub(super) fn locks_map(paths: &Paths) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(paths.prefs())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get("model_locks").and_then(|x| x.as_object()).cloned())
        .unwrap_or_default()
}

/// 返回 (端口锁?, 锁的端口, ctx 锁?, 锁的 ctx)。显式没写过这条时，
/// Qwen4-35B-A3B/A4B 各档（gguf/strata/basalt）默认锁端口 8083。
pub(super) fn lock_of(
    paths: &Paths,
    model_id: &str,
    file_key: &str,
) -> (bool, Option<u64>, bool, Option<u64>) {
    let locks = locks_map(paths);
    if let Some(o) = locks
        .get(model_id)
        .or_else(|| locks.get(file_key))
        .and_then(|v| v.as_object())
    {
        let p = o.get("port").and_then(|x| x.as_u64());
        let c = o.get("ctx").and_then(|x| x.as_u64());
        return (p.is_some(), p, c.is_some(), c);
    }
    let low = format!("{model_id} {file_key}").to_lowercase();
    if low.contains("qwen4-35b-a3b") || low.contains("qwen4-35b-a4b") {
        return (true, Some(8083), false, None);
    }
    (false, None, false, None)
}

pub(super) fn lock_for_path(paths: &Paths, path: &str) -> (bool, Option<u64>, bool, Option<u64>) {
    let stem = Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mid = scan::clean_model_id(&stem);
    let mut cands = vec![mid.clone(), stem.clone()];
    let (fam, _) = saobing_core::meta::model_quant(Path::new(path));
    if !fam.is_empty() {
        cands.push(scan::clean_model_id(&fam));
    }
    for c in &cands {
        let r = lock_of(paths, c, &model_rel_key(paths, path));
        if r.0 || r.2 {
            return r;
        }
    }
    // 即使没锁，也保留自动默认 8083（上面 lock_of 已按候选文件名判过）
    lock_of(paths, &mid, &model_rel_key(paths, path))
}

pub(super) fn model_lock_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let mut file = p["file"].as_str().unwrap_or("").trim().to_string();
    if file.starts_with('/') {
        file = model_rel_key(&paths, &file);
    }
    let kind = p["kind"].as_str().unwrap_or("");
    let locked = p["locked"].as_bool().unwrap_or(false);
    if file.is_empty() || !(kind == "port" || kind == "ctx") {
        return fail("参数不对");
    }
    let path = paths.prefs();
    let mut obj: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut locks = obj
        .get("model_locks")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let mut ent = locks
        .get(&file)
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let label = if kind == "port" { "端口" } else { "ctx" };
    if locked {
        let Some(v) = p["value"].as_u64() else {
            return fail("缺少锁定值");
        };
        if kind == "port" && !(1..=65535).contains(&v) {
            return fail("端口得在 1–65535");
        }
        if kind == "ctx" && v < 512 {
            return fail("ctx 至少 512");
        }
        ent.insert(kind.to_string(), json!(v));
        locks.insert(file.clone(), Value::Object(ent));
        obj.insert("model_locks".into(), Value::Object(locks));
        match store::write_json(&path, &Value::Object(obj)) {
            Ok(_) => ok(format!("已锁定 {file} 的{label} = {v}")),
            Err(e) => fail(e),
        }
    } else {
        ent.remove(kind);
        locks.insert(file.clone(), Value::Object(ent));
        obj.insert("model_locks".into(), Value::Object(locks));
        match store::write_json(&path, &Value::Object(obj)) {
            Ok(_) => ok(format!("已解锁 {file} 的{label}")),
            Err(e) => fail(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_tag() -> String {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("qck330-{}-{t}", std::process::id())
    }

    fn make_tmpdir() -> PathBuf {
        let d = std::env::temp_dir().join(tmp_tag());
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn touch(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, b"x").unwrap();
        p
    }

    #[test]
    fn group_expands_shards_only() {
        let dir = make_tmpdir();
        let a = touch(&dir, "X-00001-of-00002.gguf");
        touch(&dir, "X-00002-of-00002.gguf");
        touch(&dir, "X-Q4.gguf");
        std::fs::create_dir_all(dir.join("tokenizer")).unwrap();
        std::fs::write(dir.join("tokenizer").join("X-00001-of-00002.gguf"), b"y").unwrap();
        let g = model_remove_group(&dir, &a);
        let names: Vec<String> = g
            .iter()
            .map(|x| x.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec!["X-00001-of-00002.gguf", "X-00002-of-00002.gguf"]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn group_single_file_only_itself() {
        let dir = make_tmpdir();
        let a = touch(&dir, "X-Q4.gguf");
        touch(&dir, "X-00001-of-00002.gguf");
        let g = model_remove_group(&dir, &a);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0], a);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn group_different_total_not_matched() {
        let dir = make_tmpdir();
        let a = touch(&dir, "Y-00001-of-00003.gguf");
        touch(&dir, "Y-00002-of-00002.gguf");
        let g = model_remove_group(&dir, &a);
        let names: Vec<String> = g
            .iter()
            .map(|x| x.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["Y-00001-of-00003.gguf"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn candidate_keys_cover_all_four_forms() {
        let stem = "qwen4-35b-a3b-00001-of-00002";
        let fam = "Qwen4-35B-A3B";
        let rel = "qwen4-gguf/UD-IQ4_XS/qwen4-35b-a3b-00001-of-00002.gguf";
        let keys = model_remove_candidate_keys(stem, fam, rel);
        assert!(keys.contains(&scan::clean_model_id(stem)));
        assert!(keys.contains(&stem.to_string()));
        assert!(keys.contains(&scan::clean_model_id(fam)));
        assert!(keys.contains(&rel.to_string()));
        // 去重：同一值不出现两次
        let mut sorted = keys.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len());
    }
}
