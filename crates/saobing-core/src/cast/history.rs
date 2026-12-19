//! cast::history
use super::*;

// ---------------------------------------------------------------- 回退用历史

/// 旧版 `_cast_hist_root`：`.人物/历史/<表文件哈希>/`
pub fn hist_root(style_root: &Path, anchor: &Path) -> PathBuf {
    cast_dir(style_root)
        .join(HIST_SUB)
        .join(style::ckpt_key(&abspath(anchor)))
}

/// 旧版 `cast_hist_save`：留一份「并这一章之前」的整张表；空表也存 {}。
pub fn hist_save(style_root: &Path, anchor: &Path, cast: &Value, label: &str) -> String {
    let root = hist_root(style_root, anchor);
    let _ = std::fs::create_dir_all(&root);
    let ts = stamp();
    let mut dst = root.join(format!("{label}.{ts}.json"));
    let mut n = 2;
    while dst.exists() {
        dst = root.join(format!("{label}.{ts}-{n}.json"));
        n += 1;
    }
    let body = serde_json::to_string_pretty(cast).unwrap_or_else(|_| "{}".into());
    let _ = std::fs::write(&dst, body);
    dst.display().to_string()
}

/// 旧版 `cast_hist_list`：[(标签, 时间戳, 路径)]，按 (时间戳, 同秒序号) 从早到晚。
pub fn hist_list(style_root: &Path, anchor: &Path) -> Vec<(String, String, PathBuf)> {
    let root = hist_root(style_root, anchor);
    let Ok(rd) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let re = Regex::new(r"^(.+)\.(\d{8}-\d{6})(?:-(\d+))?\.json$").unwrap();
    let mut rows: Vec<((String, u64), String, PathBuf)> = Vec::new();
    for e in rd.flatten() {
        let fname = e.file_name().to_string_lossy().into_owned();
        if let Some(c) = re.captures(&fname) {
            let ts = c[2].to_string();
            let seq = c
                .get(3)
                .and_then(|m| m.as_str().parse::<u64>().ok())
                .unwrap_or(1);
            rows.push(((ts, seq), c[1].to_string(), e.path()));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter()
        .map(|((ts, _n), lb, p)| (lb, ts, p))
        .collect()
}

/// 旧版 `cast_hist_pick`：这个标签最早的那一份。
pub fn hist_pick(style_root: &Path, anchor: &Path, label: &str) -> Option<PathBuf> {
    hist_list(style_root, anchor)
        .into_iter()
        .find(|(lb, _, _)| lb == label)
        .map(|(_, _, p)| p)
}

pub(super) fn stash_note(stash: &Path, txt: &str) {
    let _ = std::fs::create_dir_all(stash);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(stash.join("还原说明.txt"))
    {
        use std::io::Write;
        let _ = f.write_all(txt.as_bytes());
    }
}

/// 旧版 `cast_restore_snap`：把 fn 还原成 snap_path 那一份；现在这张先挪进 stash。
pub fn restore_snap(fn_path: &Path, snap_path: &Path, stash: &Path, why: &str) -> (bool, String) {
    let Some(snap) = load_file(snap_path) else {
        return (
            false,
            format!(
                "回退用的那一份读不出来（{}），人物表没动",
                snap_path.display()
            ),
        );
    };
    let had = load_file(fn_path).unwrap_or_else(|| json!({}));
    let mut moved = String::new();
    let mut moved_path: Option<PathBuf> = None;
    if fn_path.is_file() {
        let _ = std::fs::create_dir_all(stash);
        let base_name = fn_path
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut dst = stash.join(&base_name);
        let stem = base_name.trim_end_matches(".json").to_string();
        let mut k = 2;
        while dst.exists() {
            dst = stash.join(format!("{stem}-{k}.json"));
            k += 1;
        }
        if let Err(e) = move_path(fn_path, &dst) {
            return (false, format!("{e}"));
        }
        moved = dst.display().to_string();
        moved_path = Some(dst);
    }
    if snap.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        stash_note(
            stash,
            &format!(
                "{why}（{}）。\n还原到的那时候这本书还没有表，所以这张表被撤掉了；要拿回来就把 {} 搬回 {}。\n\n",
                stamp_human(),
                if moved.is_empty() {
                    "（原来没有表）"
                } else {
                    &moved
                },
                fn_path.display()
            ),
        );
        return (
            true,
            format!(
                "人物表撤掉了（还原到的那时候这本书还没建表）{}",
                if moved.is_empty() {
                    String::new()
                } else {
                    format!("；原来那张在 {moved}")
                }
            ),
        );
    }
    if let Err(e) = save_file(fn_path, &snap) {
        if let Some(mp) = &moved_path {
            let _ = move_path(mp, fn_path);
        }
        return (false, format!("还原人物表写盘失败：{e}"));
    }
    stash_note(
        stash,
        &format!(
            "{why}（{}）。\n被换下来的那张表是 {}，要拿回来就把它搬回 {}。\n\n",
            stamp_human(),
            if moved.is_empty() {
                "（原来没有表）"
            } else {
                &moved
            },
            fn_path.display()
        ),
    );
    (
        true,
        format!(
            "{} 人 / {} 条关系 → 还原成 {} 人 / {} 条关系{}",
            arr(&had, "people").len(),
            arr(&had, "edges").len(),
            arr(&snap, "people").len(),
            arr(&snap, "edges").len(),
            if moved.is_empty() {
                String::new()
            } else {
                format!("；被换下来的那张在 {moved}")
            }
        ),
    )
}

/// 旧版 `_cast_hist_retire`：用完了的历史档挪进同一个回收站目录。
pub fn hist_retire(paths: &[PathBuf], stash: &Path) {
    for p in paths {
        let _ = std::fs::create_dir_all(stash);
        if let Some(name) = p.file_name() {
            let _ = move_path(p, &stash.join(name));
        }
    }
}

/// 旧版 `cast_rollback_chapter`：删了第 n 章，把那一章并进来的人和关系撤掉。
/// 没有历史档就什么都不动（不猜）。返回要拼进提示的说明（可能为空）。
pub fn rollback_chapter(novel_root: &Path, style_root: &Path, name: &str, n: u64) -> String {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return String::new();
    };
    let label = format!("ch{n:03}");
    let Some(snap) = hist_pick(style_root, &a, &label) else {
        return String::new();
    };
    let d = novel::book_dir(novel_root, name);
    if !d.is_dir() {
        return String::new();
    }
    let stash = d.join("回收站").join("人物表回退剔除");
    let fn_path = cast_file(style_root, &a);
    let (ok, msg) = restore_snap(
        &fn_path,
        &snap,
        &stash,
        &format!("《{name}》删掉第 {n} 章，人物表还原成并这一章之前的那份"),
    );
    if !ok {
        return format!("\n⚠ 人物表没回退：{msg}");
    }
    let olds: Vec<PathBuf> = hist_list(style_root, &a)
        .into_iter()
        .filter(|(lb, _, _)| *lb == label)
        .map(|(_, _, p)| p)
        .collect();
    hist_retire(&olds, &stash);
    format!("\n人物表跟着回退了：{msg}")
}
