//! cast::snapshots
use super::*;

// ---------------------------------------------------------------- 保存点

/// 旧版 `_cast_snap_root`：`.人物/保存点/<表文件哈希>/`
pub fn snap_root(fn_path: &Path) -> PathBuf {
    let dir = fn_path.parent().unwrap_or_else(|| Path::new("."));
    dir.join(SNAP_SUB).join(style::ckpt_key(&abspath(fn_path)))
}

/// 旧版 `cast_snap_save` → (成功?, 说明, ts)。
pub fn snap_save(fn_path: &Path, title: &str) -> (bool, String, String) {
    if !fn_path.is_file() {
        return (
            false,
            format!("表文件已经不在：{}", fn_path.display()),
            String::new(),
        );
    }
    let Some(cast) = load_file(fn_path) else {
        return (
            false,
            format!("表文件读不出来（{}），没存成", fn_path.display()),
            String::new(),
        );
    };
    let ts0 = stamp();
    let root = snap_root(fn_path);
    let mut dst = root.join(&ts0);
    let mut n = 2;
    while dst.exists() {
        dst = root.join(format!("{}-{n}", ts0));
        n += 1;
    }
    if let Err(e) = std::fs::create_dir_all(&dst)
        .and_then(|_| std::fs::copy(fn_path, dst.join("人物表.json")).map(|_| ()))
    {
        return (false, format!("{e}"), String::new());
    }
    let ts = dst
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let sc = cast.get("scan").cloned().unwrap_or_else(|| json!({}));
    // CHG-008 T-005：势力表文件（kind==factions）走同一棵独立保存点树，清单计数按 kind 分流
    // CHG-012 T-001：物品账（kind==items）同机制，计数＝物品行数/事件总数
    let kind = s(&cast, "kind");
    let is_fac = kind == "factions";
    let is_items = kind == "items";
    let (p_n, e_n) = if is_items {
        let ev_n: usize = arr(&cast, "items")
            .iter()
            .map(|r| arr(r, "events").len())
            .sum();
        (arr(&cast, "items").len(), ev_n)
    } else if is_fac {
        (arr(&cast, "factions").len(), arr(&cast, "fedges").len())
    } else {
        (arr(&cast, "people").len(), arr(&cast, "edges").len())
    };
    let man = json!({
        "ts": ts,
        "title": title.trim(),
        "at": stamp_human(),
        "kind": if is_items { "items" } else if is_fac { "factions" } else { "people" },
        "people": p_n,
        "edges": e_n,
        "chars": sc.get("chars").and_then(Value::as_u64).unwrap_or(0),
        "offset": sc.get("offset").and_then(Value::as_u64).unwrap_or(0),
        "done": sc.get("done").and_then(Value::as_bool).unwrap_or(false),
        "book": s(&cast, "book"),
        "key": s(&cast, "key"),
    });
    if let Err(e) = std::fs::write(
        dst.join("manifest.json"),
        serde_json::to_string_pretty(&man).unwrap_or_default(),
    ) {
        return (false, format!("保存点目录建好了但清单写不了：{e}"), ts);
    }
    let t = title.trim();
    let label = if t.is_empty() {
        "（未命名）".to_string()
    } else {
        format!("「{t}」")
    };
    let msg = if is_items {
        format!(
            "物品账保存点 {ts}{label}：{} 件物品 / {} 条事件",
            man["people"], man["edges"]
        )
    } else if is_fac {
        format!(
            "势力表保存点 {ts}{label}：{} 个势力 / {} 条势力关系",
            man["people"], man["edges"]
        )
    } else {
        format!(
            "人物表保存点 {ts}{label}：{} 人 / {} 条关系",
            man["people"], man["edges"]
        )
    };
    (true, msg, ts)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SnapRow {
    pub ts: String,
    pub dir: String,
    pub title: String,
    pub label: String,
    pub at: String,
    pub people: i64,
    pub edges: i64,
    pub chars: u64,
    pub offset: u64,
    pub done: bool,
    pub size: u64,
}

/// 旧版 `cast_snap_list`：这张表的保存点，新的在前。
pub fn snap_list(fn_path: &Path) -> Vec<SnapRow> {
    let root = snap_root(fn_path);
    let Ok(rd) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names.reverse();
    let mut out = Vec::new();
    for ts in names {
        let d = root.join(&ts);
        if !d.is_dir() {
            continue;
        }
        let tf = d.join("人物表.json");
        if !tf.is_file() {
            continue;
        }
        let man: Value = std::fs::read_to_string(d.join("manifest.json"))
            .ok()
            .and_then(|x| serde_json::from_str(&x).ok())
            .filter(|v: &Value| v.is_object())
            .unwrap_or_else(|| json!({}));
        let cast = load_file(&tf).unwrap_or_else(|| json!({}));
        let size = std::fs::metadata(&tf).map(|m| m.len()).unwrap_or(0);
        let kind = s(&cast, "kind");
        let is_fac = kind == "factions";
        let is_items = kind == "items";
        let ppl = man
            .get("people")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| {
                if is_items {
                    arr(&cast, "items").len() as i64
                } else {
                    arr(&cast, if is_fac { "factions" } else { "people" }).len() as i64
                }
            });
        let edg = man.get("edges").and_then(Value::as_i64).unwrap_or_else(|| {
            if is_items {
                arr(&cast, "items")
                    .iter()
                    .map(|r| arr(r, "events").len() as i64)
                    .sum()
            } else {
                arr(&cast, if is_fac { "fedges" } else { "edges" }).len() as i64
            }
        });
        out.push(SnapRow {
            ts: ts.clone(),
            dir: d.display().to_string(),
            title: s(&man, "title"),
            label: s(&man, "label"),
            at: s(&man, "at"),
            people: ppl,
            edges: edg,
            chars: man.get("chars").and_then(Value::as_u64).unwrap_or(0),
            offset: man.get("offset").and_then(Value::as_u64).unwrap_or(0),
            done: man.get("done").and_then(Value::as_bool).unwrap_or(false),
            size,
        });
    }
    out
}

/// 旧版 `cast_snap_restore`：回到某个人物表保存点（当前表留底进回收站/人物表回退剔除）。
pub fn snap_restore(style_root: &Path, fn_path: &Path, ts: &str) -> (bool, String) {
    snap_restore_in(fn_path, ts, style_root)
}

/// [`snap_restore`] 的显式暂存根版：回退前的留底挪进 `trash_root/回收站/人物表回退剔除/`。
pub fn snap_restore_in(fn_path: &Path, ts: &str, trash_root: &Path) -> (bool, String) {
    let snap = snap_root(fn_path).join(ts);
    let tf = snap.join("人物表.json");
    if !tf.is_file() {
        return (
            false,
            format!("人物表保存点 {ts} 已经不在了（被清掉过？重新存一个）"),
        );
    }
    let Some(cast) = load_file(&tf) else {
        return (false, format!("保存点 {ts} 里的人物表读不出来，没回退"));
    };
    let mut rep: Vec<String> = Vec::new();
    let mut keep = String::new();
    if fn_path.is_file() {
        let bak = trash_root
            .join("回收站")
            .join("人物表回退剔除")
            .join(format!(
                "{}_{}.json",
                style::ckpt_key(&abspath(fn_path)),
                stamp()
            ));
        if let Some(dir) = bak.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::copy(fn_path, &bak) {
            return (false, format!("回退中途出错（{e}）"));
        }
        keep = bak.display().to_string();
        rep.push(format!("回退前的表留底在 {keep}"));
    }
    if let Some(dir) = fn_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::copy(&tf, fn_path) {
        let tail = if keep.is_empty() {
            String::new()
        } else {
            format!("；回退前的表留底在 {keep}")
        };
        return (false, format!("回退中途出错（{e}）{tail}"));
    }
    let kind = s(&cast, "kind");
    let is_fac = kind == "factions";
    let is_items = kind == "items";
    let (pn, en) = if is_items {
        let ev_n: usize = arr(&cast, "items")
            .iter()
            .map(|r| arr(r, "events").len())
            .sum();
        (arr(&cast, "items").len(), ev_n)
    } else if is_fac {
        (arr(&cast, "factions").len(), arr(&cast, "fedges").len())
    } else {
        (arr(&cast, "people").len(), arr(&cast, "edges").len())
    };
    let tab = if is_items {
        "物品账"
    } else if is_fac {
        "势力表"
    } else {
        "人物表"
    };
    rep.push(format!(
        "{tab}换回 {pn} {} / {en} {}",
        if is_items {
            "件物品"
        } else if is_fac {
            "个势力"
        } else {
            "人"
        },
        if is_items {
            "条事件"
        } else if is_fac {
            "条势力关系"
        } else {
            "条关系"
        }
    ));
    (true, format!("{tab}已回到保存点 {ts}。{}", rep.join("；")))
}

/// 旧版 `cast_snap_delete`：默认挪进 `root/回收站/人物表保存点/` ＋还原说明；hard 真删。
pub fn snap_delete(style_root: &Path, fn_path: &Path, ts: &str, hard: bool) -> (bool, String) {
    snap_delete_in(fn_path, ts, hard, style_root)
}

/// [`snap_delete`] 的显式暂存根版：软删挪进 `trash_root/回收站/人物表保存点/`。
pub fn snap_delete_in(fn_path: &Path, ts: &str, hard: bool, trash_root: &Path) -> (bool, String) {
    let d = snap_root(fn_path).join(ts);
    if !d.is_dir() {
        return (false, format!("保存点 {ts} 已经不在了"));
    }
    let title = title_of(fn_path, None);
    if hard {
        if let Err(e) = std::fs::remove_dir_all(&d) {
            return (false, format!("{e}"));
        }
        return (true, format!("保存点 {ts} 已彻底删除（没进回收站）"));
    }
    let safe: String = title
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let safe = if safe.is_empty() {
        "表".to_string()
    } else {
        safe
    };
    let base = trash_root
        .join("回收站")
        .join("人物表保存点")
        .join(format!("{safe}.{ts}"));
    let mut dst = base.clone();
    let mut n = 2;
    while dst.exists() {
        dst = PathBuf::from(format!("{}-{n}", base.display()));
        n += 1;
    }
    if let Err(e) = move_path(&d, &dst) {
        return (false, format!("{e}"));
    }
    let note = format!(
        "这是《{title}》人物表在 {ts} 的保存点，{} 被删时挪出来的。\n\n\
要还原就先把它搬回原位置：\n    mv \"{}\" \"{}\"\n",
        stamp_human(),
        dst.display(),
        snap_root(fn_path).join(ts).display()
    );
    let _ = std::fs::write(dst.join("还原说明.txt"), note);
    (
        true,
        format!("保存点 {ts} 已挪进回收站（{}），不是真删", dst.display()),
    )
}
