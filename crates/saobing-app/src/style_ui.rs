//! style_ui
use super::*;

pub(super) fn style_index_mtime(root: &Path) -> u64 {
    std::fs::metadata(root.join("index.json"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() * 1000 + d.subsec_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn style_tags_vec_cached(root: &Path, mtime: u64) -> (Vec<(String, u64)>, usize) {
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

pub(super) fn style_view() -> Value {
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

pub(super) fn style_list(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let tag = p["tag"].as_str().filter(|s| !s.is_empty());
    let rows = style::list(&root, tag);
    json!({"ok": true, "rows": rows})
}

pub(super) fn style_get(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let eid = p["eid"].as_str().unwrap_or("");
    match style::get(&root, eid) {
        Some((row, text)) => json!({"ok": true, "row": row, "text": text}),
        None => fail(format!("没有 {eid} 这个条目")),
    }
}

pub(super) fn parse_kinds(v: &Value) -> Option<Vec<String>> {
    let out: Vec<String> = match v {
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Value::String(s) => s
            .split([',', '，', '、', ';', '；', '/', '|', '\n'])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if out.is_empty() { None } else { Some(out) }
}

pub(super) fn style_search(p: &Value) -> Value {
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

pub(super) fn style_paste(p: &Value) -> Value {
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
            (
                style::split_tags(&[fb.to_string()]),
                p["why"].as_str().unwrap_or("").to_string(),
            )
        }
    };
    let opts = style::AddOpts {
        why: if p["why"].as_str().unwrap_or("").is_empty() {
            why
        } else {
            p["why"].as_str().unwrap_or("").to_string()
        },
        source: p["source"].as_str().unwrap_or("手工粘贴").to_string(),
        who: vec![],
        book: p["book"].as_str().unwrap_or("").to_string(),
        pos: None,
        judge: None,
        eid: None,
        vec: true,
    };
    match style::add_ex(&root, &text, &tags, &opts) {
        Ok(eid) => {
            json!({"ok": true, "msg": format!("已存为 {eid}（标签：{}）", tags.join("、")), "eid": eid, "tags": tags})
        }
        Err(e) => fail(e),
    }
}

pub(super) fn style_delete(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let eid = p["eid"].as_str().unwrap_or("");
    if p["hard"].as_bool().unwrap_or(false) {
        from_res(style::delete_hard(&root, eid))
    } else {
        from_res(style::delete(&root, eid))
    }
}

pub(super) fn style_job(p: &Value) -> Value {
    let kind = p["kind"].as_str().unwrap_or("").to_string();
    let a = p.get("args").cloned().unwrap_or_else(|| json!({}));
    if let Err(e) = job_begin(
        &format!("style:{kind}"),
        &a["path"].as_str().unwrap_or("").to_string(),
    ) {
        return fail(e);
    }
    let paths = Paths::detect();
    let kind2 = kind.clone();
    std::thread::spawn(move || {
        let run =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
                let root = style_root_of(&paths);
                let pref_port = a["port"].as_u64().map(|x| x as u16);
                let svc = pick_text_server(&paths, pref_port);
                let (port, model, ctx) = svc.unwrap_or((
                    a["port"].as_u64().unwrap_or(0) as u16,
                    "local".to_string(),
                    16384,
                ));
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
                            let rep = style::harvest(
                                &root, &path, &opts, port, &model, ctx, &mut prog, &stop,
                            );
                            let okb = rep.outcome != style::HarvestOutcome::Failed;
                            (okb, rep.message)
                        }
                    }
                    "harvest_batch" => {
                        if port == 0 {
                            (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                        } else {
                            let paths_in: Vec<String> = a["paths"]
                                .as_array()
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|x| x.as_str())
                                        .map(|s| s.trim().to_string())
                                        .filter(|s| !s.is_empty())
                                        .collect()
                                })
                                .unwrap_or_default();
                            let aspect = a["aspect"].as_str().unwrap_or("").to_string();
                            let chunk = a["chunk"].as_u64().unwrap_or(0);
                            let maxn = a["max"].as_u64().unwrap_or(60);
                            let fresh = a["fresh"].as_bool().unwrap_or(false);
                            if paths_in.is_empty() && fresh {
                                (false, "没填 txt 路径".into())
                            } else {
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let mut queue = if fresh {
                                    Vec::new()
                                } else {
                                    style::queue_load(&root)
                                };
                                for p in &paths_in {
                                    if !queue.iter().any(|it| {
                                        it.path == *p
                                            && matches!(
                                                it.status.as_str(),
                                                "pending" | "running" | "cancelled"
                                            )
                                    }) {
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
                                let pend: Vec<usize> = queue
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, it)| {
                                        matches!(
                                            it.status.as_str(),
                                            "pending" | "running" | "cancelled"
                                        )
                                    })
                                    .map(|(i, _)| i)
                                    .collect();
                                let mut msgs: Vec<String> = Vec::new();
                                let mut all_ok = true;
                                for (k, &idx) in pend.iter().enumerate() {
                                    if stop() {
                                        break;
                                    }
                                    let (path_s, asp, ch, mx) = {
                                        let it = &queue[idx];
                                        (
                                            it.path.clone(),
                                            if it.aspect.trim().is_empty() {
                                                aspect.clone()
                                            } else {
                                                it.aspect.clone()
                                            },
                                            it.chunk_chars,
                                            if it.max_entries > 0 {
                                                it.max_entries
                                            } else {
                                                maxn
                                            },
                                        )
                                    };
                                    queue[idx].status = "running".into();
                                    let _ = style::queue_save(&root, &queue);
                                    prog(
                                        &format!(
                                            "[{}/{}] 提取 {}",
                                            k + 1,
                                            pend.len(),
                                            Path::new(&path_s)
                                                .file_name()
                                                .map(|x| x.to_string_lossy().into_owned())
                                                .unwrap_or_default()
                                        ),
                                        k as f64 / pend.len().max(1) as f64,
                                    );
                                    let opts = style::HarvestOpts {
                                        aspect: &asp,
                                        chunk_chars: ch as usize,
                                        max_entries: mx as usize,
                                        resume: true,
                                        vec: true,
                                    };
                                    let rep = style::harvest(
                                        &root,
                                        Path::new(&path_s),
                                        &opts,
                                        port,
                                        &model,
                                        ctx,
                                        &mut prog,
                                        &stop,
                                    );
                                    let okb = rep.outcome != style::HarvestOutcome::Failed;
                                    queue[idx].status =
                                        if okb { "done".into() } else { "failed".into() };
                                    queue[idx].msg = rep.message.clone();
                                    let _ = style::queue_save(&root, &queue);
                                    if !okb {
                                        all_ok = false;
                                    }
                                    msgs.push(format!(
                                        "[{}/{}] {}：{}",
                                        k + 1,
                                        pend.len(),
                                        Path::new(&path_s)
                                            .file_name()
                                            .map(|x| x.to_string_lossy().into_owned())
                                            .unwrap_or_default(),
                                        rep.message
                                    ));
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
                        let (chg, msg) = style::review_who(
                            &root,
                            if port == 0 { None } else { Some(port) },
                            &model,
                            book,
                            limit,
                            dry,
                            &mut prog,
                            &stop,
                        );
                        let okr = !msg.contains("写盘失败");
                        (okr, format!("[改动 {chg}] {msg}"))
                    }
                    "backfill_who" => {
                        let (chg, msg) = style::backfill_who(
                            &root,
                            a["limit"].as_u64().unwrap_or(0) as usize,
                            a["dry"].as_bool().unwrap_or(false),
                            a["book"].as_str().filter(|s| !s.is_empty()),
                            &mut prog,
                        );
                        let okr = !msg.contains("写盘失败");
                        (okr, format!("[改动 {chg}] {msg}"))
                    }
                    "backfill_fit" => {
                        let p2 = if port == 0 { None } else { Some(port) };
                        let (o, msg) = style::backfill_fit(
                            &root,
                            p2,
                            &model,
                            a["limit"].as_u64().unwrap_or(0) as usize,
                            a["dry"].as_bool().unwrap_or(false),
                            &mut prog,
                            &stop,
                        );
                        (o, msg)
                    }
                    "backfill_calls" => {
                        let fn_path = PathBuf::from(a["fn"].as_str().unwrap_or(""));
                        let (o, msg) = style::backfill_calls(
                            &root,
                            &fn_path,
                            a["book"].as_str().filter(|s| !s.is_empty()),
                            if port == 0 { None } else { Some(port) },
                            &model,
                            a["dry"].as_bool().unwrap_or(false),
                            a["limit"].as_u64().unwrap_or(80) as usize,
                            &mut prog,
                            &stop,
                        );
                        (o, msg)
                    }
                    "resume_queue" => {
                        if port == 0 {
                            (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                        } else {
                            let mut queue = style::queue_load(&root);
                            let pend: Vec<usize> = queue
                                .iter()
                                .enumerate()
                                .filter(|(_, it)| {
                                    matches!(
                                        it.status.as_str(),
                                        "pending" | "running" | "cancelled"
                                    )
                                })
                                .map(|(i, _)| i)
                                .collect();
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
                                        (
                                            it.path.clone(),
                                            it.aspect.clone(),
                                            it.chunk_chars as usize,
                                            if it.max_entries > 0 {
                                                it.max_entries as usize
                                            } else {
                                                60
                                            },
                                        )
                                    };
                                    queue[idx].status = "running".into();
                                    let _ = style::queue_save(&root, &queue);
                                    let opts = style::HarvestOpts {
                                        aspect: &aspect,
                                        chunk_chars: chunk,
                                        max_entries: maxn,
                                        resume: true,
                                        vec: true,
                                    };
                                    let rep = style::harvest(
                                        &root,
                                        Path::new(&path_s),
                                        &opts,
                                        port,
                                        &model,
                                        ctx,
                                        &mut prog,
                                        &stop,
                                    );
                                    let okb = rep.outcome != style::HarvestOutcome::Failed;
                                    if okb {
                                        queue[idx].status = "done".into();
                                    } else {
                                        queue[idx].status = "failed".into();
                                        all_ok = false;
                                    }
                                    queue[idx].msg = rep.message.clone();
                                    let _ = style::queue_save(&root, &queue);
                                    msgs.push(format!(
                                        "[{}/{}] {}：{}",
                                        k + 1,
                                        pend.len(),
                                        Path::new(&path_s)
                                            .file_name()
                                            .map(|x| x.to_string_lossy().into_owned())
                                            .unwrap_or_default(),
                                        rep.message
                                    ));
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
                            let opts = cast::CastScanOpts {
                                chunk_chars: 0,
                                resume: a["resume"].as_bool().unwrap_or(true),
                                merge: true,
                                genre: a["genre"].as_str().unwrap_or(""),
                                known: None,
                            };
                            let (o, msg, _c) = cast::cast_scan(
                                &root, &path, port, &model, ctx, &opts, &mut prog, &stop,
                            );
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

// ---------------------------------------------------------------- CHG-009 T-003：技法卡 RPC

/// 读本库已有的技法卡集合（一书一套）；传 key 时只回那一本。坏档/缺目录一律当空集（REQ-004）。
pub(super) fn style_tech_list(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let only = p["key"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let mut sets: Vec<Value> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(style::tech_dir(&root)) {
        let mut keys: Vec<String> = rd
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                n.strip_suffix(".json").map(|s| s.to_string())
            })
            .collect();
        keys.sort();
        for key in keys {
            if let Some(o) = &only {
                if o != &key {
                    continue;
                }
            }
            if let Some(set) = style::load_tech(&root, &key) {
                sets.push(serde_json::to_value(&set).unwrap_or_else(|_| json!({})));
            }
        }
    }
    json!({"ok": true, "sets": sets})
}

/// 删一张技法卡（按卡 id），改完 save_tech 落盘；条目/向量/index 一律不动（REQ-004）。
pub(super) fn style_tech_del(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let key = p["key"].as_str().unwrap_or("");
    let id = p["id"].as_str().unwrap_or("");
    let mut set = match style::load_tech(&root, key) {
        Some(s) => s,
        None => return fail("没有找到这本书的技法卡集"),
    };
    let before = set.cards.len();
    set.cards.retain(|c| c.id != id);
    if set.cards.len() == before {
        return fail("这张卡不在当前卡集里（可能已经删过了）");
    }
    match style::save_tech(&root, &set) {
        Ok(()) => ok(format!("已删 1 张技法卡，剩 {} 张", set.cards.len())),
        Err(e) => fail(e),
    }
}

/// 手动重提整书技法：先把旧卡集留底进回收站，再后台跑 tech_pass 重建。
/// 失败口径（design.md REQ-005）：不落半套脏数据；旧卡集尽量从留底原样放回，放回失败则指路回收站。
pub(super) fn style_tech_rescan(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let key = p["key"].as_str().unwrap_or("");
    let set = match style::load_tech(&root, key) {
        Some(s) => s,
        None => {
            return fail(
                "这本书还没有技法卡集：技法在整本提取读完时自动归纳，先去「细节文笔」把整本书提完。",
            );
        }
    };
    let book_path = PathBuf::from(&set.book);
    let key2 = set.key.clone();
    let title = if set.title.is_empty() {
        key2.clone()
    } else {
        set.title.clone()
    };
    let pref_port = p["port"].as_u64().map(|x| x as u16);
    if let Err(e) = job_begin("style:tech_rescan", &title) {
        return fail(e);
    }
    std::thread::spawn(move || {
        let run =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> (bool, String) {
                let root = style_root_of(&paths);
                let (port, model, ctx) = match pick_text_server(&paths, pref_port) {
                    Some((0, _, _)) | None => {
                        return (false, "没有可用的文本模型服务：先在模型服务页起一个".into());
                    }
                    Some(x) => x,
                };
                set_env(&paths, port, &model, ctx);
                job_progress("旧技法卡留底…", 0.05);
                let trash = match style::trash_tech(&root, &key2) {
                    Ok(t) => t,
                    Err(e) => return (false, e),
                };
                let note = match &trash {
                    Some(d) => format!("旧卡集已留底：{}", d.display()),
                    None => "此前没有技法卡，直接新建".to_string(),
                };
                job_progress("整书技法归纳中…", 0.35);
                match style::tech_pass(&root, &book_path, port, &model) {
                    Ok((new_set, warns)) => {
                        let mut msg =
                            format!("归纳出 {} 张技法卡。{}。", new_set.cards.len(), note);
                        for w in warns {
                            msg.push_str(&format!("\n警告：{w}"));
                        }
                        (true, msg)
                    }
                    Err(e) => {
                        let mut msg = format!("重扫失败：{e}。{note}");
                        if let Some(dir) = &trash {
                            let bak = dir.join(format!("{key2}.json"));
                            match std::fs::copy(&bak, style::tech_path(&root, &key2)) {
                                Ok(_) => msg.push_str("；旧卡集已从留底原样放回，可继续浏览。"),
                                Err(er) => msg.push_str(&format!(
                                    "；旧卡集放回失败（{er}），需要时手动从回收站挪回 技法/ 目录。"
                                )),
                            }
                        }
                        (false, msg)
                    }
                }
            }));
        let res = match run {
            Ok(r) => r,
            Err(e) => (false, format!("任务内部出错，已中断：{}", panic_text(e))),
        };
        job_finish(res.0, res.1, "style:tech_rescan");
    });
    ok("已开始重新提取技法（旧卡集先留底进回收站）")
}
