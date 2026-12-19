//! saobing-app 调度层（不依赖 tauri）：界面的每个动作都走 `dispatch(name, p)` → JSON。
//! 规则：从不让命令 panic/抛错，统一回 `{ok, msg, ...}`。

mod progress;

const WRITE_PROGRESS_PLAN: &[&str] = &["prepare", "draft", "draft_revise", "prose", "check", "memory", "cast"];

use saobing_core::paths::Paths;
use saobing_core::novel::{self, rt};
use saobing_core::{bench, cast, comfy, fetch, gpu, install, logs, opencode, remote, scan, srv, st, store, style};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub fn dispatch(name: &str, p: Value) -> Value {
    match name {
        "snapshot" => snapshot(),
        "pref_set" => pref_set(&p),
        "file_pick" => file_pick(&p),
        "ctx_default_set" => ctx_default_set(&p),
        "service_start" => service_start(&p),
        "model_feasible" => model_feasible(&p),
        "model_lock_set" => model_lock_set(&p),
        "model_autostart_set" => model_autostart_set(&p),
        "autostart_run" => autostart_run(),
        "autostart_run_sync" => {
            let paths = Paths::detect();
            let obj = prefs_obj(&paths);
            let entries = obj.get("autostart_models").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            if entries.is_empty() {
                ok("没有设置随软件启动的模型")
            } else {
                autostart_launch(entries)
            }
        }
        "model_engine_set" => model_engine_set(&p),
        "engines_view" => engines_view(),
        "settings_get" => settings_get(),
        "settings_set" => settings_set(&p),
        "system_theme_get" => system_theme_get(),
        "engine_check" => engine_check(&p),
        "engine_remove" => engine_remove(&p),
        "service_stop" => from_pair(srv::stop(&Paths::detect(), p["port"].as_u64().unwrap_or(0) as u16)),
        "service_stop_all" => {
            let paths = Paths::detect();
            let svcs = srv::server_status(&paths);
            let mut n = 0;
            for s in &svcs {
                if srv::stop(&paths, s.rec.port).0 {
                    n += 1;
                }
            }
            json!({"ok": true, "msg": format!("已停止 {} 个模型服务", n)})
        }
        "bench_start" => bench_start(&p),
        "bench_status" => bench_status(),
        "bench_cancel" => {
            BENCH_CANCEL.store(true, Ordering::SeqCst);
            json!({"ok": true, "msg": "已请求停止实测"})
        }
        "comfy_view" => comfy_view(),
        "comfy_act" => comfy_act(&p),
        "opencode_view" => serde_json::to_value(opencode::state(&Paths::detect())).unwrap_or(json!({})),
        "opencode_act" => opencode_act(&p),
        "st_view" => st_view(),
        "st_act" => st_act(&p),
        "novel_view" => novel_view(),
        "novel_skill_list" => novel_skill_list(),
        "novel_skill_read" => novel_skill_read(&p),
        "novel_skill_write" => novel_skill_write(&p),
        "novel_prompt_list" => novel_prompt_list(),
        "novel_prompt_read" => novel_prompt_read(&p),
        "novel_prompt_write" => novel_prompt_write(&p),
        "novel_detail" => novel_detail(&p),
        "novel_job" => novel_job(&p),
        "novel_job_status" => job_status(),
        "novel_job_cancel" => cancel_job(),
        "novel_job_answer" => job_answer(&p),
        "novel_sync" => novel_sync(&p),
        "model_add" => model_add(&p),
        "remote_add" => remote_add(&p),
        "remote_fetch_models" => remote_fetch_models(&p),
        "remote_key_get" => remote_key_get(&p),
        "remote_key_set" => remote_key_set(&p),
        "remote_ctx_set" => remote_ctx_set(&p),
        "remote_max_out_set" => remote_max_out_set(&p),
        "remote_test_draft" => remote_test_draft(&p),
        "remote_test_all" => remote_test_all(),
        "remote_remove" => remote_remove(&p),
        "style_view" => style_view(),
        "style_list" => style_list(&p),
        "style_get" => style_get(&p),
        "style_search" => style_search(&p),
        "style_paste" => style_paste(&p),
        "style_delete" => style_delete(&p),
        "style_job" => style_job(&p),
        "style_job_status" => job_status(),
        "style_job_cancel" => cancel_job(),
        "cast_view" => cast_view(&p),
        "cast_delete" => cast_delete(&p),
        "cast_snap" => cast_snap(&p),
        "style_st_export" => style_st_export(&p),
        "logs_sources" => logs_sources(),
        "logs_view" => logs_view(&p),
        "app_log" => {
            let path = Paths::detect().logs().join("app.log");
            logs::append_line(&path, p["line"].as_str().unwrap_or(""));
            json!({"ok": true})
        }
        "wizard_view" => wizard_view(),
        "wizard_job" => wizard_job(&p),
        "wizard_progress" => wizard_progress(),
        "open_url" => open_url(p["url"].as_str().unwrap_or("")),
        "open_path" => open_path_cmd(&p),
        "novel_root_set" => novel_root_set(&p),
        "style_check" => style_check(&p),
        "cast_save" => cast_save(&p),
        "style_dir_open" => open_path_cmd(&json!({"path": style_root_of(&Paths::detect()).display().to_string()})),
        "cast_dir_open" => open_path_cmd(&json!({"path": style_root_of(&Paths::detect()).join(".人物").display().to_string()})),
        "novel_dir_open" => {
            let paths = Paths::detect();
            let dir = novel_root_of(&paths).join(p["name"].as_str().unwrap_or(""));
            open_path_cmd(&json!({"path": dir.display().to_string()}))
        }
        _ => json!({"ok": false, "msg": format!("不认识的命令：{name}")}),
    }
}

fn ok(msg: impl Into<String>) -> Value {
    json!({"ok": true, "msg": msg.into()})
}
fn fail(msg: impl Into<String>) -> Value {
    json!({"ok": false, "msg": msg.into()})
}
fn from_pair((o, m): (bool, String)) -> Value {
    json!({"ok": o, "msg": m})
}
fn from_res(r: Result<String, String>) -> Value {
    match r {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

fn novel_root_of(p: &Paths) -> PathBuf {
    let (prefs, _) = store::load_prefs(&p.prefs());
    prefs
        .rest
        .get("novel_root")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty() && Path::new(s).is_dir())
        .map(PathBuf::from)
        .unwrap_or_else(|| p.home.join("小说"))
}

fn style_root_of(p: &Paths) -> PathBuf {
    p.home.join("文笔库")
}

/// 设置线程局部 env（novel 翻译层用）。
fn set_env(p: &Paths, port: u16, model: &str, ctx: u64) {
    rt::set_env(rt::Env {
        home: p.home.clone(),
        novel_root: novel_root_of(p),
        style_root: style_root_of(p),
        logs_dir: p.logs(),
        port,
        model: model.to_string(),
        ctx,
    });
}

fn pick_text_server(p: &Paths, pref_port: Option<u16>) -> Option<(u16, String, u64)> {
    let rows = srv::server_status(p);
    let pick = pref_port
        .and_then(|pt| rows.iter().find(|r| r.rec.port == pt && r.ready))
        .or_else(|| rows.iter().find(|r| r.ready && !r.rec.multimodal));
    pick.map(|r| (r.rec.port, if r.rec.file.is_empty() { "local".to_string() } else { r.rec.file.clone() }, r.rec.ctx))
}

// ---------------------------------------------------------------- 任务（长动作）管理

struct Job {
    busy: bool,
    kind: String,
    name: String,
    stage: String,
    pct: f64,
    last_ok: Option<bool>,
    last_msg: String,
    last_kind: String,
}

static JOB: OnceLock<Mutex<Job>> = OnceLock::new();
static JOB_CANCEL: AtomicBool = AtomicBool::new(false);
static BENCH_CANCEL: AtomicBool = AtomicBool::new(false);
static BENCH_RUNNING: AtomicBool = AtomicBool::new(false);

/// 系统文件选择框（zenity；服务进程没有显示环境，由界面进程本地执行）。
fn file_pick(p: &Value) -> Value {
    let title = p["title"].as_str().unwrap_or("选择文件");
    let mut cmd = std::process::Command::new("zenity");
    cmd.arg("--file-selection").arg(format!("--title={title}"));
    if p["dir"].as_bool().unwrap_or(false) {
        cmd.arg("--directory");
    } else {
        cmd.arg("--file-filter=文本文件 | *.txt *.md")
            .arg("--file-filter=所有文件 | *");
    }
    let out = cmd.output();
    match out {
        Ok(o) if o.status.success() => {
            let path = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if path.is_empty() {
                json!({"ok": false, "cancel": true, "msg": "没有选文件"})
            } else {
                json!({"ok": true, "path": path, "msg": "已选择"})
            }
        }
        Ok(_) => json!({"ok": false, "cancel": true, "msg": "已取消"}),
        Err(e) => json!({"ok": false, "msg": format!("打开文件选择框失败：{e}")}),
    }
}

fn job_state() -> &'static Mutex<Job> {
    JOB.get_or_init(|| {
        Mutex::new(Job {
            busy: false,
            kind: String::new(),
            name: String::new(),
            stage: "空闲".into(),
            pct: 0.0,
            last_ok: None,
            last_msg: String::new(),
            last_kind: String::new(),
        })
    })
}

fn job_begin(kind: &str, name: &str) -> Result<(), String> {
    let mut j = job_state().lock().unwrap();
    if j.busy {
        return Err(format!("上一件事还在跑（{}）…等它结束或先取消", j.stage));
    }
    j.busy = true;
    j.kind = kind.to_string();
    j.name = name.to_string();
    j.stage = "准备中…".into();
    j.pct = 0.0;
    JOB_CANCEL.store(false, Ordering::SeqCst);
    clear_pending();
    Ok(())
}

fn job_progress(stage: &str, pct: f64) {
    if let Ok(mut j) = job_state().lock() {
        j.stage = stage.to_string();
        j.pct = j.pct.max(pct.clamp(0.0, 0.995));
    }
}

fn job_finish(ok_: bool, msg: String, kind: &str) {
    clear_pending();
    if let Ok(mut j) = job_state().lock() {
        j.busy = false;
        j.stage = if ok_ { "完成".into() } else { "失败".into() };
        j.pct = 1.0;
        j.last_ok = Some(ok_);
        j.last_msg = msg;
        j.last_kind = kind.to_string();
    }
}

fn job_status() -> Value {
    let j = job_state().lock().unwrap();
    let ask = pending_state()
        .0
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|p| json!({"kind": p.kind, "payload": p.payload})));
    let mut v = json!({
        "busy": j.busy, "kind": j.kind, "name": j.name,
        "stage": j.stage, "pct": j.pct,
        "cancel": JOB_CANCEL.load(Ordering::SeqCst),
        "last": {"ok": j.last_ok, "msg": j.last_msg, "kind": j.last_kind},
    });
    if let Some(a) = ask {
        v["ask"] = a;
    }
    v
}

fn cancel_job() -> Value {
    JOB_CANCEL.store(true, Ordering::SeqCst);
    let (m, cv) = pending_state();
    if let Ok(mut g) = m.lock() {
        if let Some(p) = g.as_mut() {
            p.answer = Some(Value::Null);
            cv.notify_all();
        }
    }
    let cut = novel::cancel_all();
    if cut > 0 {
        ok(format!("已请求取消，断开 {} 个在飞的模型请求", cut))
    } else {
        ok("已请求取消；当前这一步做完就停")
    }
}

fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "未知错误".into()
    }
}

/// 后台任务向界面提问（第 N 章要求 / 写前问答 / 验收硬缺口）：线等界面用
/// `novel_job_answer` 回话。取消或界面关闭时返回 None，调用方按“没答”处理。
struct PendingAsk {
    kind: String,
    payload: Value,
    answer: Option<Value>,
}

static PENDING: OnceLock<(Mutex<Option<PendingAsk>>, std::sync::Condvar)> = OnceLock::new();

fn pending_state() -> &'static (Mutex<Option<PendingAsk>>, std::sync::Condvar) {
    PENDING.get_or_init(|| (Mutex::new(None), std::sync::Condvar::new()))
}

fn ask_ui(kind: &str, payload: Value) -> Option<Value> {
    let (m, cv) = pending_state();
    let mut g = m.lock().unwrap();
    *g = Some(PendingAsk { kind: kind.to_string(), payload, answer: None });
    loop {
        if JOB_CANCEL.load(Ordering::SeqCst) {
            *g = None;
            return None;
        }
        let (g2, _) = cv.wait_timeout(g, std::time::Duration::from_millis(200)).unwrap();
        g = g2;
        if let Some(p) = g.as_mut() {
            if let Some(a) = p.answer.take() {
                *g = None;
                return if a.is_null() { None } else { Some(a) };
            }
        }
    }
}

fn job_answer(p: &Value) -> Value {
    let (m, cv) = pending_state();
    let mut g = m.lock().unwrap();
    match g.as_mut() {
        Some(pend) => {
            pend.answer = Some(p.get("answer").cloned().unwrap_or(Value::Null));
            cv.notify_all();
            ok("已回应")
        }
        None => fail("现在没有在等回话"),
    }
}

fn clear_pending() {
    let (m, cv) = pending_state();
    if let Ok(mut g) = m.lock() {
        *g = None;
        cv.notify_all();
    }
}

fn model_add(p: &Value) -> Value {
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
            return fail(format!("模型目录里已经有同名文件 {}，先挪走或改名", chk.file));
        }
        if let Err(e) = std::fs::copy(&src, &dst) {
            return fail(format!("复制失败：{e}"));
        }
    }
    json!({"ok": true, "msg": format!("已添加 {}（{:.2} GiB，{} 张量）·原路径 {}", chk.file, chk.size as f64 / 1073741824.0, chk.tensors, src.display()),
           "path": dst.display().to_string(), "file": chk.file})
}

// ---------------------------------------------------------------- 第 1 页：模型服务

fn engine_label_of(k: &str) -> &'static str {
    match k {
        "kobold" => "KoboldCpp",
        "strata" => "Strata",
        "basalt" => "Basalt",
        _ => "llama.cpp",
    }
}

fn engine_avail(paths: &Paths, k: &str) -> bool {
    match k {
        "llama" => srv::llama_bin_at(&paths.home).join("llama-server").is_file(),
        "basalt" => {
            let b = srv::basalt_bin_at(&paths.home);
            !b.is_empty() && Path::new(&b).is_file()
        }
        "kobold" => srv::kobold_state_at(&paths.home).installed,
        "strata" => srv::strata_bin_at(&paths.home).is_file(),
        _ => false,
    }
}

fn prefs_obj(paths: &Paths) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(paths.prefs())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn model_engine_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let model_id = p["model_id"].as_str().unwrap_or("").trim().to_string();
    let engine = p["engine"].as_str().unwrap_or("").trim().to_string();
    if model_id.is_empty() || !matches!(engine.as_str(), "llama" | "kobold" | "strata" | "basalt") {
        return fail("参数不对");
    }
    let path = paths.prefs();
    let mut obj = prefs_obj(&paths);
    let mut me = obj.get("model_engine").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    me.insert(model_id.clone(), json!(engine));
    obj.insert("model_engine".into(), Value::Object(me));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(format!("{} 的引擎已设为 {}（已记住，下次沿用）", model_id, engine_label_of(&engine))),
        Err(e) => fail(e),
    }
}

fn autostart_cfg_engine(cfg: &Value, path: &str) -> String {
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
fn autostart_reserved_vram(paths: &Paths, exclude_path: &str) -> u64 {
    let obj = prefs_obj(paths);
    let entries = obj.get("autostart_models").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    if entries.is_empty() {
        return 0;
    }
    let cache = store::load_prefs(&paths.prefs()).0.kv_cache.unwrap_or_else(|| "f16".into());
    let svcs = srv::server_status(paths);
    let mut sum = 0u64;
    for (mid, cfg) in entries {
        let path = cfg["path"].as_str().unwrap_or("").to_string();
        if path.is_empty() || path == exclude_path || !Path::new(&path).is_file() {
            continue;
        }
        if svcs.iter().any(|s| s.rec.path == path && s.rec.port == cfg["port"].as_u64().unwrap_or(0) as u16) {
            continue;
        }
        if svcs.iter().any(|s| s.rec.path == path) {
            continue;
        }
        let engine = autostart_cfg_engine(&cfg, &path);
        let ctx = cfg["ctx"].as_u64().unwrap_or(8192);
        let _ = mid;
        let fe = srv::engine_feasible(paths, &engine, Path::new(&path), ctx, &cache, None, 4096);
        sum = sum.saturating_add(fe.vram_mib);
    }
    sum
}

/// 单独一个（路径,端口,ctx,引擎）现在能不能启动：算上其他随软件启动模型的显存预留。
fn autostart_fit(paths: &Paths, path: &str, engine: &str, ctx: u64) -> (bool, u64, u64, String) {
    let cache = store::load_prefs(&paths.prefs()).0.kv_cache.unwrap_or_else(|| "f16".into());
    let eng = autostart_cfg_engine(&json!({"engine": engine}), path);
    let fe = srv::engine_feasible(paths, &eng, Path::new(path), ctx, &cache, None, 4096);
    let reserved = autostart_reserved_vram(paths, path);
    let free_eff = srv::gpu_free_mib().saturating_sub(reserved);
    let ok = fe.ok && fe.vram_mib <= free_eff.saturating_sub(700);
    let why = if !ok {
        format!(
            "显存装不下：需约 {} MiB，扣除其他随软件启动预留 {} MiB 后可用 {} MiB（{}）",
            fe.vram_mib, reserved, free_eff, fe.why
        )
    } else {
        fe.why
    };
    (ok, fe.vram_mib, reserved, why)
}

fn model_autostart_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let model_id = p["model_id"].as_str().unwrap_or("").trim().to_string();
    if model_id.is_empty() {
        return fail("缺少 model_id");
    }
    let enabled = p["enabled"].as_bool().unwrap_or(false);
    let path = paths.prefs();
    let mut obj = prefs_obj(&paths);
    let mut me = obj.get("autostart_models").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    if enabled {
        let mpath = p["path"].as_str().unwrap_or("").trim().to_string();
        if mpath.is_empty() {
            return fail("缺少模型路径");
        }
        let mport = p["port"].as_u64().unwrap_or(0);
        let mctx = p["ctx"].as_u64().unwrap_or(8192);
        let mengine = p["engine"].as_str().unwrap_or("llama");
        let running_self = srv::server_status(&paths).iter().any(|r| r.rec.path == mpath);
        if !running_self {
            let (ok, need, reserved, why) = autostart_fit(&paths, &mpath, mengine, mctx);
            if !ok {
                return fail(format!("不能设为随软件启动：{why}（需 {} MiB / 预留 {} MiB）", need, reserved));
            }
        } else if !mpath.is_empty() {
            // 正在跑也要检查跟其他随软件启动预留的冲突（只算别人）
            let reserved = autostart_reserved_vram(&paths, &mpath);
            let cache = store::load_prefs(&paths.prefs()).0.kv_cache.unwrap_or_else(|| "f16".into());
            let eng = autostart_cfg_engine(&json!({"engine": mengine}), &mpath);
            let fe = srv::engine_feasible(&paths, &eng, Path::new(&mpath), mctx, &cache, None, 4096);
            if reserved > 0 && fe.vram_mib.saturating_add(reserved) + 700 > srv::gpu_free_mib().saturating_add(fe.vram_mib) {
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
fn autostart_launch(entries: serde_json::Map<String, Value>) -> Value {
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
            free_rem = free_rem.saturating_sub(srv::engine_feasible(&paths, &autostart_cfg_engine(&cfg, &path), Path::new(&path), ctx, &cache, None, 4096).vram_mib);
            println!("[autostart] {model_id} :{port} 已在运行，跳过");
            continue;
        }
        // 启动前先按显存预算判断：扣掉前面已经排上的随软件启动模型后还装不装得下
        let eng_for_fit = autostart_cfg_engine(&cfg, &path);
        let fe = srv::engine_feasible(&paths, &eng_for_fit, Path::new(&path), ctx, &cache, None, 4096);
        if fe.ok && fe.vram_mib + 700 > free_rem {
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
                free_rem = free_rem.saturating_sub(fe.vram_mib);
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

fn autostart_run() -> Value {
    let paths = Paths::detect();
    let obj = prefs_obj(&paths);
    let entries = obj.get("autostart_models").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    if entries.is_empty() {
        return ok("没有设置随软件启动的模型");
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = autostart_launch(entries);
    });
    ok("已触发随软件启动模型")
}

fn engines_view() -> Value {
    let paths = Paths::detect();
    let home = &paths.home;
    let llama_bin = srv::llama_bin_at(home);
    let q4_bin = srv::llama_bin_qwen4_at(home);
    let basalt_bin = srv::basalt_bin_at(home);
    let kb = srv::kobold_state_at(home);
    let st = srv::strata_state_at(home);
    let strata_bin = srv::strata_bin_at(home);
    let file_mib = |p: &Path| std::fs::metadata(p).map(|m| m.len() as f64 / 1048576.0).unwrap_or(0.0).round() as u64;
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

fn engine_check(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("");
    match key {
        "llama" => {
            let ver = install::llama_ver();
            match install::resolve_asset(&ver) {
                Ok((asset, url)) => ok(format!("llama.cpp 目标版本 {} 的发布包可用：{}
下载源：{}
点「安装/升级」会自动下载安装", ver, asset, url)),
                Err(e) => fail(format!("检查 llama.cpp 更新失败：{e}")),
            }
        }
        "basalt" => {
            let bin = srv::basalt_bin_at(&paths.home);
            if bin.is_empty() || !Path::new(&bin).is_file() {
                ok("Basalt 未安装（没找到可执行文件）；没有自动下载源，请按安装向导说明放到默认位置后重新检测")
            } else {
                ok(format!("Basalt 已安装：{}
这个引擎没有自动更新源，需要时手动替换可执行文件", bin))
            }
        }
        "kobold" => {
            let st = srv::kobold_state_at(&paths.home);
            if st.installed {
                ok(format!("KoboldCpp {}（{}）已安装：{}
这个引擎没有自动更新源，需要时手动替换安装目录", st.ver, if st.cuda { "CUDA" } else { "CPU" }, st.py))
            } else {
                ok("KoboldCpp 未安装（需要 koboldcpp.py 和所需动态库）；没有自动下载源")
            }
        }
        "strata" => {
            let bin = srv::strata_bin_at(&paths.home);
            let st = srv::strata_state_at(&paths.home);
            if bin.is_file() {
                ok(format!("Strata {} 已安装：{}
这个引擎没有自动更新源，需要时手动替换可执行文件", st.ver, bin.display()))
            } else {
                ok("Strata 未安装（没找到可执行文件）；没有自动下载源")
            }
        }
        _ => fail("不认识的引擎"),
    }
}

fn engine_remove(p: &Value) -> Value {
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
                && bp.parent().and_then(|p| p.file_name()).map(|x| x == "bin").unwrap_or(false)
            {
                bp.parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or(bp)
            } else {
                bp
            }
        }
        "kobold" => {
            let kb = srv::kobold_state_at(home);
            if !kb.installed {
                return fail("KoboldCpp 没装，没什么可删");
            }
            PathBuf::from(&kb.py).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from(&kb.py))
        }
        _ => return fail("不认识的引擎"),
    };
    if !target.exists() {
        return fail(format!("找不到 {}", target.display()));
    }
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let trash = paths.data_dir.join("回收站").join("引擎");
    if let Err(e) = std::fs::create_dir_all(&trash) {
        return fail(format!("建回收站失败：{e}"));
    }
    let dst = trash.join(format!("{ts}-{key}-{}", target.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
    match std::fs::rename(&target, &dst) {
        Ok(_) => ok(format!("已把 {} 挪进回收站：{}（可手动还原）", target.display(), dst.display())),
        Err(e) => fail(format!("挪进回收站失败（没有动原文件）：{e}")),
    }
}

fn model_rel_key(paths: &Paths, path: &str) -> String {
    let root = paths.home.join("llama.cpp").join("models");
    Path::new(path)
        .strip_prefix(&root)
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string())
}

fn locks_map(paths: &Paths) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(paths.prefs())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get("model_locks").and_then(|x| x.as_object()).cloned())
        .unwrap_or_default()
}

/// 返回 (端口锁?, 锁的端口, ctx 锁?, 锁的 ctx)。显式没写过这条时，
/// Qwen4-35B-A3B/A4B 各档（gguf/strata/basalt）默认锁端口 8083。
fn lock_of(paths: &Paths, model_id: &str, file_key: &str) -> (bool, Option<u64>, bool, Option<u64>) {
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

fn lock_for_path(paths: &Paths, path: &str) -> (bool, Option<u64>, bool, Option<u64>) {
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

fn model_lock_set(p: &Value) -> Value {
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
    let mut locks = obj.get("model_locks").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let mut ent = locks.get(&file).and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let label = if kind == "port" { "端口" } else { "ctx" };
    if locked {
        let Some(v) = p["value"].as_u64() else { return fail("缺少锁定值") };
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

pub fn cpu_topology() -> (usize, usize, String) {
    use std::collections::HashSet;
    use std::sync::OnceLock;
    static INFO: OnceLock<(usize, usize, String)> = OnceLock::new();
    INFO.get_or_init(|| {
        let text = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let mut model = String::new();
        let mut pairs: HashSet<String> = HashSet::new();
        let mut cores_field = 0usize;
        let mut threads = 0usize;
        let mut phys = String::new();
        let mut core: Option<String> = None;
        let mut in_block = false;
        let mut block_cores = 0usize;
        for line in text.lines().chain(std::iter::once("")) {
            if line.trim().is_empty() {
                if in_block {
                    threads += 1;
                    if let Some(c) = core.take() {
                        pairs.insert(format!("{phys}:{c}"));
                    }
                    if block_cores > 0 {
                        cores_field = cores_field.max(block_cores);
                    }
                }
                phys.clear();
                core = None;
                in_block = false;
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "processor" => in_block = true,
                    "physical id" => phys = v.to_string(),
                    "core id" => core = Some(v.to_string()),
                    "cpu cores" => block_cores = v.parse().unwrap_or(0),
                    "model name" if model.is_empty() => model = v.to_string(),
                    _ => {}
                }
            } else if k_eq(line.trim_start()) {
                in_block = true;
            }
        }
        let logical = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
        let threads = if threads > 0 { threads } else { logical };
        let cores = if !pairs.is_empty() {
            pairs.len()
        } else if cores_field > 0 {
            cores_field
        } else {
            threads
        };
        (cores, threads, model)
    })
    .clone()
}

fn k_eq(s: &str) -> bool {
    s.starts_with("processor")
}

fn cpu_stats() -> (f64, usize, usize, String) {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    // 上一次采样：(时间, idle, total, 当时算出的百分比)
    static PREV: OnceLock<Mutex<Option<(Instant, u64, u64, f64)>>> = OnceLock::new();
    let (cores, threads, model) = cpu_topology();
    let stat = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let Some(line) = stat.lines().next().filter(|l| l.starts_with("cpu ")) else {
        return (0.0, cores, threads, model);
    };
    let vals: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|x| x.parse::<u64>().ok())
        .collect();
    if vals.len() < 4 {
        return (0.0, cores, threads, model);
    }
    let total: u64 = vals.iter().take(8).sum();
    let idle: u64 = vals.get(3).copied().unwrap_or(0) + vals.get(4).copied().unwrap_or(0);
    let now = Instant::now();
    let m = PREV.get_or_init(|| Mutex::new(None));
    let mut g = m.lock().unwrap();
    let pct = match *g {
        Some((t, pi, pt, pp)) => {
            if now.duration_since(t) < Duration::from_millis(600) {
                pp
            } else if total > pt {
                let dt = (total - pt) as f64;
                let di = idle.saturating_sub(pi) as f64;
                let p = ((1.0 - di / dt) * 100.0).clamp(0.0, 100.0);
                *g = Some((now, idle, total, p));
                p
            } else {
                *g = Some((now, idle, total, pp));
                pp
            }
        }
        None => {
            let p = if total > 0 {
                ((1.0 - idle as f64 / total as f64) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            *g = Some((now, idle, total, p));
            p
        }
    };
    ((pct * 10.0).round() / 10.0, cores, threads, model)
}

fn legacy_prefs_value() -> Option<Value> {
    let lp = saobing_core::paths::legacy().prefs;
    std::fs::read_to_string(lp).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())
}

fn settings_path() -> PathBuf {
    Paths::detect().config_dir.join("settings.json")
}

fn settings_obj() -> serde_json::Map<String, Value> {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn autostart_file() -> PathBuf {
    Paths::detect()
        .home
        .join(".config")
        .join("autostart")
        .join("saobing-model-controller-rs.desktop")
}

fn autostart_apply(on: bool) -> Result<String, String> {
    let f = autostart_file();
    if !on {
        if f.exists() {
            std::fs::remove_file(&f).map_err(|e| format!("删除自启文件失败：{e}"))?;
        }
        return Ok("已关闭随系统启动".into());
    }
    if let Some(dir) = f.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建自启目录失败：{e}"))?;
    }
    let exe = std::env::current_exe().map_err(|e| format!("取程序路径失败：{e}"))?;
    let cfg = Paths::detect().config_dir;
    let _ = std::fs::create_dir_all(&cfg);
    let icon = cfg.join("icon.png");
    let _ = std::fs::write(&icon, include_bytes!("../icons/128x128.png"));
    let body = format!(
        "[Desktop Entry]\nType=Application\nName=Ai Controller BY ICE\nComment=本地模型 / 小说工坊 / 文笔库 控制器\nExec=\"{}\"\nIcon={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exe.display(),
        icon.display()
    );
    std::fs::write(&f, body).map_err(|e| format!("写自启文件失败：{e}"))?;
    Ok(format!("已开启随系统启动：{}", f.display()))
}

fn settings_get() -> Value {
    let o = settings_obj();
    let theme = o.get("theme").and_then(|v| v.as_str()).unwrap_or("system").to_string();
    let autostart = autostart_file().is_file();
    let close_to_tray = o.get("close_to_tray").and_then(|v| v.as_bool()).unwrap_or(false);
    let topbar_monitor = o.get("topbar_monitor").and_then(|v| v.as_bool()).unwrap_or(true);
    let cfg = Paths::detect();
    json!({
        "ok": true,
        "theme": theme,
        "autostart": autostart,
        "autostart_file": autostart_file().display().to_string(),
        "close_to_tray": close_to_tray,
        "topbar_monitor": topbar_monitor,
        "config_dir": cfg.config_dir.display().to_string(),
        "data_dir": cfg.data_dir.display().to_string(),
        "download_dir": cfg.download_dir.display().to_string(),
        "home": cfg.home.display().to_string(),
        "version": env!("CARGO_PKG_VERSION"),
    })
}

fn gsettings_text(schema: &str, key: &str) -> String {
    std::process::Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_matches('\'').trim().to_string())
        .unwrap_or_default()
}

fn system_theme_get() -> Value {
    let cs = gsettings_text("org.gnome.desktop.interface", "color-scheme").to_lowercase();
    let gtk = gsettings_text("org.gnome.desktop.interface", "gtk-theme").to_lowercase();
    let theme = if cs.contains("prefer-dark") || cs == "dark" {
        "dark"
    } else if cs.contains("prefer-light") || cs == "light" {
        "light"
    } else if gtk.contains("dark") {
        "dark"
    } else {
        "light"
    };
    json!({"ok": true, "theme": theme, "color_scheme": cs, "gtk_theme": gtk})
}

fn settings_set(p: &Value) -> Value {
    let key = p["key"].as_str().unwrap_or("");
    let path = settings_path();
    let mut obj = settings_obj();
    match key {
        "theme" => {
            let v = p["value"].as_str().unwrap_or("system");
            if !matches!(v, "system" | "light" | "dark") {
                return fail("主题只能是 system / light / dark");
            }
            obj.insert("theme".into(), json!(v));
            if let Err(e) = store::write_json(&path, &Value::Object(obj)) {
                return fail(e);
            }
            ok(format!("主题已保存：{}", v))
        }
        "autostart" => {
            let on = p["value"].as_bool().unwrap_or(false);
            let msg = match autostart_apply(on) {
                Ok(m) => m,
                Err(e) => return fail(e),
            };
            obj.insert("autostart".into(), json!(on));
            let _ = store::write_json(&path, &Value::Object(obj));
            ok(msg)
        }
        "close_to_tray" => {
            let on = p["value"].as_bool().unwrap_or(false);
            obj.insert("close_to_tray".into(), json!(on));
            if let Err(e) = store::write_json(&path, &Value::Object(obj)) {
                return fail(e);
            }
            ok(if on { "已开启：关闭主窗口时最小化到托盘" } else { "已关闭：关闭主窗口直接退出" })
        }
        "topbar_monitor" => {
            let on = p["value"].as_bool().unwrap_or(true);
            obj.insert("topbar_monitor".into(), json!(on));
            if let Err(e) = store::write_json(&path, &Value::Object(obj)) {
                return fail(e);
            }
            ok(if on { "标题栏已显示系统监控" } else { "标题栏已隐藏系统监控" })
        }
        _ => fail("不认识的设置项"),
    }
}

pub fn cpu_percent_now() -> f64 {
    cpu_stats().0
}

pub fn ram_used_total_mib() -> (u64, u64) {
    let t = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |k: &str| -> Option<u64> {
        t.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
    };
    let total = get("MemTotal:").unwrap_or(0) / 1024;
    let avail = get("MemAvailable:").or_else(|| get("MemFree:")).unwrap_or(0) / 1024;
    (total.saturating_sub(avail), total)
}

fn ram_used_mib() -> Option<u64> {
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    let get = |k: &str| -> Option<u64> {
        t.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
    };
    let total = get("MemTotal:");
    let avail = get("MemAvailable:").or_else(|| get("MemFree:"));
    match (total, avail) {
        (Some(a), Some(b)) if a > b => Some((a - b) / 1024),
        _ => None,
    }
}

type ReachEntry = (Option<bool>, String);
static REMOTE_REACH: OnceLock<Mutex<HashMap<u16, ReachEntry>>> = OnceLock::new();
static REMOTE_TESTING_ALL: AtomicBool = AtomicBool::new(false);

fn reach_state() -> &'static Mutex<HashMap<u16, ReachEntry>> {
    REMOTE_REACH.get_or_init(|| Mutex::new(HashMap::new()))
}

fn set_reach(port: u16, ok: Option<bool>, msg: &str) {
    if let Ok(mut g) = reach_state().lock() {
        g.insert(port, (ok, msg.to_string()));
    }
}

fn update_reach_by_key(paths: &Paths, key: &str, ok: bool, msg: &str) {
    let port = key.parse::<u16>().ok();
    if let Some(m) = remote::list(paths).into_iter().find(|m| m.id == key || Some(m.port) == port) {
        set_reach(m.port, Some(ok), msg);
    }
}

pub fn remote_test_all() -> Value {
    if REMOTE_TESTING_ALL.swap(true, Ordering::SeqCst) {
        return ok("远程模型连通性测试已在进行");
    }
    std::thread::spawn(|| {
        let paths = Paths::detect();
        let rows = remote::list(&paths);
        if let Ok(mut g) = reach_state().lock() {
            for rm in &rows {
                g.insert(rm.port, (None, "测试中…".to_string()));
            }
        }
        for rm in rows {
            match remote::test_connection(&rm) {
                Ok(m) => set_reach(rm.port, Some(true), &m),
                Err(e) => set_reach(rm.port, Some(false), &e),
            }
        }
        REMOTE_TESTING_ALL.store(false, Ordering::SeqCst);
    });
    ok("已开始测试远程模型连通性")
}

pub fn remote_add(p: &Value) -> Value {
    let paths = Paths::detect();
    let provider = p["provider"].as_str().unwrap_or("");
    let model = p["model"].as_str().unwrap_or("");
    let base_url = p["base_url"].as_str().unwrap_or("");
    let api_key = p["api_key"].as_str().unwrap_or("");
    let label = p["label"].as_str().unwrap_or("");
    let ctx = p["ctx"].as_u64().unwrap_or(64000);
    let think = p["think"].as_str().unwrap_or("auto");
    let think_level = p["think_level"].as_str().unwrap_or("");
    let max_out = p["max_out"].as_u64().unwrap_or(0);
    let pre_tested = p["pre_tested"].as_bool().unwrap_or(false);
    match remote::add(&paths, provider, model, base_url, api_key, label, ctx, think, think_level, max_out) {
        Ok(rm) => {
            let (test_ok, tmsg) = if pre_tested {
                (true, "已通过添加前连通测试".to_string())
            } else {
                match remote::test_connection(&rm) {
                    Ok(m) => (true, m),
                    Err(e) => (false, e),
                }
            };
            set_reach(rm.port, Some(test_ok), &tmsg);
            json!({
                "ok": true,
                "test_ok": test_ok,
                "test_msg": tmsg,
                "msg": format!("已添加远程模型：{}（{}）；{}", rm.label, remote::provider_name(&rm.provider), tmsg),
                "model": remote::list_ui(&paths).into_iter().find(|x| x["port"].as_u64() == Some(rm.port as u64)),
            })
        }
        Err(e) => fail(e),
    }
}

fn merge_catalog_meta(mut rows: Vec<Value>, catalog: &[Value]) -> Vec<Value> {
    for row in &mut rows {
        let id = row["id"].as_str().unwrap_or("").to_string();
        if let Some(c) = catalog.iter().find(|x| x["id"].as_str() == Some(id.as_str())) {
            if let Some(label) = c["label"].as_str() {
                row["label"] = json!(label);
            }
            if row.get("ctx").and_then(Value::as_u64).unwrap_or(0) == 0 {
                if let Some(ctx) = c.get("ctx") {
                    row["ctx"] = ctx.clone();
                }
            }
            if c.get("reasoning").and_then(Value::as_bool).unwrap_or(false) {
                row["reasoning"] = json!(true);
            }
        }
    }
    rows
}

pub fn remote_fetch_models(p: &Value) -> Value {
    let provider = p["provider"].as_str().unwrap_or("");
    let base_url = p["base_url"].as_str().unwrap_or("");
    let api_key = p["api_key"].as_str().unwrap_or("");
    if provider.trim() == "custom" {
        return match remote::fetch_models(provider, base_url, api_key) {
            Ok(models) => json!({"ok": true, "msg": format!("已获取 {} 个可用模型", models.len()), "models": models}),
            Err(e) => fail(e),
        };
    }
    let paths = Paths::detect();
    let catalog = remote::catalog_models(&paths, provider).unwrap_or_default();
    let builtin = remote::builtin_models(provider);
    if api_key.trim().is_empty() {
        if !catalog.is_empty() {
            return json!({
                "ok": true,
                "catalog": true,
                "msg": format!("未填写 API Key，已显示当前厂商模型目录（{} 个）；填写 Key 后可拉取账号可用模型", catalog.len()),
                "models": catalog,
            });
        }
        if !builtin.is_empty() {
            return json!({
                "ok": true,
                "builtin": true,
                "msg": format!("未填写 API Key，已显示内置常用模型（{} 个）；填写 Key 后可获取厂商实时模型列表", builtin.len()),
                "models": builtin,
            });
        }
        return fail("获取模型目录失败，请检查网络或稍后重试");
    }
    match remote::fetch_models(provider, base_url, api_key) {
        Ok(live) => {
            let merged = merge_catalog_meta(live, &catalog);
            json!({"ok": true, "msg": format!("已获取 {} 个可用模型", merged.len()), "models": merged})
        }
        Err(e) if !catalog.is_empty() => json!({
            "ok": true,
            "catalog": true,
            "fallback": true,
            "msg": format!("实时获取失败：{e}；已显示公共模型目录（{} 个）", catalog.len()),
            "models": catalog,
        }),
        Err(e) if !builtin.is_empty() => json!({
            "ok": true,
            "builtin": true,
            "fallback": true,
            "msg": format!("实时获取失败：{e}；先显示内置常用模型（{} 个）", builtin.len()),
            "models": builtin,
        }),
        Err(e) => fail(e),
    }
}

fn remote_key_get(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"].as_str().map(|s| s.to_string()).or_else(|| p["port"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    match remote::key_get(&paths, &key) {
        Ok(k) => json!({"ok": true, "key": k, "masked": remote::mask_key(&k)}),
        Err(e) => fail(e),
    }
}

fn remote_key_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"].as_str().map(|s| s.to_string()).or_else(|| p["port"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    let new_key = p["api_key"].as_str().unwrap_or("");
    let pre_tested = p["pre_tested"].as_bool().unwrap_or(false);
    match remote::key_set(&paths, &key, new_key) {
        Ok(m) => {
            let (test_ok, tmsg) = if pre_tested {
                (true, "已通过保存前连通测试".to_string())
            } else {
                match remote::test_by_id(&paths, &key) {
                    Ok(x) => (true, x),
                    Err(e) => (false, e),
                }
            };
            update_reach_by_key(&paths, &key, test_ok, &tmsg);
            json!({"ok": true, "test_ok": test_ok, "test_msg": tmsg, "msg": format!("{}；{}", m, tmsg)})
        }
        Err(e) => fail(e),
    }
}

fn remote_ctx_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"].as_str().map(|s| s.to_string()).or_else(|| p["port"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    let ctx = p["ctx"].as_u64().unwrap_or(0);
    match remote::ctx_set(&paths, &key, ctx) {
        Ok(v) => json!({"ok": true, "ctx": v, "msg": format!("上下文长度已更新为 {}", v)}),
        Err(e) => fail(e),
    }
}

fn remote_max_out_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"].as_str().map(|s| s.to_string()).or_else(|| p["port"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    let max_out = p["max_out"].as_u64().unwrap_or(0);
    match remote::max_out_set(&paths, &key, max_out) {
        Ok(v) => json!({"ok": true, "max_out": v, "msg": format!("最大输出长度已更新为 {}", v)}),
        Err(e) => fail(e),
    }
}

fn remote_test_draft(p: &Value) -> Value {
    let provider = p["provider"].as_str().unwrap_or("");
    let model = p["model"].as_str().unwrap_or("");
    let base_url = p["base_url"].as_str().unwrap_or("");
    let api_key = p["api_key"].as_str().unwrap_or("");
    match remote::test_draft(provider, model, base_url, api_key) {
        Ok(m) => json!({"ok": true, "test_ok": true, "msg": m}),
        Err(e) => json!({"ok": false, "test_ok": false, "msg": e}),
    }
}

fn remote_remove(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"].as_str().map(|s| s.to_string()).or_else(|| p["port"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    match remote::remove(&paths, &key) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

fn snapshot() -> Value {
    let p = Paths::detect();
    let probe = gpu::probe_quick();
    let items = scan::scan_home(&p);
    let (stt, state_note) = store::load_state(&p.state());
    let running: HashSet<u16> = stt.servers.values().map(|r| r.port).collect();
    let (prefs, prefs_note) = store::load_prefs(&p.prefs());
    let services = srv::server_status(&p);
    let profiles = ctx_profiles_view(&p);
    let cache = prefs.kv_cache.clone().unwrap_or_else(|| "f16".to_string());
    let raw_models: Vec<scan::ModelRow> = scan::model_list(&items, &running, prefs.quant_pref.as_deref())
        .into_iter()
        .filter(|m| !m.group.contains("扩散"))
        .collect();
    let text_count = items.iter().filter(|it| !it.group.contains("扩散")).count();
    let free_mib = probe.primary().map(|g| g.free_mib()).unwrap_or(0);
    let (cpu_pct, cpu_cores, cpu_threads, cpu_model) = cpu_stats();
    let saved_engines = prefs.rest.get("model_engine").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let autostart_models = prefs.rest.get("autostart_models").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let legacy = legacy_prefs_value();
    // 没单独选过引擎的模型用旧版记下的默认引擎（basalt），不跟着别的模型改动走
    let last_engine = match legacy.as_ref().and_then(|v| v.get("engine")).and_then(|v| v.as_str()) {
        Some(e) if matches!(e, "llama" | "kobold" | "strata" | "basalt") => e.to_string(),
        _ => "llama".to_string(),
    };
    let legacy_ctx: serde_json::Map<String, Value> = legacy
        .as_ref()
        .and_then(|v| v.get("ctx_default"))
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let locked_ports: HashSet<u16> = raw_models
        .iter()
        .filter_map(|m| {
            let mid = if m.family.trim().is_empty() { scan::clean_model_id(&m.file) } else { scan::clean_model_id(&m.family) };
            let (pl, pv, _, _) = lock_of(&p, &mid, &m.file);
            if pl { pv.map(|x| x as u16) } else { None }
        })
        .collect();
    // 随软件启动但当前没在跑的模型，先把它计划占的显存预留出来，用来给别的模型算能不能启动
    let autostart_planned: Vec<(String, u64)> = autostart_models
        .iter()
        .filter_map(|(_mid, cfg)| {
            let path = cfg["path"].as_str().unwrap_or("").to_string();
            if path.is_empty() || !Path::new(&path).is_file() || services.iter().any(|s| s.rec.path == path) {
                return None;
            }
            let engine = autostart_cfg_engine(cfg, &path);
            let ctx = cfg["ctx"].as_u64().unwrap_or(8192);
            let fe = srv::engine_feasible(&p, &engine, Path::new(&path), ctx, &cache, None, 4096);
            Some((path, fe.vram_mib))
        })
        .collect();
    let models: Vec<Value> = raw_models
        .iter()
        .map(|m| {
            let stem = m
                .file
                .trim_end_matches(".gguf")
                .trim_end_matches(".strata")
                .trim_end_matches(".basalt");
            let prof = profiles
                .get(&m.family)
                .or_else(|| profiles.get(stem))
                .or_else(|| profiles.get(&m.file));
            let model_id = if m.family.trim().is_empty() { scan::clean_model_id(&m.file) } else { scan::clean_model_id(&m.family) };
            let (port_locked, port_lock, ctx_locked, ctx_lock) = lock_of(&p, &model_id, &m.file);
            let leg_ctx = || {
                legacy_ctx
                    .get(&m.family)
                    .or_else(|| legacy_ctx.get(m.family.as_str()))
                    .or_else(|| legacy_ctx.get(&model_id))
                    .or_else(|| {
                        // 旧 prefs 的 key 是家族名（可能没有量化尾缀），按前缀/包含匹配一次
                        legacy_ctx.iter().find(|(k, _)| {
                            let kk = k.to_lowercase();
                            let fam = m.family.to_lowercase();
                            fam.starts_with(&kk) || kk.starts_with(&fam)
                        }).map(|(_, v)| v)
                    })
                    .and_then(|v| v.as_u64())
            };
            let dctx = ctx_lock.unwrap_or_else(|| {
                prefs
                    .ctx_for(&m.family)
                    .or_else(leg_ctx)
                    .or_else(|| prof.and_then(|x| x["rec"].as_u64()))
                    .unwrap_or_else(|| if m.train_ctx > 0 { m.train_ctx.min(32768) } else { 8192 })
            });
            let low = m.file.to_lowercase();
                    // 生效引擎：有单独选过就用记住的；没选过按这个模型的原生默认（.basalt→Basalt、.strata→Strata、其余 llama.cpp）
            let native = if low.ends_with(".basalt") {
                "basalt"
            } else if low.ends_with(".strata") {
                "strata"
            } else {
                "llama"
            };
            let mut chosen = native.to_string();
            if let Some(cand) = saved_engines.get(&model_id).and_then(|v| v.as_str()) {
                if matches!(cand, "llama" | "kobold" | "strata" | "basalt") && engine_avail(&p, cand) {
                    chosen = cand.to_string();
                }
            }
            if !engine_avail(&p, &chosen) {
                chosen = "llama".to_string();
            }
            if m.embed {
                chosen = "llama".to_string();
            }
            let (eng, eng_label) = (chosen.as_str(), engine_label_of(&chosen));
            let moe = scan::is_moe_model(Path::new(&m.path));
            let (mut fit_ok, need_mib, ram_mib, mut fit_why, fit_basis) = if m.embed {
                (true, 374u64, 0u64, "编码器 -ngl 0（会占用少量 CUDA 上下文）".to_string(), "embed".to_string())
            } else {
                let use_eng = if low.ends_with(".basalt") { "basalt" } else if low.ends_with(".strata") { "strata" } else { eng };
                let fe = srv::engine_feasible(&p, use_eng, Path::new(&m.path), dctx, &cache, Some(moe), 4096);
                (fe.ok, fe.vram_mib, fe.ram_mib, fe.why, fe.basis)
            };
            let reserved_others: u64 = autostart_planned
                .iter()
                .filter(|(pth, _)| *pth != m.path)
                .map(|(_, v)| *v)
                .sum();
            if reserved_others > 0 {
                let free_eff = free_mib.saturating_sub(reserved_others);
                let fits = need_mib <= free_eff.saturating_sub(700);
                fit_ok = fit_ok && fits;
                if fits {
                    fit_why = format!("{fit_why}；已扣除其他随软件启动预留 {reserved_others} MiB");
                } else {
                    fit_why = format!("{fit_why}；扣除其他随软件启动预留 {reserved_others} MiB 后只剩 {free_eff} MiB，装不下");
                }
            }
            let svc = services
                .iter()
                .find(|s| s.rec.path == m.path || (s.rec.path.is_empty() && s.rec.file == m.file));
            let mut v = serde_json::to_value(m).unwrap_or_else(|_| json!({}));
            if let Some(o) = v.as_object_mut() {
                o.insert("model_id".into(), json!(model_id));
                o.insert("autostart".into(), json!(autostart_models.contains_key(&model_id)));
                o.insert("ctx_default".into(), json!(dctx));
                o.insert("port_locked".into(), json!(port_locked));
                o.insert("port_lock".into(), json!(port_lock));
                o.insert("ctx_locked".into(), json!(ctx_locked));
                o.insert("ctx_lock".into(), json!(ctx_lock));
                if !port_locked {
                    if let Some(sg) = m.suggest {
                        if locked_ports.contains(&sg) {
                            let adj = scan::suggest_port(8080, &locked_ports);
                            o.insert("suggest".into(), json!(adj));
                        }
                    }
                }
                o.insert("engine".into(), json!(eng));
                o.insert("engine_label".into(), json!(eng_label));
                o.insert("moe".into(), json!(moe));
                o.insert("fit_ok".into(), json!(fit_ok));
                o.insert("need_mib".into(), json!(need_mib));
                o.insert("ram_mib".into(), json!(ram_mib));
                o.insert("fit_why".into(), json!(fit_why));
                o.insert("fit_basis".into(), json!(fit_basis));
                o.insert("free_mib".into(), json!(free_mib));
                o.insert("running".into(), json!(svc.is_some()));
                o.insert("running_port".into(), json!(svc.map(|s| s.rec.port)));
                o.insert("running_ready".into(), json!(svc.map(|s| s.ready).unwrap_or(false)));
            }
            v
        })
        .collect();
    let mut remote_models = remote::list_ui(&p);
    let reach = reach_state().lock().map(|g| g.clone()).unwrap_or_default();
    for m in &mut remote_models {
        let port = m["port"].as_u64().unwrap_or(0) as u16;
        let (st, msg) = reach.get(&port).cloned().unwrap_or((None, "测试中…".to_string()));
        m["reachable"] = match st {
            Some(v) => json!(v),
            None => Value::Null,
        };
        m["reach_text"] = json!(match st {
            Some(true) => "可达",
            Some(false) => "不可达",
            None => "测试中",
        });
        m["reach_msg"] = json!(msg);
    }
    let home = &p.home;
    let gpus: Vec<Value> = probe
        .gpus
        .iter()
        .map(|g| {
            json!({
                "index": g.index, "name": g.name,
                "total_mib": g.total_mib, "used_mib": g.used_mib,
                "free_mib": g.free_mib(), "backend": g.backend.label(),
            })
        })
        .collect();
    json!({
        "gpu": {"gpus": gpus, "note": probe.note, "ram_total_mib": probe.ram_total_mib, "ram_used_mib": ram_used_mib().unwrap_or(0)},
        "cpu": {"percent": cpu_pct, "cores": cpu_cores, "threads": cpu_threads, "model": cpu_model},
        "engines": {
            "llama_bin": srv::llama_bin_at(home).display().to_string(),
            "llama_bin_qwen4": srv::llama_bin_qwen4_at(home).display().to_string(),
            "basalt_bin": srv::basalt_bin_at(home),
            "kobold": srv::kobold_state_at(home),
            "strata": srv::strata_state_at(home),
        },
        "models": models,
        "quants": scan::quant_choices(&items),
        "model_count": text_count,
        "services": services,
        "remote_models": remote_models,
        "remote_providers": remote::providers(),
        "prefs": {
            "kv_cache": prefs.kv_cache,
            "engine": prefs.engine,
            "quant_pref": prefs.quant_pref,
            "ctx_default": prefs.ctx_default,
            "novel_root": novel_root_of(&p).display().to_string(),
        },
        "profiles": profiles,
        "notes": {"state": state_note, "prefs": prefs_note},
        "root": {"home": home.display().to_string(), "data_dir": p.data_dir.display().to_string()},
    })
}

fn pref_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("");
    if key.is_empty() {
        return fail("key 不能为空");
    }
    let path = paths.prefs();
    let mut obj: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    obj.insert(key.to_string(), p.get("value").cloned().unwrap_or(Value::Null));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(format!("偏好已保存：{key}")),
        Err(e) => fail(e),
    }
}

fn ctx_default_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let family = p["family"].as_str().unwrap_or("").trim().to_string();
    let ctx = p["ctx"].as_u64().unwrap_or(0);
    if family.is_empty() || ctx < 512 {
        return fail("家族名不能为空，ctx 不能低于 512");
    }
    let path = paths.prefs();
    let mut obj: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut tbl = obj.get("ctx_default").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    tbl.insert(family.clone(), json!(ctx));
    obj.insert("ctx_default".into(), Value::Object(tbl));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(format!("已记住 {family} → ctx {ctx}")),
        Err(e) => fail(e),
    }
}

fn model_feasible(p: &Value) -> Value {
    let paths = Paths::detect();
    let path = p["path"].as_str().unwrap_or("");
    if path.is_empty() {
        return fail("缺少模型路径");
    }
    let engine = p["engine"].as_str().unwrap_or("llama");
    let ctx = p["ctx"].as_u64().unwrap_or(8192);
    let cache = p["cache"].as_str().unwrap_or("f16");
    let moe = p["moe"].as_bool().unwrap_or(false);
    let moe_cache = p["moe_cache"].as_u64().unwrap_or(4096);
    let fe = srv::engine_feasible(&paths, engine, Path::new(path), ctx, cache, Some(moe), moe_cache);
    let reserved = autostart_reserved_vram(&paths, path);
    let (fit_ok, why) = if reserved > 0 {
        let free_eff = srv::gpu_free_mib().saturating_sub(reserved);
        let fits = fe.ok && fe.vram_mib <= free_eff.saturating_sub(700);
        (
            fits,
            if fits {
                format!("{}；已扣除其他随软件启动预留 {} MiB", fe.why, reserved)
            } else {
                format!("{}；扣除其他随软件启动预留 {} MiB 后只剩 {} MiB，装不下", fe.why, reserved, free_eff)
            },
        )
    } else {
        (fe.ok, fe.why)
    };
    json!({"ok": true, "fit_ok": fit_ok, "vram_mib": fe.vram_mib, "ram_mib": fe.ram_mib, "why": why, "basis": fe.basis})
}

fn service_start(p: &Value) -> Value {
    let paths = Paths::detect();
    let path = p["path"].as_str().unwrap_or("");
    if path.is_empty() {
        return fail("没选模型");
    }
    let (port_locked, port_lock, _cl, _cv) = lock_for_path(&paths, path);
    let req_port = p["port"].as_u64().unwrap_or(0);
    let use_port = if let (true, Some(lp)) = (port_locked, port_lock) {
        if req_port != 0 && req_port != lp {
            return fail(format!("端口已锁定为 {lp}，先点锁图标解锁再改"));
        }
        lp as u16
    } else {
        req_port as u16
    };
    let mut spec = srv::StartSpec::new(
        path,
        use_port,
        p["ctx"].as_u64().unwrap_or(8192),
        p["ngl"].as_i64().unwrap_or(srv::NGL_ALL),
    );
    spec.alias = p["alias"].as_str().unwrap_or("").to_string();
    spec.force = p["force"].as_bool().unwrap_or(false);
    spec.cache = p["cache"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
    spec.engine = p["engine"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
    spec.moe = p["moe"].as_bool();
    spec.moe_cache = p["moe_cache"].as_i64().unwrap_or(4096);
    spec.expert_cache = p["expert_cache"].as_u64();
    spec.vram_reserve_mib = p["vram_reserve_mib"].as_u64();
    spec.basalt_ram_reserve_mib = p["basalt_ram_reserve_mib"].as_i64();
    match srv::start(&paths, &spec) {
        Ok(s) => ok(s.msg),
        Err(e) => fail(e),
    }
}

fn bench_start(p: &Value) -> Value {
    let paths = Paths::detect();
    if BENCH_RUNNING.load(Ordering::SeqCst) {
        return fail("实测已经在跑了");
    }
    let model = p["model"].as_str().unwrap_or("").to_string();
    if model.is_empty() {
        return fail("没选模型");
    }
    BENCH_RUNNING.store(true, Ordering::SeqCst);
    BENCH_CANCEL.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let b = bench::Bench::new(&paths);
        let _rep = b.run_with(Path::new(&model), &|| BENCH_CANCEL.load(Ordering::SeqCst));
        BENCH_RUNNING.store(false, Ordering::SeqCst);
    });
    ok("已开始实测 ctx（进度会在下面刷新）")
}

fn bench_status() -> Value {
    let paths = Paths::detect();
    let st = std::fs::read_to_string(paths.cache().join("ctx-probe.status.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or(Value::Null);
    json!({"running": BENCH_RUNNING.load(Ordering::SeqCst), "status": st})
}

// ---------------------------------------------------------------- 第 2 页：ComfyUI

fn comfy_view() -> Value {
    let paths = Paths::detect();
    let mut v = serde_json::to_value(comfy::state(&paths)).unwrap_or(json!({}));
    if let Some(obj) = v.as_object_mut() {
        obj.insert("catalog".into(), serde_json::to_value(comfy::catalog(&paths)).unwrap_or(json!([])));
    }
    v
}

fn comfy_act(p: &Value) -> Value {
    let paths = Paths::detect();
    let op = p["op"].as_str().unwrap_or("");
    match op {
        "start" => {
            if comfy::state(&paths).alive {
                return ok("ComfyUI 已经在跑了，直接打开页面");
            }
            let svcs: Vec<srv::ServerRow> = srv::server_status(&paths).into_iter().filter(|s| s.ready).collect();
            if !svcs.is_empty() {
                let stop_them = p["stop_services"].as_bool().unwrap_or(false);
                if !stop_them {
                    let list = svcs
                        .iter()
                        .map(|s| format!(":{} {}（ctx {}）", s.rec.port, s.rec.file, s.rec.ctx))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let g = gpu::probe_quick();
                    let vram_note = g.primary().map(|x| format!("当前显存 {} / {} MiB。", x.used_mib, x.total_mib)).unwrap_or_default();
                    return json!({"ok":false, "need_stop":true,
                        "msg": format!("显存可能不够，先停掉模型服务？现在有 {} 个模型服务在跑：\n{}\n\nComfyUI 出图会占用较多显存，{}先停掉这些模型服务再启动？", svcs.len(), list, vram_note)});
                }
                for s in &svcs {
                    let _ = srv::stop(&paths, s.rec.port);
                }
            }
            from_res(comfy::start(&paths))
        }
        "open" => from_res(comfy::open(&paths)),
        "free" => from_res(comfy::free()),
        "close" => from_res(comfy::close(&paths)),
        _ => fail("未知 ComfyUI 动作"),
    }
}

// ---------------------------------------------------------------- 第 3 页：opencode

fn opencode_act(p: &Value) -> Value {
    let paths = Paths::detect();
    let op = p["op"].as_str().unwrap_or("");
    match op {
        "web-start" => from_res(opencode::web_start(&paths)),
        "web-stop" => from_res(opencode::web_stop()),
        "web-open" => from_res(opencode::web_open(&paths)),
        "web-log" => ok(opencode::log_tail(&paths, 8000)),
        "sessions" => match opencode::sessions(&paths) {
            Ok(rows) => json!({"ok": true, "rows": rows, "msg": format!("{} 条会话", rows.len())}),
            Err(e) => fail(e),
        },
        "sessions-clear" => from_res(opencode::sessions_clear(&paths)),
        "log-clear" => from_res(opencode::log_clear(&paths)),
        "trash-open" => from_res(opencode::trash_open(&paths)),
        "terminal" => from_res(opencode::terminal(&paths)),
        "attach" => {
            let model = p["model"].as_str().unwrap_or("");
            let port = p["port"].as_u64().unwrap_or(0) as u16;
            let ctx = p["ctx"].as_u64().unwrap_or(0);
            from_res(opencode::attach(&paths, model, port, ctx))
        }
        _ => fail("未知 opencode 动作"),
    }
}

// ---------------------------------------------------------------- 第 4 页：SillyTavern

fn st_view() -> Value {
    let paths = Paths::detect();
    let ports: Vec<u16> = srv::server_status(&paths).into_iter().map(|r| r.rec.port).collect();
    let st_obj = st::state(&paths, &ports);
    let mut v = serde_json::to_value(&st_obj).unwrap_or(json!({}));
    let services: Vec<Value> = srv::server_status(&paths)
        .into_iter()
        .filter(|r| r.ready)
        .map(|r| json!({"port": r.rec.port, "file": r.rec.file, "ctx": r.rec.ctx, "engine": r.rec.engine}))
        .collect();
    v["services"] = json!(services);
    v
}

fn st_act(p: &Value) -> Value {
    let paths = Paths::detect();
    let op = p["op"].as_str().unwrap_or("");
    match op {
        "start" => from_res(st::start(&paths)),
        "stop" => from_res(st::stop(&paths)),
        "open" => from_res(st::open(&paths)),
        "log" => ok(st::log_tail(&paths, st::LOG_TAIL_BYTES)),
        "attach" => {
            let model = p["model"].as_str().unwrap_or("");
            let port = p["port"].as_u64().unwrap_or(0) as u16;
            let ctx = p["ctx"].as_u64().unwrap_or(0);
            from_res(st::set_backend(&paths, model, port, ctx))
        }
        _ => fail("未知 SillyTavern 动作"),
    }
}

// ---------------------------------------------------------------- 第 5 页：小说工坊

fn novel_view() -> Value {
    let paths = Paths::detect();
    let root = novel_root_of(&paths);
    set_env(&paths, 0, "", 8192);
    let mut books = rt::novel_list();
    let style_root = style_root_of(&paths);
    for b in books.iter_mut() {
        let name = b["name"].as_str().unwrap_or("").to_string();
        let d = root.join(&name);
        let has_cards = ["设定卡.md", "人物状态.md", "前情摘要.md", "故事线.md"]
            .iter()
            .any(|f| std::fs::metadata(d.join(f)).map(|m| m.len() > 0).unwrap_or(false));
        let (a, c) = cast::novel_cast_load(&root, &style_root, &name);
        let cast_file = if c.is_some() {
            a.map(|x| cast::cast_file(&style_root, &x).display().to_string()).unwrap_or_default()
        } else {
            String::new()
        };
        b["has_cards"] = json!(has_cards);
        b["has_cast"] = json!(!cast_file.is_empty());
        b["cast_file"] = json!(cast_file);
    }
    let remotes = remote::list_ui(&paths);
    let services: Vec<Value> = srv::server_status(&paths)
        .into_iter()
        .filter(|r| r.ready && !r.rec.multimodal)
        .map(|r| {
            let mut o = json!({"port": r.rec.port, "file": r.rec.file, "alias": r.rec.alias, "engine": r.rec.engine, "ctx": r.rec.ctx});
            if r.rec.engine == "remote" {
                if let Some(rm) = remotes.iter().find(|x| x["port"].as_u64() == Some(r.rec.port as u64)) {
                    o["label"] = rm["label"].clone();
                    o["provider_name"] = rm["provider_name"].clone();
                }
            }
            o
        })
        .collect();
    json!({"books": books, "services": services, "root": root.display().to_string()})
}

fn novel_skill_list() -> Value {
    let paths = Paths::detect();
    set_env(&paths, 0, "", 8192);
    json!({"ok": true, "items": novel::skill_files_list()})
}

fn novel_skill_read(p: &Value) -> Value {
    let path = p["path"].as_str().unwrap_or("");
    match novel::skill_file_read(path) {
        Ok(t) => json!({"ok": true, "text": t}),
        Err(e) => fail(e),
    }
}

fn novel_skill_write(p: &Value) -> Value {
    let paths = Paths::detect();
    set_env(&paths, 0, "", 8192);
    let path = p["path"].as_str().unwrap_or("");
    let text = p["text"].as_str().unwrap_or("");
    match novel::skill_file_write(path, text) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

fn novel_prompt_root() -> PathBuf {
    let paths = Paths::detect();
    novel_root_of(&paths)
}

fn novel_prompt_list() -> Value {
    let root = novel_prompt_root();
    json!({"ok": true, "items": saobing_core::prompts::list_files(&root)})
}

fn novel_prompt_read(p: &Value) -> Value {
    let root = novel_prompt_root();
    let path = p["path"].as_str().unwrap_or("");
    match saobing_core::prompts::read_file(&root, path) {
        Ok(t) => json!({"ok": true, "text": t}),
        Err(e) => fail(e),
    }
}

fn novel_prompt_write(p: &Value) -> Value {
    let root = novel_prompt_root();
    let path = p["path"].as_str().unwrap_or("");
    let text = p["text"].as_str().unwrap_or("");
    match saobing_core::prompts::write_file(&root, path, text) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

fn novel_detail(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = novel_root_of(&paths);
    set_env(&paths, 0, "", 8192);
    let name = p["name"].as_str().unwrap_or("");
    let d = root.join(name);
    let _ = novel::novel_outline_read(name);
    let m = novel::meta(&root, name);
    let cards: Vec<Value> = ["设定卡", "人物状态", "大纲", "前情摘要", "故事线", "其他", "开书备注", "伏笔清单"]
        .iter()
        .map(|c| {
            let fp = d.join(format!("{c}.md"));
            let t = novel::read(&fp);
            let mt = std::fs::metadata(&fp).and_then(|m| m.modified()).ok().and_then(|x| x.duration_since(std::time::UNIX_EPOCH).ok()).map(|x| x.as_secs()).unwrap_or(0);
            json!({"name": c, "text": t, "chars": t.chars().count(), "mtime": mt, "path": fp.display().to_string()})
        })
        .collect();
    let chapters: Vec<Value> = novel::chapters(&root, name)
        .iter()
        .map(|cp| {
            let txt = novel::read(cp);
            let no = novel::novel_chapter_no(cp).unwrap_or(0);
            let title = txt.lines().next().unwrap_or("").trim().to_string();
            let words = txt.chars().filter(|c| !c.is_whitespace()).count();
            let mt = std::fs::metadata(cp).and_then(|m| m.modified()).ok().and_then(|x| x.duration_since(std::time::UNIX_EPOCH).ok()).map(|x| x.as_secs()).unwrap_or(0);
            json!({"path": cp.display().to_string(), "file": cp.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(),
                   "no": no, "title": title, "words": words, "mtime": mt})
        })
        .collect();
    let plan = novel::novel_plan(name);
    let (gap, unplanned) = novel::novel_plan_task_gap(name, None);
    let healthy = novel::novel_plan_health(name);
    let outline_txt = novel::read(&d.join("大纲.md"));
    let style_root = style_root_of(&paths);
    let (cast_path, cast_val) = cast::novel_cast_load(&root, &style_root, name);
    let cast_file = if cast_val.is_some() {
        cast_path.map(|x| cast::cast_file(&style_root, &x).display().to_string()).unwrap_or_default()
    } else {
        String::new()
    };
    let plan_rows_pack = {
        let all = novel::novel_plan_rows(name);
        let total = all.len();
        let lim = novel::NOVEL_PLAN_ROWS_MAX.max(200);
        let have = chapters.iter().filter_map(|c| c["no"].as_i64()).max().unwrap_or(0);
        let mut start = 0usize;
        if total > lim {
            let next_no = have + 1;
            start = all.iter().position(|r| r["no"].as_i64().unwrap_or(0) >= next_no).unwrap_or(total.saturating_sub(lim));
            start = start.saturating_sub(20);
            if start + lim > total { start = total.saturating_sub(lim); }
        }
        json!({"rows": all.into_iter().skip(start).take(lim).collect::<Vec<_>>(), "total": total, "start": start, "limit": lim})
    };
    json!({
        "meta": m,
        "archived": novel::is_archived(name),
        "cast_file": cast_file,
        "outline_txt": outline_txt,
        "cards": cards,
        "chapters": chapters,
        "plan": plan,
        "plan_volumes": novel::novel_plan_volumes(name),
        "gap": gap,
        "unplanned": unplanned,
        "plan_rows": plan_rows_pack,
        "plan_health": {"items": healthy.0, "note": healthy.1},
        "gap_warn": novel::novel_plan_gap_warn(name, None),
        "blueprint_txt": novel::novel_blueprint_read(name),
        "requirements_txt": novel::novel_requirements_read(name),
        "blueprint_tpl": novel::NOVEL_BLUEPRINT_TEMPLATE,
        "timeline": novel::timeline_load(name),
    })
}

fn novel_sync(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = novel_root_of(&paths);
    set_env(&paths, 0, "", 8192);
    let op = p["op"].as_str().unwrap_or("");
    let name = p["name"].as_str().unwrap_or("");
    if matches!(op, "archive_book" | "archive_list" | "archive_restore") {
        return match op {
            "archive_book" => {
                {
                    let j = job_state().lock().unwrap();
                    if j.busy && j.name == name {
                        return fail(format!("《{name}》还有任务在跑，等它结束或取消后再归档"));
                    }
                }
                from_pair(novel::novel_archive_book(name))
            }
            "archive_list" => json!({"ok": true, "rows": novel::novel_archive_list()}),
            _ => from_pair(novel::novel_archive_restore(p["id"].as_str().unwrap_or(""))),
        };
    }
    let read_only = matches!(
        op,
        "plan_health" | "plan_audit" | "snap_list" | "chapter_read" | "export" | "storyboard_view" | "residue" | "style_profile_read" | "requirements_read" | "timeline_get"
    );
    if !read_only && !name.is_empty() && novel::is_archived(name) {
        return fail(format!("《{name}》已归档收官；先在「归档列表」里回档解压后再操作"));
    }
    match op {
        "set_genre" => from_pair(novel::novel_set_genre(name, p["genre"].as_str().unwrap_or(""))),
        "plan_health" => {
            let (items, note) = novel::novel_plan_health(name);
            json!({"ok": true, "items": items, "msg": note})
        }
        "timeline_get" => json!({"ok": true, "timeline": novel::timeline_load(name)}),
        "timeline_save" => from_pair(novel::timeline_save(name, p.get("timeline").unwrap_or(&json!({})))),
        "plan_text_save" => {
            let r0 = novel::novel_plan_set_text(name, p["text"].as_str().unwrap_or(""));
            from_pair(with_plan_timeline(name, r0))
        }
        "blueprint_save" => from_pair(novel::novel_blueprint_save(name, p["text"].as_str().unwrap_or(""))),
        "plan_full_save" => {
            let total = p["total"].as_u64().unwrap_or(0);
            let ending = p["ending"].as_str().unwrap_or("");
            let vols: Vec<(u64, u64, String)> = p["volumes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| {
                            Some((
                                v["start"].as_u64()?,
                                v["end"].as_u64()?,
                                v["content"].as_str().unwrap_or("").to_string(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let r0 = novel::novel_plan_full_save(name, total, ending, &vols);
            from_pair(with_plan_timeline(name, r0))
        }
        "plan_audit" => {
            let rows = novel::novel_plan_audit(name, None);
            json!({"ok": true, "rows": rows, "msg": format!("计划体检 {} 条", rows.len())})
        }
        "save_plan" => {
            let text = p["block"].as_str().unwrap_or("");
            let d = novel::book_dir(&root, name);
            let _ = novel::novel_outline_read(name);
            let bak_dir = d.join("回收站/修改前/记忆卡");
            let _ = std::fs::create_dir_all(&bak_dir);
            let ts = novel::stamp_short();
            for fn_ in ["大纲.md", "章节计划.md"] {
                let fp = d.join(fn_);
                if fp.is_file() {
                    let stem = fn_.trim_end_matches(".md");
                    let _ = std::fs::copy(&fp, bak_dir.join(format!("{stem}.{ts}.md")));
                }
            }
            let r0 = match novel::novel_outline_write(name, text) {
                Ok(_) => (true, "大纲已保存".to_string()),
                Err(e) => (false, e),
            };
            from_pair(with_plan_timeline(name, r0))
        }
        "snap_list" => json!({"ok": true, "rows": novel::novel_snap_list(name)}),
        "snap_save" => {
            let (o, m, ts) = novel::novel_snap_save(name, p["label"].as_str().unwrap_or("手动"), p["title"].as_str().unwrap_or(""));
            json!({"ok": o, "msg": m, "ts": ts})
        }
        "snap_restore" => from_pair(novel::novel_snap_restore(name, p["ts"].as_str().unwrap_or(""), p["backup"].as_bool().unwrap_or(false))),
        "snap_delete" => from_pair(novel::novel_snap_delete(name, p["ts"].as_str().unwrap_or(""), p["hard"].as_bool().unwrap_or(false))),
        "delete_book" => {
            let hard = p["hard"].as_bool().unwrap_or(false);
            let drop_cast = p["drop_cast"].as_bool();
            let cast_msg = novel::novel_cast_on_delete(name, hard, drop_cast);
            let (o, m) = novel::novel_delete(name, hard);
            let msg = if cast_msg.is_empty() { m } else { format!("{}\n{}", m, cast_msg) };
            from_pair((o, msg))
        }
        "chapter_delete" => from_pair(novel::novel_delete_chapter(name, &PathBuf::from(p["path"].as_str().unwrap_or("")), p["hard"].as_bool().unwrap_or(false))),
        "chapter_read" => {
            let t = novel::read(&PathBuf::from(p["path"].as_str().unwrap_or("")));
            ok(t)
        }
        "export" => from_pair(novel::novel_export_as(name, p["out"].as_str().unwrap_or(""), p["format"].as_str().unwrap_or("txt"), p["split"].as_bool().unwrap_or(false))),
        "storyboard_view" => {
            let no = p["no"].as_i64().unwrap_or(0);
            let sb = novel::_novel_storyboard_find(name, no);
            let txt = sb.as_ref().map(|x| novel::read(x)).unwrap_or_default();
            let tpi = novel::_novel_storyboard_row_text(name, no, None);
            json!({"ok": true, "text": txt, "task": tpi, "has": sb.is_some()})
        }
        "residue" => {
            let msg = novel::novel_audit_residue(name, None);
            ok(msg)
        }
        "card_write" => {
            let card = p["card"].as_str().unwrap_or("");
            let cards = ["设定卡", "人物状态", "大纲", "前情摘要", "故事线", "其他", "开书备注", "伏笔清单"];
            if !cards.contains(&card) {
                return fail(format!("不认识的卡名：{card}"));
            }
            let d = novel::book_dir(&root, name);
            let bak_dir = d.join("回收站/修改前/记忆卡");
            let _ = std::fs::create_dir_all(&bak_dir);
            let ts = novel::stamp_short();
            if card == "大纲" {
                let _ = novel::novel_outline_read(name);
                for fn_ in ["大纲.md", "章节计划.md"] {
                    let fp = d.join(fn_);
                    if fp.is_file() {
                        let stem = fn_.trim_end_matches(".md");
                        let _ = std::fs::copy(&fp, bak_dir.join(format!("{stem}.{ts}.md")));
                    }
                }
                let r0 = match novel::novel_outline_write(name, p["text"].as_str().unwrap_or("")) {
                    Ok(_) => (true, "大纲已保存".to_string()),
                    Err(e) => (false, e),
                };
                return from_pair(with_plan_timeline(name, r0));
            }
            let fp = d.join(format!("{card}.md"));
            if fp.is_file() {
                let _ = std::fs::copy(&fp, bak_dir.join(format!("{card}.{ts}.md")));
            }
            match novel::write(&fp, p["text"].as_str().unwrap_or("")) {
                Ok(_) => ok(format!("{card} 已保存")),
                Err(e) => fail(e),
            }
        }
        "chapter_write" => {
            let fp = PathBuf::from(p["path"].as_str().unwrap_or(""));
            if fp.is_file() {
                let d = novel::book_dir(&root, name);
                let bak_dir = d.join("回收站/修改前");
                let _ = std::fs::create_dir_all(&bak_dir);
                let ts = novel::stamp_short();
                let fname = fp.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|| "ch.md".into());
                let _ = std::fs::copy(&fp, bak_dir.join(format!("{fname}.{ts}.md")));
            }
            match novel::write(&fp, p["text"].as_str().unwrap_or("")) {
                Ok(_) => ok("章节已保存"),
                Err(e) => fail(e),
            }
        }
        "style_profile_read" => ok(novel::novel_style_text(name)),
        "style_profile_write" => match novel::novel_style_save_text(name, p["text"].as_str().unwrap_or("")) {
            Ok(_) => ok("文笔和文风已保存"),
            Err(e) => fail(e),
        },
        "requirements_read" => ok(novel::novel_requirements_read(name)),
        "requirements_write" => match novel::novel_requirements_save(name, p["text"].as_str().unwrap_or("")) {
            Ok(msg) => ok(msg),
            Err(e) => fail(e),
        },
        "plan_put_line" => {
            let no = p["no"].as_i64().unwrap_or(0);
            let r0 = novel::novel_plan_put_line(name, no, p["line"].as_str().unwrap_or(""));
            from_pair(with_plan_timeline_one(name, no, r0))
        }
        _ => fail(format!("未知小说同步动作：{op}")),
    }
}


fn ask_blueprint(name: &str, draft: &str, idea: &str) -> Option<String> {
    match ask_ui("blueprint", json!({"name": name, "draft": draft, "idea": idea, "tpl": novel::NOVEL_BLUEPRINT_TEMPLATE})) {
        Some(v) => {
            if v["cancel"].as_bool().unwrap_or(false) {
                None
            } else {
                let t = v["text"].as_str().unwrap_or("").trim();
                Some(if t.is_empty() { draft.to_string() } else { t.to_string() })
            }
        }
        None => None,
    }
}

fn ask_style(name: &str, data: &Value) -> Option<Value> {
    let payload = json!({
        "name": name,
        "current": data["current"].as_str().unwrap_or(""),
        "optimized": data["optimized"].as_str().unwrap_or(""),
        "flaws": data["flaws"].clone(),
    });
    match ask_ui("style_profile", payload) {
        Some(v) => {
            if v == json!("cancel") || v["cancel"].as_bool().unwrap_or(false) {
                None
            } else {
                Some(v)
            }
        }
        None => None,
    }
}

fn with_plan_timeline(name: &str, res: (bool, String)) -> (bool, String) {
    if !res.0 {
        return res;
    }
    let (_, m) = novel::novel_timeline_plan_sync(name);
    if m.is_empty() || m.contains("没有未写章节") {
        res
    } else {
        (true, format!("{}\n时间线：{}", res.1, m))
    }
}

fn with_plan_timeline_one(name: &str, no: i64, res: (bool, String)) -> (bool, String) {
    if !res.0 || no <= 0 {
        return res;
    }
    let (_, m) = novel::novel_timeline_plan_sync_one(name, no);
    if m.is_empty() || m.contains("不需要") || m.contains("没有未写章节") {
        res
    } else {
        (true, format!("{}\n时间线：{}", res.1, m))
    }
}

fn with_plan_timeline_from(name: &str, res: (bool, String), from_no: i64) -> (bool, String) {
    if !res.0 {
        return res;
    }
    let (_, m) = novel::novel_timeline_plan_sync_from(name, from_no.max(1));
    if m.is_empty() || m.contains("没有未写章节") {
        res
    } else {
        (true, format!("{}\n时间线：{}", res.1, m))
    }
}

fn novel_job(p: &Value) -> Value {
    let kind = p["kind"].as_str().unwrap_or("").to_string();
    let name = p["name"].as_str().unwrap_or("").to_string();
    let a = p.get("args").cloned().unwrap_or_else(|| json!({}));
    let guard_name = if !name.is_empty() { name.clone() } else { a["name"].as_str().unwrap_or("").to_string() };
    if !guard_name.is_empty() && novel::is_archived(&guard_name) {
        return fail(format!("《{guard_name}》已归档收官；先在「归档列表」里回档解压后再操作"));
    }
    if let Err(e) = job_begin(&format!("novel:{kind}"), &name) {
        return fail(e);
    }
    let paths = Paths::detect();
    let kind2 = kind.clone();
    let cleanup_name = name.clone();
    let cleanup_kind = kind2.clone();
    std::thread::spawn(move || {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
        let pref_port = a["port"].as_u64().map(|x| x as u16);
        let svc = pick_text_server(&paths, pref_port);
        let (port, model, ctx) = svc.unwrap_or((a["port"].as_u64().unwrap_or(0) as u16, a["model"].as_str().unwrap_or("local").to_string(), a["ctx"].as_u64().unwrap_or(16384)));
        set_env(&paths, port, &model, ctx);
        let stop = || JOB_CANCEL.load(Ordering::SeqCst);
        let mut prog = |stage: &str, pct: f64| job_progress(stage, pct);
        let res: (bool, String) = match kind.as_str() {
            "create" => {
                let bp_cb = |draft: &str, idea: &str| ask_blueprint(&name, draft, idea);
                let plan_total = a["plan_total"].as_u64().filter(|x| *x > 0);
                let requirements = a["requirements"].as_str().unwrap_or("");
                let r0 = novel::novel_create(&name, a["genre"].as_str().unwrap_or(""), a["idea"].as_str().unwrap_or(""), plan_total, requirements, &mut prog, Some(&bp_cb));
                with_plan_timeline(&name, r0)
            }
            "write" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let count = a["count"].as_u64().unwrap_or(1).max(1) as usize;
                    let askq = a["ask"].as_bool().unwrap_or(false);
                    let words = a["words"].as_u64().unwrap_or(4000);
                    let user_hint = a["hint"].as_str().unwrap_or("").to_string();
                    let style_ref = a["style_ref"].as_bool().unwrap_or(true);
                    let first_note = a["note"].as_str().unwrap_or("").to_string();
                    let is_remote = novel::srv_info(port).engine == "remote";
                    let meter_key = format!("write|{}", if is_remote { "remote" } else { "local" });
                    let mut meter = progress::StageMeter::load(&paths.data_dir, &meter_key, WRITE_PROGRESS_PLAN, 0.0, 1.0);
                    let pmax = novel::novel_plan(&name)["planned_max"].as_i64().unwrap_or(0);
                    let mut msgs: Vec<String> = Vec::new();
                    let mut done = 0usize;
                    let mut failed = false;
                    for i in 0..count {
                        if stop() {
                            break;
                        }
                        let cur = novel::novel_context(&name)["next_no"].as_i64().unwrap_or(1);
                        if pmax > 0 && cur > pmax {
                            msgs.push(format!("计划只排到第 {pmax} 章，后面的没写"));
                            break;
                        }
                        let def_note = if i == 0 { first_note.clone() } else { String::new() };
                        let note = if i == 0 && !first_note.trim().is_empty() {
                            first_note.clone()
                        } else {
                            match ask_ui("note", json!({"no": cur, "default": def_note})) {
                                Some(v) if !v["cancel"].as_bool().unwrap_or(false) => v["note"].as_str().unwrap_or("").to_string(),
                                _ => {
                                    msgs.push(format!("第 {cur} 章的要求没填，这次没写"));
                                    break;
                                }
                            }
                        };
                        let ask_cb = |no: i64, qs: &[Value]| -> Vec<Value> {
                            match ask_ui("ask", json!({"no": no, "qs": qs})) {
                                Some(v) => v["answers"].as_array().cloned().unwrap_or_default(),
                                None => vec![Value::Null; qs.len()],
                            }
                        };
                        let confirm_cb = |body: &str, title: &str, why: &str| -> (bool, String) {
                            match ask_ui("confirm", json!({"title": title, "why": why, "body": body})) {
                                Some(v) => (v["ok"].as_bool().unwrap_or(false), v["body"].as_str().unwrap_or("").to_string()),
                                None => (false, String::new()),
                            }
                        };
                        // 修订闭环（CHG-001）：校验没通过时把问题清单摆到界面，回 None＝取消/丢弃本章
                        let revise_cb = |probs: &[Value]| -> Option<Vec<Value>> {
                            match ask_ui("revise", json!({"no": cur, "problems": probs})) {
                                Some(v) => {
                                    if v["cancel"].as_bool().unwrap_or(false) {
                                        None
                                    } else {
                                        v["answers"].as_array().cloned()
                                    }
                                }
                                None => None,
                            }
                        };
                        // 草稿审阅：初稿和问题一起摆到界面，作者可自己改或让模型轻微修改，确认后再写正文
                        let draft_review_cb = |payload: &Value| -> Option<Value> {
                            ask_ui("draft", payload.clone())
                        };
                        // 界面「写作提示词」只拼进本章要求，不能占内部重试通道 hint（否则写前核对/问答/验收重写全被跳过）
                        let note = if user_hint.trim().is_empty() {
                            note
                        } else if note.trim().is_empty() {
                            user_hint.clone()
                        } else {
                            format!("{}\n\n{}", note, user_hint)
                        };
                        meter.set_window(i as f64 / count as f64, 1.0 / count as f64);
                        {
                            let (lab, p) = meter.enter("prepare", &format!("第 {}/{} 章：正在写第 {cur} 章…", i + 1, count), 0.0);
                            job_progress(&lab, p);
                        }
                        let ask_opt: Option<&dyn Fn(i64, &[Value]) -> Vec<Value>> = if askq { Some(&ask_cb) } else { None };
                        let (okw, msg) = {
                            let mut wprog = |stage: &str, frac: f64| {
                                let (ph, label) = progress::split_phase(stage);
                                let (lab, p) = match ph {
                                    Some(ph) => meter.enter(ph, label, frac),
                                    None => meter.enter_current(label, frac),
                                };
                                job_progress(&lab, p);
                            };
                            novel::novel_write_chapter(&name, &note, words, &mut wprog, "", style_ref, &stop, Some(&confirm_cb), ask_opt, Some(&revise_cb), Some(&draft_review_cb))
                        };
                        if !okw {
                            msgs.push(msg);
                            failed = true;
                            break;
                        }
                        done += 1;
                        if stop() {
                            break;
                        }
                        let (cok, cmsg) = {
                            let mut cprog = |st: &str, pc: f64| {
                                let (lab, p) = meter.enter("cast", st, pc);
                                job_progress(&lab, p);
                            };
                            cast::novel_cast_update(&novel_root_of(&paths), &style_root_of(&paths), &name, Some(port), &model, ctx, None, None, "写新章", &mut cprog, &stop)
                        };
                        msgs.push(format!("第 {cur} 章：完成{}", if cok { format!("；人物表：{cmsg}") } else { format!("；⚠ {cmsg}") }));
                    }
                    meter.finish(&paths.data_dir);
                    let joined = msgs.join("\n\n");
                    if failed {
                        (false, joined)
                    } else if done == 0 {
                        (false, if joined.is_empty() { "已中断，没有写成新章".into() } else { joined })
                    } else {
                        (true, joined)
                    }
                }
            }
            "compress_memory" => {
                let cards: Vec<String> = a["cards"].as_array().map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
                novel::novel_compress_memory(&name, &cards, &mut prog)
            }
            "cast_clean" => {
                let (okc, msgc) = cast::novel_cast_cleanup(&novel_root_of(&paths), &style_root_of(&paths), &name, port, &model);
                (okc, msgc)
            }
            "cast_calls_fill" => cast::novel_cast_infer_calls(
                &novel_root_of(&paths),
                &style_root_of(&paths),
                &name,
                port,
                &model,
                &mut prog,
            ),
            "memory" => {
                let chs = novel::novel_chapters(&name);
                match chs.last() {
                    Some(last) => novel::novel_update_memory(&name, last, &mut prog),
                    None => (false, "这本还没有正文".into()),
                }
            }
            "rebuild" => novel::novel_rebuild_memory(&name, &mut prog, &stop),
            "timeline_rebuild" => novel::novel_timeline_rebuild(&name, &mut prog, &stop),
            "timeline_plan" => novel::novel_timeline_plan_sync(&name),
            "reread" => novel::novel_model_reread(&name, &mut prog, &stop, None, None, "", None),
            "plan_extend" => {
                let r0 = novel::novel_extend_outline(&name, &mut prog);
                with_plan_timeline(&name, r0)
            }
            "plan_align_blueprint" => {
                let r0 = novel::novel_plan_align_blueprint(&name, &mut prog);
                with_plan_timeline(&name, r0)
            }
            "plan_calibrate" => {
                let (okc, patches, msg) = novel::novel_calibrate_plan(&name, &mut prog);
                let r0 = if okc && !patches.is_empty() {
                    let (n, m2) = novel::novel_calibrate_plan_apply(&name, &patches);
                    (true, format!("{msg}\n{m2}（应用 {n} 处）"))
                } else {
                    (okc, msg)
                };
                with_plan_timeline(&name, r0)
            }
            "detail_volume" => {
                let vol = a["vol_idx"].as_i64().unwrap_or(0);
                let overwrite = a["overwrite"].as_bool().unwrap_or(false);
                let thicken = a["thicken"].as_bool().unwrap_or(false);
                let vol_start = novel::novel_plan_volumes(&name)
                    .get(vol.max(0) as usize)
                    .and_then(|v| v["start"].as_i64())
                    .unwrap_or(0);
                let (okd, data, msg) = novel::novel_detail_volume(&name, vol, overwrite, thicken, &mut prog, None);
                let r0 = if okd {
                    if let Some(dv) = &data {
                        let (n, m2) = novel::novel_detail_volume_apply(&name, Some(dv));
                        (true, format!("{msg}\n{m2}（应用 {n} 处）"))
                    } else {
                        (okd, msg)
                    }
                } else {
                    (okd, msg)
                };
                if vol_start > 0 {
                    with_plan_timeline_from(&name, r0, vol_start)
                } else {
                    with_plan_timeline(&name, r0)
                }
            }
            "task_expand" => {
                let r0 = novel::novel_task_expand(&name, &mut prog);
                with_plan_timeline(&name, r0)
            }
            "task_split" => {
                let r0 = novel::novel_task_split(&name, &mut prog, None);
                with_plan_timeline(&name, r0)
            }
            "storyboard" => {
                let no = a["no"].as_i64().unwrap_or(0);
                let target = a["target"].as_i64().unwrap_or(2000);
                let force = a["force"].as_bool().unwrap_or(false);
                let rep = novel::novel_storyboard(&name, no, target, force, a["note"].as_str().unwrap_or(""));
                let okb = rep.get("ok").and_then(Value::as_bool).unwrap_or(true);
                let msg = rep.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
                (okb, msg)
            }
            "storyboard_book" => novel::novel_storyboard_decompose_book(&name, &mut prog, &stop, a["only_stale"].as_bool().unwrap_or(true), None),
            "styleprofile" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let style_cb = |data: &Value| ask_style(&name, data);
                    novel::novel_style_profile_confirm(&name, &mut prog, Some(&style_cb))
                }
            }
            "fsbackfill" => novel::novel_foreshadow_backfill(&name, a["lo"].as_str().unwrap_or(""), a["hi"].as_str().unwrap_or(""), &mut prog, &stop),
            "import" => {
                let path = a["path"].as_str().unwrap_or("");
                let nm = a["name"].as_str().filter(|s| !s.is_empty());
                let idea = a["idea"].as_str().unwrap_or("");
                let bp_cb = |draft: &str, idea2: &str| ask_blueprint(&name, draft, idea2);
                let style_cb = |data: &Value| ask_style(&name, data);
                novel::novel_import(
                    path,
                    nm,
                    &mut prog,
                    &stop,
                    a["memory"].as_bool().unwrap_or(true),
                    a["reread"].as_bool().unwrap_or(false),
                    a["genre"].as_str().unwrap_or(""),
                    a["cont"].as_bool().unwrap_or(true),
                    idea,
                    Some(&bp_cb),
                    a["styleprofile"].as_bool().unwrap_or(true),
                    Some(&style_cb),
                    a["requirements"].as_str().unwrap_or(""),
                )
            }
            "tidy" => {
                let paths2: Vec<PathBuf> = a["paths"].as_array().map(|arr| arr.iter().filter_map(|x| x.as_str()).map(PathBuf::from).collect()).unwrap_or_default();
                let workers = a["workers"].as_u64().unwrap_or(2) as usize;
                novel::novel_tidy_chapters(&name, &paths2, workers, &mut prog, &stop, a["note"].as_str().unwrap_or(""))
            }
            "revise_chapter" => {
                let path = PathBuf::from(a["path"].as_str().unwrap_or(""));
                let note = a["note"].as_str().unwrap_or("").to_string();
                let words = a["words"].as_u64().unwrap_or(0);
                let strip = a["strip"].as_bool().unwrap_or(false);
                let (okr, msg) = if strip {
                    novel::novel_clean_then_append(&name, &path, &note, words, &mut prog, true)
                } else {
                    novel::novel_revise_chapter(&name, &path, &note, &mut prog, words, a["hint"].as_str().unwrap_or(""), None)
                };
                if okr && path.is_file() {
                    let no = novel::novel_chapter_no(&path).map(|x| x as u64);
                    let body = novel::read(&path);
                    let mut cprog = |st: &str, pc: f64| job_progress(st, 0.95 + 0.045 * pc.clamp(0.0, 1.0));
                    let (cok, cmsg) = cast::novel_cast_update(
                        &novel_root_of(&paths),
                        &style_root_of(&paths),
                        &name,
                        Some(port),
                        &model,
                        ctx,
                        Some(vec![body]),
                        no,
                        "改章",
                        &mut cprog,
                        &stop,
                    );
                    (okr, format!("{msg}\n{}", if cok { format!("人物表：{cmsg}") } else { format!("⚠ {cmsg}") }))
                } else {
                    (okr, msg)
                }
            }
            "clean_junk" => {
                let path = PathBuf::from(a["path"].as_str().unwrap_or(""));
                let old = novel::read(&path);
                let (o, cleaned, rep) = novel::novel_clean_junk(&name, &path, &mut prog);
                if !o {
                    (false, rep)
                } else if cleaned.trim() == old.trim() {
                    (true, rep)
                } else {
                    let d = novel::book_dir(&novel_root_of(&paths), &name);
                    let bak_dir = d.join("回收站/修改前");
                    let _ = std::fs::create_dir_all(&bak_dir);
                    let base = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    let stem = base.trim_end_matches(".md");
                    let mut bak = bak_dir.join(format!("{stem}.{}.md", novel::stamp_short()));
                    let mut k = 2usize;
                    while bak.exists() {
                        bak = bak_dir.join(format!("{stem}.{}.{k}.md", novel::stamp_short()));
                        k += 1;
                    }
                    let _ = std::fs::copy(&path, &bak);
                    match novel::write(&path, &format!("{}\n", cleaned)) {
                        Ok(_) => (true, format!("{}（改前留底 {}）", rep, bak.display())),
                        Err(e) => (false, format!("清理完成但写回失败：{e}")),
                    }
                }
            }
            "revise_card" => novel::novel_revise_card(&name, a["card"].as_str().unwrap_or(""), a["note"].as_str().unwrap_or(""), &mut prog),
            "revise_cards" => {
                let cards: Vec<String> = a["cards"].as_array().map(|arr| arr.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect()).unwrap_or_default();
                novel::novel_revise_cards(&name, &cards, a["note"].as_str().unwrap_or(""), &mut prog)
            }
            "expand_whole" => {
                let no = a["no"].as_i64().unwrap_or(0);
                let chs = novel::novel_chapters(&name);
                let pth = chs.iter().find(|p| novel::novel_chapter_no(p) == Some(no)).cloned();
                match pth {
                    Some(p) => {
                        let body = novel::read(&p);
                        let words = a["words"].as_u64().unwrap_or(4000);
                        let (okx, msg, _rv) = novel::novel_expand_whole(&name, no, &body, words, "", &mut prog);
                        (okx, msg)
                    }
                    None => (false, format!("没有第 {no} 章")),
                }
            }
            "state_format" => novel::novel_state_upgrade(&name, &mut prog),
            "plan_ask" => {
                let no = a["no"].as_i64().unwrap_or(0);
                let rows = novel::novel_plan_rows(&name);
                let line = rows
                    .iter()
                    .find(|r| r.get("no").and_then(Value::as_i64) == Some(no))
                    .and_then(|r| r.get("line").and_then(Value::as_str).map(|s| s.to_string()))
                    .unwrap_or_default();
                let seed = {
                    let re = regex_lite_strip_no(&line, no);
                    re
                };
                prog(&format!("正在让模型重排第 {no} 章的任务单…"), 0.2);
                let (okt, got, secs, why) = novel::novel_task_ask(&name, &[(no, seed, String::new())]);
                match got.get(&no) {
                    Some(l) if !l.is_empty() => {
                        let (ok2, msg) = novel::novel_plan_put_line(&name, no, l);
                        (ok2, format!("{msg}（{} 秒）：{l}", secs as i64))
                    }
                    _ => (
                        false,
                        format!("模型这次没排出一张合格的任务单（{} 秒），第 {no} 章那一行原样没动。原因：{}", secs as i64, if why.is_empty() { "没答出来" } else { &why }),
                    ),
                }
            }
            "write_two" => {
                let name2 = a["name2"].as_str().unwrap_or("").to_string();
                if name2.is_empty() || name2 == name {
                    (false, "要挑两本不同的书".into())
                } else if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let p1 = paths.clone();
                    let p2 = paths.clone();
                    let m1 = model.clone();
                    let m2 = model.clone();
                    let n1 = name.clone();
                    let n2 = name2.clone();
                    let note = a["note"].as_str().unwrap_or("").to_string();
                    let note2 = note.clone();
                    let words = a["words"].as_u64().unwrap_or(4000);
                    let style_ref = a["style_ref"].as_bool().unwrap_or(true);
                    let h1 = std::thread::spawn(move || {
                        set_env(&p1, port, &m1, ctx);
                        let mut pr = |st: &str, pc: f64| {
                            let (_, label) = progress::split_phase(st);
                            job_progress(&label.replace("写下一章", &format!("写《{n1}》")), pc);
                        };
                        novel::novel_write_chapter(&n1, &note, words, &mut pr, "", style_ref, &|| JOB_CANCEL.load(Ordering::SeqCst), Some(&|_b: &str, _t: &str, _w: &str| (true, String::new())), None, None, None)
                    });
                    let h2 = std::thread::spawn(move || {
                        set_env(&p2, port, &m2, ctx);
                        let mut pr = |st: &str, pc: f64| {
                            let (_, label) = progress::split_phase(st);
                            job_progress(&label.replace("写下一章", &format!("写《{n2}》")), pc);
                        };
                        novel::novel_write_chapter(&n2, &note2, words, &mut pr, "", style_ref, &|| JOB_CANCEL.load(Ordering::SeqCst), Some(&|_b: &str, _t: &str, _w: &str| (true, String::new())), None, None, None)
                    });
                    let r1 = h1.join().unwrap_or((false, "线程异常".into()));
                    let r2 = h2.join().unwrap_or((false, "线程异常".into()));
                    (r1.0 && r2.0, format!("《{name}》：{}\n\n《{name2}》：{}", r1.1, r2.1))
                }
            }
            _ => (false, format!("未知小说任务：{kind}")),
        };
        res
        }));
        let mut res = match run {
            Ok(r) => r,
            Err(e) => (false, format!("任务内部出错，已中断：{}", panic_text(e))),
        };
        if !res.0 || JOB_CANCEL.load(Ordering::SeqCst) {
            let note = match cleanup_kind.as_str() {
                "create" => novel::novel_drop_empty_book(&cleanup_name),
                "write" | "import" => novel::novel_cleanup_partial(&cleanup_name),
                _ => String::new(),
            };
            if !note.trim().is_empty() {
                let clean = format!("已清理本次未完成：{}", note.trim());
                res.1 = if res.1.is_empty() {
                    clean
                } else if res.1.contains('\n') {
                    format!("{}\n{}", res.1, clean)
                } else {
                    format!("{}；{}", res.1, clean)
                };
            }
        }
        job_finish(res.0, res.1, &format!("novel:{kind2}"));
    });
    ok("已开始")
}

// ---------------------------------------------------------------- 第 6 页：文笔库

fn style_index_mtime(root: &Path) -> u64 {
    std::fs::metadata(root.join("index.json"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() * 1000 + d.subsec_millis() as u64)
        .unwrap_or(0)
}

fn style_tags_vec_cached(root: &Path, mtime: u64) -> (Vec<(String, u64)>, usize) {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<Option<(u64, Vec<(String, u64)>, usize)>>> = OnceLock::new();
    let m = CACHE.get_or_init(|| Mutex::new(None));
    let mut g = m.lock().unwrap();
    if let Some((t, tags, vc)) = g.as_ref() {
        if *t == mtime {
            return (tags.clone(), *vc);
        }
    }
    let tags = style::tags_all(root);
    let vc = style::vec_count(root);
    *g = Some((mtime, tags.clone(), vc));
    (tags, vc)
}

fn style_view() -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    set_env(&paths, 0, "", 8192);
    let mtime = style_index_mtime(&root);
    let rows = style::index(&root);
    let (tags, vec_count) = style_tags_vec_cached(&root, mtime);
    let casts = cast::list(&root);
    let queue = style::queue_load(&root);
    let pending = style::queue_pending(&queue).len();
    let books = rt::novel_list();
    json!({
        "count": rows.len(),
        "index_mtime": mtime,
        "vec_count": vec_count,
        "embed_alive": style::embed_alive(),
        "tags": tags,
        "casts": casts,
        "queue_pending": pending,
        "books": books,
        "root": root.display().to_string(),
    })
}

fn style_list(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let tag = p["tag"].as_str().filter(|s| !s.is_empty());
    let rows = style::list(&root, tag);
    json!({"ok": true, "rows": rows})
}

fn style_get(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let eid = p["eid"].as_str().unwrap_or("");
    match style::get(&root, eid) {
        Some((row, text)) => json!({"ok": true, "row": row, "text": text}),
        None => fail(format!("没有 {eid} 这个条目")),
    }
}

fn parse_kinds(v: &Value) -> Option<Vec<String>> {
    let out: Vec<String> = match v {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        Value::String(s) => s.split([',', '，', '、', ';', '；', '/', '|', '\n']).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
        _ => Vec::new(),
    };
    if out.is_empty() { None } else { Some(out) }
}

fn style_search(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let q = p["query"].as_str().unwrap_or("");
    let limit = p["limit"].as_u64().unwrap_or(3) as usize;
    let kinds: Option<Vec<String>> = parse_kinds(&p["kinds"]);
    let rel = p["rel"].as_str().filter(|s| !s.is_empty());
    let book = p["book"].as_str().filter(|s| !s.is_empty());
    let (hits, mode, info) = style::search_filtered(&root, q, limit, kinds.as_deref(), rel, book);
    json!({"ok": true, "mode": mode, "info": info, "hits": hits})
}

fn style_paste(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let text = p["text"].as_str().unwrap_or("").trim().to_string();
    if text.is_empty() {
        return fail("正文是空的");
    }
    let hint = p["hint"].as_str().unwrap_or("");
    let pref_port = p["port"].as_u64().map(|x| x as u16);
    let (port, model, _ctx) = match pick_text_server(&paths, pref_port) {
        Some(x) => x,
        None => return fail("没有可用的文本模型服务：先在模型服务页起一个，再回来存段落"),
    };
    set_env(&paths, port, &model, 16384);
    let (tags, why) = match style::tag_passage(port, &model, &text, hint) {
        Ok((t, w)) if !t.is_empty() => (t, w),
        _ => {
            let fb = p["tags"].as_str().unwrap_or("");
            if fb.trim().is_empty() {
                return fail("模型没打出标签（可手动填标签再试）");
            }
            (style::split_tags(&[fb.to_string()]), p["why"].as_str().unwrap_or("").to_string())
        }
    };
    let opts = style::AddOpts {
        why: if p["why"].as_str().unwrap_or("").is_empty() { why } else { p["why"].as_str().unwrap_or("").to_string() },
        source: p["source"].as_str().unwrap_or("手工粘贴").to_string(),
        who: vec![],
        book: p["book"].as_str().unwrap_or("").to_string(),
        pos: None,
        judge: None,
        eid: None,
        vec: true,
    };
    match style::add_ex(&root, &text, &tags, &opts) {
        Ok(eid) => json!({"ok": true, "msg": format!("已存为 {eid}（标签：{}）", tags.join("、")), "eid": eid, "tags": tags}),
        Err(e) => fail(e),
    }
}

fn style_delete(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let eid = p["eid"].as_str().unwrap_or("");
    if p["hard"].as_bool().unwrap_or(false) {
        from_res(style::delete_hard(&root, eid))
    } else {
        from_res(style::delete(&root, eid))
    }
}

fn style_job(p: &Value) -> Value {
    let kind = p["kind"].as_str().unwrap_or("").to_string();
    let a = p.get("args").cloned().unwrap_or_else(|| json!({}));
    if let Err(e) = job_begin(&format!("style:{kind}"), &a["path"].as_str().unwrap_or("").to_string()) {
        return fail(e);
    }
    let paths = Paths::detect();
    let kind2 = kind.clone();
    std::thread::spawn(move || {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
        let root = style_root_of(&paths);
        let pref_port = a["port"].as_u64().map(|x| x as u16);
        let svc = pick_text_server(&paths, pref_port);
        let (port, model, ctx) = svc.unwrap_or((a["port"].as_u64().unwrap_or(0) as u16, "local".to_string(), 16384));
        set_env(&paths, port, &model, ctx);
        let stop = || JOB_CANCEL.load(Ordering::SeqCst);
        let mut prog = |stage: &str, pct: f64| job_progress(stage, pct);
        let res: (bool, String) = match kind.as_str() {
            "harvest" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let path = PathBuf::from(a["path"].as_str().unwrap_or(""));
                    let aspect = a["aspect"].as_str().unwrap_or("").to_string();
                    let opts = style::HarvestOpts {
                        aspect: &aspect,
                        chunk_chars: a["chunk"].as_u64().unwrap_or(0) as usize,
                        max_entries: a["max"].as_u64().unwrap_or(60) as usize,
                        resume: !a["fresh"].as_bool().unwrap_or(false),
                        vec: !a["no_vec"].as_bool().unwrap_or(false),
                    };
                    let rep = style::harvest(&root, &path, &opts, port, &model, ctx, &mut prog, &stop);
                    let okb = rep.outcome != style::HarvestOutcome::Failed;
                    (okb, rep.message)
                }
            }
            "harvest_batch" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let paths_in: Vec<String> = a["paths"].as_array().map(|arr| arr.iter().filter_map(|x| x.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
                    let aspect = a["aspect"].as_str().unwrap_or("").to_string();
                    let chunk = a["chunk"].as_u64().unwrap_or(0);
                    let maxn = a["max"].as_u64().unwrap_or(60);
                    let fresh = a["fresh"].as_bool().unwrap_or(false);
                    if paths_in.is_empty() && fresh {
                        (false, "没填 txt 路径".into())
                    } else {
                        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                        let mut queue = if fresh { Vec::new() } else { style::queue_load(&root) };
                        for p in &paths_in {
                            if !queue.iter().any(|it| it.path == *p && matches!(it.status.as_str(), "pending" | "running" | "cancelled")) {
                                queue.push(style::QueueItem {
                                    path: p.clone(),
                                    aspect: aspect.clone(),
                                    status: "pending".into(),
                                    chunk_chars: chunk,
                                    max_entries: maxn,
                                    vec: true,
                                    ts: now,
                                    ..Default::default()
                                });
                            }
                        }
                        let _ = style::queue_save(&root, &queue);
                        let pend: Vec<usize> = queue.iter().enumerate().filter(|(_, it)| matches!(it.status.as_str(), "pending" | "running" | "cancelled")).map(|(i, _)| i).collect();
                        let mut msgs: Vec<String> = Vec::new();
                        let mut all_ok = true;
                        for (k, &idx) in pend.iter().enumerate() {
                            if stop() {
                                break;
                            }
                            let (path_s, asp, ch, mx) = {
                                let it = &queue[idx];
                                (it.path.clone(), if it.aspect.trim().is_empty() { aspect.clone() } else { it.aspect.clone() }, it.chunk_chars, if it.max_entries > 0 { it.max_entries } else { maxn })
                            };
                            queue[idx].status = "running".into();
                            let _ = style::queue_save(&root, &queue);
                            prog(&format!("[{}/{}] 提取 {}", k + 1, pend.len(), Path::new(&path_s).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()), k as f64 / pend.len().max(1) as f64);
                            let opts = style::HarvestOpts { aspect: &asp, chunk_chars: ch as usize, max_entries: mx as usize, resume: true, vec: true };
                            let rep = style::harvest(&root, Path::new(&path_s), &opts, port, &model, ctx, &mut prog, &stop);
                            let okb = rep.outcome != style::HarvestOutcome::Failed;
                            queue[idx].status = if okb { "done".into() } else { "failed".into() };
                            queue[idx].msg = rep.message.clone();
                            let _ = style::queue_save(&root, &queue);
                            if !okb {
                                all_ok = false;
                            }
                            msgs.push(format!("[{}/{}] {}：{}", k + 1, pend.len(), Path::new(&path_s).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(), rep.message));
                        }
                        if msgs.is_empty() {
                            (true, "队列里没有要跑的文件".into())
                        } else {
                            (all_ok, msgs.join("\n"))
                        }
                    }
                }
            }
            "review" => {
                let book = a["book"].as_str().filter(|s| !s.is_empty());
                let limit = a["limit"].as_u64().unwrap_or(0) as usize;
                let dry = a["dry"].as_bool().unwrap_or(false);
                let (chg, msg) = style::review_who(&root, if port == 0 { None } else { Some(port) }, &model, book, limit, dry, &mut prog, &stop);
                let okr = !msg.contains("写盘失败");
                (okr, format!("[改动 {chg}] {msg}"))
            }
            "backfill_who" => {
                let (chg, msg) = style::backfill_who(&root, a["limit"].as_u64().unwrap_or(0) as usize, a["dry"].as_bool().unwrap_or(false), a["book"].as_str().filter(|s| !s.is_empty()), &mut prog);
                let okr = !msg.contains("写盘失败");
                (okr, format!("[改动 {chg}] {msg}"))
            }
            "backfill_fit" => {
                let p2 = if port == 0 { None } else { Some(port) };
                let (o, msg) = style::backfill_fit(&root, p2, &model, a["limit"].as_u64().unwrap_or(0) as usize, a["dry"].as_bool().unwrap_or(false), &mut prog, &stop);
                (o, msg)
            }
            "backfill_calls" => {
                let fn_path = PathBuf::from(a["fn"].as_str().unwrap_or(""));
                let (o, msg) = style::backfill_calls(&root, &fn_path, a["book"].as_str().filter(|s| !s.is_empty()), if port == 0 { None } else { Some(port) }, &model, a["dry"].as_bool().unwrap_or(false), a["limit"].as_u64().unwrap_or(80) as usize, &mut prog, &stop);
                (o, msg)
            }
            "resume_queue" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                } else {
                    let mut queue = style::queue_load(&root);
                    let pend: Vec<usize> = queue.iter().enumerate().filter(|(_, it)| matches!(it.status.as_str(), "pending" | "running" | "cancelled")).map(|(i, _)| i).collect();
                    if pend.is_empty() {
                        (true, "队列里没有没跑完的提取".into())
                    } else {
                        let mut msgs: Vec<String> = Vec::new();
                        let mut all_ok = true;
                        for (k, &idx) in pend.iter().enumerate() {
                            if stop() {
                                break;
                            }
                            let (path_s, aspect, chunk, maxn) = {
                                let it = &queue[idx];
                                (it.path.clone(), it.aspect.clone(), it.chunk_chars as usize, if it.max_entries > 0 { it.max_entries as usize } else { 60 })
                            };
                            queue[idx].status = "running".into();
                            let _ = style::queue_save(&root, &queue);
                            let opts = style::HarvestOpts { aspect: &aspect, chunk_chars: chunk, max_entries: maxn, resume: true, vec: true };
                            let rep = style::harvest(&root, Path::new(&path_s), &opts, port, &model, ctx, &mut prog, &stop);
                            let okb = rep.outcome != style::HarvestOutcome::Failed;
                            if okb { queue[idx].status = "done".into(); } else { queue[idx].status = "failed".into(); all_ok = false; }
                            queue[idx].msg = rep.message.clone();
                            let _ = style::queue_save(&root, &queue);
                            msgs.push(format!("[{}/{}] {}：{}", k + 1, pend.len(), Path::new(&path_s).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(), rep.message));
                        }
                        (all_ok, msgs.join("\n"))
                    }
                }
            }
            "cast_scan" => {
                if port == 0 {
                    (false, "没有可用的文本模型服务".into())
                } else {
                    let path = PathBuf::from(a["path"].as_str().unwrap_or(""));
                    let opts = cast::CastScanOpts { chunk_chars: 0, resume: a["resume"].as_bool().unwrap_or(true), merge: true, genre: a["genre"].as_str().unwrap_or(""), known: None };
                    let (o, msg, _c) = cast::cast_scan(&root, &path, port, &model, ctx, &opts, &mut prog, &stop);
                    (o, msg)
                }
            }
            _ => (false, format!("未知文笔库任务：{kind}")),
        };
        res
        }));
        let res = match run {
            Ok(r) => r,
            Err(e) => (false, format!("任务内部出错，已中断：{}", panic_text(e))),
        };
        job_finish(res.0, res.1, &format!("style:{kind2}"));
    });
    ok("已开始")
}

fn cast_view(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match cast::load_file(&fp) {
        Some(c) => {
            let (mm, dot, note) = cast::graph_render(&c);
            json!({"ok": true, "cast": c, "mermaid": mm, "dot": dot, "graph_note": note})
        }
        None => fail("读不到这张人物表"),
    }
}

fn cast_delete(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (dst, msg) = cast::delete_file(&root, &fp, p["hard"].as_bool().unwrap_or(false));
    json!({"ok": dst.is_some(), "msg": msg})
}

fn cast_snap(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match p["op"].as_str().unwrap_or("") {
        "save" => {
            let (o, m, ts) = cast::snap_save(&fp, p["title"].as_str().unwrap_or(""));
            json!({"ok": o, "msg": m, "ts": ts})
        }
        "list" => json!({"ok": true, "rows": cast::snap_list(&fp)}),
        "restore" => from_pair(cast::snap_restore(&root, &fp, p["ts"].as_str().unwrap_or(""))),
        "delete" => from_pair(cast::snap_delete(&root, &fp, p["ts"].as_str().unwrap_or(""), p["hard"].as_bool().unwrap_or(false))),
        _ => fail("未知人物表保存点动作"),
    }
}

fn style_st_export(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let name = p["name"].as_str().filter(|s| !s.is_empty()).unwrap_or("文笔库");
    from_pair(rt::st_export_style(&root, &paths, name, p["tag"].as_str().filter(|s| !s.is_empty())))
}

// ---------------------------------------------------------------- 第 7 页：日志

fn log_source_list(p: &Paths) -> Vec<(String, String, PathBuf)> {
    vec![
        ("app".into(), "软件日志".into(), p.logs().join("app.log")),
        ("novel".into(), "小说工坊活动".into(), p.logs().join("act-novel.log")),
        ("style".into(), "文笔库活动".into(), p.logs().join("act-style.log")),
        ("st".into(), "SillyTavern".into(), st::log_path(p)),
        ("opencode".into(), "opencode".into(), opencode::web_log(p)),
        ("comfy".into(), "ComfyUI".into(), p.home.join("comfy.log")),
    ]
}

fn logs_sources() -> Value {
    let paths = Paths::detect();
    let mut rows: Vec<Value> = log_source_list(&paths)
        .into_iter()
        .map(|(k, n, pp)| json!({"key": k, "name": n, "path": pp.display().to_string(), "exists": pp.is_file()}))
        .collect();
    let st = store::load_state(&paths.state()).0;
    for r in st.servers.values() {
        rows.push(json!({"key": format!("srv:{}", r.port), "name": format!("服务 :{} {}", r.port, r.file), "path": r.log, "exists": Path::new(&r.log).is_file()}));
    }
    json!({"ok": true, "sources": rows})
}

fn logs_view(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("app");
    let max_bytes = p["max_bytes"].as_u64().unwrap_or(16000) as usize;
    let mut path: Option<PathBuf> = log_source_list(&paths).into_iter().find(|(k, _, _)| k == key).map(|(_, _, p)| p);
    if path.is_none() {
        if let Some(port_s) = key.strip_prefix("srv:") {
            let st = store::load_state(&paths.state()).0;
            if let Some(r) = st.servers.values().find(|r| r.port.to_string() == port_s) {
                path = Some(PathBuf::from(&r.log));
            }
        }
    }
    let Some(path) = path else { return fail("未知日志来源") };
    match logs::tail(&path, max_bytes) {
        Ok(t) => json!({"ok": true, "text": t, "path": path.display().to_string()}),
        Err(e) => json!({"ok": false, "msg": e, "text": "", "path": path.display().to_string()}),
    }
}

// ---------------------------------------------------------------- 第 8 页：安装向导

fn wizard_view() -> Value {
    let paths = Paths::detect();
    let comps: Vec<Value> = install::status()
        .into_iter()
        .map(|c| json!({"key": c.key, "label": c.label, "installed": c.installed, "detail": c.detail, "reason": c.reason, "fix": c.fix, "installable": c.installable}))
        .collect();
    let srcs: Vec<Value> = install::sources()
        .into_iter()
        .map(|s| json!({"key": s.key, "label": s.label, "domestic": s.domestic, "foreign": s.foreign, "note": s.note}))
        .collect();
    json!({"components": comps, "sources": srcs, "download_dir": paths.download_dir.display().to_string()})
}

fn wizard_job(p: &Value) -> Value {
    let kind = p["kind"].as_str().unwrap_or("").to_string();
    let a = p.get("args").cloned().unwrap_or_else(|| json!({}));
    if let Err(e) = job_begin(&format!("wizard:{kind}"), "") {
        return fail(e);
    }
    let paths = Paths::detect();
    let kind2 = kind.clone();
    std::thread::spawn(move || {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
        let mut prog = |stage: &str, pct: f64| job_progress(stage, pct);
        let res: (bool, String) = match kind.as_str() {
            "install_llama" => {
                let mut o = install::LlamaOpt::from(&paths);
                o.dry_run = a["dry_run"].as_bool().unwrap_or(false);
                if let Some(v) = a["ver"].as_str().filter(|s| !s.is_empty()) {
                    o.ver = v.to_string();
                }
                if let Some(t) = a["tar"].as_str().filter(|s| !s.is_empty()) {
                    o.tar = Some(PathBuf::from(t));
                }
                prog("正在检查/下载 llama.cpp 运行包…", 0.1);
                match install::install_llama(&o) {
                    Ok(rep) => (true, format!("[{}] {} → {}\n{}", rep.action, rep.url, rep.dest, rep.steps.join("\n"))),
                    Err(e) => (false, e),
                }
            }
            "download" => {
                let url = a["url"].as_str().unwrap_or("").to_string();
                let fname = a["file"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()).unwrap_or_else(|| {
                    url.rsplit('/').next().unwrap_or("download.bin").split('?').next().unwrap_or("download.bin").to_string()
                });
                let dest = paths.download_dir.join(&fname);
                let status = paths.cache().join("download-status.json");
                let o = fetch::Opt { url: url.clone(), dest: dest.clone(), status: status.clone(), max_time_secs: fetch::DEFAULT_MAX_TIME_SECS, overwrite: a["overwrite"].as_bool().unwrap_or(false) };
                prog(&format!("下载 {fname} …"), 0.05);
                match fetch::fetch(&o) {
                    Ok(pr) => (true, format!("{} → {}（{} 字节）", pr.msg, dest.display(), pr.got_bytes.max(pr.total_bytes))),
                    Err(e) => (false, e),
                }
            }
            "cancel_download" => {
                let status = paths.cache().join("download-status.json");
                match fetch::cancel(&status) {
                    Ok(m) => (true, m),
                    Err(e) => (false, e),
                }
            }
            "install_llama_cancel" => {
                let status = paths.cache().join("install-llama.json");
                match fetch::cancel(&status) {
                    Ok(m) => (true, m),
                    Err(e) => (false, e),
                }
            }
            _ => (false, format!("未知向导任务：{kind}")),
        };
        res
        }));
        let res = match run {
            Ok(r) => r,
            Err(e) => (false, format!("任务内部出错，已中断：{}", panic_text(e))),
        };
        job_finish(res.0, res.1, &format!("wizard:{kind2}"));
    });
    ok("已开始")
}

fn wizard_progress() -> Value {
    let paths = Paths::detect();
    let dl = fetch::load_status(&paths.cache().join("download-status.json"));
    let dlv = dl.map(|p| serde_json::to_value(p).unwrap_or(Value::Null)).unwrap_or(Value::Null);
    json!({"job": job_status(), "download": dlv})
}

fn open_url(url: &str) -> Value {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return fail("只放行 http/https 链接");
    }
    let prog = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    match std::process::Command::new(prog).arg(url).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        Ok(_) => ok(format!("已交给系统浏览器打开 {url}")),
        Err(e) => fail(format!("起 {prog} 失败：{e}")),
    }
}

fn regex_lite_strip_no(line: &str, no: i64) -> String {
    let t = line.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '*' | '·' | '、'));
    if let Some(rest) = t.strip_prefix('第') {
        let rest = rest.trim_start();
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.parse::<i64>().ok() == Some(no) {
            let after = &rest[digits.len()..];
            if let Some(a) = after.strip_prefix('章') {
                return a.trim().to_string();
            }
        }
    }
    line.trim().to_string()
}

fn ctx_profiles_view(p: &Paths) -> Value {
    let own = store::import_ctx_profiles(&p.ctx_profiles());
    let rows = match own {
        Ok((r, _)) if !r.is_empty() => r,
        _ => store::import_ctx_profiles(&saobing_core::paths::legacy().ctx_profiles).map(|x| x.0).unwrap_or_default(),
    };
    let mut m = serde_json::Map::new();
    for r in rows {
        m.insert(r.key.clone(), json!({"max": r.max, "rec": r.rec, "file": r.file, "tested": r.tested}));
    }
    Value::Object(m)
}

fn open_path_cmd(p: &Value) -> Value {
    let path = p["path"].as_str().unwrap_or("");
    if path.is_empty() || !Path::new(path).exists() {
        return fail(format!("找不到 {path}"));
    }
    let prog = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    match std::process::Command::new(prog).arg(path).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        Ok(_) => ok(format!("已交给系统打开：{path}")),
        Err(e) => fail(format!("起 {prog} 失败：{e}")),
    }
}

fn novel_root_set(p: &Value) -> Value {
    let dir = p["dir"].as_str().unwrap_or("").trim();
    if dir.is_empty() {
        return fail("目录不能为空");
    }
    let abs = std::path::absolute(dir).unwrap_or_else(|_| PathBuf::from(dir));
    if let Err(e) = std::fs::create_dir_all(&abs) {
        return fail(format!("建目录失败：{e}"));
    }
    let paths = Paths::detect();
    let path = paths.prefs();
    let mut obj: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    obj.insert("novel_root".into(), json!(abs.display().to_string()));
    match store::write_json(&path, &Value::Object(obj)) {
        Ok(_) => ok(format!("作品目录已切到 {}", abs.display())),
        Err(e) => fail(e),
    }
}

fn style_check(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let mut new = p["text"].as_str().unwrap_or("").to_string();
    if new.trim().is_empty() {
        if let Some(path) = p["path"].as_str().filter(|s| !s.is_empty()) {
            new = match novel::read_text_file(Path::new(path), 40_000_000) {
                Ok((t, _, _)) => t,
                Err(e) => return fail(e),
            };
        }
    }
    if new.trim().is_empty() {
        return fail("没有要查的文字（填文本或选文件）");
    }
    let mut olds: Vec<String> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let nr = novel_root_of(&paths);
    if let Some(book) = p["book"].as_str().filter(|s| !s.is_empty()) {
        let chs = novel::chapters(&nr, book);
        let texts: Vec<String> = chs.iter().map(|c| novel::read(c)).collect();
        labels.push(format!("《{book}》{} 章", texts.len()));
        olds.extend(texts);
    }
    if p["lib"].as_bool().unwrap_or(true) {
        let rows = style::index(&root);
        let n = rows.len();
        for r in &rows {
            olds.push(style::entry_text(&root, r));
        }
        labels.push(format!("文笔库 {n} 条"));
    }
    if olds.is_empty() {
        return fail("得至少选一个对照对象（书或文笔库）");
    }
    let (chars, rate, frags, over) = style::check(&new, &olds);
    let mut lines = vec![
        format!("新文字 {chars} 字；对照：{}", labels.join(" + ")),
        format!("重复率：{:.3}%（阈值 0.500%），{}", rate * 100.0, if over { "超过阈值：在重复自己或抄参考" } else { "没超阈值" }),
    ];
    if !frags.is_empty() {
        lines.push(format!("雷同片段：{}", frags.iter().take(5).cloned().collect::<Vec<_>>().join(" ｜ ")));
    }
    json!({"ok": true, "msg": lines.join("\n"), "chars": chars, "rate": rate, "over": over, "frags": frags})
}

fn cast_save(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let cast = p.get("cast").cloned().unwrap_or_else(|| json!({}));
    if !fp.is_file() {
        return fail("表文件已经不在");
    }
    match cast::save_file(&fp, &cast) {
        Ok(_) => ok("人物表已保存"),
        Err(e) => fail(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 每个页面的首个读取命令都能跑通不崩() {
        for (name, p) in [
            ("snapshot", json!({})),
            ("novel_view", json!({})),
            ("style_view", json!({})),
            ("logs_sources", json!({})),
            ("wizard_view", json!({})),
            ("comfy_view", json!({})),
            ("opencode_view", json!({})),
            ("st_view", json!({})),
        ] {
            let v = dispatch(name, p);
            assert!(v.is_object(), "{name} 没返回对象");
        }
        let snap = dispatch("snapshot", json!({}));
        assert!(snap.get("models").and_then(|x| x.as_array()).is_some(), "模型表要在");
        assert!(snap.get("gpu").is_some());
        let wiz = dispatch("wizard_view", json!({}));
        assert!(wiz.get("components").and_then(|x| x.as_array()).map(|a| !a.is_empty()).unwrap_or(false));
        let unknown = dispatch("no_such_cmd", json!({}));
        assert_eq!(unknown["ok"], false);
    }
}
