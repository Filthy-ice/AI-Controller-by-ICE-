#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! saobing-app：桌面壳（Tauri 2）。所有动作走一个通用命令 `cmd(name, p)` → JSON。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::Manager;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

struct DialogState {
    id: String,
    label: String,
    title: String,
    html: String,
    buttons: serde_json::Value,
    theme: String,
    script: String,
    footer_check: serde_json::Value,
    result: Option<serde_json::Value>,
    events: VecDeque<serde_json::Value>,
    // QCK-318：loaded 握手——dialog_open 只建窗不显示，弹框文档 boot 后报 dialog_loaded 才
    // place/show/present/focus 并拆旧窗，避免同轮「拆旧＋建新＋显示」挤在 WebKitGTK 2.52.6
    // 首帧竞态里整窗灰。prev_label＝开新框时的旧弹框 label，关闭动作移交 dialog_loaded。
    // width/height 为 dialog_open 的逻辑尺寸，供 loaded/rekick 时 outer_size 未 realize 的兜底定位。
    loaded: bool,
    prev_label: Option<String>,
    width: f64,
    height: f64,
}

static DIALOG: OnceLock<Mutex<Option<DialogState>>> = OnceLock::new();

// QCK-311：enableGTKAppId 下每次 GTK activate 都会让 tauri run_return Ready 重跑 setup
// （tauri-2.12.5 无 ran_setup 守卫），旧静态窗 label "main" 重复注册即 panic 101。
// 幂等闸：第二次及以后 setup 整体 no-op——托盘/线程/建窗均不重复。见 setup 顶部。
static SETUP_RAN: AtomicBool = AtomicBool::new(false);

fn dialog_state() -> &'static Mutex<Option<DialogState>> {
    DIALOG.get_or_init(|| Mutex::new(None))
}

fn cur_dialog_label() -> Option<String> {
    dialog_state()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.label.clone()))
}

/// 把弹框放到主窗口的几何中心（用户要求的基准），主窗位置/尺寸不可得时回退主窗所在显示器中心。
/// 会话环境 GDK_BACKEND=x11（XWayland），绝对定位可用；`set_position` 成功后不再调 `center()`，
/// 避免覆盖成屏幕中心。父窗 transient 关系与置顶保留，弹窗仍可拖动。
fn place_dialog_over_main(app: &tauri::AppHandle, w: &tauri::WebviewWindow, fallback: (f64, f64)) {
    let main = app.get_webview_window("main");
    let Some(main) = main else {
        let _ = w.center();
        return;
    };
    let main_monitor = main.current_monitor().ok().flatten();
    let scale = match main_monitor.as_ref() {
        Some(m) => m.scale_factor().max(1.0),
        None => w
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor().max(1.0))
            .unwrap_or(1.0),
    };
    // 窗口尚未 realize 时 outer_size 可能是 0，用 dialog_open 的逻辑尺寸换算成物理像素兜底
    let dsize = w
        .outer_size()
        .ok()
        .filter(|s| s.width > 0 && s.height > 0)
        .unwrap_or_else(|| {
            tauri::PhysicalSize::new(
                (fallback.0 * scale).round().max(1.0) as u32,
                (fallback.1 * scale).round().max(1.0) as u32,
            )
        });
    if let (Ok(mpos), Ok(msize)) = (main.outer_position(), main.outer_size()) {
        if msize.width > 0 && msize.height > 0 {
            let mut x = mpos.x + (msize.width as i32 - dsize.width as i32) / 2;
            let mut y = mpos.y + (msize.height as i32 - dsize.height as i32) / 2;
            // clamp 只是防出屏（下界=显示器原点，上界=显示器尺寸−弹窗尺寸），不改变“主窗中心”基准
            if let Some(mon) = main_monitor.as_ref() {
                let mp = mon.position();
                let ms = mon.size();
                let min_x = mp.x;
                let min_y = mp.y;
                let max_x = (mp.x + ms.width as i32 - dsize.width as i32).max(min_x);
                let max_y = (mp.y + ms.height as i32 - dsize.height as i32).max(min_y);
                x = x.clamp(min_x, max_x);
                y = y.clamp(min_y, max_y);
            }
            let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
            return;
        }
    }
    // 回退：主窗所在显示器中心；再拿不到用弹窗自身显示器；都没有则 center() 兜底
    let Some(mon) = main_monitor.or_else(|| w.current_monitor().ok().flatten()) else {
        let _ = w.center();
        return;
    };
    let mp = mon.position();
    let ms = mon.size();
    let x = mp.x + (ms.width as i32 - dsize.width as i32) / 2;
    let y = mp.y + (ms.height as i32 - dsize.height as i32) / 2;
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

fn dialog_cmd(app: &tauri::AppHandle, name: &str, p: serde_json::Value) -> serde_json::Value {
    use serde_json::json;
    match name {
        "dialog_open" => {
            let id = p["id"].as_str().unwrap_or("").to_string();
            if id.is_empty() {
                return json!({"ok": false, "msg": "缺少弹框 id"});
            }
            let title = p["title"].as_str().unwrap_or("").to_string();
            let html = p["html"].as_str().unwrap_or("").to_string();
            let buttons = p.get("buttons").cloned().unwrap_or_else(|| json!([]));
            let theme = p["theme"].as_str().unwrap_or("dark").to_string();
            let script = p["script"].as_str().unwrap_or("").to_string();
            let footer_check = p
                .get("footerCheck")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            let width = p["width"].as_f64().unwrap_or(760.0).clamp(360.0, 1600.0);
            let height = p["height"].as_f64().unwrap_or(560.0).clamp(220.0, 1200.0);
            // QCK-318：每个弹框用独立 label（dialog-<id>）。旧窗不在这里关——记录 prev_label，
            // 移交 dialog_loaded 在新窗真正显示后再拆，消除同轮拆除×初始化的 WebKit 首帧竞态。
            let prev_label = cur_dialog_label();
            let safe: String = id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            let safe = if safe.is_empty() {
                "x".to_string()
            } else {
                safe
            };
            let label = format!("dialog-{safe}");
            {
                let mut g = dialog_state().lock().unwrap();
                *g = Some(DialogState {
                    id: id.clone(),
                    label: label.clone(),
                    title: title.clone(),
                    html,
                    buttons,
                    theme,
                    script,
                    footer_check,
                    result: None,
                    events: VecDeque::new(),
                    loaded: false,
                    prev_label,
                    width,
                    height,
                });
            }
            let build_with = |parent: Option<&tauri::WebviewWindow>| -> Result<_, String> {
                let wb = tauri::WebviewWindowBuilder::new(
                    app,
                    &label,
                    tauri::WebviewUrl::App(format!("dialog.html?id={safe}").into()),
                )
                .title(title.as_str())
                .inner_size(width, height)
                .min_inner_size(340.0, 220.0)
                .resizable(true)
                .decorations(false)
                .always_on_top(true)
                .visible(false);
                match parent {
                    // 作为主窗口的 transient 子窗：Wayland 不能绝对定位，交给合成器贴到父窗上
                    Some(main) => wb.parent(main).map_err(|e| e.to_string()),
                    None => Ok(wb),
                }
            };
            let main_win = app.get_webview_window("main");
            let built = if let Some(main) = main_win.as_ref() {
                match build_with(Some(main)) {
                    Ok(wb) => wb.build(),
                    Err(_) => match build_with(None) {
                        Ok(wb) => wb.build(),
                        Err(e) => {
                            return json!({"ok": false, "msg": format!("建弹框窗口失败：{e}")});
                        }
                    },
                }
            } else {
                match build_with(None) {
                    Ok(wb) => wb.build(),
                    Err(e) => return json!({"ok": false, "msg": format!("建弹框窗口失败：{e}")}),
                }
            };
            match built {
                Ok(w) => {
                    // QCK-318：建窗成功不再 show/place/present/focus——显示动作全部移交
                    // dialog_loaded（弹框文档 boot 首条语句回执），灰窗竞态根因即在此同轮抢跑。
                    let _ = w.set_icon(window_icon());
                    #[cfg(target_os = "linux")]
                    {
                        use gtk::prelude::*;
                        if let Ok(gw) = w.gtk_window() {
                            gw.set_icon_name(Some("saobing-model-controller-rs"));
                        }
                    }
                    json!({"ok": true})
                }
                Err(e) => {
                    *dialog_state().lock().unwrap() = None;
                    json!({"ok": false, "msg": format!("建弹框窗口失败：{e}")})
                }
            }
        }
        "dialog_get" => {
            let id = p["id"].as_str().unwrap_or("");
            let g = dialog_state().lock().unwrap();
            match g.as_ref() {
                Some(st) if st.id == id => json!({"ok": true, "data": {
                    "title": st.title, "html": st.html, "buttons": st.buttons, "theme": st.theme, "script": st.script, "footerCheck": st.footer_check
                }}),
                _ => json!({"ok": false, "msg": "弹框已失效"}),
            }
        }
        "dialog_loaded" => {
            // QCK-318：握手回执＝真正显示时点。place→show→present→focus 后新文档已绘制，
            // 再拆旧窗（同 WebProcess 冲突消除）；已 loaded 幂等 no-op。
            let id = p["id"].as_str().unwrap_or("");
            let (label, fallback, prev) = {
                let mut g = dialog_state().lock().unwrap();
                match g.as_mut() {
                    Some(st) if st.id == id => {
                        if st.loaded {
                            return json!({"ok": true});
                        }
                        st.loaded = true;
                        (
                            st.label.clone(),
                            (st.width, st.height),
                            st.prev_label.take(),
                        )
                    }
                    _ => return json!({"ok": false}),
                }
            };
            if let Some(w) = app.get_webview_window(&label) {
                place_dialog_over_main(app, &w, fallback);
                let _ = w.show();
                // show 后已 realize，再精确定位一次（沿用旧 open 内双 place 口径）
                place_dialog_over_main(app, &w, fallback);
                #[cfg(target_os = "linux")]
                {
                    use gtk::prelude::*;
                    if let Ok(gw) = w.gtk_window() {
                        gw.present();
                    }
                }
                let _ = w.set_focus();
            }
            if let Some(old) = prev {
                if old != label {
                    if let Some(w) = app.get_webview_window(&old) {
                        let _ = w.close();
                    }
                }
            }
            json!({"ok": true})
        }
        "dialog_rekick" => {
            // QCK-318：看门狗补救——boot 一直没回执（首帧灰窗竞态）时强制重显并 reload，
            // 文档重载后 boot 重跑再报 dialog_loaded，握手链自愈。已 loaded＝no-op。
            let id = p["id"].as_str().unwrap_or("");
            let (label, fallback) = {
                let g = dialog_state().lock().unwrap();
                match g.as_ref() {
                    Some(st) if st.id == id => {
                        if st.loaded {
                            return json!({"ok": true});
                        }
                        (st.label.clone(), (st.width, st.height))
                    }
                    _ => return json!({"ok": false}),
                }
            };
            if let Some(w) = app.get_webview_window(&label) {
                place_dialog_over_main(app, &w, fallback);
                let _ = w.show();
                #[cfg(target_os = "linux")]
                {
                    use gtk::prelude::*;
                    if let Ok(gw) = w.gtk_window() {
                        gw.present();
                    }
                }
                let _ = w.set_focus();
                let _ = w.reload();
            }
            json!({"ok": true})
        }
        "dialog_answer" => {
            let id = p["id"].as_str().unwrap_or("");
            let value = p.get("value").cloned().unwrap_or(serde_json::Value::Null);
            let mut close_label: Option<String> = None;
            {
                let mut g = dialog_state().lock().unwrap();
                if let Some(st) = g.as_mut() {
                    if st.id == id {
                        st.result = Some(value);
                        close_label = Some(st.label.clone());
                    }
                }
            }
            if let Some(lbl) = close_label {
                if let Some(w) = app.get_webview_window(&lbl) {
                    let _ = w.close();
                }
            }
            json!({"ok": true})
        }
        "dialog_emit" => {
            let id = p["id"].as_str().unwrap_or("");
            let mut g = dialog_state().lock().unwrap();
            if let Some(st) = g.as_mut() {
                if st.id == id {
                    st.events.push_back(json!({"action": p["action"], "payload": p.get("payload").cloned().unwrap_or(json!({}))}));
                }
            }
            json!({"ok": true})
        }
        "dialog_result" => {
            let id = p["id"].as_str().unwrap_or("");
            let mut g = dialog_state().lock().unwrap();
            match g.as_mut() {
                Some(st) if st.id == id => {
                    let closed = app.get_webview_window(&st.label).is_none();
                    let events: Vec<serde_json::Value> = st.events.drain(..).collect();
                    json!({
                        "ok": true,
                        "ready": st.result.is_some(),
                        "value": st.result.clone().unwrap_or(serde_json::Value::Null),
                        "events": events,
                        "closed": closed && st.result.is_none(),
                        // QCK-318：三处透传铁律之一——modal 看门狗据此判握手是否完成
                        "loaded": st.loaded,
                    })
                }
                _ => {
                    json!({"ok": true, "ready": false, "closed": true, "events": [], "loaded": false})
                }
            }
        }
        "dialog_drag" => {
            if let Some(lbl) = cur_dialog_label() {
                if let Some(w) = app.get_window(&lbl) {
                    let _ = w.start_dragging();
                }
            }
            json!({"ok": true})
        }
        "dialog_resize" => {
            use tauri_runtime::ResizeDirection;
            let dir = match p["dir"].as_str().unwrap_or("") {
                "North" => ResizeDirection::North,
                "South" => ResizeDirection::South,
                "East" => ResizeDirection::East,
                "West" => ResizeDirection::West,
                "NorthEast" => ResizeDirection::NorthEast,
                "NorthWest" => ResizeDirection::NorthWest,
                "SouthEast" => ResizeDirection::SouthEast,
                "SouthWest" => ResizeDirection::SouthWest,
                _ => ResizeDirection::SouthEast,
            };
            if let Some(lbl) = cur_dialog_label() {
                if let Some(w) = app.get_window(&lbl) {
                    let _ = w.start_resize_dragging(dir);
                }
            }
            json!({"ok": true})
        }
        "dialog_fit" => {
            let h = p["h"].as_f64().unwrap_or(0.0);
            if let Some(lbl) = cur_dialog_label() {
                if let Some(win) = app.get_window(&lbl) {
                    if let Ok(sz) = win.inner_size() {
                        let sf = win.scale_factor().unwrap_or(1.0);
                        let w_logical = sz.width as f64 / sf;
                        let _ = win
                            .set_size(tauri::LogicalSize::new(w_logical, h.clamp(300.0, 1000.0)));
                    }
                }
            }
            json!({"ok": true})
        }
        "dialog_close" => {
            let id = p["id"].as_str().unwrap_or("");
            let mut close_label: Option<String> = None;
            let mut prev_label: Option<String> = None;
            {
                let mut g = dialog_state().lock().unwrap();
                if let Some(st) = g.as_ref() {
                    if st.id != id {
                        return json!({"ok": true});
                    }
                }
                if let Some(st) = g.take() {
                    close_label = Some(st.label);
                    // QCK-318：握手尚未到达就被关（看门狗超时兜底路径）——prev_label 一并兜底拆，防旧窗泄漏
                    prev_label = st.prev_label;
                }
            }
            if let Some(lbl) = close_label.as_deref() {
                if let Some(w) = app.get_webview_window(lbl) {
                    let _ = w.close();
                }
            }
            if let Some(old) = prev_label.as_deref() {
                if Some(old) != close_label.as_deref() {
                    if let Some(w) = app.get_webview_window(old) {
                        let _ = w.close();
                    }
                }
            }
            json!({"ok": true})
        }
        _ => json!({"ok": false, "msg": "未知弹框命令"}),
    }
}

/// 需要桌面会话才能做的动作（xdg-open / 终端模拟器）留在界面进程里执行；其余都交给常驻服务进程
fn is_desktop_local(name: &str, p: &serde_json::Value) -> bool {
    let op = p["op"].as_str().unwrap_or("");
    match name {
        "open_url" | "open_path" | "style_dir_open" | "cast_dir_open" | "file_pick"
        | "system_theme_get" => true,
        "comfy_act" => op == "open",
        "opencode_act" => matches!(op, "web-open" | "terminal" | "trash-open"),
        "st_act" => op == "open",
        _ => false,
    }
}

/// 软件本体分工：`--service` 常驻进程是软件后台，界面进程通过 Unix socket 把命令交给它；
/// 服务没跑（手动单开界面）时退回界面进程内直接执行。
fn run_dispatch(name: &str, p: serde_json::Value) -> serde_json::Value {
    #[cfg(unix)]
    {
        if !is_desktop_local(name, &p) {
            if let Some(v) = ipc::request(name, &p) {
                return v;
            }
        }
    }
    saobing_app::dispatch(name, p)
}

#[cfg(unix)]
mod ipc {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;
    use std::time::Duration;

    pub fn sock_path() -> PathBuf {
        if let Ok(d) = std::env::var("XDG_RUNTIME_DIR") {
            if !d.is_empty() {
                return PathBuf::from(d).join("saobing-controller.sock");
            }
        }
        let uid = std::env::var("UID").ok().unwrap_or_else(|| {
            std::process::Command::new("id")
                .arg("-u")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "0".into())
        });
        PathBuf::from("/tmp").join(format!("saobing-controller-{uid}.sock"))
    }

    pub fn request(name: &str, p: &Value) -> Option<Value> {
        let mut s = UnixStream::connect(sock_path()).ok()?;
        let req = json!({"name": name, "p": p});
        s.write_all(req.to_string().as_bytes()).ok()?;
        s.write_all(b"\n").ok()?;
        s.flush().ok()?;
        let mut line = String::new();
        let mut r = BufReader::new(s);
        r.read_line(&mut line).ok()?;
        if line.is_empty() {
            return None;
        }
        serde_json::from_str(&line).ok()
    }

    pub fn alive() -> bool {
        matches!(request("__ping__", &json!({})), Some(v) if v["ok"].as_bool() == Some(true))
    }

    /// 常驻服务主循环：接管软件后台的全部 dispatch 命令，并按设置拉起「随软件启动」的模型
    pub fn serve() -> ! {
        let path = sock_path();
        if UnixStream::connect(&path).is_ok() {
            eprintln!("[service] 已有服务在跑（{}），退出", path.display());
            std::process::exit(0);
        }
        let _ = std::fs::remove_file(&path);
        let listener = match UnixListener::bind(&path) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[service] 绑定 {} 失败：{e}", path.display());
                std::process::exit(1);
            }
        };
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        println!("[service] 控制器常驻服务已启动（{}）", path.display());
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            let out = saobing_app::dispatch("autostart_run_sync", json!({}));
            println!("[service] {}", out["msg"].as_str().unwrap_or(""));
        });
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            let _ = saobing_app::dispatch("remote_test_all", json!({}));
        });
        for stream in listener.incoming() {
            match stream {
                Ok(s) => {
                    std::thread::spawn(move || handle(s));
                }
                Err(e) => eprintln!("[service] accept 失败：{e}"),
            }
        }
        unreachable!("listener.incoming() 不会结束")
    }

    fn handle(stream: UnixStream) {
        let mut line = String::new();
        {
            let mut r = BufReader::new(&stream);
            if r.read_line(&mut line).is_err() || line.trim().is_empty() {
                return;
            }
        }
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                respond(
                    &stream,
                    &json!({"ok": false, "msg": format!("请求不是合法 JSON：{e}")}),
                );
                return;
            }
        };
        let name = req["name"].as_str().unwrap_or("");
        if name == "__ping__" {
            respond(&stream, &json!({"ok": true, "msg": "pong"}));
            return;
        }
        let p = req.get("p").cloned().unwrap_or_else(|| json!({}));
        let out = saobing_app::dispatch(name, p);
        respond(&stream, &out);
    }

    fn respond(mut stream: &UnixStream, v: &Value) {
        let body = v.to_string();
        let _ = stream.write_all(body.as_bytes());
        let _ = stream.write_all(b"\n");
        let _ = stream.flush();
    }
}

#[tauri::command]
fn cmd(app: tauri::AppHandle, name: String, p: Option<serde_json::Value>) -> serde_json::Value {
    let p = p.unwrap_or_else(|| serde_json::json!({}));
    if name.starts_with("dialog_") {
        return dialog_cmd(&app, &name, p);
    }
    if name == "clipboard_read" {
        return clipboard_read();
    }
    if name == "clipboard_write" {
        clipboard_write(p["text"].as_str().unwrap_or(""));
        return serde_json::json!({"ok": true});
    }
    if name == "window_theme_set" {
        let eff = p["theme"].as_str().unwrap_or("dark");
        if let Some(w) = app.get_webview_window("main") {
            let t = match eff {
                "light" => Some(tauri::Theme::Light),
                _ => Some(tauri::Theme::Dark),
            };
            let _ = w.set_theme(t);
        }
        apply_window_theme(if eff == "light" { "light" } else { "dark" });
        return serde_json::json!({"ok": true});
    }
    run_dispatch(&name, p)
}

/// 非窗口类命令走线程池：避免启动模型/ComfyUI/ST 等同步阻塞把 GTK 主线程（界面）卡死
#[tauri::command]
async fn cmd_bg(name: String, p: Option<serde_json::Value>) -> serde_json::Value {
    let p = p.unwrap_or_else(|| serde_json::json!({}));
    match tauri::async_runtime::spawn_blocking(move || run_dispatch(&name, p)).await {
        Ok(v) => v,
        Err(e) => serde_json::json!({"ok": false, "msg": format!("后台执行失败：{e}")}),
    }
}

fn tray_icon() -> Image<'static> {
    Image::new_owned(include_bytes!("../icons/tray64.rgba").to_vec(), 64, 64)
}

fn window_icon() -> Image<'static> {
    Image::new_owned(include_bytes!("../icons/win128.rgba").to_vec(), 128, 128)
}

#[cfg(target_os = "linux")]
fn clipboard_read() -> serde_json::Value {
    let cb = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
    let text = cb
        .wait_for_text()
        .map(|s| s.to_string())
        .unwrap_or_default();
    serde_json::json!({"ok": true, "text": text})
}

#[cfg(not(target_os = "linux"))]
fn clipboard_read() -> serde_json::Value {
    serde_json::json!({"ok": false, "msg": "当前系统不支持内置剪贴板"})
}

#[cfg(target_os = "linux")]
fn clipboard_write(text: &str) {
    let cb = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
    cb.set_text(text);
    cb.store();
}

#[cfg(not(target_os = "linux"))]
fn clipboard_write(_text: &str) {}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn stop_all_services() {
    let paths = saobing_core::paths::Paths::detect();
    for s in saobing_core::srv::server_status(&paths) {
        let _ = saobing_core::srv::stop(&paths, s.rec.port);
    }
}

fn tray_status_text() -> String {
    let p = saobing_core::paths::Paths::detect();
    let svcs = saobing_core::srv::server_status(&p);
    let probe = saobing_core::gpu::probe_quick();
    let cf = saobing_core::comfy::state(&p);
    let mut parts = vec!["Ai Controller BY ICE".to_string()];
    parts.push(if svcs.is_empty() {
        "没有模型在跑".into()
    } else {
        format!("{} 个模型在跑", svcs.len())
    });
    if cf.alive {
        if cf.vram_used_mib > 0 {
            parts.push(format!("ComfyUI 在跑，占 {} MiB", cf.vram_used_mib));
        } else {
            parts.push("ComfyUI 在跑".into());
        }
    }
    if let Some(g) = probe.primary() {
        parts.push(format!("显存 {}/{} MiB", g.used_mib, g.total_mib));
    }
    parts.join(" · ")
}

/// 托盘栏紧凑指标：CPU%、内存占用%、内存剩余 GiB、显存占用%、显存剩余 GiB
fn tray_metrics() -> (f64, f64, f64, f64, f64) {
    let cpu = saobing_app::cpu_percent_now();
    let (ru, rt) = saobing_app::ram_used_total_mib();
    let (rp, rrem) = if rt > 0 {
        (
            ru as f64 / rt as f64 * 100.0,
            rt.saturating_sub(ru) as f64 / 1024.0,
        )
    } else {
        (0.0, 0.0)
    };
    let probe = saobing_core::gpu::probe_quick();
    let (vp, vrem) = match probe.primary() {
        Some(g) => (
            if g.total_mib > 0 {
                g.used_mib as f64 / g.total_mib as f64 * 100.0
            } else {
                0.0
            },
            g.free_mib() as f64 / 1024.0,
        ),
        None => (0.0, 0.0),
    };
    (cpu, rp, rrem, vp, vrem)
}

/// 5×7 点阵字模：环内用来标 C / R / G
fn glyph5x7(ch: u8) -> [u8; 7] {
    match ch {
        b'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        b'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        b'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
        _ => [0; 7],
    }
}

/// 画一个 64×64 环形进度图标（和左下角收起后的环形仪表同款），环内写 C / R / G
fn ring_icon(frac: f64, rgb: (u8, u8, u8), letter: u8) -> Image<'static> {
    const N: usize = 64;
    let mut buf = vec![0u8; N * N * 4];
    let c = (N as f64 - 1.0) / 2.0;
    let ro = 28.0f64;
    let ri = 20.5f64;
    let frac = frac.clamp(0.0, 1.0);
    let two_pi = std::f64::consts::PI * 2.0;
    for y in 0..N {
        for x in 0..N {
            let dx = x as f64 - c;
            let dy = y as f64 - c;
            let d = (dx * dx + dy * dy).sqrt();
            if d >= ri - 1.0 && d <= ro + 1.0 {
                let edge = ((d - (ri - 1.0)).min((ro + 1.0) - d)).clamp(0.0, 1.0);
                let mut ang = dx.atan2(-dy);
                if ang < 0.0 {
                    ang += two_pi;
                }
                let in_arc = ang / two_pi <= frac;
                let (r, g, b, a) = if in_arc {
                    (rgb.0, rgb.1, rgb.2, (edge * 255.0) as u8)
                } else {
                    (120, 132, 150, (edge * 80.0) as u8)
                };
                let i = (y * N + x) * 4;
                buf[i] = r;
                buf[i + 1] = g;
                buf[i + 2] = b;
                buf[i + 3] = a;
            }
        }
    }
    // 环内字母（5×7 点阵，3 倍放大 = 15×21，居中）
    let rows = glyph5x7(letter);
    let scale = 3usize;
    let gw = 5 * scale;
    let gh = 7 * scale;
    let ox = (N - gw) / 2;
    let oy = (N - gh) / 2;
    for (ry, bits) in rows.iter().enumerate() {
        for cx in 0..5usize {
            if (bits >> (4 - cx)) & 1 == 1 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = ox + cx * scale + sx;
                        let py = oy + ry * scale + sy;
                        let i = (py * N + px) * 4;
                        buf[i] = rgb.0;
                        buf[i + 1] = rgb.1;
                        buf[i + 2] = rgb.2;
                        buf[i + 3] = 255;
                    }
                }
            }
        }
    }
    Image::new_owned(buf, N as u32, N as u32)
}

fn cpu_core_freqs() -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..=127 {
        let p = format!("/sys/devices/system/cpu/cpu{i}/cpufreq/scaling_cur_freq");
        match std::fs::read_to_string(&p)
            .ok()
            .and_then(|t| t.trim().parse::<f64>().ok())
        {
            Some(khz) => out.push(khz / 1_000_000.0),
            None => break,
        }
    }
    if out.is_empty() {
        if let Ok(t) = std::fs::read_to_string("/proc/cpuinfo") {
            for l in t.lines() {
                if l.starts_with("cpu MHz") {
                    if let Some(v) = l
                        .split(':')
                        .nth(1)
                        .and_then(|x| x.trim().parse::<f64>().ok())
                    {
                        out.push(v / 1000.0);
                    }
                }
            }
        }
    }
    out
}

/// 菜单里最多列出多少个核心行（其余合并成一行平均频率）
const MAX_CORE_ROWS: usize = 16;

fn core_row_text(i: usize, f: f64) -> String {
    format!("线程 {}：{:.2} GHz", i + 1, f)
}

fn core_overflow_text(freqs: &[f64]) -> String {
    let rest = &freqs[MAX_CORE_ROWS..];
    let avg = if rest.is_empty() {
        0.0
    } else {
        rest.iter().sum::<f64>() / rest.len() as f64
    };
    format!("其余 {} 线程平均：{:.2} GHz", rest.len(), avg)
}

fn handle_tray_menu(app: &tauri::AppHandle, id: &str) {
    if id.ends_with("show") {
        show_main(app);
    } else if id.ends_with("stop_all") {
        std::thread::spawn(|| stop_all_services());
    } else if id.ends_with("quit") {
        let a = app.clone();
        std::thread::spawn(move || {
            stop_all_services();
            let _ = a.exit(0);
        });
    }
}

fn ensure_desktop_integration() {
    let home = saobing_core::paths::Paths::detect().home;
    let hicolor = home.join(".local/share/icons/hicolor");
    let sizes: [(u32, &[u8]); 6] = [
        (24, include_bytes!("../icons/24x24.png")),
        (32, include_bytes!("../icons/32x32.png")),
        (48, include_bytes!("../icons/48x48.png")),
        (64, include_bytes!("../icons/64x64.png")),
        (128, include_bytes!("../icons/128x128.png")),
        (256, include_bytes!("../icons/128x128@2x.png")),
    ];
    for (sz, bytes) in sizes {
        let dir = hicolor.join(format!("{sz}x{sz}")).join("apps");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("saobing-model-controller-rs.png"), bytes);
    }
    let index = hicolor.join("index.theme");
    if !index.is_file() {
        if let Ok(sys_idx) = std::fs::read("/usr/share/icons/hicolor/index.theme") {
            let _ = std::fs::write(&index, sys_idx);
        }
    }
    let _ = std::process::Command::new("gtk-update-icon-cache")
        .arg("-f")
        .arg("-t")
        .arg("-q")
        .arg(&hicolor)
        .status();
    let apps = home.join(".local/share/applications");
    let _ = std::fs::create_dir_all(&apps);
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let body = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Ai Controller BY ICE\nComment=本地模型服务 / 小说工坊 / 文笔库 / ComfyUI 控制器\nExec=env GDK_BACKEND=x11 \"{}\"\nIcon=saobing-model-controller-rs\nTerminal=false\nCategories=Utility;Development;\nStartupNotify=true\nStartupWMClass=saobing-app\n",
        exe
    );
    let _ = std::fs::write(apps.join("local.SaobingModelControllerRs.desktop"), &body);
    // 已开启随系统启动时，顺手把自启文件的程序路径刷新成当前可执行文件
    let auto = home.join(".config/autostart/saobing-model-controller-rs.desktop");
    if auto.is_file() {
        let auto_body = format!(
            "[Desktop Entry]\nType=Application\nName=Ai Controller BY ICE\nComment=本地模型 / 小说工坊 / 文笔库 控制器\nExec=env GDK_BACKEND=x11 \"{}\"\nIcon=saobing-model-controller-rs\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            exe
        );
        let _ = std::fs::write(&auto, auto_body);
    }
}

fn close_to_tray_enabled() -> bool {
    let p = saobing_core::paths::Paths::detect()
        .config_dir
        .join("settings.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("close_to_tray").and_then(|x| x.as_bool()))
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn theme_dir_exists(name: &str) -> bool {
    let home = saobing_core::paths::Paths::detect().home;
    [
        format!("/usr/share/themes/{name}/gtk-3.0"),
        format!("{}/.themes/{name}/gtk-3.0", home.display()),
        format!("{}/.local/share/themes/{name}/gtk-3.0", home.display()),
    ]
    .iter()
    .any(|p| std::path::Path::new(p).is_dir())
}

/// 把浅色/深色主题同步到原生 GTK 窗口（标题栏颜色跟着变），而不是只改 prefer-dark
#[cfg(target_os = "linux")]
fn apply_window_theme(eff: &str) {
    use gtk::prelude::*;
    use std::sync::OnceLock;
    static NAMES: OnceLock<(String, String)> = OnceLock::new();
    let (light, dark) = NAMES
        .get_or_init(|| {
            let cur = gtk::Settings::default()
                .and_then(|s| s.gtk_theme_name())
                .map(|g| g.to_string())
                .unwrap_or_else(|| "Adwaita".to_string());
            let (mut light, mut dark) = if cur.ends_with("-dark") {
                (cur.trim_end_matches("-dark").to_string(), cur.clone())
            } else {
                (cur.clone(), format!("{cur}-dark"))
            };
            if !theme_dir_exists(&dark) {
                dark = if theme_dir_exists("Adwaita-dark") {
                    "Adwaita-dark".into()
                } else {
                    light.clone()
                };
            }
            if !theme_dir_exists(&light) {
                light = if theme_dir_exists("Adwaita") {
                    "Adwaita".into()
                } else {
                    dark.clone()
                };
            }
            (light, dark)
        })
        .clone();
    if let Some(st) = gtk::Settings::default() {
        let is_dark = eff == "dark";
        st.set_gtk_application_prefer_dark_theme(is_dark);
        st.set_gtk_theme_name(Some(if is_dark {
            dark.as_str()
        } else {
            light.as_str()
        }));
    }
}

#[cfg(not(target_os = "linux"))]
fn apply_window_theme(_eff: &str) {}

fn main() {
    // 软件本体的常驻服务形态：systemd 用户单元开机拉起，不建窗口、不等桌面登录；
    // 模型由它按「随软件启动」设置拉起并归它管，桌面界面起来后通过 socket 接上这个服务进程
    if std::env::args().any(|a| a == "--service") {
        #[cfg(unix)]
        ipc::serve();
        #[cfg(not(unix))]
        {
            eprintln!("--service 只支持 unix");
            std::process::exit(1);
        }
    }
    // 走 XWayland：IceTranslator 等 X11 全局热键（F1 截图）在原生 Wayland 窗口聚焦时抓不到键；
    // 旧 Python Tk 版本来就在 X11 上，保持一致。标题栏另用 GTK HeaderBar 自绘，主题切换仍生效。
    #[cfg(target_os = "linux")]
    unsafe {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    ensure_desktop_integration();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && close_to_tray_enabled() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            // QCK-311 幂等闸：二次 activate 重跑 setup 时直接 no-op，杜绝重复建窗/托盘/线程。
            if SETUP_RAN.swap(true, Ordering::SeqCst) {
                return Ok(());
            }
            // QCK-311：conf 已去静态窗（windows=[]），仅当 main 窗不存在时动态创建，
            // 参数逐项对齐旧 conf 静态窗（label main / index.html / 1280×880 / min 1100×700 / resizable）。
            if app.get_webview_window("main").is_none() {
                tauri::WebviewWindowBuilder::new(
                    app,
                    "main",
                    tauri::WebviewUrl::App("index.html".into()),
                )
                .title("Ai Controller BY ICE")
                .inner_size(1280.0, 880.0)
                .min_inner_size(1100.0, 700.0)
                .resizable(true)
                .build()?;
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_icon(window_icon());
                #[cfg(target_os = "linux")]
                {
                    use gtk::prelude::*;
                    if let Ok(gw) = w.gtk_window() {
                        gw.set_icon_name(Some("saobing-model-controller-rs"));
                        // X11 下默认是窗口管理器标题栏（不跟本进程 GTK 主题）；挂 GTK 自绘标题栏，
                        // 亮/暗主题切换才能连标题栏一起变色
                        let hb = gtk::HeaderBar::new();
                        hb.set_title(Some("Ai Controller BY ICE"));
                        hb.set_show_close_button(true);
                        gw.set_titlebar(Some(&hb));
                    }
                    gtk::Window::set_default_icon_name("saobing-model-controller-rs");
                }
                let sp = saobing_core::paths::Paths::detect()
                    .config_dir
                    .join("settings.json");
                if let Ok(t) = std::fs::read_to_string(sp) {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
                        match v.get("theme").and_then(|x| x.as_str()) {
                            Some("light") => {
                                let _ = w.set_theme(Some(tauri::Theme::Light));
                                apply_window_theme("light");
                            }
                            Some("dark") => {
                                let _ = w.set_theme(Some(tauri::Theme::Dark));
                                apply_window_theme("dark");
                            }
                            _ => {}
                        }
                    }
                }
                let _ = w.show();
                let _ = w.unminimize();
            }
            // 启动后少量延时再拉一次：X11 下 WM 可能把服务拉起的窗口按 Iconic/Hidden 落地
            {
                let h = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    let h2 = h.clone();
                    let _ = h.run_on_main_thread(move || show_main(&h2));
                });
            }
            let (cpu0, rp0, rrem0, vp0, vrem0) = tray_metrics();
            let (ru0, rt0) = saobing_app::ram_used_total_mib();
            let freqs0 = cpu_core_freqs();
            let probe0 = saobing_core::gpu::probe_quick();
            let gpu0_name = probe0
                .primary()
                .map(|g| g.name.clone())
                .unwrap_or_else(|| "显卡".into());
            let gpu0_used_g = probe0
                .primary()
                .map(|g| g.used_mib as f64 / 1024.0)
                .unwrap_or(0.0);
            let gpu0_total_g = probe0
                .primary()
                .map(|g| g.total_mib as f64 / 1024.0)
                .unwrap_or(0.0);

            // 三个环形监控的菜单只放只读信息项（全部 disabled），不放任何可点击动作
            // 显示顺序按 GNOME 规则（后注册排左）：先 G、R、C，最后主图标 → [logo] C R G
            let gpu_l1 = MenuItem::with_id(
                app,
                "vram:l1",
                format!("显存占用 {:.0}% · 剩余 {:.1} GiB", vp0, vrem0),
                false,
                None::<&str>,
            )?;
            let gpu_l2 = MenuItem::with_id(
                app,
                "vram:l2",
                format!(
                    "已用 {:.1} / 共 {:.1} GiB · {}",
                    gpu0_used_g, gpu0_total_g, gpu0_name
                ),
                false,
                None::<&str>,
            )?;
            let vmenu = Menu::with_items(app, &[&gpu_l1, &gpu_l2])?;
            let tv = TrayIconBuilder::with_id("vram")
                .icon(ring_icon(vp0 / 100.0, (34, 211, 238), b'G'))
                .tooltip(format!("显存占用 {:.0}% · 剩余 {:.1} GiB", vp0, vrem0))
                .menu(&vmenu)
                .show_menu_on_left_click(true)
                .build(app)?;
            let _ = tv.set_title(Some(&format!("{:.0}%", vp0)));

            let ram_l1 = MenuItem::with_id(
                app,
                "ram:l1",
                format!("内存占用 {:.0}% · 剩余 {:.1} GiB", rp0, rrem0),
                false,
                None::<&str>,
            )?;
            let ram_l2 = MenuItem::with_id(
                app,
                "ram:l2",
                format!(
                    "已用 {:.1} / 共 {:.1} GiB",
                    ru0 as f64 / 1024.0,
                    rt0 as f64 / 1024.0
                ),
                false,
                None::<&str>,
            )?;
            let rmenu = Menu::with_items(app, &[&ram_l1, &ram_l2])?;
            let tr = TrayIconBuilder::with_id("ram")
                .icon(ring_icon(rp0 / 100.0, (167, 139, 250), b'R'))
                .tooltip(format!("内存占用 {:.0}% · 剩余 {:.1} GiB", rp0, rrem0))
                .menu(&rmenu)
                .show_menu_on_left_click(true)
                .build(app)?;
            let _ = tr.set_title(Some(&format!("{:.0}%", rp0)));

            let (pc0, th0, _cpu_model0) = saobing_app::cpu_topology();
            let cpu_head = MenuItem::with_id(
                app,
                "cpu:head",
                format!("CPU 使用率 {:.0}% · {} 核 {} 线程", cpu0, pc0, th0),
                false,
                None::<&str>,
            )?;
            let mut cpu_core_items = Vec::new();
            let show_n = freqs0.len().min(MAX_CORE_ROWS);
            for (i, f) in freqs0.iter().take(show_n).enumerate() {
                cpu_core_items.push(MenuItem::with_id(
                    app,
                    format!("cpu:c{i}"),
                    core_row_text(i, *f),
                    false,
                    None::<&str>,
                )?);
            }
            let cpu_overflow = if freqs0.len() > MAX_CORE_ROWS {
                Some(MenuItem::with_id(
                    app,
                    "cpu:over",
                    core_overflow_text(&freqs0),
                    false,
                    None::<&str>,
                )?)
            } else {
                None
            };
            let mut cm_items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = Vec::new();
            cm_items.push(&cpu_head);
            for it in &cpu_core_items {
                cm_items.push(it);
            }
            if let Some(ov) = &cpu_overflow {
                cm_items.push(ov);
            }
            let cmenu = Menu::with_items(app, &cm_items)?;
            let tc = TrayIconBuilder::with_id("cpu")
                .icon(ring_icon(cpu0 / 100.0, (52, 211, 153), b'C'))
                .tooltip(format!("CPU 使用率 {:.0}% · {} 核 {} 线程", cpu0, pc0, th0))
                .menu(&cmenu)
                .show_menu_on_left_click(true)
                .build(app)?;
            let _ = tc.set_title(Some(&format!("{:.0}%", cpu0)));

            // 应用自己的标志托盘项（最后注册 → 显示在最左边），只有它挂软件菜单
            let status = MenuItem::with_id(
                app,
                "main:status",
                "Ai Controller BY ICE",
                false,
                None::<&str>,
            )?;
            let show = MenuItem::with_id(app, "main:show", "显示主窗口", true, None::<&str>)?;
            let stop_all = MenuItem::with_id(app, "main:stop_all", "全部停止", true, None::<&str>)?;
            let quit = MenuItem::with_id(
                app,
                "main:quit",
                "退出（先停掉所有模型）",
                true,
                None::<&str>,
            )?;
            let menu = Menu::with_items(app, &[&status, &show, &stop_all, &quit])?;
            let tray = TrayIconBuilder::with_id("main")
                .icon(tray_icon())
                .tooltip("Ai Controller BY ICE")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| handle_tray_menu(app, event.id().as_ref()))
                .build(app)?;
            let _ = tray.set_title(None::<&str>);

            // 随软件启动的模型由常驻服务进程负责；服务没跑（手动单开界面）时界面自己兜底拉起
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_secs(2));
                #[cfg(unix)]
                {
                    if ipc::alive() {
                        return;
                    }
                }
                let _ = saobing_app::dispatch("autostart_run", serde_json::json!({}));
            });

            // 状态线程：每 2 秒更新环形图标、数值标签和各只读信息菜单
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut last = String::new();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    let text = tray_status_text();
                    if text != last {
                        last = text.clone();
                        let _ = status.set_text(&text);
                    }
                    let (cpu, rp, rrem, vp, vrem) = tray_metrics();
                    let (ru, rt) = saobing_app::ram_used_total_mib();
                    let freqs = cpu_core_freqs();
                    let probe = saobing_core::gpu::probe_quick();
                    let g = probe.primary();
                    let gname = g.map(|x| x.name.clone()).unwrap_or_else(|| "显卡".into());
                    let gused = g.map(|x| x.used_mib as f64 / 1024.0).unwrap_or(0.0);
                    let gtotal = g.map(|x| x.total_mib as f64 / 1024.0).unwrap_or(0.0);

                    let (pcores, pthreads, _) = saobing_app::cpu_topology();
                    let _ = cpu_head.set_text(&format!(
                        "CPU 使用率 {:.0}% · {} 核 {} 线程",
                        cpu, pcores, pthreads
                    ));
                    for (i, it) in cpu_core_items.iter().enumerate() {
                        let f = freqs.get(i).copied().unwrap_or(0.0);
                        let _ = it.set_text(&core_row_text(i, f));
                    }
                    if let Some(ov) = &cpu_overflow {
                        let _ = ov.set_text(&core_overflow_text(&freqs));
                    }
                    let _ = ram_l1.set_text(&format!("内存占用 {:.0}% · 剩余 {:.1} GiB", rp, rrem));
                    let _ = ram_l2.set_text(&format!(
                        "已用 {:.1} / 共 {:.1} GiB",
                        ru as f64 / 1024.0,
                        rt as f64 / 1024.0
                    ));
                    let _ = gpu_l1.set_text(&format!("显存占用 {:.0}% · 剩余 {:.1} GiB", vp, vrem));
                    let _ = gpu_l2.set_text(&format!(
                        "已用 {:.1} / 共 {:.1} GiB · {}",
                        gused, gtotal, gname
                    ));

                    if let Some(t) = handle.tray_by_id("cpu") {
                        let _ = t.set_icon(Some(ring_icon(cpu / 100.0, (52, 211, 153), b'C')));
                        let _ = t.set_title(Some(&format!("{:.0}%", cpu)));
                    }
                    if let Some(t) = handle.tray_by_id("ram") {
                        let _ = t.set_icon(Some(ring_icon(rp / 100.0, (167, 139, 250), b'R')));
                        let _ = t.set_title(Some(&format!("{:.0}%", rp)));
                    }
                    if let Some(t) = handle.tray_by_id("vram") {
                        let _ = t.set_icon(Some(ring_icon(vp / 100.0, (34, 211, 238), b'G')));
                        let _ = t.set_title(Some(&format!("{:.0}%", vp)));
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![cmd, cmd_bg])
        .run(tauri::generate_context!())
        .expect("启动 Ai Controller BY ICE 失败");
}

// QCK-311 源码守卫：防后续编辑拆除幂等闸/建窗守卫或给 conf 回填静态窗。
#[cfg(test)]
mod qck311_tests {
    /// 取 setup 实现所在源码（剔除本测试模块自身，避免断言字符串自证）。
    fn setup_source() -> String {
        include_str!("main.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap()
            .to_string()
    }

    fn tight(s: &str) -> String {
        s.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn qck311_conf_has_no_static_windows() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json 解析");
        let windows = &conf["app"]["windows"];
        assert!(
            windows.is_array() && windows.as_array().unwrap().is_empty(),
            "REQ-001：app.windows 必须为空数组（去静态 main 窗）"
        );
        // 其余口径不动：enableGTKAppId 与 identifier 原样保留
        assert_eq!(conf["app"]["enableGTKAppId"], serde_json::json!(true));
        assert_eq!(conf["identifier"], "local.SaobingModelControllerRs");
    }

    #[test]
    fn qck311_setup_idempotency_gate_present() {
        let src = setup_source();
        let compact = tight(&src);
        assert!(
            compact.contains("staticSETUP_RAN:AtomicBool=AtomicBool::new(false)"),
            "REQ-002：SETUP_RAN 幂等闸 static 声明缺失"
        );
        let setup_at = compact
            .find(".setup(|app|{")
            .expect("REQ-002：setup 闭包缺失");
        let gate_at = compact
            .find("SETUP_RAN.swap(true,Ordering::SeqCst)")
            .expect("REQ-002：SETUP_RAN.swap 幂等闸缺失");
        assert!(
            compact[gate_at..].contains("returnOk(())"),
            "REQ-002：幂等闸二次 activate 早返缺失"
        );
        let exists_at = compact
            .find("get_webview_window(\"main\").is_none()")
            .expect("REQ-002：动态建窗 exists 守卫缺失");
        assert!(
            setup_at < gate_at && gate_at < exists_at,
            "REQ-002：幂等闸必须位于 setup 顶部、建窗守卫之前"
        );
    }

    #[test]
    fn qck311_dynamic_window_params_match_old_conf() {
        let compact = tight(&setup_source());
        for needle in [
            "WebviewWindowBuilder::new(app,\"main\",tauri::WebviewUrl::App(\"index.html\".into()",
            ".title(\"AiControllerBYICE\")",
            ".inner_size(1280.0,880.0)",
            ".min_inner_size(1100.0,700.0)",
            ".resizable(true)",
        ] {
            assert!(
                compact.contains(needle),
                "REQ-002/003：动态建窗参数与旧 conf 不一致，缺失 {needle}"
            );
        }
    }
}
