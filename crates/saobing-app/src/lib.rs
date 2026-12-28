//! saobing-app 调度层（不依赖 tauri）：界面的每个动作都走 `dispatch(name, p)` → JSON。
//! 规则：从不让命令 panic/抛错，统一回 `{ok, msg, ...}`。

mod cast_ui;
mod logs_ui;
mod models_ui;
mod novel_ui;
mod progress;
mod remote_ui;
mod style_ui;
use cast_ui::*;
use logs_ui::*;
use models_ui::*;
use novel_ui::*;
use remote_ui::*;
use style_ui::*;

const WRITE_PROGRESS_PLAN: &[&str] = &[
    "prepare",
    "draft",
    "draft_revise",
    "prose",
    "check",
    "memory",
    "cast",
];

use saobing_core::novel::{self, rt};
use saobing_core::paths::Paths;
use saobing_core::{
    bench, cast, comfy, fetch, gpu, install, logs, opencode, remote, scan, srv, st, store, style,
};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub fn dispatch(name: &str, p: Value) -> Value {
    match name {
        "snapshot" => snapshot(),
        "side_stats" => side_stats(),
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
            let entries = obj
                .get("autostart_models")
                .and_then(|v| v.as_object())
                .cloned()
                .unwrap_or_default();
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
        "service_stop" => from_pair(srv::stop(
            &Paths::detect(),
            p["port"].as_u64().unwrap_or(0) as u16,
        )),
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
        "opencode_view" => {
            serde_json::to_value(opencode::state(&Paths::detect())).unwrap_or(json!({}))
        }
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
        "novel_prompt_preview" => novel_prompt_preview(&p),
        "novel_prompt_reset" => novel_prompt_reset(&p),
        "novel_detail" => novel_detail(&p),
        "novel_pipeline" => novel_pipeline(),
        "novel_job" => novel_job(&p),
        "novel_job_status" => job_status(),
        "novel_job_cancel" => cancel_job(),
        "novel_job_answer" => job_answer(&p),
        "novel_import_gate" => novel_import_gate(&p),
        "novel_sync" => novel_sync(&p),
        "model_add" => model_add(&p),
        "model_remove" => model_remove(&p),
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
        "style_tech_list" => style_tech_list(&p),
        "style_tech_del" => style_tech_del(&p),
        "style_tech_rescan" => style_tech_rescan(&p),
        "cast_view" => cast_view(&p),
        // QCK-335 REQ-002：丢弃重提预览（幂等，不存在也算成功），取消路径零写入。
        "cast_slots_preview_drop" => {
            let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
            json!({"ok": cast::slots_preview_drop(&fp)})
        }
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
        "faction_dedup_state" => faction_dedup_state(&p),
        "faction_dedup_apply" => faction_dedup_apply(&p),
        "faction_affil_unbind" => faction_affil_unbind(&p),
        "style_dir_open" => {
            open_path_cmd(&json!({"path": style_root_of(&Paths::detect()).display().to_string()}))
        }
        "cast_dir_open" => open_path_cmd(
            &json!({"path": style_root_of(&Paths::detect()).join(".人物").display().to_string()}),
        ),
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
    pick.map(|r| {
        (
            r.rec.port,
            if r.rec.file.is_empty() {
                "local".to_string()
            } else {
                r.rec.file.clone()
            },
            r.rec.ctx,
        )
    })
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
        j.stage = if ok_ {
            "完成".into()
        } else {
            "失败".into()
        };
        j.pct = 1.0;
        j.last_ok = Some(ok_);
        j.last_msg = msg;
        j.last_kind = kind.to_string();
    }
}

fn job_status() -> Value {
    let j = job_state().lock().unwrap();
    let ask = pending_state().0.lock().ok().and_then(|g| {
        g.as_ref()
            .map(|p| json!({"kind": p.kind, "payload": p.payload}))
    });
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
    *g = Some(PendingAsk {
        kind: kind.to_string(),
        payload,
        answer: None,
    });
    loop {
        if JOB_CANCEL.load(Ordering::SeqCst) {
            *g = None;
            return None;
        }
        let (g2, _) = cv
            .wait_timeout(g, std::time::Duration::from_millis(200))
            .unwrap();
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
        let logical = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0);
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
    std::fs::read_to_string(lp)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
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
    let theme = o
        .get("theme")
        .and_then(|v| v.as_str())
        .unwrap_or("system")
        .to_string();
    let autostart = autostart_file().is_file();
    let close_to_tray = o
        .get("close_to_tray")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let topbar_monitor = o
        .get("topbar_monitor")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let novel_mid_pick = o
        .get("novel_mid_pick")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let cfg = Paths::detect();
    json!({
        "ok": true,
        "theme": theme,
        "autostart": autostart,
        "autostart_file": autostart_file().display().to_string(),
        "close_to_tray": close_to_tray,
        "topbar_monitor": topbar_monitor,
        "novel_mid_pick": novel_mid_pick,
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
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .trim_matches('\'')
                .trim()
                .to_string()
        })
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
            ok(if on {
                "已开启：关闭主窗口时最小化到托盘"
            } else {
                "已关闭：关闭主窗口直接退出"
            })
        }
        "topbar_monitor" => {
            let on = p["value"].as_bool().unwrap_or(true);
            obj.insert("topbar_monitor".into(), json!(on));
            if let Err(e) = store::write_json(&path, &Value::Object(obj)) {
                return fail(e);
            }
            ok(if on {
                "标题栏已显示系统监控"
            } else {
                "标题栏已隐藏系统监控"
            })
        }
        "novel_mid_pick" => {
            let on = p["value"].as_bool().unwrap_or(true);
            obj.insert("novel_mid_pick".into(), json!(on));
            if let Err(e) = store::write_json(&path, &Value::Object(obj)) {
                return fail(e);
            }
            ok(if on {
                "已开启写中补查文笔：按场写作时每场开头按模型意图补查一次文笔库"
            } else {
                "已关闭写中补查文笔：只在写章前查一次，行为与旧版等同"
            })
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
    let avail = get("MemAvailable:")
        .or_else(|| get("MemFree:"))
        .unwrap_or(0)
        / 1024;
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

/// 侧栏 CPU 读数构造（QCK-287）：snapshot 的 "cpu" 与 side_stats 共用同一份，防形状漂移。
fn cpu_block() -> Value {
    let (percent, cores, threads, model) = cpu_stats();
    json!({"percent": percent, "cores": cores, "threads": threads, "model": model})
}

/// 侧栏显存/内存读数构造（QCK-287）：snapshot 的 "gpu" 与 side_stats 共用同一份。
/// 算法口径不变：总量取 probe.ram_total_mib，已用取 ram_used_mib()（(MemTotal−MemAvailable)/1024）。
fn gpu_block(probe: &gpu::Probe) -> Value {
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
        "gpus": gpus, "note": probe.note.clone(),
        "ram_total_mib": probe.ram_total_mib, "ram_used_mib": ram_used_mib().unwrap_or(0),
    })
}

/// 侧栏资源读数的轻量轮询 op（QCK-287）：只算 cpu 与 gpu/内存两块，不做 scan/store/services 等重活。
/// 字段形状与 snapshot 里对应部分逐字段一致（共用 cpu_block/gpu_block），算法与口径一律不改。
fn side_stats() -> Value {
    json!({
        "ok": true,
        "cpu": cpu_block(),
        "gpu": gpu_block(&gpu::probe_quick()),
    })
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
    let raw_models: Vec<scan::ModelRow> =
        scan::model_list(&items, &running, prefs.quant_pref.as_deref())
            .into_iter()
            .filter(|m| !m.group.contains("扩散"))
            .collect();
    let text_count = items.iter().filter(|it| !it.group.contains("扩散")).count();
    let free_mib = probe.primary().map(|g| g.free_mib()).unwrap_or(0);
    let saved_engines = prefs
        .rest
        .get("model_engine")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let autostart_models = prefs
        .rest
        .get("autostart_models")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let legacy = legacy_prefs_value();
    // 没单独选过引擎的模型用旧版记下的默认引擎（basalt），不跟着别的模型改动走
    let last_engine = match legacy
        .as_ref()
        .and_then(|v| v.get("engine"))
        .and_then(|v| v.as_str())
    {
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
            let mid = if m.family.trim().is_empty() {
                scan::clean_model_id(&m.file)
            } else {
                scan::clean_model_id(&m.family)
            };
            let (pl, pv, _, _) = lock_of(&p, &mid, &m.file);
            if pl { pv.map(|x| x as u16) } else { None }
        })
        .collect();
    // 随软件启动但当前没在跑的模型，先把它计划占的显存预留出来，用来给别的模型算能不能启动
    let autostart_planned: Vec<(String, u64)> = autostart_models
        .iter()
        .filter_map(|(_mid, cfg)| {
            let path = cfg["path"].as_str().unwrap_or("").to_string();
            if path.is_empty()
                || !Path::new(&path).is_file()
                || services.iter().any(|s| s.rec.path == path)
            {
                return None;
            }
            let engine = autostart_cfg_engine(cfg, &path);
            // QCK-312：Basalt 为自适应引擎，计划条目不计入固定显存预留（上界非占用）。
            if engine == "basalt" {
                return None;
            }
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
            // QCK-312 补全：basalt 目标判定与 feasibility.rs 同口径（引擎名或 .basalt 后缀）。
            let use_eng: &str = if low.ends_with(".basalt") {
                "basalt"
            } else if low.ends_with(".strata") {
                "strata"
            } else {
                eng
            };
            let is_basalt = !m.embed && (use_eng == "basalt" || low.ends_with(".basalt"));
            let (mut fit_ok, need_mib, ram_mib, mut fit_why, fit_basis) = if m.embed {
                (true, 374u64, 0u64, "编码器 -ngl 0（会占用少量 CUDA 上下文）".to_string(), "embed".to_string())
            } else {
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
                let fits = reserved_fit_ok(is_basalt, true, need_mib, free_eff);
                fit_ok = fit_ok && fits;
                if is_basalt {
                    fit_why = format!("{fit_why}；其他随软件启动预留 {reserved_others} MiB（自适应引擎不按上界硬拦，实际由引擎判定）");
                } else if fits {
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
        let (st, msg) = reach
            .get(&port)
            .cloned()
            .unwrap_or((None, "测试中…".to_string()));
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
    json!({
        "gpu": gpu_block(&probe),
        "cpu": cpu_block(),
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
    obj.insert(
        key.to_string(),
        p.get("value").cloned().unwrap_or(Value::Null),
    );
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
    let mut tbl = obj
        .get("ctx_default")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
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
    let fe = srv::engine_feasible(
        &paths,
        engine,
        Path::new(path),
        ctx,
        cache,
        Some(moe),
        moe_cache,
    );
    let reserved = autostart_reserved_vram(&paths, path);
    // QCK-312 补全：basalt 目标自适应，预留>0 时不按其上界做静态硬拦，why 只给 advisory。
    let is_basalt = engine == "basalt" || path.to_lowercase().ends_with(".basalt");
    let (fit_ok, why) = if reserved > 0 {
        let free_eff = srv::gpu_free_mib().saturating_sub(reserved);
        let fits = reserved_fit_ok(is_basalt, fe.ok, fe.vram_mib, free_eff);
        (
            fits,
            if is_basalt {
                format!(
                    "{}；其他随软件启动预留 {} MiB（自适应引擎不按上界硬拦，实际由引擎判定）",
                    fe.why, reserved
                )
            } else if fits {
                format!("{}；已扣除其他随软件启动预留 {} MiB", fe.why, reserved)
            } else {
                format!(
                    "{}；扣除其他随软件启动预留 {} MiB 后只剩 {} MiB，装不下",
                    fe.why, reserved, free_eff
                )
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
    spec.cache = p["cache"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    spec.engine = p["engine"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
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
        obj.insert(
            "catalog".into(),
            serde_json::to_value(comfy::catalog(&paths)).unwrap_or(json!([])),
        );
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
            let svcs: Vec<srv::ServerRow> = srv::server_status(&paths)
                .into_iter()
                .filter(|s| s.ready)
                .collect();
            if !svcs.is_empty() {
                let stop_them = p["stop_services"].as_bool().unwrap_or(false);
                if !stop_them {
                    let list = svcs
                        .iter()
                        .map(|s| format!(":{} {}（ctx {}）", s.rec.port, s.rec.file, s.rec.ctx))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let g = gpu::probe_quick();
                    let vram_note = g
                        .primary()
                        .map(|x| format!("当前显存 {} / {} MiB。", x.used_mib, x.total_mib))
                        .unwrap_or_default();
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
    let ports: Vec<u16> = srv::server_status(&paths)
        .into_iter()
        .map(|r| r.rec.port)
        .collect();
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

// ---------------------------------------------------------------- 第 6 页：文笔库

fn style_st_export(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let name = p["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("文笔库");
    from_pair(rt::st_export_style(
        &root,
        &paths,
        name,
        p["tag"].as_str().filter(|s| !s.is_empty()),
    ))
}

// ---------------------------------------------------------------- 第 7 页：日志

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
        let run =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
                let prog = |stage: &str, pct: f64| job_progress(stage, pct);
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
                            Ok(rep) => (
                                true,
                                format!(
                                    "[{}] {} → {}\n{}",
                                    rep.action,
                                    rep.url,
                                    rep.dest,
                                    rep.steps.join("\n")
                                ),
                            ),
                            Err(e) => (false, e),
                        }
                    }
                    "download" => {
                        let url = a["url"].as_str().unwrap_or("").to_string();
                        let fname = a["file"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| {
                                url.rsplit('/')
                                    .next()
                                    .unwrap_or("download.bin")
                                    .split('?')
                                    .next()
                                    .unwrap_or("download.bin")
                                    .to_string()
                            });
                        let dest = paths.download_dir.join(&fname);
                        let status = paths.cache().join("download-status.json");
                        let o = fetch::Opt {
                            url: url.clone(),
                            dest: dest.clone(),
                            status: status.clone(),
                            max_time_secs: fetch::DEFAULT_MAX_TIME_SECS,
                            overwrite: a["overwrite"].as_bool().unwrap_or(false),
                        };
                        prog(&format!("下载 {fname} …"), 0.05);
                        match fetch::fetch(&o) {
                            Ok(pr) => (
                                true,
                                format!(
                                    "{} → {}（{} 字节）",
                                    pr.msg,
                                    dest.display(),
                                    pr.got_bytes.max(pr.total_bytes)
                                ),
                            ),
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
    let dlv = dl
        .map(|p| serde_json::to_value(p).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    json!({"job": job_status(), "download": dlv})
}

fn open_url(url: &str) -> Value {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return fail("只放行 http/https 链接");
    }
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    match std::process::Command::new(prog)
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(_) => ok(format!("已交给系统浏览器打开 {url}")),
        Err(e) => fail(format!("起 {prog} 失败：{e}")),
    }
}

fn regex_lite_strip_no(line: &str, no: i64) -> String {
    let t =
        line.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '*' | '·' | '、'));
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
        _ => store::import_ctx_profiles(&saobing_core::paths::legacy().ctx_profiles)
            .map(|x| x.0)
            .unwrap_or_default(),
    };
    let mut m = serde_json::Map::new();
    for r in rows {
        m.insert(
            r.key.clone(),
            json!({"max": r.max, "rec": r.rec, "file": r.file, "tested": r.tested}),
        );
    }
    Value::Object(m)
}

fn open_path_cmd(p: &Value) -> Value {
    let path = p["path"].as_str().unwrap_or("");
    if path.is_empty() || !Path::new(path).exists() {
        return fail(format!("找不到 {path}"));
    }
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    match std::process::Command::new(prog)
        .arg(path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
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
        format!(
            "重复率：{:.3}%（阈值 0.500%），{}",
            rate * 100.0,
            if over {
                "超过阈值：在重复自己或抄参考"
            } else {
                "没超阈值"
            }
        ),
    ];
    if !frags.is_empty() {
        lines.push(format!(
            "雷同片段：{}",
            frags
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ｜ ")
        ));
    }
    json!({"ok": true, "msg": lines.join("\n"), "chars": chars, "rate": rate, "over": over, "frags": frags})
}

fn cast_save(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let cast = p.get("cast").cloned().unwrap_or_else(|| json!({}));
    if !fp.is_file() {
        return fail("表文件已经不在");
    }
    // CHG-008 T-005：可选势力表载荷——`fac` 整对象，或 `factions`/`fedges` 分键；
    // 无载荷＝行为与旧前端完全一致（单文件照旧落盘，不碰势力表）。
    let facs_payload = match p.get("fac") {
        Some(v) if v.is_object() => Some(v.clone()),
        _ => p.get("factions").and_then(Value::as_array).map(|a| {
            let mut m = json!({ "factions": a.clone() });
            if let Some(fe) = p.get("fedges").and_then(Value::as_array) {
                m["fedges"] = json!(fe.clone());
            }
            if let Some(n) = p.get("note").and_then(Value::as_str) {
                m["note"] = json!(n);
            }
            m
        }),
    };
    let (notes, _) = cast::sanitize_relation_gender(&cast);
    let mut extra: Vec<String> = Vec::new();
    if !notes.is_empty() {
        extra.push(format!(
            "机械修正：{}",
            notes.iter().take(6).cloned().collect::<Vec<_>>().join("；")
        ));
    }
    // CHG-012 T-004：可选物品账载荷——`items` 整对象 {items,note?}；带载荷＝与人物/势力同一次保存落盘＋改前留底。
    let items_payload = p.get("items").filter(|v| v.is_object()).cloned();
    // QCK-334：可选槽位表载荷——`slots` 整对象 {slots,exc,occ,note?}；载荷没带键＝旧前端完全兼容。
    let slots_payload = p.get("slots").filter(|v| v.is_object()).cloned();
    // 级联守卫基准：保存前先抓盘上旧人物表/旧势力表（无文件＝空表），供物品账悬空引用清理对照。
    let old_cast = cast::load_file(&fp).unwrap_or_else(|| json!({"people": [], "edges": []}));
    let old_facs = cast::faction_load(&fp).0;
    let mut new_facs = old_facs.clone();
    let mut saved_msg = String::new();
    if let Some(facs) = facs_payload {
        new_facs = facs.clone();
        if let Some(items) = items_payload {
            // 三文件同存：人物＋势力先走势力口径（含删势力级联与 affil 归一），物品账再单独落盘
            let (saved, fnotes) = cast::cast_save_faction_payload(&fp, &cast, &facs);
            if !saved {
                return fail(fnotes.join("；"));
            }
            extra.extend(fnotes);
            let (isaved, inotes) = cast::items_payload_save_only(&fp, &items);
            if !isaved {
                return fail(inotes.join("；"));
            }
            extra.extend(inotes);
            saved_msg = "人物表、势力表与物品账已保存".to_string();
        } else {
            let (saved, fnotes) = cast::cast_save_faction_payload(&fp, &cast, &facs);
            if !saved {
                return fail(fnotes.join("；"));
            }
            extra.extend(fnotes);
            saved_msg = "人物表与势力表已保存".to_string();
        }
    } else if let Some(items) = items_payload {
        let (saved, inotes) = cast::cast_save_item_payload(&fp, &cast, &items);
        if !saved {
            return fail(inotes.join("；"));
        }
        extra.extend(inotes);
        saved_msg = "人物表与物品账已保存".to_string();
    }
    if let Some(slots) = slots_payload {
        let (saved, snes) = cast::cast_save_slot_payload(&fp, &cast, &slots);
        if !saved {
            return fail(snes.join("；"));
        }
        extra.extend(snes);
        // QCK-334：槽位落盘后按盘上物品账机械重算占用快照（无槽位定义时空转）。
        extra.extend(cast::slots_occ_sync(&fp));
        // QCK-335 REQ-002：槽位载荷保存成功＝提议已过目并落盘，重提预览随即作废。
        cast::slots_preview_drop(&fp);
        saved_msg = if saved_msg.is_empty() {
            "人物表与槽位表已保存".to_string()
        } else {
            format!("{saved_msg}与槽位表")
        };
    }
    if !saved_msg.is_empty() {
        // CHG-012 T-005：删人/删势力/别称归名的物品账级联，挂在每一次带载荷的保存之后
        let cn = cast::items_prune_dangling(&fp, &old_cast, &cast, &old_facs, &new_facs);
        extra.extend(cn);
        let msg = if extra.is_empty() {
            saved_msg
        } else {
            format!("{saved_msg}（{}）", extra.join("；"))
        };
        return ok(msg);
    }
    // 无物品载荷的旧路径：删人/删势力同样要级联物品账（盘上没账则空转）
    match cast::save_file(&fp, &cast) {
        Ok(_) => {
            let cn = cast::items_prune_dangling(&fp, &old_cast, &cast, &old_facs, &old_facs);
            extra.extend(cn);
            let msg = if extra.is_empty() {
                "人物表已保存".to_string()
            } else {
                format!("人物表已保存（{}）", extra.join("；"))
            };
            ok(msg)
        }
        Err(e) => fail(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QCK-334：cast_save 旧载荷（无 slots 键）零触碰槽位文件；带载荷双落盘＋占用跟算。
    #[test]
    fn cast_save无槽位载荷时旧前端行为不变() {
        let dir = std::env::temp_dir().join(format!("qck334-rpc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("测试书戊.json");
        std::fs::write(
            &fp,
            serde_json::to_string(&json!({
                "kind": "cast", "book": "", "key": "测试书戊", "title": "测试书戊",
                "people": [{"name": "甲", "sex": "男", "age": "", "kinds": [], "aliases": [], "edges": []}],
                "edges": []
            }))
            .unwrap(),
        )
        .unwrap();
        let cast = json!({"kind": "cast", "people": [{"name": "甲", "aliases": []}], "edges": []});
        let v = cast_save(&json!({"file": fp.display().to_string(), "cast": cast}));
        assert!(v["ok"].as_bool().unwrap_or(false), "旧载荷保存应通过：{v}");
        assert!(
            !cast::slots_file(&fp).exists(),
            "没带 slots 键绝不生槽位文件（旧前端兼容）"
        );
        let v2 = cast_save(&json!({
            "file": fp.display().to_string(), "cast": cast,
            "slots": {
                "slots": [{"name": "右手", "cap": 1, "who": ["甲"], "src": "", "note": ""}],
                "exc": [], "occ": []
            }
        }));
        assert!(
            v2["ok"].as_bool().unwrap_or(false),
            "槽位载荷保存应通过：{v2}"
        );
        assert!(cast::slots_file(&fp).is_file());
        let (sl, w) = cast::slots_load(&fp);
        assert!(w.is_empty(), "槽位文件应可回读：{w:?}");
        assert_eq!(
            sl.get("slots").and_then(Value::as_array).map(|a| a.len()),
            Some(1)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// QCK-335 REQ-002：预览通道 RPC 面——cast_view 无预览回 null／有预览透出；
    /// cast_slots_preview_drop 幂等；cast_save 带槽位载荷成功后预览自动作废。
    #[test]
    fn 重提预览通道视图路由与保存清预览() {
        let dir = std::env::temp_dir().join(format!(
            "qck335-rpc-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("测试书己.json");
        std::fs::write(
            &fp,
            serde_json::to_string(&json!({
                "kind": "cast", "book": "", "key": "测试书己", "title": "测试书己",
                "people": [{"name": "甲", "aliases": []}], "edges": []
            }))
            .unwrap(),
        )
        .unwrap();
        let fparam = json!({"file": fp.display().to_string()});
        let cast = json!({"kind": "cast", "people": [{"name": "甲", "aliases": []}], "edges": []});
        // 无预览：cast_view 出 null 键（旧前端不收不显）
        let v = dispatch("cast_view", fparam.clone());
        assert_eq!(v["ok"], json!(true), "cast_view 应成功：{v}");
        assert_eq!(v["slots_preview"], Value::Null, "无预览要回 null");
        // 手写预览文件后 cast_view 原样透出
        let pfp = cast::slots_preview_file(&fp);
        std::fs::create_dir_all(pfp.parent().unwrap()).unwrap();
        std::fs::write(
            &pfp,
            serde_json::to_string(&json!({
                "kind": "slots_preview", "book": "", "key": "测试书己", "title": "测试书己",
                "ts": 0, "schema": 1,
                "slots": [{"name": "右手", "cap": 1, "who": ["甲"], "man": false}],
                "exc": [], "occ": []
            }))
            .unwrap(),
        )
        .unwrap();
        let v2 = dispatch("cast_view", fparam.clone());
        assert_eq!(
            v2["slots_preview"]["kind"],
            json!("slots_preview"),
            "预览要透出：{v2}"
        );
        assert_eq!(
            v2["slots_preview"]["slots"].as_array().map(|a| a.len()),
            Some(1)
        );
        // drop 路由：删文件＋幂等
        let d1 = dispatch("cast_slots_preview_drop", fparam.clone());
        assert_eq!(d1["ok"], json!(true), "drop 应成功：{d1}");
        assert!(!pfp.exists(), "drop 后预览文件不在");
        let d2 = dispatch("cast_slots_preview_drop", fparam.clone());
        assert_eq!(d2["ok"], json!(true), "无预览 drop 仍幂等 ok");
        // cast_save 槽位分支成功即清预览
        std::fs::write(&pfp, "{\"kind\":\"slots_preview\"}").unwrap();
        let s = dispatch(
            "cast_save",
            json!({
                "file": fp.display().to_string(), "cast": cast,
                "slots": {"slots": [{"name": "右手", "cap": 1, "who": ["甲"]}], "exc": [], "occ": []}
            }),
        );
        assert_eq!(s["ok"], json!(true), "槽位载荷保存应成功：{s}");
        assert!(!pfp.exists(), "保存成功后预览要自动作废");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 每个页面的首个读取命令都能跑通不崩() {
        for (name, p) in [
            ("snapshot", json!({})),
            ("side_stats", json!({})),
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
        assert!(
            snap.get("models").and_then(|x| x.as_array()).is_some(),
            "模型表要在"
        );
        assert!(snap.get("gpu").is_some());
        // QCK-287：侧栏轻量 op 必须自成一体，且 cpu/gpu 两块字段与 snapshot 逐项对齐（共用构造，禁形状漂移）
        let side = dispatch("side_stats", json!({}));
        assert_eq!(side["ok"], json!(true), "side_stats 要返回 ok=true");
        assert!(
            side["gpu"]["gpus"].as_array().is_some(),
            "side_stats 的显存数组要在"
        );
        assert!(
            side["cpu"]["percent"].as_f64().is_some(),
            "side_stats 的 CPU 百分比要在"
        );
        assert!(
            side.get("models").is_none() && side.get("services").is_none(),
            "side_stats 不该带 snapshot 的重活字段"
        );
        for k in ["gpus", "note", "ram_total_mib", "ram_used_mib"] {
            assert_eq!(
                snap["gpu"].get(k).is_some(),
                side["gpu"].get(k).is_some(),
                "side_stats.gpu.{k} 与 snapshot 形状不一致"
            );
        }
        for k in ["percent", "cores", "threads", "model"] {
            assert_eq!(
                snap["cpu"].get(k).is_some(),
                side["cpu"].get(k).is_some(),
                "side_stats.cpu.{k} 与 snapshot 形状不一致"
            );
        }
        let wiz = dispatch("wizard_view", json!({}));
        assert!(
            wiz.get("components")
                .and_then(|x| x.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false)
        );
        let unknown = dispatch("no_such_cmd", json!({}));
        assert_eq!(unknown["ok"], false);
    }

    /// QCK-277：cast_save 把 sanitize 的机械修正 notes 拼进返回 msg，让用户看得见摘掉/修正。
    #[test]
    fn cast_save_返回机械修正提示() {
        let dir = std::env::temp_dir().join("qck277-cast-save-test");
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("测试书甲.json");
        std::fs::write(&fp, "{}").unwrap();
        let cast = json!({
            "people": [
                {"name": "人物甲", "sex": "男", "aliases": [], "kinds": []},
                {"name": "人物乙", "sex": "女", "aliases": [], "kinds": []}
            ],
            "edges": [
                {"a": "人物乙", "ar": "女儿", "rel": "父女", "b": "人物甲", "br": "父亲"},
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿"},
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿"}
            ]
        });
        let r = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast}),
        );
        assert_eq!(r["ok"], true, "保存应成功：{r}");
        let msg = r["msg"].as_str().unwrap_or_default().to_string();
        assert!(msg.contains("机械修正"), "msg 应带 sanitize 提示：{msg}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CHG-008 T-005：cast_save 带势力载荷双落盘＋双保存点；cast_view 透出势力三块；无载荷＝旧行为。
    #[test]
    fn cast_save带势力载荷双落盘且cast_view透出势力块() {
        let dir = std::env::temp_dir().join("chg008-cast-faction-app");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("测试书甲.json");
        let cast = json!({
            "book":"/tmp/测试书甲.txt","key":"测试书甲","title":"测试书甲",
            "people":[
                {"name":"人物甲","aliases":[],"affil":[{"f":"势力甲","act":"加入","day":3,"no":1}]},
                {"name":"人物乙","aliases":[],"affil":[{"f":"势力乙","act":"加入","day":1,"no":1}]}
            ],
            "edges":[]
        });
        std::fs::write(&fp, cast.to_string()).unwrap();
        let facs = json!({
            "kind":"factions",
            "factions":[
                {"name":"势力甲","aliases":["甲门"],"type":"门派","parent":"","desc":"","n":1,"cues":[],"src":"明写"},
                {"name":"势力乙","aliases":[],"type":"","parent":"甲门","desc":"","n":0,"cues":[],"src":"推断"}
            ],
            "fedges":[{"a":"势力甲","b":"势力乙","rel":"统属","n":0,"cues":[],"src":"推断"}],
            "note":""
        });
        let r = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast, "fac": facs}),
        );
        assert_eq!(r["ok"], true, "带势力载荷应保存成功：{r}");
        let fac_fp = dir.join("势力").join("测试书甲.json");
        assert!(fac_fp.is_file(), "势力表要落在势力子目录");
        assert!(!cast::snap_list(&fp).is_empty(), "人物表有改前保存点");
        assert!(
            cast::snap_list(&fac_fp).is_empty(),
            "首次建势力表没有改前版本，跳过后补保存点（不报错）"
        );
        // 二次带载荷保存：势力表已存在，双保存点各归各树
        let r11 = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast, "fac": facs}),
        );
        assert_eq!(r11["ok"], true, "二次保存应成功：{r11}");
        assert!(
            !cast::snap_list(&fac_fp).is_empty(),
            "势力表要有自己的改前保存点"
        );
        assert_ne!(
            cast::snap_list(&fp).len(),
            cast::snap_list(&fac_fp).len(),
            "两棵保存点树互不串（人物 2 个 / 势力 1 个）"
        );
        let v = dispatch("cast_view", json!({"file": fp.to_string_lossy()}));
        assert_eq!(v["ok"], true);
        assert_eq!(v["factions"].as_array().map(|a| a.len()), Some(2));
        assert_eq!(v["fedges"].as_array().map(|a| a.len()), Some(1));
        assert_eq!(v["faction_exists"], json!(true));
        // 故事日取不到＝(0,0) 全量折叠
        assert_eq!(v["affil_derived"]["人物甲"], json!(["势力甲"]));
        assert_eq!(v["affil_derived"]["人物乙"], json!(["势力乙"]));
        assert!(
            v["affil_events"]["人物甲"].as_array().is_some(),
            "明细弹框要拿到原事件数组"
        );
        // 无载荷兼容：只落人物表，势力表一个字节不动
        let before = std::fs::read_to_string(&fac_fp).unwrap();
        let r2 = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast}),
        );
        assert_eq!(r2["ok"], true, "无载荷要照旧成功：{r2}");
        assert_eq!(
            std::fs::read_to_string(&fac_fp).unwrap(),
            before,
            "无载荷不许碰势力表（含 ts）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CHG-012 T-004/T-005：cast_save 带物品载荷三文件落盘＋cast_view 透出物品块；
    /// 保存里删人触发物品账级联（holders 引用清理＋改前留底）。
    #[test]
    fn cast_save带物品载荷落盘且删人级联物品账() {
        let dir = std::env::temp_dir().join(format!(
            "chg012-rpc-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("测试书甲.json");
        let cast = json!({
            "book":"/tmp/测试书甲.txt","key":"测试书甲","title":"测试书甲",
            "people":[{"name":"人物甲","aliases":[]},{"name":"人物乙","aliases":[]}],
            "edges":[]
        });
        std::fs::write(&fp, cast.to_string()).unwrap();
        let items = json!({
            "kind": "items",
            "note": "物品账说明甲",
            "items": [{
                "name": "物品甲", "cat": "器物", "grade": "", "qty0": 2, "state0": "完好", "where0": "背包",
                "holders": ["人物甲", "人物乙"],
                "owner": {"type": "faction", "name": "势力甲"},
                "desc": "", "pos": "贯穿", "rank": 1, "note": "",
                "events": [{"day": 1, "no": 1, "act": "获得", "people_delta": [{"op": "+", "name": "人物乙"}], "cue": "第1章"}]
            }]
        });
        let r = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast, "items": items}),
        );
        assert_eq!(r["ok"], true, "带物品载荷应保存成功：{r}");
        let ifp = dir.join("物品").join("测试书甲.json");
        assert!(ifp.is_file(), "物品账要落在物品子目录");
        let v = dispatch("cast_view", json!({"file": fp.to_string_lossy()}));
        assert_eq!(v["ok"], true);
        assert_eq!(v["items_exists"], json!(true));
        assert_eq!(v["items"].as_array().map(|a| a.len()), Some(1));
        let cur = v["items_current"].as_array().cloned().unwrap_or_default();
        assert_eq!(cur.len(), 1, "折叠行应随行给出：{v}");
        assert_eq!(cur[0]["qty"], json!(2), "无故事日＝全量折叠，qty 由基值推");
        assert_eq!(v["items_note"], json!("物品账说明甲"));
        // 删掉人物乙再存（只带物品载荷之外的改动）：holders 与事件引用应级联清掉
        let cast2 = json!({
            "book":"/tmp/测试书甲.txt","key":"测试书甲","title":"测试书甲",
            "people":[{"name":"人物甲","aliases":[]}],
            "edges":[]
        });
        let r2 = dispatch(
            "cast_save",
            json!({"file": fp.to_string_lossy(), "cast": cast2}),
        );
        assert_eq!(r2["ok"], true, "删人保存应成功：{r2}");
        assert!(
            r2["msg"].as_str().unwrap_or("").contains("物品账级联"),
            "删人级联应在保存回执里可见：{r2}"
        );
        let back: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&ifp).unwrap()).unwrap();
        let row = &back["items"][0];
        assert_eq!(
            row["holders"],
            json!(["人物甲"]),
            "holders 应清掉已删人物：{row}"
        );
        let ev0 = &row["events"][0];
        assert_eq!(ev0["people_delta"], json!([]), "事件人物引用应清掉：{ev0}");
        assert!(!cast::snap_list(&ifp).is_empty(), "级联改动前应自动留底");
        // 人物表文件在级联后仍是删人后的形状（级联不回头盖人物表）
        let on_disk: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&fp).unwrap()).unwrap();
        assert_eq!(on_disk["people"].as_array().map(|a| a.len()), Some(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// QCK-312 源码守卫：app 层误报消费入口对 basalt 一律不把 13800 上界当预留/硬闸——
    /// 已在跑不扣、预算跳过豁免、启动成功重读实际、planned 与 reserved 不计入；
    /// 非 basalt 的闸门与预留公式逐项原样保留（回归断言，防后续编辑拆闸）。
    #[test]
    fn qck312_app层消费入口对basalt排除上界预留与预算跳过() {
        let mu = include_str!("models_ui.rs");
        let lib = include_str!("lib.rs");
        let launch = mu
            .split("pub(super) fn autostart_launch")
            .nth(1)
            .and_then(|s| s.split("pub(super) fn autostart_run").next())
            .expect("autostart_launch 要在");
        assert!(
            launch.contains("if eng_running != \"basalt\""),
            "守卫缺失：已在跑分支 basalt 不再扣上界"
        );
        assert!(
            launch.contains("eng_for_fit != \"basalt\" && fe.vram_mib + 700 > free_rem"),
            "守卫缺失：预算跳过判定 basalt 豁免"
        );
        assert!(
            launch.contains("engine == \"basalt\" || eng_for_fit == \"basalt\"")
                && launch.contains("srv::gpu_free_mib()"),
            "守卫缺失：启动成功后 basalt 重读实际空闲"
        );
        assert!(
            launch.contains("free_rem.saturating_sub(fe.vram_mib)"),
            "回归：非 basalt 启动成功仍按估计数扣减"
        );
        let reserved = mu
            .split("pub(super) fn autostart_reserved_vram")
            .nth(1)
            .and_then(|s| s.split("pub(super) fn autostart_fit").next())
            .expect("autostart_reserved_vram 要在");
        assert!(
            reserved.contains("if engine == \"basalt\" {") && reserved.contains("continue;"),
            "守卫缺失：autostart_reserved_vram 排除 basalt"
        );
        // QCK-312 补全：三处对 basalt 目标的静态上界硬闸全部收进共享判定，basalt 分支不做比较。
        let helper = mu
            .split("pub(super) fn reserved_fit_ok")
            .nth(1)
            .and_then(|s| s.split("pub(super) fn autostart_fit").next())
            .expect("reserved_fit_ok 要在");
        assert!(
            helper.contains("if is_basalt {"),
            "守卫缺失：reserved_fit_ok basalt 分支要在"
        );
        let basalt_arm = helper
            .split("if is_basalt {")
            .nth(1)
            .unwrap_or("")
            .split("} else {")
            .next()
            .unwrap_or("");
        assert!(
            basalt_arm.contains("fe_ok") && !basalt_arm.contains("free_eff.saturating_sub(700)"),
            "守卫缺失：basalt 分支直接跟随 fe_ok 且禁现静态上界比较"
        );
        assert!(
            helper.contains("fe_ok && need_mib <= free_eff.saturating_sub(700)"),
            "回归：非 basalt 静态判定公式原样保留（fe.ok && need<=free_eff-700）"
        );
        let fit_fn = mu
            .split("pub(super) fn autostart_fit")
            .nth(1)
            .and_then(|s| s.split("pub(super) fn model_autostart_set").next())
            .expect("autostart_fit 要在");
        assert!(
            fit_fn.contains(
                "let is_basalt = eng == \"basalt\" || path.to_lowercase().ends_with(\".basalt\");"
            ) && fit_fn
                .contains("let ok = reserved_fit_ok(is_basalt, fe.ok, fe.vram_mib, free_eff);"),
            "守卫缺失：autostart_fit 改走共享判定且 basalt 判定与 feasibility 同口径"
        );
        assert!(
            fit_fn.contains("（自适应引擎不按上界硬拦，实际由引擎判定）"),
            "守卫缺失：autostart_fit basalt 预留>0 时 why 追加 advisory"
        );
        assert!(
            !fit_fn.contains("fe.vram_mib <= free_eff"),
            "守卫缺失：autostart_fit 禁现绕过共享判定的直连比较"
        );
        assert!(
            fit_fn.contains(
                "\"显存装不下：需约 {} MiB，扣除其他随软件启动预留 {} MiB 后可用 {} MiB（{}）\""
            ),
            "回归：autostart_fit 非 basalt 装不下文案原样"
        );
        let planned = lib
            .split("let autostart_planned")
            .nth(1)
            .and_then(|s| s.split(".collect();").next())
            .expect("autostart_planned 要在");
        assert!(
            planned.contains("if engine == \"basalt\" {") && planned.contains("return None;"),
            "守卫缺失：autostart_planned 排除 basalt"
        );
        let snap = lib
            .split("if reserved_others > 0 {")
            .nth(1)
            .and_then(|s| s.split("let svc = services").next())
            .expect("snapshot reserved_others 段要在");
        assert!(
            snap.contains("let fits = reserved_fit_ok(is_basalt, true, need_mib, free_eff);")
                && snap.contains("fit_ok = fit_ok && fits;")
                && snap.contains("if is_basalt {"),
            "守卫缺失：snapshot 模型行 basalt 走共享判定且预留不置 false"
        );
        assert!(
            snap.contains("（自适应引擎不按上界硬拦，实际由引擎判定）")
                && !snap.contains("need_mib <= free_eff.saturating_sub(700)"),
            "守卫缺失：snapshot basalt 分支禁现静态上界比较且有 advisory"
        );
        assert!(
            lib.contains(
                "let is_basalt = !m.embed && (use_eng == \"basalt\" || low.ends_with(\".basalt\"));"
            ),
            "守卫缺失：snapshot basalt 判定与 feasibility 同口径且不影响 embed 行"
        );
        assert!(
            snap.contains("；已扣除其他随软件启动预留 {reserved_others} MiB")
                && snap.contains("MiB 后只剩 {free_eff} MiB，装不下"),
            "回归：snapshot 非 basalt fits/why 判定原样"
        );
        let mf = lib
            .split("fn model_feasible")
            .nth(1)
            .and_then(|s| s.split("fn service_start").next())
            .expect("model_feasible 要在");
        assert!(
            mf.contains("let is_basalt = engine == \"basalt\" || path.to_lowercase().ends_with(\".basalt\");")
                && mf.contains("let fits = reserved_fit_ok(is_basalt, fe.ok, fe.vram_mib, free_eff);"),
            "守卫缺失：model_feasible 改走共享判定且 basalt 判定与 feasibility 同口径"
        );
        assert!(
            mf.contains("（自适应引擎不按上界硬拦，实际由引擎判定）")
                && !mf.contains("fe.vram_mib <= free_eff"),
            "守卫缺失：model_feasible basalt 分支禁现静态上界比较且有 advisory"
        );
        assert!(
            mf.contains("{}；已扣除其他随软件启动预留 {} MiB")
                && mf.contains("{}；扣除其他随软件启动预留 {} MiB 后只剩 {} MiB，装不下"),
            "回归：model_feasible 非 basalt fits/why 判定原样"
        );
    }

    /// QCK-312 补全函数级断言：reserved>0 场景下 basalt 目标不被上界硬拦，
    /// 同条件非 basalt 按静态判定（装不下即 false），公式与改前三处逐项一致。
    #[test]
    fn qck312_reserved_fit_ok_basalt不硬拦且非basalt按静态判定() {
        // reserved>0 致 free_eff=1000（静态余量 1000-700=300）：
        // basalt 上界 13800 不再参与比较，fit 直接跟随 fe.ok=true；
        assert!(
            reserved_fit_ok(true, true, 13800, 1000),
            "basalt 预留>0 绝不置 false"
        );
        // 同条件 llama/strata/kobold/q4gguf 口径：装不下 → false。
        assert!(
            !reserved_fit_ok(false, true, 13800, 1000),
            "非 basalt 静态判定回归"
        );
        // 边界：need==free_eff-700 恰好装得下（与改前 <= 口径一致）。
        assert!(reserved_fit_ok(false, true, 300, 1000));
        assert!(!reserved_fit_ok(false, true, 301, 1000));
        // fe.ok=false 透传：basalt 跟随 fe.ok，非 basalt 短路。
        assert!(!reserved_fit_ok(true, false, 13800, 999_999));
        assert!(!reserved_fit_ok(false, false, 1, 999_999));
    }
}
