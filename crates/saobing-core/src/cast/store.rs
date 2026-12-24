//! cast::store
use super::*;

// ---------------------------------------------------------------- 存取

pub fn cast_file(style_root: &Path, path: &Path) -> PathBuf {
    cast_dir(style_root).join(format!("{}.json", style::ckpt_key(path)))
}

/// 旧版 `style_cast_load`：没建过表＝None（不是"建过了但表里没人"）。
pub fn load(style_root: &Path, path: &Path) -> Option<Value> {
    let fn_path = cast_file(style_root, path);
    if !fn_path.is_file() {
        return None;
    }
    load_file(&fn_path)
}

/// 旧版 `style_cast_save`：更新 book/key/title/ts 后写回。
pub fn save(style_root: &Path, path: &Path, cast: &Value) -> Result<PathBuf, String> {
    let clean = sanitize_relation_gender(cast).1;
    let mut m = clean.as_object().cloned().unwrap_or_default();
    let ap = abspath(path);
    m.insert("book".into(), json!(ap.display().to_string()));
    m.insert("key".into(), json!(style::ckpt_key(&ap)));
    m.insert(
        "title".into(),
        json!(
            path.file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default()
        ),
    );
    m.insert("ts".into(), json!(now_ts()));
    let fn_path = cast_file(style_root, path);
    pretty_write(&fn_path, &Value::Object(m))?;
    Ok(fn_path)
}

/// 旧版 `style_cast_load_file`：按表文件本身读（不要求原 txt 还在）。
pub fn load_file(fn_path: &Path) -> Option<Value> {
    let txt = std::fs::read_to_string(fn_path).ok()?;
    let v: Value = serde_json::from_str(&txt).ok()?;
    if v.is_object() { Some(v) } else { None }
}

/// 旧版 `style_cast_save_file`：写回指定表文件（不重算路径）。
pub fn save_file(fn_path: &Path, cast: &Value) -> Result<PathBuf, String> {
    let clean = sanitize_relation_gender(cast).1;
    let mut m = clean.as_object().cloned().unwrap_or_default();
    m.insert("ts".into(), json!(now_ts()));
    pretty_write(fn_path, &Value::Object(m))?;
    Ok(fn_path.to_path_buf())
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CastRow {
    pub file: String,
    pub key: String,
    pub title: String,
    pub book: String,
    pub exists: bool,
    pub people: usize,
    pub edges: usize,
    pub offset: u64,
    pub chars: u64,
    pub done: bool,
    pub schema: Value,
    pub mtime: u64,
}

/// 旧版 `style_cast_list`：库里已经建了表的那几本，新的在前。
pub fn list(style_root: &Path) -> Vec<CastRow> {
    let dir = cast_dir(style_root);
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        let fname = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() || !fname.ends_with(".json") {
            continue;
        }
        let Some(cast) = load_file(&p) else { continue };
        let sc = cast.get("scan").cloned().unwrap_or_else(|| json!({}));
        let bk = s(&cast, "book");
        let mt = std::fs::metadata(&p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let title = {
            let t = s(&cast, "title");
            if !t.is_empty() {
                t
            } else if !bk.is_empty() {
                Path::new(&bk)
                    .file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_default()
            } else {
                fname.clone()
            }
        };
        let key = {
            let k = s(&cast, "key");
            if k.is_empty() {
                fname.trim_end_matches(".json").to_string()
            } else {
                k
            }
        };
        out.push(CastRow {
            file: p.display().to_string(),
            key,
            title,
            exists: !bk.is_empty() && Path::new(&bk).is_file(),
            people: arr(&cast, "people").len(),
            edges: arr(&cast, "edges").len(),
            offset: sc.get("offset").and_then(Value::as_u64).unwrap_or(0),
            chars: sc.get("chars").and_then(Value::as_u64).unwrap_or(0),
            done: sc
                .get("done")
                .map(|v| v.as_bool().unwrap_or(false))
                .unwrap_or(false),
            schema: sc.get("schema").cloned().unwrap_or(Value::Null),
            mtime: mt,
            book: bk,
        });
    }
    out.sort_by(|a, b| b.mtime.cmp(&a.mtime));
    out
}

pub(super) fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if let Some(dir) = dst.parent() {
        std::fs::create_dir_all(dir)?;
    }
    match std::fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) => {
            std::fs::copy(src, dst)?;
            std::fs::remove_file(src)
        }
    }
}

/// 旧版 `style_cast_delete_file`：默认挪进 `root/回收站/人物表.<ts>/` ＋还原说明；hard 真删。
/// 返回 (Some(dst 或 "" 表示真删), 说明)；失败是 (None, 原因)。
pub fn delete_file(style_root: &Path, fn_path: &Path, hard: bool) -> (Option<String>, String) {
    delete_file_in(style_root, fn_path, hard, style_root)
}

/// 工坊那份人物表的存储根＝书目录（书目录里有 `novel.json`，文笔库根没有）。
fn is_book_store(store_root: &Path) -> bool {
    store_root.join("novel.json").is_file()
}

/// [`delete_file`] 的显式暂存根版：软删挪进 `trash_root/回收站/人物表.<ts>/`。
/// 工坊要落 `小说/回收站/`（表在书目录里，挪进书目录等于挪进书自己身上），文笔库沿用原口径。
pub fn delete_file_in(
    store_root: &Path,
    fn_path: &Path,
    hard: bool,
    trash_root: &Path,
) -> (Option<String>, String) {
    if !fn_path.is_file() {
        return (None, format!("表文件已经不在：{}", fn_path.display()));
    }
    let cast = load_file(fn_path).unwrap_or_else(|| json!({}));
    let title = title_of(fn_path, Some(&cast));
    if hard {
        if let Err(e) = std::fs::remove_file(fn_path) {
            return (None, format!("{e}"));
        }
        let snap = snap_root(fn_path);
        if snap.is_dir() {
            let _ = std::fs::remove_dir_all(&snap);
        }
        // CHG-008 T-005：势力表与它的保存点树随人物表一起彻底清账
        let fac_fp = faction_file(fn_path);
        if fac_fp.is_file() {
            let _ = std::fs::remove_file(&fac_fp);
        }
        let fac_snap = snap_root(&fac_fp);
        if fac_snap.is_dir() {
            let _ = std::fs::remove_dir_all(&fac_snap);
        }
        // CHG-012 T-005：物品账与它的保存点树随人物表一起彻底清账
        let it_fp = items_file(fn_path);
        if it_fp.is_file() {
            let _ = std::fs::remove_file(&it_fp);
        }
        let it_snap = snap_root(&it_fp);
        if it_snap.is_dir() {
            let _ = std::fs::remove_dir_all(&it_snap);
        }
        let anchor = s(&cast, "book");
        if !anchor.trim().is_empty() {
            let hr = hist_root(store_root, Path::new(anchor.trim()));
            if hr.is_dir() {
                let _ = std::fs::remove_dir_all(&hr);
            }
        }
        let consequence = if is_book_store(store_root) {
            "写新章时不再按这张表锁人名和辈分；要恢复就在工坊里重新提取一次。"
        } else {
            "这本书的段落现在不再按人筛，检索照旧只按标签走；要恢复就重扫一次。"
        };
        return (
            Some(String::new()),
            format!(
                "《{title}》的整张人物表已彻底删除（连同保存点和历史档，没进回收站）。{consequence}"
            ),
        );
    }
    let base = trash_root
        .join("回收站")
        .join(format!("人物表.{}", stamp()));
    let mut dst = base.clone();
    let mut n = 2;
    while dst.exists() {
        dst = PathBuf::from(format!("{}-{n}", base.display()));
        n += 1;
    }
    if let Err(e) = move_path(fn_path, &dst.join(fn_path.file_name().unwrap())) {
        return (None, format!("{e}"));
    }
    let moved = dst.join(fn_path.file_name().unwrap());
    let note = format!(
        "这是《{title}》那张人物表被删掉时的原地文件（{}）。\n\n\
原位置：{}\n原书：{}\n表里有 {} 个人、{} 条关系。\n\n\
要还原就把它搬回原位置（界面里点「刷新书目」就能看到）：\n    mv \"{}\" \"{}\"\n",
        stamp_human(),
        fn_path.display(),
        {
            let b = s(&cast, "book");
            if b.is_empty() {
                "（表里没记）".to_string()
            } else {
                b
            }
        },
        arr(&cast, "people").len(),
        arr(&cast, "edges").len(),
        moved.display(),
        fn_path.display()
    );
    // CHG-008 T-005：势力表按逐文件挪，势力子树必须随行（含其保存点树），任何删表入口都级联走
    let fac_fp = faction_file(fn_path);
    let mut fac_note = String::new();
    if fac_fp.is_file() {
        let fac_dst = dst.join("势力").join(fac_fp.file_name().unwrap());
        match move_path(&fac_fp, &fac_dst) {
            Ok(()) => {
                fac_note = format!(
                    "\n势力表也在：{}\n要一并还原就搬回去：\n    mv \"{}\" \"{}\"\n",
                    fac_dst.display(),
                    fac_dst.display(),
                    fac_fp.display()
                );
            }
            Err(e) => fac_note = format!("\n⚠ 势力表没挪动（{e}），还在 {}", fac_fp.display()),
        }
    }
    let fac_snap = snap_root(&fac_fp);
    if fac_snap.is_dir() {
        let fs_dst = dst.join("势力保存点");
        match move_path(&fac_snap, &fs_dst) {
            Ok(()) => fac_note.push_str(&format!(
                "势力保存点整树也在：{}\n要还原就搬回：\n    mv \"{}\" \"{}\"\n",
                fs_dst.display(),
                fs_dst.display(),
                fac_snap.display()
            )),
            Err(e) => fac_note.push_str(&format!("；势力保存点没挪动（{e}）")),
        }
    }
    // CHG-012 T-005：物品账（`物品/` 子目录那份）同口径随行挪回收站（含保存点树），任何删表入口都级联走
    let it_fp = items_file(fn_path);
    let mut it_note = String::new();
    if it_fp.is_file() {
        let it_dst = dst.join("物品").join(it_fp.file_name().unwrap());
        match move_path(&it_fp, &it_dst) {
            Ok(()) => {
                it_note = format!(
                    "\n物品账也在：{}\n要一并还原就搬回去：\n    mv \"{}\" \"{}\"\n",
                    it_dst.display(),
                    it_dst.display(),
                    it_fp.display()
                );
            }
            Err(e) => it_note = format!("\n⚠ 物品账没挪动（{e}），还在 {}", it_fp.display()),
        }
    }
    let it_snap = snap_root(&it_fp);
    if it_snap.is_dir() {
        let is_dst = dst.join("物品保存点");
        match move_path(&it_snap, &is_dst) {
            Ok(()) => it_note.push_str(&format!(
                "物品账保存点整树也在：{}\n要还原就搬回：\n    mv \"{}\" \"{}\"\n",
                is_dst.display(),
                is_dst.display(),
                it_snap.display()
            )),
            Err(e) => it_note.push_str(&format!("；物品账保存点没挪动（{e}）")),
        }
    }
    let _ = std::fs::write(
        dst.join("还原说明.txt"),
        format!("{note}{fac_note}{it_note}"),
    );
    let consequence = if is_book_store(store_root) {
        "写新章时不再按这张表锁人名和辈分；要恢复就把它搬回这本书的 .人物/，或者在工坊里重新提取。"
    } else {
        "这本书的段落现在不再按人筛，检索照旧只按标签走；要恢复这张表就把它搬回 .人物/，或者重扫一次。"
    };
    (
        Some(dst.display().to_string()),
        format!(
            "《{title}》的整张人物表已经挪进 {}（不是真删，回收站里有还原说明）。{consequence}",
            dst.display()
        ),
    )
}

pub(super) fn title_of(fn_path: &Path, cast: Option<&Value>) -> String {
    let owned;
    let c = match cast {
        Some(c) => c,
        None => {
            owned = load_file(fn_path).unwrap_or_else(|| json!({}));
            &owned
        }
    };
    let t = s(c, "title").trim().to_string();
    if !t.is_empty() {
        return t;
    }
    let bk = s(c, "book");
    if !bk.is_empty() {
        if let Some(n) = Path::new(&bk).file_name() {
            let n = n.to_string_lossy().into_owned();
            if !n.is_empty() {
                return n;
            }
        }
    }
    fn_path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default()
}
