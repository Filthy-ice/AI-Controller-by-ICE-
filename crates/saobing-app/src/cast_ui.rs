//! cast_ui
use super::*;

/// 这张人物表归谁管：工坊那份在 `<小说根>/<书名>/.人物/` 下 → 存储根＝书目录、暂存根＝小说根；
/// 文笔库那份在 `<文笔库>/.人物/` 下 → 两者都是文笔库根。只看路径形状，不碰文件系统。
pub(super) fn cast_roots(novel_root: &Path, style_root: &Path, file: &Path) -> (PathBuf, PathBuf) {
    let to_style = || (style_root.to_path_buf(), style_root.to_path_buf());
    let dir = match file.parent() {
        Some(d) => d,
        None => return to_style(),
    };
    if dir.file_name().and_then(|x| x.to_str()) != Some(cast::SUB_CAST) {
        return to_style();
    }
    let book = match dir.parent() {
        Some(b) => b,
        None => return to_style(),
    };
    if book == novel_root || !book.starts_with(novel_root) {
        return to_style();
    }
    (book.to_path_buf(), novel_root.to_path_buf())
}

/// CHG-008 T-005：这张工坊书侧表对应哪本书（`<小说根>/<书名>/.人物/*.json`）；文笔库表返回 None。
fn book_side_name(novel_root: &Path, fp: &Path) -> Option<String> {
    let dir = fp.parent()?;
    if dir.file_name().and_then(|x| x.to_str())? != cast::SUB_CAST {
        return None;
    }
    let book = dir.parent()?;
    if book == novel_root || !book.starts_with(novel_root) {
        return None;
    }
    Some(book.file_name()?.to_str()?.to_string())
}

pub(super) fn cast_view(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match cast::load_file(&fp) {
        Some(c) => {
            let c = cast::sanitize_relation_gender(&c).1;
            // mermaid/dot：只画第一关系层；mermaid_all/dot_all：全层（第二/三层虚线＋后缀）。
            let (mm, dot, note) = cast::graph_render(&c);
            let (mm_all, dot_all, _note_all, has_secondary) = cast::graph_render_all(&c);
            // CHG-008 T-005：势力扩展——按当前故事日折叠归属；取不到故事日给 (0,0) 全量折叠。
            let paths = Paths::detect();
            let nr = novel_root_of(&paths);
            let (day, no) = book_side_name(&nr, &fp)
                .and_then(|n| cast::cast_story_clock(&nr, &n))
                .unwrap_or((0, 0));
            let fac = cast::faction_view_block(&fp, &c, day, no);
            // CHG-012 T-004：物品账扩展块——盘上原表＋按当前故事日折叠的展示行（口径同 affil_derived）。
            let it = cast::items_view_block(&fp, day, no);
            // QCK-334：槽位表扩展块——盘上三层＋渲染文本（老书无文件＝空骨架零噪音）。
            let sl = cast::slots_view_block(&fp);
            json!({
                "ok": true, "cast": c,
                "mermaid": mm, "dot": dot, "graph_note": note,
                "mermaid_all": mm_all, "dot_all": dot_all,
                "has_secondary": has_secondary,
                "factions": fac["factions"], "fedges": fac["fedges"],
                "affil_derived": fac["affil_derived"], "affil_events": fac["affil_events"],
                "faction_exists": fac["faction_exists"],
                "faction_note": fac["faction_note"],
                "faction_warnings": fac["faction_warnings"],
                "items": it["items"], "items_current": it["items_current"],
                "items_exists": it["items_exists"], "items_note": it["items_note"],
                "items_warnings": it["items_warnings"],
                // QCK-313：装载只读对账（owner 类型×名字错配警告，不改盘）。
                "items_owner_recheck": it["items_owner_recheck"],
                // QCK-334：槽位三层数据与视图文本（旧前端不收不显，向后兼容）。
                "slots": sl["slots"], "slot_exc": sl["slot_exc"], "slot_occ": sl["slot_occ"],
                "slots_exists": sl["slots_exists"], "slots_note": sl["slots_note"],
                "slots_warnings": sl["slots_warnings"], "slots_view_text": sl["slots_view_text"],
                // QCK-335 REQ-002：重提预览通道——预览文件在＝提议合并表，不在＝null（旧前端不收）。
                "slots_preview": cast::slots_preview_load(&fp).unwrap_or(Value::Null),
                // CHG-008 T-005：把折叠用的故事钟原样回传，前端手动记归属后可按同一时点本地重折。
                "fac_day": day, "fac_no": no
            })
        }
        None => fail("读不到这张人物表"),
    }
}

pub(super) fn cast_delete(p: &Value) -> Value {
    let paths = Paths::detect();
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (store, trash) = cast_roots(&novel_root_of(&paths), &style_root_of(&paths), &fp);
    let (dst, msg) =
        cast::delete_file_in(&store, &fp, p["hard"].as_bool().unwrap_or(false), &trash);
    json!({"ok": dst.is_some(), "msg": msg})
}

pub(super) fn cast_snap(p: &Value) -> Value {
    let paths = Paths::detect();
    let fp0 = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (_store, trash) = cast_roots(&novel_root_of(&paths), &style_root_of(&paths), &fp0);
    // CHG-008 T-005：fac=true → 对这张人物表配对的势力表文件走同一套保存点动作（快照树按文件独立配对）。
    // CHG-012 T-004：it=true → 同机制走配对的物品账文件。
    let fp = if p["fac"].as_bool().unwrap_or(false) {
        cast::faction_file(&fp0)
    } else if p["it"].as_bool().unwrap_or(false) {
        cast::items_file(&fp0)
    } else {
        fp0
    };
    cast_snap_at(p, &fp, &trash)
}

fn cast_snap_at(p: &Value, fp: &Path, trash: &Path) -> Value {
    match p["op"].as_str().unwrap_or("") {
        "save" => {
            let (o, m, ts) = cast::snap_save(&fp, p["title"].as_str().unwrap_or(""));
            json!({"ok": o, "msg": m, "ts": ts})
        }
        "list" => json!({"ok": true, "rows": cast::snap_list(&fp)}),
        "restore" => from_pair(cast::snap_restore_in(
            &fp,
            p["ts"].as_str().unwrap_or(""),
            &trash,
        )),
        "delete" => from_pair(cast::snap_delete_in(
            &fp,
            p["ts"].as_str().unwrap_or(""),
            p["hard"].as_bool().unwrap_or(false),
            &trash,
        )),
        _ => fail("未知人物表保存点动作"),
    }
}

/// CHG-033 T-003：势力去重状态（bound／pending 组／行数）——GUI 徽标与按钮入口都读它。
pub(super) fn faction_dedup_state(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let mut v = cast::dedup_state(&fp);
    v["ok"] = json!(true);
    v
}

/// CHG-033：确认合并／全部拒绝的机械应用（确认前不落任何合并；含物品 owner 回刷）。
pub(super) fn faction_dedup_apply(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let approved: Vec<usize> = p["approved"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_u64().map(|y| y as usize))
                .collect()
        })
        .unwrap_or_default();
    let reject_all = p["reject_all"].as_bool().unwrap_or(false);
    let (okm, msg) = cast::apply_dedup(&fp, &approved, reject_all);
    if okm { ok(msg) } else { fail(msg) }
}

/// CHG-033：清空人物表全部归属事件（机械解绑，改前自动留底）——已绑拒收去重后的补救动作。
pub(super) fn faction_affil_unbind(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (okm, msg) = cast::unbind_all(&fp);
    if okm { ok(msg) } else { fail(msg) }
}

#[cfg(test)]
mod cast_ui_tests {
    use super::*;

    fn roots() -> (PathBuf, PathBuf) {
        (
            PathBuf::from("/home/u/小说"),
            PathBuf::from("/home/u/文笔库"),
        )
    }

    #[test]
    fn 工坊表路径的暂存根是小说根() {
        let (nr, sr) = roots();
        let f = nr.join("测试书甲").join(cast::SUB_CAST).join("ab12.json");
        let (store, trash) = cast_roots(&nr, &sr, &f);
        assert_eq!(store, nr.join("测试书甲"), "存储根＝书目录");
        assert_eq!(trash, nr, "回收站落小说根，不落书目录也不落文笔库");
    }

    #[test]
    fn 文笔库表路径的暂存根是文笔库根() {
        let (nr, sr) = roots();
        let f = sr.join(cast::SUB_CAST).join("ab12.json");
        let (store, trash) = cast_roots(&nr, &sr, &f);
        assert_eq!(store, sr);
        assert_eq!(trash, sr, "沿用文笔库原口径");
    }

    #[test]
    fn 势力保存点动作落在势力文件上() {
        // CHG-008 T-005：fac 路径解析＋save/list/restore 全链走势力文件，不碰人物文件。
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("chg008-snap-fac-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fp = dir.join("表甲.json");
        std::fs::write(
            &fp,
            serde_json::to_vec(&json!({"people": [], "edges": []})).unwrap(),
        )
        .unwrap();
        let facs = json!({ "factions": [{ "name": "势力甲", "aliases": [], "type": "", "parent": "", "desc": "", "n": 0, "cues": [], "src": "手填" }], "fedges": [] });
        cast::faction_save(&fp, &facs).unwrap();
        let ffp = cast::faction_file(&fp);
        assert!(ffp.is_file(), "势力文件应落在同名 势力/ 子目录");
        let trash = dir.join("回收根");
        let r = cast_snap_at(&json!({"op": "save", "title": "手动留底"}), &ffp, &trash);
        assert_eq!(r["ok"], json!(true), "势力表存保存点应成功：{}", r);
        let ts = r["ts"].as_str().unwrap_or_default().to_string();
        let l = cast_snap_at(&json!({"op": "list"}), &ffp, &trash);
        assert_eq!(
            l["rows"].as_array().map(Vec::len),
            Some(1),
            "列表应见保存点：{}",
            l
        );
        let mut facs2 = facs.clone();
        facs2["factions"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "name": "势力乙", "aliases": [], "type": "", "parent": "", "desc": "", "n": 0, "cues": [], "src": "手填" }));
        cast::faction_save(&fp, &facs2).unwrap();
        let b = cast_snap_at(&json!({"op": "restore", "ts": ts}), &ffp, &trash);
        assert_eq!(b["ok"], json!(true), "回导应成功：{}", b);
        let (back, _) = cast::faction_load(&fp);
        assert_eq!(
            back["factions"].as_array().map(Vec::len),
            Some(1),
            "回导后只剩旧行：{}",
            back
        );
        assert_eq!(
            cast_snap_at(&json!({"op": "没这个动作"}), &ffp, &trash)["ok"],
            json!(false),
            "未知动作应失败"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 表不在人物目录下按文笔库兜底() {
        let (nr, sr) = roots();
        let f = PathBuf::from("/tmp/别处.json");
        let (store, trash) = cast_roots(&nr, &sr, &f);
        assert_eq!((store, trash), (sr.clone(), sr));
    }
}
