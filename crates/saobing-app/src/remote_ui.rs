//! 远程模型 UI 侧命令（状态表、连通性测试、增删改查询）。
use super::*;

pub(super) type ReachEntry = (Option<bool>, String);
static REMOTE_REACH: OnceLock<Mutex<HashMap<u16, ReachEntry>>> = OnceLock::new();
static REMOTE_TESTING_ALL: AtomicBool = AtomicBool::new(false);

pub(super) fn reach_state() -> &'static Mutex<HashMap<u16, ReachEntry>> {
    REMOTE_REACH.get_or_init(|| Mutex::new(HashMap::new()))
}

fn set_reach(port: u16, ok: Option<bool>, msg: &str) {
    if let Ok(mut g) = reach_state().lock() {
        g.insert(port, (ok, msg.to_string()));
    }
}

fn update_reach_by_key(paths: &Paths, key: &str, ok: bool, msg: &str) {
    let port = key.parse::<u16>().ok();
    if let Some(m) = remote::list(paths)
        .into_iter()
        .find(|m| m.id == key || Some(m.port) == port)
    {
        set_reach(m.port, Some(ok), msg);
    }
}

pub(super) fn remote_test_all() -> Value {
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

pub(super) fn remote_add(p: &Value) -> Value {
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
    match remote::add(
        &paths,
        provider,
        model,
        base_url,
        api_key,
        label,
        ctx,
        think,
        think_level,
        max_out,
    ) {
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
        if let Some(c) = catalog
            .iter()
            .find(|x| x["id"].as_str() == Some(id.as_str()))
        {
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

pub(super) fn remote_fetch_models(p: &Value) -> Value {
    let provider = p["provider"].as_str().unwrap_or("");
    let base_url = p["base_url"].as_str().unwrap_or("");
    let api_key = p["api_key"].as_str().unwrap_or("");
    if provider.trim() == "custom" {
        return match remote::fetch_models(provider, base_url, api_key) {
            Ok(models) => {
                json!({"ok": true, "msg": format!("已获取 {} 个可用模型", models.len()), "models": models})
            }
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

pub(super) fn remote_key_get(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| p["port"].as_u64().map(|x| x.to_string()))
        .unwrap_or_default();
    match remote::key_get(&paths, &key) {
        Ok(k) => json!({"ok": true, "key": k, "masked": remote::mask_key(&k)}),
        Err(e) => fail(e),
    }
}

pub(super) fn remote_key_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| p["port"].as_u64().map(|x| x.to_string()))
        .unwrap_or_default();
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

pub(super) fn remote_ctx_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| p["port"].as_u64().map(|x| x.to_string()))
        .unwrap_or_default();
    let ctx = p["ctx"].as_u64().unwrap_or(0);
    match remote::ctx_set(&paths, &key, ctx) {
        Ok(v) => json!({"ok": true, "ctx": v, "msg": format!("上下文长度已更新为 {}", v)}),
        Err(e) => fail(e),
    }
}

pub(super) fn remote_max_out_set(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| p["port"].as_u64().map(|x| x.to_string()))
        .unwrap_or_default();
    let max_out = p["max_out"].as_u64().unwrap_or(0);
    match remote::max_out_set(&paths, &key, max_out) {
        Ok(v) => json!({"ok": true, "max_out": v, "msg": format!("最大输出长度已更新为 {}", v)}),
        Err(e) => fail(e),
    }
}

pub(super) fn remote_test_draft(p: &Value) -> Value {
    let provider = p["provider"].as_str().unwrap_or("");
    let model = p["model"].as_str().unwrap_or("");
    let base_url = p["base_url"].as_str().unwrap_or("");
    let api_key = p["api_key"].as_str().unwrap_or("");
    match remote::test_draft(provider, model, base_url, api_key) {
        Ok(m) => json!({"ok": true, "test_ok": true, "msg": m}),
        Err(e) => json!({"ok": false, "test_ok": false, "msg": e}),
    }
}

pub(super) fn remote_remove(p: &Value) -> Value {
    let paths = Paths::detect();
    let key = p["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| p["port"].as_u64().map(|x| x.to_string()))
        .unwrap_or_default();
    match remote::remove(&paths, &key) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}
