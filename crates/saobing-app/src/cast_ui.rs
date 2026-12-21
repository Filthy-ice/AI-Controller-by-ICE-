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

pub(super) fn cast_view(p: &Value) -> Value {
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    match cast::load_file(&fp) {
        Some(c) => {
            let c = cast::sanitize_relation_gender(&c).1;
            // mermaid/dot：只画第一关系层；mermaid_all/dot_all：全层（第二/三层虚线＋后缀）。
            let (mm, dot, note) = cast::graph_render(&c);
            let (mm_all, dot_all, _note_all, has_secondary) = cast::graph_render_all(&c);
            json!({
                "ok": true, "cast": c,
                "mermaid": mm, "dot": dot, "graph_note": note,
                "mermaid_all": mm_all, "dot_all": dot_all,
                "has_secondary": has_secondary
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
    let fp = PathBuf::from(p["file"].as_str().unwrap_or(""));
    let (_store, trash) = cast_roots(&novel_root_of(&paths), &style_root_of(&paths), &fp);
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
    fn 表不在人物目录下按文笔库兜底() {
        let (nr, sr) = roots();
        let f = PathBuf::from("/tmp/别处.json");
        let (store, trash) = cast_roots(&nr, &sr, &f);
        assert_eq!((store, trash), (sr.clone(), sr));
    }
}
