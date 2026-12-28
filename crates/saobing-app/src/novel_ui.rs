//! novel_ui
use super::*;

// ---------------------------------------------------------------- 第 5 页：小说工坊

/// 工坊人物表的存储根＝书目录（表在 `<书目录>/.人物/`）；书目录不在＝没表可动。
fn cast_store(paths: &Paths, name: &str) -> Option<PathBuf> {
    cast::workshop::ensure(&novel_root_of(paths), &style_root_of(paths), name).map(|(s, _)| s)
}

/// 重扫／建表都必须拿到原书 txt：不在就给出拒绝文案（调用处直接返回失败，**绝不动旧表**，
/// 也不许悄悄沿用工坊或文笔库里的旧表）。原书路径为空与文件不在分开说，用户知道下一步填什么。
pub(super) fn missing_src_txt(name: &str, path: &str, action: &str) -> String {
    let p = path.trim();
    if p.is_empty() {
        format!("《{name}》没登记原书 txt，没法{action}；先在这本书的登记里填上原书路径")
    } else {
        format!(
            "《{name}》的原书 txt 不在（{p}），没法{action}；旧表一个字节没动，也没有别的表会顶替它"
        )
    }
}

/// 原书 txt 在不在：在＝`None`（放行），不在＝`Some(拒绝文案)`。
pub(super) fn src_txt_guard(name: &str, path: &str, action: &str) -> Option<String> {
    let p = path.trim();
    if p.is_empty() || !Path::new(p).is_file() {
        Some(missing_src_txt(name, p, action))
    } else {
        None
    }
}

pub(super) fn novel_view() -> Value {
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
            .any(|f| {
                std::fs::metadata(d.join(f))
                    .map(|m| m.len() > 0)
                    .unwrap_or(false)
            });
        let (a, c) = cast::workshop::load_book(&root, &style_root, &name);
        let cast_file = match (a, c.is_some()) {
            (Some(p), true) => p.display().to_string(),
            _ => String::new(),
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

pub(super) fn novel_skill_list() -> Value {
    let paths = Paths::detect();
    set_env(&paths, 0, "", 8192);
    json!({"ok": true, "items": novel::skill_files_list()})
}

pub(super) fn novel_skill_read(p: &Value) -> Value {
    let path = p["path"].as_str().unwrap_or("");
    match novel::skill_file_read(path) {
        Ok(t) => json!({"ok": true, "text": t}),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_skill_write(p: &Value) -> Value {
    let paths = Paths::detect();
    set_env(&paths, 0, "", 8192);
    let path = p["path"].as_str().unwrap_or("");
    let text = p["text"].as_str().unwrap_or("");
    match novel::skill_file_write(path, text) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_prompt_root() -> PathBuf {
    let paths = Paths::detect();
    novel_root_of(&paths)
}

pub(super) fn novel_prompt_list() -> Value {
    let root = novel_prompt_root();
    json!({"ok": true, "items": saobing_core::prompts::list_files(&root)})
}

pub(super) fn novel_prompt_read(p: &Value) -> Value {
    let root = novel_prompt_root();
    let path = p["path"].as_str().unwrap_or("");
    match saobing_core::prompts::read_file(&root, path) {
        Ok(t) => json!({"ok": true, "text": t}),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_prompt_write(p: &Value) -> Value {
    let root = novel_prompt_root();
    let path = p["path"].as_str().unwrap_or("");
    let text = p["text"].as_str().unwrap_or("");
    match saobing_core::prompts::write_file(&root, path, text) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_prompt_preview(p: &Value) -> Value {
    let root = novel_prompt_root();
    let id = p["id"].as_str().unwrap_or("");
    match saobing_core::prompts::preview(&root, id) {
        Ok(v) => json!({"ok": true, "text": v["text"], "name": v["name"]}),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_prompt_reset(p: &Value) -> Value {
    let root = novel_prompt_root();
    let path = p["path"].as_str().unwrap_or("");
    match saobing_core::prompts::reset_file(&root, path) {
        Ok(m) => ok(m),
        Err(e) => fail(e),
    }
}

pub(super) fn novel_detail(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = novel_root_of(&paths);
    set_env(&paths, 0, "", 8192);
    let name = p["name"].as_str().unwrap_or("");
    let d = root.join(name);
    let _ = novel::novel_outline_read(name);
    let _ = novel::novel_foreshadow_single_source(name);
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
    let (cast_pair, cast_guide) = cast::workshop::ensure_report(&root, &style_root, name);
    let (cast_path, cast_val) = match cast_pair {
        Some((store, akey)) => {
            let (fp, c) = cast::workshop::read_table(&store, &akey, name);
            (Some(fp), c)
        }
        None => (None, None),
    };
    let cast_file = match (cast_path, cast_val.is_some()) {
        (Some(p), true) => p.display().to_string(),
        _ => String::new(),
    };
    let (plan_rows_pack, written_rows) = {
        let all = novel::novel_plan_rows(name);
        // CHG-020：已写章节表数据源——【已写计划】任务行全量返回，不受 plan_rows 窗口裁剪影响。
        let written_rows: Vec<Value> = all
            .iter()
            .filter(|r| r["written"].as_bool().unwrap_or(false))
            .cloned()
            .collect();
        let total = all.len();
        let lim = novel::NOVEL_PLAN_ROWS_MAX.max(200);
        let have = chapters
            .iter()
            .filter_map(|c| c["no"].as_i64())
            .max()
            .unwrap_or(0);
        let mut start = 0usize;
        if total > lim {
            let next_no = have + 1;
            start = all
                .iter()
                .position(|r| r["no"].as_i64().unwrap_or(0) >= next_no)
                .unwrap_or(total.saturating_sub(lim));
            start = start.saturating_sub(20);
            if start + lim > total {
                start = total.saturating_sub(lim);
            }
        }
        (
            json!({"rows": all.into_iter().skip(start).take(lim).collect::<Vec<_>>(), "total": total, "start": start, "limit": lim}),
            written_rows,
        )
    };
    json!({
        "meta": m,
        "archived": novel::is_archived(name),
        "cast_file": cast_file,
        "cast_guide": cast_guide.unwrap_or_default(),
        "outline_txt": outline_txt,
        "cards": cards,
        "chapters": chapters,
        "plan": plan,
        "plan_volumes": novel::novel_plan_volumes(name),
        "gap": gap,
        "unplanned": unplanned,
        "plan_rows": plan_rows_pack,
        "written_rows": written_rows,
        "plan_health": {"items": healthy.0, "note": healthy.1},
        "gap_warn": novel::novel_plan_gap_warn(name, None),
        "blueprint_txt": novel::novel_blueprint_read(name),
        "requirements_txt": novel::novel_requirements_read(name),
        "blueprint_tpl": novel::NOVEL_BLUEPRINT_TEMPLATE,
        "timeline": novel::timeline_load(name),
        "emotion": novel::emotion_view(name),
        "power": novel::power_view(name),
    })
}

// CHG-027 REQ-003：流程登记表升为与书无关的独立只读 RPC，返回 n24 pipeline_view 同结构 {version,nodes,edges}；
// 无参数、无写口，n24 登记表与守卫零改动。
pub(super) fn novel_pipeline() -> Value {
    novel::pipeline_view()
}

pub(super) fn novel_sync(p: &Value) -> Value {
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
        "plan_health"
            | "plan_audit"
            | "snap_list"
            | "chapter_read"
            | "export"
            | "storyboard_view"
            | "storyboard_summaries"
            | "residue"
            | "style_profile_read"
            | "requirements_read"
            | "timeline_get"
            | "emotion_get"
            | "power_get"
            | "import_cache_info"
            | "delete_residue"
    );
    if !read_only && !name.is_empty() && novel::is_archived(name) {
        return fail(format!(
            "《{name}》已归档收官；先在「归档列表」里回档解压后再操作"
        ));
    }
    match op {
        "set_genre" => from_pair(novel::novel_set_genre(
            name,
            p["genre"].as_str().unwrap_or(""),
        )),
        "plan_health" => {
            let (items, note) = novel::novel_plan_health(name);
            json!({"ok": true, "items": items, "msg": note})
        }
        "timeline_get" => json!({"ok": true, "timeline": novel::timeline_load(name)}),
        "timeline_save" => from_pair(novel::timeline_save(
            name,
            p.get("timeline").unwrap_or(&json!({})),
        )),
        "emotion_get" => json!({"ok": true, "emotion": novel::emotion_view(name)}),
        "emotion_save" => from_pair(novel::emotion_save(
            name,
            p.get("emotion").unwrap_or(&json!({})),
        )),
        "power_get" => json!({"ok": true, "power": novel::power_view(name)}),
        "power_save" => from_pair(novel::power_save(
            name,
            p.get("power").unwrap_or(&json!({})),
        )),
        "plan_text_save" => {
            let r0 = novel::novel_plan_set_text(name, p["text"].as_str().unwrap_or(""));
            from_pair(with_plan_timeline(name, r0))
        }
        "plan_same_day_set" => from_pair(novel::novel_plan_allow_same_day_set(
            name,
            p["allow"].as_bool().unwrap_or(false),
        )),
        "blueprint_save" => from_pair(novel::novel_blueprint_save(
            name,
            p["text"].as_str().unwrap_or(""),
        )),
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
            let (o, m, ts) = novel::novel_snap_save(
                name,
                p["label"].as_str().unwrap_or("手动"),
                p["title"].as_str().unwrap_or(""),
            );
            json!({"ok": o, "msg": m, "ts": ts})
        }
        "snap_restore" => from_pair(novel::novel_snap_restore(
            name,
            p["ts"].as_str().unwrap_or(""),
            p["backup"].as_bool().unwrap_or(false),
        )),
        "snap_delete" => from_pair(novel::novel_snap_delete(
            name,
            p["ts"].as_str().unwrap_or(""),
            p["hard"].as_bool().unwrap_or(false),
        )),
        "delete_book" => {
            let hard = p["hard"].as_bool().unwrap_or(false);
            // 工坊人物表就在这本书的目录里（`<书目录>/.人物/`），随整个书目录一起进回收站／真删。
            from_pair(novel::novel_delete(name, hard))
        }
        "import_cache_info" => novel::import_cache_info(),
        "import_cache_clear" => {
            let scope = p["scope"].as_str().unwrap_or("unknown");
            if !matches!(scope, "all" | "unknown" | "book") {
                return fail(format!("不认识的清理范围：{scope}"));
            }
            let cb = p["name"].as_str().unwrap_or("").trim();
            if scope == "book" && cb.is_empty() {
                return fail("没填书名，不知道要清哪本书的导入缓存");
            }
            let src = if scope == "book" {
                // 优先用调用方显式传的原书路径：勾「忽略缓存」重导时这本书可能刚被删掉、
                // meta 已不存在，只能靠用户选的 txt 路径对上索引里的 src。缺省才回退 meta。
                let explicit = p["src"].as_str().unwrap_or("").trim().to_string();
                if explicit.is_empty() {
                    novel::novel_meta(cb)["src"]
                        .as_str()
                        .unwrap_or("")
                        .trim()
                        .to_string()
                } else {
                    explicit
                }
            } else {
                String::new()
            };
            let (n, bytes, msg) = novel::import_cache_clear(scope, cb, &src);
            json!({"ok": true, "count": n, "bytes": bytes, "msg": msg})
        }
        "delete_residue" => {
            if name.is_empty() {
                return fail("没填书名，查不了这本书的残留");
            }
            let src = novel::novel_meta(name)["src"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_string();
            let info = novel::import_cache_info();
            let rows = info["rows"].as_array().cloned().unwrap_or_default();
            let mine: Vec<&Value> = rows
                .iter()
                .filter(|r| {
                    let b = r["book"].as_str().unwrap_or("");
                    let s = r["src"].as_str().unwrap_or("");
                    b == name || (!src.is_empty() && s == src)
                })
                .collect();
            let cbytes: u64 = mine.iter().map(|r| r["bytes"].as_u64().unwrap_or(0)).sum();
            let unknown = info["unknown"].as_u64().unwrap_or(0);
            // 残留清账看的是工坊这份（书目录里），不是文笔库那张素材表。
            let (_cf, cast_val) = cast::workshop::load_book(&root, &style_root_of(&paths), name);
            let (has_table, people, edges) = match cast_val.as_ref() {
                Some(v) => {
                    let cnt = |k: &str| {
                        v.get(k)
                            .and_then(Value::as_array)
                            .map(|a| a.len())
                            .unwrap_or(0)
                    };
                    (true, cnt("people"), cnt("edges"))
                }
                None => (false, 0, 0),
            };
            let trash = novel::novel_book_trash_count(name);
            let cast_trash = novel::novel_cast_trash_count(name);
            let msg = format!(
                "导入缓存 {} 条（{}）；无法归属的旧缓存 {} 条（勾彻底删除时一并清掉）；人物表{}；根回收站旧备份 {} 项；回收站里这本书的人物表备份 {} 份",
                mine.len(),
                novel::import_cache_bytes_text(cbytes),
                unknown,
                if has_table {
                    format!(" {} 人 / {} 条关系", people, edges)
                } else {
                    "（没有）".to_string()
                },
                trash,
                cast_trash
            );
            json!({
                "ok": true,
                "cache": {"count": mine.len(), "bytes": cbytes, "unknown": unknown},
                "cast": {"has_table": has_table, "people": people, "edges": edges},
                "trash": trash,
                "cast_trash": cast_trash,
                "msg": msg,
            })
        }
        "chapter_delete" => from_pair(novel::novel_delete_chapter(
            name,
            &PathBuf::from(p["path"].as_str().unwrap_or("")),
            p["hard"].as_bool().unwrap_or(false),
        )),
        "chapter_read" => {
            let t = novel::read(&PathBuf::from(p["path"].as_str().unwrap_or("")));
            ok(t)
        }
        "export" => from_pair(novel::novel_export_as(
            name,
            p["out"].as_str().unwrap_or(""),
            p["format"].as_str().unwrap_or("txt"),
            p["split"].as_bool().unwrap_or(false),
        )),
        "storyboard_view" => {
            let no = p["no"].as_i64().unwrap_or(0);
            let sb = novel::_novel_storyboard_find(name, no);
            let txt = sb.as_ref().map(|x| novel::read(x)).unwrap_or_default();
            let tpi = novel::_novel_storyboard_row_text(name, no, None);
            json!({"ok": true, "text": txt, "task": tpi, "has": sb.is_some()})
        }
        // CHG-020：已写章节表事件/情绪/钩子列的分镜摘要数据源（只读）。
        "storyboard_summaries" => {
            json!({"ok": true, "rows": novel::novel_storyboard_summaries(name)})
        }
        "residue" => {
            let msg = novel::novel_audit_residue(name, None);
            ok(msg)
        }
        "card_write" => {
            let card = p["card"].as_str().unwrap_or("");
            let cards = [
                "设定卡",
                "人物状态",
                "大纲",
                "前情摘要",
                "故事线",
                "其他",
                "开书备注",
                "伏笔清单",
            ];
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
                let fname = fp
                    .file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "ch.md".into());
                let _ = std::fs::copy(&fp, bak_dir.join(format!("{fname}.{ts}.md")));
            }
            match novel::write(&fp, p["text"].as_str().unwrap_or("")) {
                Ok(_) => ok("章节已保存"),
                Err(e) => fail(e),
            }
        }
        "style_profile_read" => ok(novel::novel_style_text(name)),
        "style_profile_write" => {
            match novel::novel_style_save_text(name, p["text"].as_str().unwrap_or("")) {
                Ok(_) => ok("文笔和文风已保存"),
                Err(e) => fail(e),
            }
        }
        "requirements_read" => ok(novel::novel_requirements_read(name)),
        "requirements_write" => {
            match novel::novel_requirements_save(name, p["text"].as_str().unwrap_or("")) {
                Ok(msg) => ok(msg),
                Err(e) => fail(e),
            }
        }
        "plan_put_line" => {
            let no = p["no"].as_i64().unwrap_or(0);
            let r0 = novel::novel_plan_put_line(name, no, p["line"].as_str().unwrap_or(""));
            from_pair(with_plan_timeline_one(name, no, r0))
        }
        _ => fail(format!("未知小说同步动作：{op}")),
    }
}

pub(super) fn ask_blueprint(name: &str, draft: &str, idea: &str) -> Option<String> {
    match ask_ui(
        "blueprint",
        json!({"name": name, "draft": draft, "idea": idea, "tpl": novel::NOVEL_BLUEPRINT_TEMPLATE}),
    ) {
        Some(v) => {
            if v["cancel"].as_bool().unwrap_or(false) {
                None
            } else {
                let t = v["text"].as_str().unwrap_or("").trim();
                Some(if t.is_empty() {
                    draft.to_string()
                } else {
                    t.to_string()
                })
            }
        }
        None => None,
    }
}

pub(super) fn ask_style(name: &str, data: &Value) -> Option<Value> {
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

// CHG-024：实力维度作者确认弹窗（镜像 ask_style；前端 power_dimensions 弹框确认后回填 dimensions）。
pub(super) fn ask_power_dimensions(name: &str, data: &Value) -> Option<Value> {
    let payload = json!({
        "name": name,
        "current": data["current"].clone(),
        "proposed": data["proposed"].clone(),
    });
    match ask_ui("power_dimensions", payload) {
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

pub(super) fn with_plan_timeline(name: &str, res: (bool, String)) -> (bool, String) {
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

pub(super) fn with_plan_timeline_one(name: &str, no: i64, res: (bool, String)) -> (bool, String) {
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

pub(super) fn with_plan_timeline_from(
    name: &str,
    res: (bool, String),
    from_no: i64,
) -> (bool, String) {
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

pub(super) fn novel_job(p: &Value) -> Value {
    let kind = p["kind"].as_str().unwrap_or("").to_string();
    let name = p["name"].as_str().unwrap_or("").to_string();
    let a = p.get("args").cloned().unwrap_or_else(|| json!({}));
    let guard_name = if !name.is_empty() {
        name.clone()
    } else {
        a["name"].as_str().unwrap_or("").to_string()
    };
    if !guard_name.is_empty() && novel::is_archived(&guard_name) {
        return fail(format!(
            "《{guard_name}》已归档收官；先在「归档列表」里回档解压后再操作"
        ));
    }
    if let Err(e) = job_begin(&format!("novel:{kind}"), &name) {
        return fail(e);
    }
    let paths = Paths::detect();
    let kind2 = kind.clone();
    let cleanup_name = name.clone();
    let cleanup_kind = kind2.clone();
    std::thread::spawn(move || {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            move || -> (bool, String) {
                let pref_port = a["port"].as_u64().map(|x| x as u16);
                let svc = pick_text_server(&paths, pref_port);
                let (port, model, ctx) = svc.unwrap_or((
                    a["port"].as_u64().unwrap_or(0) as u16,
                    a["model"].as_str().unwrap_or("local").to_string(),
                    a["ctx"].as_u64().unwrap_or(16384),
                ));
                set_env(&paths, port, &model, ctx);
                let stop = || JOB_CANCEL.load(Ordering::SeqCst);
                let mut prog = |stage: &str, pct: f64| job_progress(stage, pct);
                let res: (bool, String) = match kind.as_str() {
                    "create" => {
                        let bp_cb = |draft: &str, idea: &str| ask_blueprint(&name, draft, idea);
                        let plan_total = a["plan_total"].as_u64().filter(|x| *x > 0);
                        let requirements = a["requirements"].as_str().unwrap_or("");
                        let r0 = novel::novel_create(
                            &name,
                            a["genre"].as_str().unwrap_or(""),
                            a["idea"].as_str().unwrap_or(""),
                            plan_total,
                            requirements,
                            &mut prog,
                            Some(&bp_cb),
                        );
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
                            let meter_key =
                                format!("write|{}", if is_remote { "remote" } else { "local" });
                            let mut meter = progress::StageMeter::load(
                                &paths.data_dir,
                                &meter_key,
                                WRITE_PROGRESS_PLAN,
                                0.0,
                                1.0,
                            );
                            let pmax = novel::novel_plan(&name)["planned_max"]
                                .as_i64()
                                .unwrap_or(0);
                            let mut msgs: Vec<String> = Vec::new();
                            let mut done = 0usize;
                            let mut failed = false;
                            for i in 0..count {
                                if stop() {
                                    break;
                                }
                                let cur =
                                    novel::novel_context(&name)["next_no"].as_i64().unwrap_or(1);
                                if pmax > 0 && cur > pmax {
                                    msgs.push(format!("计划只排到第 {pmax} 章，后面的没写"));
                                    break;
                                }
                                let def_note = if i == 0 {
                                    first_note.clone()
                                } else {
                                    String::new()
                                };
                                let note = if i == 0 && !first_note.trim().is_empty() {
                                    first_note.clone()
                                } else {
                                    match ask_ui("note", json!({"no": cur, "default": def_note})) {
                                        Some(v) if !v["cancel"].as_bool().unwrap_or(false) => {
                                            v["note"].as_str().unwrap_or("").to_string()
                                        }
                                        _ => {
                                            msgs.push(format!("第 {cur} 章的要求没填，这次没写"));
                                            break;
                                        }
                                    }
                                };
                                let ask_cb = |no: i64, qs: &[Value]| -> Vec<Value> {
                                    match ask_ui("ask", json!({"no": no, "qs": qs})) {
                                        Some(v) => {
                                            v["answers"].as_array().cloned().unwrap_or_default()
                                        }
                                        None => vec![Value::Null; qs.len()],
                                    }
                                };
                                let confirm_cb =
                                    |body: &str, title: &str, why: &str| -> (bool, String) {
                                        match ask_ui(
                                            "confirm",
                                            json!({"title": title, "why": why, "body": body}),
                                        ) {
                                            Some(v) => (
                                                v["ok"].as_bool().unwrap_or(false),
                                                v["body"].as_str().unwrap_or("").to_string(),
                                            ),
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
                                    let (lab, p) = meter.enter(
                                        "prepare",
                                        &format!("第 {}/{} 章：正在写第 {cur} 章…", i + 1, count),
                                        0.0,
                                    );
                                    job_progress(&lab, p);
                                }
                                let ask_opt: Option<&dyn Fn(i64, &[Value]) -> Vec<Value>> =
                                    if askq { Some(&ask_cb) } else { None };
                                let (okw, msg) = {
                                    let mut wprog = |stage: &str, frac: f64| {
                                        let (ph, label) = progress::split_phase(stage);
                                        let (lab, p) = match ph {
                                            Some(ph) => meter.enter(ph, label, frac),
                                            None => meter.enter_current(label, frac),
                                        };
                                        job_progress(&lab, p);
                                    };
                                    novel::novel_write_chapter(
                                        &name,
                                        &note,
                                        words,
                                        &mut wprog,
                                        "",
                                        style_ref,
                                        &stop,
                                        Some(&confirm_cb),
                                        ask_opt,
                                        Some(&revise_cb),
                                        Some(&draft_review_cb),
                                    )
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
                                let (cok, cmsg) = match cast_store(&paths, &name) {
                                    Some(store) => {
                                        let mut cprog = |st: &str, pc: f64| {
                                            let (lab, p) = meter.enter("cast", st, pc);
                                            job_progress(&lab, p);
                                        };
                                        cast::novel_cast_update(
                                            &novel_root_of(&paths),
                                            &store,
                                            &name,
                                            Some(port),
                                            &model,
                                            ctx,
                                            None,
                                            None,
                                            "写新章",
                                            &mut cprog,
                                            &stop,
                                        )
                                    }
                                    None => {
                                        (false, format!("《{name}》的书目录不在，人物表没处更新"))
                                    }
                                };
                                msgs.push(format!(
                                    "第 {cur} 章：完成{}",
                                    if cok {
                                        format!("；人物表：{cmsg}")
                                    } else {
                                        format!("；⚠ {cmsg}")
                                    }
                                ));
                            }
                            meter.finish(&paths.data_dir);
                            let joined = msgs.join("\n\n");
                            if failed {
                                (false, joined)
                            } else if done == 0 {
                                (
                                    false,
                                    if joined.is_empty() {
                                        "已中断，没有写成新章".into()
                                    } else {
                                        joined
                                    },
                                )
                            } else {
                                (true, joined)
                            }
                        }
                    }
                    "compress_memory" => {
                        let cards: Vec<String> = a["cards"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        novel::novel_compress_memory(&name, &cards, &mut prog)
                    }
                    "cast_clean" => match cast_store(&paths, &name) {
                        Some(store) => {
                            let (okc, msgc) = cast::novel_cast_cleanup(
                                &novel_root_of(&paths),
                                &store,
                                &name,
                                port,
                                &model,
                            );
                            (okc, msgc)
                        }
                        None => (false, format!("《{name}》的书目录不在，没有人物表可清")),
                    },
                    "cast_calls_fill" => match cast_store(&paths, &name) {
                        Some(store) => cast::novel_cast_infer_calls(
                            &novel_root_of(&paths),
                            &store,
                            &name,
                            port,
                            &model,
                            &mut prog,
                        ),
                        None => (false, format!("《{name}》的书目录不在，人物表没处补称呼")),
                    },
                    "cast_infer_roles" => match cast_store(&paths, &name) {
                        Some(store) => cast::novel_cast_infer_roles(
                            &novel_root_of(&paths),
                            &store,
                            &name,
                            port,
                            &model,
                            cast::RoleInferMode::Both,
                            &mut prog,
                        ),
                        None => (
                            false,
                            format!("《{name}》的书目录不在，人物表没处推叙事角色"),
                        ),
                    },
                    "cast_age_recheck" => {
                        if port == 0 {
                            (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                        } else {
                            match cast_store(&paths, &name) {
                                Some(store) => cast::novel_cast_fill_profiles(
                                    &novel_root_of(&paths),
                                    &store,
                                    &name,
                                    port,
                                    &model,
                                    &mut prog,
                                ),
                                None => {
                                    (false, format!("《{name}》的书目录不在，人物表没处复核年龄"))
                                }
                            }
                        }
                    }
                    "cast_build" => 'build: {
                        if port == 0 {
                            break 'build (
                                false,
                                "没有可用的文本模型服务：先在模型服务页起一个".into(),
                            );
                        }
                        let nr = novel_root_of(&paths);
                        let path = a["path"].as_str().unwrap_or("").trim().to_string();
                        if let Some(no) =
                            src_txt_guard(&name, &path, "建人物表（填这本书导入用的那个 txt）")
                        {
                            break 'build (false, no);
                        }
                        // 建表只认工坊本地：不迁移，也不碰文笔库那张素材表。
                        let Some(store) = cast::workshop::ensure_local(&nr, &name).map(|(s, _)| s)
                        else {
                            break 'build (
                                false,
                                format!("《{name}》的书目录不存在，人物表没处放"),
                            );
                        };
                        let genre = novel::novel_meta(&name)["genre"]
                            .as_str()
                            .unwrap_or("")
                            .to_string();
                        let mut sp =
                            |stage: &str, pct: f64| job_progress(stage, pct.clamp(0.0, 1.0));
                        let (oks, scan_msg, _) = novel::novel_cast_scan(
                            &name,
                            Path::new(&path),
                            &mut sp,
                            &stop,
                            true,
                            false,
                            None,
                            &genre,
                        );
                        if !oks {
                            break 'build (false, format!("建表失败：{scan_msg}"));
                        }
                        prog("人物表：正在复核人物关系…", 0.86);
                        let (_, audit_msg) =
                            cast::novel_cast_audit_relations(&nr, &store, &name, port, &model);
                        prog("人物表：正在复核年龄…", 0.93);
                        let mut fp = |stage: &str, pct: f64| {
                            job_progress(stage, 0.93 + pct.clamp(0.0, 1.0) * 0.07)
                        };
                        let (_, fill_msg) = cast::novel_cast_fill_profiles(
                            &nr, &store, &name, port, &model, &mut fp,
                        );
                        let mut segs: Vec<String> = vec![scan_msg];
                        for x in [audit_msg, fill_msg] {
                            if !x.trim().is_empty() {
                                segs.push(x);
                            }
                        }
                        (true, format!("建人物表：{}", segs.join("；")))
                    }
                    "cast_reextract" => 're: {
                        if port == 0 {
                            break 're (
                                false,
                                "没有可用的文本模型服务：先在模型服务页起一个".into(),
                            );
                        }
                        let nr = novel_root_of(&paths);
                        let sr = style_root_of(&paths);
                        let Some((store, ap)) = cast::workshop::ensure(&nr, &sr, &name) else {
                            break 're (false, format!("《{name}》的书目录不存在，人物表没处放"));
                        };
                        let meta = novel::novel_meta(&name);
                        let src = meta["src"].as_str().unwrap_or("").trim().to_string();
                        if let Some(no) = src_txt_guard(&name, &src, "整本重扫") {
                            break 're (false, no);
                        }
                        let genre = meta["genre"].as_str().unwrap_or("").to_string();
                        let old = cast::load(&store, &ap);
                        if old.is_none() {
                            break 're (
                                false,
                                format!("《{name}》还没有人物表：先导入或点「给这本书建人物表…」"),
                            );
                        }
                        let cnt = |k: &str| {
                            old.as_ref()
                                .and_then(|v| v.get(k))
                                .and_then(Value::as_array)
                                .map(|a| a.len())
                                .unwrap_or(0)
                        };
                        let (np, ne) = (cnt("people"), cnt("edges"));
                        let (dst, dmsg) = cast::workshop::delete_book(&nr, &sr, &name, false, &nr);
                        if dst.is_none() {
                            break 're (false, dmsg);
                        }
                        prog("人物表：旧表已挪进小说回收站，正在整本重扫…", 0.05);
                        let mut sp = |stage: &str, pct: f64| {
                            job_progress(stage, 0.05 + pct.clamp(0.0, 1.0) * 0.75);
                        };
                        let (oks, scan_msg, _) = novel::novel_cast_scan(
                            &name,
                            Path::new(&src),
                            &mut sp,
                            &stop,
                            false,
                            false,
                            None,
                            &genre,
                        );
                        if !oks {
                            break 're (
                                false,
                                format!("重扫失败：{scan_msg}（旧表在回收站，可还原）"),
                            );
                        }
                        prog("人物表：整本重扫完成，正在复核人物关系…", 0.85);
                        let (_, audit_msg) =
                            cast::novel_cast_audit_relations(&nr, &store, &name, port, &model);
                        prog("人物表：关系复核完成，正在复核年龄…", 0.90);
                        let mut fp = |stage: &str, pct: f64| {
                            job_progress(stage, 0.90 + pct.clamp(0.0, 1.0) * 0.10);
                        };
                        let (_, fill_msg) = cast::novel_cast_fill_profiles(
                            &nr, &store, &name, port, &model, &mut fp,
                        );
                        let mut segs: Vec<String> =
                            vec![format!("旧表（{np} 人 / {ne} 条关系）已挪进小说回收站")];
                        for x in [scan_msg, audit_msg, fill_msg] {
                            if !x.trim().is_empty() {
                                segs.push(x);
                            }
                        }
                        (true, format!("重新提取人物表：{}", segs.join("；")))
                    }
                    "cast_slots_reextract" => match cast_store(&paths, &name) {
                        Some(store) => cast::novel_cast_slots_reextract(
                            &novel_root_of(&paths),
                            &store,
                            &name,
                            port,
                            &model,
                            &mut prog,
                        ),
                        None => (false, format!("《{name}》的书目录不在，槽位表没处重提")),
                    },
                    "memory" => {
                        let chs = novel::novel_chapters(&name);
                        match chs.last() {
                            Some(last) => novel::novel_update_memory(&name, last, &mut prog),
                            None => (false, "这本还没有正文".into()),
                        }
                    }
                    "rebuild" => novel::novel_rebuild_memory(&name, &mut prog, &stop),
                    "timeline_rebuild" => novel::novel_timeline_rebuild(&name, &mut prog, &stop),
                    "faction_dedup_scan" => {
                        novel::novel_faction_dedup_scan(&name, &mut prog, &stop)
                    }
                    "emotion_extract" => novel::emotion_extract(
                        &name,
                        a["force"].as_bool().unwrap_or(false),
                        &mut prog,
                        &stop,
                    ),
                    "written_plan_extract" => novel::written_plan_extract(
                        &name,
                        a["force"].as_bool().unwrap_or(false),
                        &mut prog,
                        &stop,
                    ),
                    "power_extract" => novel::power_extract(
                        &name,
                        a["force"].as_bool().unwrap_or(false),
                        &mut prog,
                        &stop,
                    ),
                    "power_dimensions" => {
                        let dims_cb = |data: &Value| ask_power_dimensions(&name, data);
                        novel::power_dimensions(
                            &name,
                            a["force"].as_bool().unwrap_or(false),
                            &mut prog,
                            &stop,
                            Some(&dims_cb),
                        )
                    }
                    "timeline_plan" => novel::novel_timeline_plan_sync(&name),
                    "reread" => {
                        // QCK-297：手动重读保持原行为（cards_only=false），蓝图/计划原文不上交。
                        let (ok, msg, _, _) = novel::novel_model_reread(
                            &name, &mut prog, &stop, None, None, true, "", None, false,
                        );
                        (ok, msg)
                    }
                    "plan_extend" => {
                        let r0 = novel::novel_extend_outline_stop(&name, &mut prog, &stop);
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
                        let (okd, data, msg) = novel::novel_detail_volume(
                            &name, vol, overwrite, thicken, &mut prog, None,
                        );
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
                        let rep = novel::novel_storyboard(
                            &name,
                            no,
                            target,
                            force,
                            a["note"].as_str().unwrap_or(""),
                        );
                        let okb = rep.get("ok").and_then(Value::as_bool).unwrap_or(true);
                        let msg = rep
                            .get("msg")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        (okb, msg)
                    }
                    "storyboard_book" => novel::novel_storyboard_decompose_book(
                        &name,
                        &mut prog,
                        &stop,
                        a["only_stale"].as_bool().unwrap_or(true),
                        false, // QCK-298：手动重算分镜入口维持 only_stale 指纹重拆语义
                        None,
                    ),
                    "styleprofile" => {
                        if port == 0 {
                            (false, "没有可用的文本模型服务：先在模型服务页起一个".into())
                        } else {
                            let style_cb = |data: &Value| ask_style(&name, data);
                            novel::novel_style_profile_confirm(&name, &mut prog, Some(&style_cb))
                        }
                    }
                    "fsbackfill" => novel::novel_foreshadow_backfill(
                        &name,
                        a["lo"].as_str().unwrap_or(""),
                        a["hi"].as_str().unwrap_or(""),
                        &mut prog,
                        &stop,
                    ),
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
                            a["allow_same_day"].as_bool().unwrap_or(false),
                            a["nocache"].as_bool().unwrap_or(false),
                            a["gates"].as_bool().unwrap_or(false),
                        )
                    }
                    "import_resume" => {
                        // QCK-295 分段导入续跑：按书目录 .导入进度.json 停在哪个闸续哪段；
                        // 记忆段（gate_cast 续跑）要弹续写蓝图确认，回调与整本导入同款。
                        // CHG-030：收口段实力维度提议同样弹窗确认（镜像蓝图接线，复用 ask_power_dimensions）。
                        let nm3 = name.clone();
                        let bp_cb = |draft: &str, idea2: &str| ask_blueprint(&name, draft, idea2);
                        let pd_cb = |data: &Value| ask_power_dimensions(&name, data);
                        novel::novel_import_resume(
                            &nm3,
                            &mut prog,
                            &stop,
                            Some(&bp_cb),
                            Some(&pd_cb),
                        )
                    }
                    "tidy" => {
                        let paths2: Vec<PathBuf> = a["paths"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str())
                                    .map(PathBuf::from)
                                    .collect()
                            })
                            .unwrap_or_default();
                        let workers = a["workers"].as_u64().unwrap_or(2) as usize;
                        novel::novel_tidy_chapters(
                            &name,
                            &paths2,
                            workers,
                            &mut prog,
                            &stop,
                            a["note"].as_str().unwrap_or(""),
                        )
                    }
                    "revise_chapter" => {
                        let path = PathBuf::from(a["path"].as_str().unwrap_or(""));
                        let note = a["note"].as_str().unwrap_or("").to_string();
                        let words = a["words"].as_u64().unwrap_or(0);
                        let strip = a["strip"].as_bool().unwrap_or(false);
                        let (okr, msg) = if strip {
                            novel::novel_clean_then_append(
                                &name, &path, &note, words, &mut prog, true,
                            )
                        } else {
                            novel::novel_revise_chapter(
                                &name,
                                &path,
                                &note,
                                &mut prog,
                                words,
                                a["hint"].as_str().unwrap_or(""),
                                None,
                            )
                        };
                        if okr && path.is_file() {
                            let no = novel::novel_chapter_no(&path).map(|x| x as u64);
                            let body = novel::read(&path);
                            let mut cprog = |st: &str, pc: f64| {
                                job_progress(st, 0.95 + 0.045 * pc.clamp(0.0, 1.0))
                            };
                            let (cok, cmsg) = match cast_store(&paths, &name) {
                                Some(store) => cast::novel_cast_update(
                                    &novel_root_of(&paths),
                                    &store,
                                    &name,
                                    Some(port),
                                    &model,
                                    ctx,
                                    Some(vec![body]),
                                    no,
                                    "改章",
                                    &mut cprog,
                                    &stop,
                                ),
                                None => (false, format!("《{name}》的书目录不在，人物表没处更新")),
                            };
                            (
                                okr,
                                format!(
                                    "{msg}\n{}",
                                    if cok {
                                        format!("人物表：{cmsg}")
                                    } else {
                                        format!("⚠ {cmsg}")
                                    }
                                ),
                            )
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
                            let base = path
                                .file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let stem = base.trim_end_matches(".md");
                            let mut bak =
                                bak_dir.join(format!("{stem}.{}.md", novel::stamp_short()));
                            let mut k = 2usize;
                            while bak.exists() {
                                bak =
                                    bak_dir.join(format!("{stem}.{}.{k}.md", novel::stamp_short()));
                                k += 1;
                            }
                            let _ = std::fs::copy(&path, &bak);
                            match novel::write(&path, &format!("{}\n", cleaned)) {
                                Ok(_) => (true, format!("{}（改前留底 {}）", rep, bak.display())),
                                Err(e) => (false, format!("清理完成但写回失败：{e}")),
                            }
                        }
                    }
                    "revise_card" => novel::novel_revise_card(
                        &name,
                        a["card"].as_str().unwrap_or(""),
                        a["note"].as_str().unwrap_or(""),
                        &mut prog,
                    ),
                    "revise_cards" => {
                        let cards: Vec<String> = a["cards"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str())
                                    .map(|x| x.to_string())
                                    .collect()
                            })
                            .unwrap_or_default();
                        novel::novel_revise_cards(
                            &name,
                            &cards,
                            a["note"].as_str().unwrap_or(""),
                            &mut prog,
                        )
                    }
                    "expand_whole" => {
                        let no = a["no"].as_i64().unwrap_or(0);
                        let chs = novel::novel_chapters(&name);
                        let pth = chs
                            .iter()
                            .find(|p| novel::novel_chapter_no(p) == Some(no))
                            .cloned();
                        match pth {
                            Some(p) => {
                                let body = novel::read(&p);
                                let words = a["words"].as_u64().unwrap_or(4000);
                                let (okx, msg, _rv) = novel::novel_expand_whole(
                                    &name, no, &body, words, "", &mut prog,
                                );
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
                            .and_then(|r| {
                                r.get("line").and_then(Value::as_str).map(|s| s.to_string())
                            })
                            .unwrap_or_default();
                        let seed = {
                            let re = regex_lite_strip_no(&line, no);
                            re
                        };
                        prog(&format!("正在让模型重排第 {no} 章的任务单…"), 0.2);
                        let (_okt, got, secs, why) =
                            novel::novel_task_ask(&name, &[(no, seed, String::new())]);
                        match got.get(&no) {
                            Some(l) if !l.is_empty() => {
                                let (ok2, msg) = novel::novel_plan_put_line(&name, no, l);
                                (ok2, format!("{msg}（{} 秒）：{l}", secs as i64))
                            }
                            _ => (
                                false,
                                format!(
                                    "模型这次没排出一张合格的任务单（{} 秒），第 {no} 章那一行原样没动。原因：{}",
                                    secs as i64,
                                    if why.is_empty() { "没答出来" } else { &why }
                                ),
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
                                    job_progress(
                                        &label.replace("写下一章", &format!("写《{n1}》")),
                                        pc,
                                    );
                                };
                                novel::novel_write_chapter(
                                    &n1,
                                    &note,
                                    words,
                                    &mut pr,
                                    "",
                                    style_ref,
                                    &|| JOB_CANCEL.load(Ordering::SeqCst),
                                    Some(&|_b: &str, _t: &str, _w: &str| (true, String::new())),
                                    None,
                                    None,
                                    None,
                                )
                            });
                            let h2 = std::thread::spawn(move || {
                                set_env(&p2, port, &m2, ctx);
                                let mut pr = |st: &str, pc: f64| {
                                    let (_, label) = progress::split_phase(st);
                                    job_progress(
                                        &label.replace("写下一章", &format!("写《{n2}》")),
                                        pc,
                                    );
                                };
                                novel::novel_write_chapter(
                                    &n2,
                                    &note2,
                                    words,
                                    &mut pr,
                                    "",
                                    style_ref,
                                    &|| JOB_CANCEL.load(Ordering::SeqCst),
                                    Some(&|_b: &str, _t: &str, _w: &str| (true, String::new())),
                                    None,
                                    None,
                                    None,
                                )
                            });
                            let r1 = h1.join().unwrap_or((false, "线程异常".into()));
                            let r2 = h2.join().unwrap_or((false, "线程异常".into()));
                            (
                                r1.0 && r2.0,
                                format!("《{name}》：{}\n\n《{name2}》：{}", r1.1, r2.1),
                            )
                        }
                    }
                    _ => (false, format!("未知小说任务：{kind}")),
                };
                res
            },
        ));
        let mut res = match run {
            Ok(r) => r,
            Err(e) => (false, format!("任务内部出错，已中断：{}", panic_text(e))),
        };
        if !res.0 {
            let failed_stage = job_state()
                .lock()
                .ok()
                .map(|j| j.stage.trim().to_string())
                .unwrap_or_default();
            if !failed_stage.is_empty() && !failed_stage.starts_with("失败") {
                let prefix = format!("失败阶段：{}", failed_stage);
                if !res.1.contains("失败阶段") {
                    res.1 = if res.1.trim().is_empty() {
                        prefix
                    } else {
                        format!("{}\n{}", prefix, res.1)
                    };
                }
            }
        }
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
        // QCK-293 分段导入暂停＝任务正常结束：busy=false 界面不锁，last_kind 带 novel: 前缀
        // （checkNovelJob 对非 novel:/style: 前缀直接过滤，不带前缀 ▶ 永远出不来）。
        if let Some(stage) = novel::import_paused_stage(&res.1) {
            job_finish(
                true,
                novel::import_gate_label(&stage).to_string(),
                "novel:import_paused",
            );
            return;
        }
        job_finish(res.0, res.1, &format!("novel:{kind2}"));
    });
    ok("已开始")
}

/// QCK-293 只读查询：这本书有没有停在半路的分段导入（`.导入进度.json` 在哪个闸）。
/// 书目录不在/没断点都返回 `paused:false`，绝不报错——GUI 每次进书都要调它。
pub(super) fn novel_import_gate(p: &Value) -> Value {
    let name = p["name"].as_str().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return json!({"ok": false, "msg": "没给书名", "paused": false, "stage": ""});
    }
    let paths = Paths::detect();
    let d = novel::book_dir(&novel_root_of(&paths), &name);
    let fp = d.join(".导入进度.json");
    let stage = std::fs::read_to_string(&fp)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| {
            v.get("stage")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();
    if stage.is_empty() {
        return json!({"ok": true, "paused": false, "stage": ""});
    }
    json!({"ok": true, "paused": true, "stage": stage, "msg": novel::import_gate_label(&stage)})
}

#[cfg(test)]
mod src_guard_tests {
    use super::*;

    #[test]
    fn 原书路径为空与文件不在都给出拒绝文案() {
        let g = src_txt_guard("测试书甲", "   ", "整本重扫").expect("空路径该拒绝");
        assert!(g.contains("没登记原书 txt"), "{g}");
        assert!(g.contains("整本重扫"), "{g}");
        let gone = std::env::temp_dir().join("sb-qck253-确实不存在的原书.txt");
        let _ = std::fs::remove_file(&gone);
        let g2 = src_txt_guard("测试书甲", &gone.display().to_string(), "建人物表")
            .expect("文件不在该拒绝");
        assert!(g2.contains("原书 txt 不在"), "{g2}");
        assert!(g2.contains("旧表一个字节没动"), "{g2}");
        let here =
            std::env::temp_dir().join(format!("sb-qck253-在的原书-{}.txt", std::process::id()));
        std::fs::write(&here, "正文").unwrap();
        assert!(src_txt_guard("测试书甲", &here.display().to_string(), "整本重扫").is_none());
        let _ = std::fs::remove_file(&here);
    }

    /// QCK-295 GUI 回归：暂停语义字段不变（last_kind=novel:import_paused），
    /// 暂停态取消键原位变播放键，▶ 悬停文案与闸名文案按新闸位更新。
    #[test]
    fn 分段导入暂停态界面字段回归() {
        let ui = include_str!("novel_ui.rs");
        assert!(
            ui.contains("\"novel:import_paused\""),
            "暂停收口 last_kind 不许改语义"
        );
        assert!(
            ui.contains("import_resume\" =>")
                && ui.contains(
                    "novel_import_resume(\n                            &nm3,\n                            &mut prog,\n                            &stop,\n                            Some(&bp_cb),\n                            Some(&pd_cb),\n                        )"
                ),
            "续跑分支必须把蓝图与实力维度回调都传给 novel_import_resume"
        );
        let js = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("app/app.js"),
        )
        .expect("app.js 在位");
        assert!(
            js.contains("$('nv-cancel').classList.toggle('hidden', show);"),
            "暂停态必须原位隐藏取消键"
        );
        assert!(
            js.contains("rs.classList.toggle('hidden', !show);"),
            "暂停态必须原位显示播放键"
        );
        assert!(
            js.contains("const gate = gateNameLabel(g.stage);"),
            "闸名文案按 QCK-305 四闸映射（gate_cast/gate_faction/gate_items→其余记忆闸）"
        );
        // QCK-297 缺陷A：跑动期必须清 last 行；import_paused 落定不再重复写 last 行（文案在 stage 行）。
        assert!(
            js.contains("$('nv-job-last').textContent = '';"),
            "busy 分支必须清空 nv-job-last，暂停文案不许挂一整轮"
        );
        assert!(
            js.contains("js.last.ok != null && js.last.kind !== 'novel:import_paused'"),
            "空闲且非暂停收口才写 last 行（与 stage 行去重）"
        );
        assert!(
            js.contains("if (last.kind !== 'novel:import_paused') {"),
            "busy→idle 落定处 import_paused 不再写 last 行，toast 保留"
        );
        let html = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("app/index.html"),
        )
        .expect("index.html 在位");
        assert!(
            html.contains("继续导入（从断点续跑）"),
            "▶ 悬停提示必须改为从断点续跑"
        );
    }
}
