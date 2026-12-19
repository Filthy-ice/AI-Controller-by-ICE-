//! cast_ui
use super::*;

pub(super) fn cast_view(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match cast::load_file(&fp) {
        Some(c) => {
            let c = cast::sanitize_relation_gender(&c).1;
            let (mm, dot, note) = cast::graph_render(&c);
            json!({"ok": true, "cast": c, "mermaid": mm, "dot": dot, "graph_note": note})
        }
        None => fail("读不到这张人物表"),
    }
}

pub(super) fn cast_delete(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (dst, msg) = cast::delete_file(&root, &fp, p["hard"].as_bool().unwrap_or(false));
    json!({"ok": dst.is_some(), "msg": msg})
}

pub(super) fn cast_snap(p: &Value) -> Value {
    let paths = Paths::detect();
    let root = style_root_of(&paths);
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match p["op"].as_str().unwrap_or("") {
        "save" => {
            let (o, m, ts) = cast::snap_save(&fp, p["title"].as_str().unwrap_or(""));
            json!({"ok": o, "msg": m, "ts": ts})
        }
        "list" => json!({"ok": true, "rows": cast::snap_list(&fp)}),
        "restore" => from_pair(cast::snap_restore(
            &root,
            &fp,
            p["ts"].as_str().unwrap_or(""),
        )),
        "delete" => from_pair(cast::snap_delete(
            &root,
            &fp,
            p["ts"].as_str().unwrap_or(""),
            p["hard"].as_bool().unwrap_or(false),
        )),
        _ => fail("未知人物表保存点动作"),
    }
}
