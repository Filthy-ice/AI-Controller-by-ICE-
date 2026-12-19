//! logs_ui
use super::*;

pub(super) fn log_source_list(p: &Paths) -> Vec<(String, String, PathBuf)> {
    vec![
        ("app".into(), "软件日志".into(), p.logs().join("app.log")),
        (
            "novel".into(),
            "小说工坊活动".into(),
            p.logs().join("act-novel.log"),
        ),
        (
            "style".into(),
            "文笔库活动".into(),
            p.logs().join("act-style.log"),
        ),
        ("st".into(), "SillyTavern".into(), st::log_path(p)),
        ("opencode".into(), "opencode".into(), opencode::web_log(p)),
        ("comfy".into(), "ComfyUI".into(), p.home.join("comfy.log")),
    ]
}

pub(super) fn logs_sources() -> Value {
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

pub(super) fn logs_view(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["key"].as_str().unwrap_or("app");
    let max_bytes = p["max_bytes"].as_u64().unwrap_or(16000) as usize;
    let mut path: Option<PathBuf> = log_source_list(&paths)
        .into_iter()
        .find(|(k, _, _)| k == key)
        .map(|(_, _, p)| p);
    if path.is_none() {
        if let Some(port_s) = key.strip_prefix("srv:") {
            let st = store::load_state(&paths.state()).0;
            if let Some(r) = st.servers.values().find(|r| r.port.to_string() == port_s) {
                path = Some(PathBuf::from(&r.log));
            }
        }
    }
    let Some(path) = path else {
        return fail("未知日志来源");
    };
    match logs::tail(&path, max_bytes) {
        Ok(t) => json!({"ok": true, "text": t, "path": path.display().to_string()}),
        Err(e) => json!({"ok": false, "msg": e, "text": "", "path": path.display().to_string()}),
    }
}

// ---------------------------------------------------------------- 第 8 页：安装向导
