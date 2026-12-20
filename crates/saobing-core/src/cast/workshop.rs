//! cast::workshop
//!
//! 小说工坊自己那份人物表的存储根＝**书目录**（`<小说根>/<书名>/.人物/`），
//! 与文笔库那份彻底分开：工坊链路的解析只认工坊本地信息，
//! 只有「`.人物/` 还不存在＝工坊这份从未初始化」那一次迁移会读文笔库目录，而且只复制不搬走
//! （文笔库那份是段落素材库按人筛的资产，搬走会让素材库立刻失去人物归属）。
use super::*;

/// 工坊这本书的存储根＝书目录；书目录不在就没有工坊表可言（不创建目录）。
pub fn store_root(novel_root: &Path, name: &str) -> Option<PathBuf> {
    let d = novel::book_dir(novel_root, name);
    d.is_dir().then_some(d)
}

/// 只扫这一个表目录，按 `book` 字段找出原书基名等于 `base` 的那条原书路径。
fn scan_book_field(dir: &Path, base: &str) -> Option<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return None;
    };
    let mut names: Vec<String> = rd
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for fn_name in names {
        if !fn_name.ends_with(".json") {
            continue;
        }
        let cast = load_file(&dir.join(&fn_name)).unwrap_or_else(|| json!({}));
        let book = s(&cast, "book");
        if !book.is_empty()
            && Path::new(&book)
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .as_deref()
                == Some(base)
        {
            return Some(PathBuf::from(book));
        }
    }
    None
}

/// 工坊自己的表钥匙：meta 的 `src` 优先 → 工坊表目录里 `book` 字段的「导入自 …」兜底
/// → 自建书 `<书目录>/<书名>.txt`。**不读文笔库目录**（日常解析必须只认工坊那份）。
pub fn resolve_anchor(novel_root: &Path, store: &Path, name: &str) -> Option<PathBuf> {
    let meta = novel::meta(novel_root, name);
    let p = meta
        .get("src")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if !p.is_empty() {
        return Some(abspath(Path::new(&p)));
    }
    let idea = meta.get("idea").and_then(Value::as_str).unwrap_or("");
    let re = Regex::new(r"导入自\s*([^（(\n]+)").unwrap();
    if let Some(base) = re.captures(idea).map(|c| c[1].trim().to_string()) {
        if let Some(found) = scan_book_field(&cast_dir(store), &base) {
            return Some(found);
        }
    }
    store.is_dir().then(|| store.join(format!("{name}.txt")))
}

fn copy_file_atomic(src: &Path, dst: &Path) -> Result<(), String> {
    let Some(dir) = dst.parent() else {
        return Err(format!("目标路径没有父目录：{}", dst.display()));
    };
    std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    let tmp = PathBuf::from(format!("{}.tmp", dst.display()));
    // 先写临时文件再改名：中途失败不会在工坊位置留下半截表。
    if let Err(e) = std::fs::copy(src, &tmp) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("复制 {} 失败：{e}", src.display()));
    }
    match std::fs::rename(&tmp, dst) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(format!("{} 换成正式文件失败：{e}", dst.display()))
        }
    }
}

/// 逐文件复制整棵树；任一条失败即返回说明（源目录只读不动）。返回复制的文件数。
fn copy_dir_tree(src: &Path, dst: &Path) -> Result<usize, String> {
    if !src.is_dir() {
        return Ok(0);
    }
    std::fs::create_dir_all(dst).map_err(|e| format!("建 {} 失败：{e}", dst.display()))?;
    let mut n = 0usize;
    let mut stack: Vec<(PathBuf, PathBuf)> = vec![(src.to_path_buf(), dst.to_path_buf())];
    while let Some((s, d)) = stack.pop() {
        let rd = std::fs::read_dir(&s).map_err(|e| format!("读 {} 失败：{e}", s.display()))?;
        for e in rd {
            let Ok(e) = e else { continue };
            let sp = e.path();
            let dp = d.join(e.file_name());
            if sp.is_dir() {
                std::fs::create_dir_all(&dp)
                    .map_err(|ex| format!("建 {} 失败：{ex}", dp.display()))?;
                stack.push((sp, dp));
                continue;
            }
            copy_file_atomic(&sp, &dp)?;
            n += 1;
        }
    }
    Ok(n)
}

/// 一次性复制迁移：表 json＋保存点整树＋历史整树落进工坊，**文笔库原件一个字节都不动**。
/// 表本体复制失败是 `Err`；保存点/历史没复制全是 `Ok(.., Some(说明))`。
fn migrate(
    store: &Path,
    style_root: &Path,
    anchor: &Path,
) -> Result<(usize, usize, Option<String>), String> {
    let src = cast_file(style_root, anchor);
    if !src.is_file() {
        return Err(format!("文笔库没有这本书的表（{}）", src.display()));
    }
    let dst = cast_file(store, anchor);
    copy_file_atomic(&src, &dst)?;
    let mut note: Option<String> = None;
    let snaps = match copy_dir_tree(&snap_root(&src), &snap_root(&dst)) {
        Ok(n) => n,
        Err(e) => {
            note = Some(format!("表已复制，但保存点没复制全：{e}"));
            0
        }
    };
    let hists = match copy_dir_tree(&hist_root(style_root, anchor), &hist_root(store, anchor)) {
        Ok(n) => n,
        Err(e) => {
            let tail = match note.take() {
                Some(x) => format!("{x}；历史也没复制全：{e}"),
                None => format!("表已复制，但历史没复制全：{e}"),
            };
            note = Some(tail);
            0
        }
    };
    Ok((snaps, hists, note))
}

/// 解析＋（必要时）一次性迁移：返回 (工坊存储根, 工坊表钥匙) 与可诊断说明。
/// 已有工坊表时是纯读取、零副作用、不碰文笔库。
pub fn ensure_report(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
) -> (Option<(PathBuf, PathBuf)>, Option<String>) {
    let Some(store) = store_root(novel_root, name) else {
        return (
            None,
            Some(format!("《{name}》的书目录不存在，工坊人物表没处放")),
        );
    };
    let local = resolve_anchor(novel_root, &store, name);
    if let Some(a) = local.as_ref() {
        if cast_file(&store, a).is_file() {
            // 工坊已有表：纯读取，不碰文笔库。
            return (Some((store, a.clone())), None);
        }
    }
    if cast_dir(&store).exists() {
        // `.人物/` 已在＝这份工坊表初始化过（删表只挪走 json 与保存点/历史，不删这个目录）：
        // 一律不再从文笔库复制，否则用户删掉的表会被迁移复活。
        return match local {
            Some(a) => (Some((store, a)), None),
            None => (None, Some(format!("《{name}》找不到工坊人物表的钥匙"))),
        };
    }
    // 工坊从未初始化：迁移期允许读一次文笔库表目录定位复制源（meta.src 同钥匙 ＋ 老书「导入自」兜底）。
    let mut sources: Vec<PathBuf> = Vec::new();
    for a in local
        .iter()
        .chain(book_src(novel_root, style_root, name).iter())
    {
        if !sources.iter().any(|x| x == a) {
            sources.push(a.clone());
        }
    }
    let mut diag: Option<String> = None;
    for a in sources {
        match migrate(&store, style_root, &a) {
            Ok((_, _, Some(warn))) => return (Some((store.clone(), a)), Some(warn)),
            Ok((_, _, None)) => return (Some((store.clone(), a)), None),
            Err(e) => diag = Some(e),
        }
    }
    match local {
        Some(a) => (Some((store, a)), diag),
        None => (
            None,
            Some(diag.unwrap_or_else(|| format!("《{name}》找不到工坊人物表的钥匙"))),
        ),
    }
}

/// [`ensure_report`] 的取结果版。
pub fn ensure(novel_root: &Path, style_root: &Path, name: &str) -> Option<(PathBuf, PathBuf)> {
    ensure_report(novel_root, style_root, name).0
}

/// 只认工坊本地的解析（存储根＝书目录 ＋ [`resolve_anchor`]），**完全不读文笔库、也不迁移**。
/// 导入链路用它：导入自己会扫建表，把文笔库那张（可能带错年龄的）旧表继承进来＝老换壳复活。
pub fn ensure_local(novel_root: &Path, name: &str) -> Option<(PathBuf, PathBuf)> {
    let store = store_root(novel_root, name)?;
    let anchor = resolve_anchor(novel_root, &store, name)?;
    Some((store, anchor))
}

/// 工坊表文件路径（表还没建时也返回该建在哪）。
pub fn file(novel_root: &Path, style_root: &Path, name: &str) -> Option<PathBuf> {
    let (store, anchor) = ensure(novel_root, style_root, name)?;
    Some(cast_file(&store, &anchor))
}

/// 工坊侧读表：返回 (工坊表文件路径, 表)。没建过表＝(该文件路径, None)。
pub fn load_book(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
) -> (Option<PathBuf>, Option<Value>) {
    let Some((store, anchor)) = ensure(novel_root, style_root, name) else {
        return (None, None);
    };
    let (fp, cast) = read_table(&store, &anchor, name);
    (Some(fp), cast)
}

/// [`load_book`] 的不迁移版：只认工坊本地已有的那张表，绝不从文笔库复制（导入链路用）。
pub fn load_book_local(novel_root: &Path, name: &str) -> (Option<PathBuf>, Option<Value>) {
    let Some((store, anchor)) = ensure_local(novel_root, name) else {
        return (None, None);
    };
    let (fp, cast) = read_table(&store, &anchor, name);
    (Some(fp), cast)
}

/// 读 `store`（＝书目录）里这张表，并按人物状态卡补性别、复核关系性别。
pub fn read_table(store: &Path, anchor: &Path, name: &str) -> (PathBuf, Option<Value>) {
    let fp = cast_file(store, anchor);
    let Some(mut cast) = load_file(&fp) else {
        return (fp, None);
    };
    fill_sex(&mut cast, &novel::read(&store.join("人物状态.md")));
    (fp, Some(sanitize_relation_gender(&cast).1))
}

/// 工坊侧写表。
pub fn save_book(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    cast: &Value,
) -> Result<PathBuf, String> {
    let Some((store, anchor)) = ensure(novel_root, style_root, name) else {
        return Err(format!("《{name}》的书目录不存在，人物表没处放"));
    };
    save(&store, &anchor, cast)
}

/// 工坊侧删表：软删的暂存根＝`trash_root`（工坊一律传小说根），hard 连保存点与历史一起清。
pub fn delete_book(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    hard: bool,
    trash_root: &Path,
) -> (Option<String>, String) {
    let Some((store, anchor)) = ensure(novel_root, style_root, name) else {
        return (None, format!("《{name}》的书目录不存在，没有人物表可删"));
    };
    delete_file_in(&store, &cast_file(&store, &anchor), hard, trash_root)
}

/// 工坊侧历史目录（`<书目录>/.人物/历史/<anchor哈希>/`）。
pub fn hist(store: &Path, anchor: &Path) -> PathBuf {
    hist_root(store, anchor)
}

/// 反查这条原书路径在工坊里属于哪本书：按 meta.src 对上号，或书目录里已有这张表。
/// 只在只拿到路径、拿不到书名的旧入口里用（找不到就返回 None，绝不回落到文笔库根）。
pub fn owner_store(novel_root: &Path, anchor: &Path) -> Option<PathBuf> {
    let ap = abspath(anchor);
    let rd = std::fs::read_dir(novel_root).ok()?;
    let mut names: Vec<String> = Vec::new();
    for e in rd.flatten() {
        if !e.path().is_dir() {
            continue;
        }
        let n = e.file_name().to_string_lossy().into_owned();
        if n == novel::TRASH || n.starts_with('.') {
            continue;
        }
        names.push(n);
    }
    names.sort();
    for n in names {
        let d = novel::book_dir(novel_root, &n);
        let src = novel::meta(novel_root, &n)
            .get("src")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !src.is_empty() && abspath(Path::new(&src)) == ap {
            return Some(d);
        }
        if cast_file(&d, anchor).is_file() {
            return Some(d);
        }
    }
    None
}

#[cfg(test)]
mod workshop_tests {
    use super::*;
    use crate::novel::{Env, novel_list, novel_snap_restore, novel_snap_save, set_env};

    fn fresh(tag: &str) -> (PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "sb-workshop-{}-{:?}-{tag}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        let nr = d.join("小说");
        let sr = d.join("文笔库");
        std::fs::create_dir_all(&nr).unwrap();
        std::fs::create_dir_all(&sr).unwrap();
        (nr, sr)
    }

    fn book_dir_of(nr: &Path, name: &str) -> PathBuf {
        let d = nr.join(name);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn meta_with_src(nr: &Path, name: &str, src: &Path) {
        std::fs::write(
            nr.join(name).join("novel.json"),
            json!({"name": name, "src": src.display().to_string()}).to_string(),
        )
        .unwrap();
    }

    fn cast_of(names: &[&str]) -> Value {
        json!({
            "people": names
                .iter()
                .map(|n| json!({"name": n, "sex": "女", "age": "20岁", "aliases": [], "kinds": [], "n": 1}))
                .collect::<Vec<_>>(),
            "edges": names
                .windows(2)
                .map(|w| json!({"a": w[0], "ar": "姐姐", "b": w[1], "br": "妹妹", "rel": "姐妹", "n": 1, "aa": []}))
                .collect::<Vec<_>>()
        })
    }

    fn people_n(v: Option<&Value>) -> usize {
        v.map(|c| arr(c, "people").len()).unwrap_or(usize::MAX)
    }

    /// 整棵树逐文件字节快照（相对路径→内容），用来断言「一个字节都没动」。
    fn tree_bytes(root: &Path) -> Vec<(String, Vec<u8>)> {
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                out.push((
                    p.strip_prefix(root).unwrap().display().to_string(),
                    std::fs::read(&p).unwrap_or_default(),
                ));
            }
        }
        out.sort();
        out
    }

    fn use_env(nr: &Path, sr: &Path) {
        set_env(Env {
            home: nr.parent().unwrap().to_path_buf(),
            novel_root: nr.to_path_buf(),
            style_root: sr.to_path_buf(),
            logs_dir: nr.join("日志"),
            port: 0,
            model: "local".to_string(),
            ctx: 16384,
        });
    }

    #[test]
    fn 工坊人物表与它的保存点历史都落在书目录里() {
        let (nr, sr) = fresh("paths");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书甲.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").expect("书目录在就该给出工坊存储根");
        assert_eq!(store, d, "工坊存储根就是书目录");
        let f = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        assert!(
            f.starts_with(d.join(SUB_CAST)),
            "表要落书目录：{}",
            f.display()
        );
        let (ok, msg, _ts) = snap_save(&f, "改前");
        assert!(ok, "{msg}");
        assert!(
            snap_root(&f).starts_with(d.join(SUB_CAST)),
            "保存点跟着表走：{}",
            snap_root(&f).display()
        );
        hist_save(&store, &anchor, &cast_of(&["人物甲"]), "ch001");
        assert!(
            hist_root(&store, &anchor).starts_with(d.join(SUB_CAST)),
            "历史跟着工坊根走：{}",
            hist_root(&store, &anchor).display()
        );
        assert!(
            !cast_dir(&sr).join(f.file_name().unwrap()).exists(),
            "工坊建表不该在文笔库落一份"
        );
    }

    #[test]
    fn 迁移是复制_工坊拿到表保存点历史而文笔库一个字节没动() {
        let (nr, sr) = fresh("migrate");
        book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书乙.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok, m, _ts) = snap_save(&sf, "旧点");
        assert!(ok, "{m}");
        hist_save(&sr, &src, &cast_of(&["人物甲"]), "import");
        let before = tree_bytes(&cast_dir(&sr));
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert_eq!(anchor, abspath(&src), "迁移沿用同一把钥匙");
        let wf = cast_file(&store, &anchor);
        assert!(wf.is_file(), "工坊该有表：{}", wf.display());
        assert_eq!(people_n(load(&store, &anchor).as_ref()), 2);
        assert_eq!(
            s(&load(&store, &anchor).unwrap(), "book"),
            src.display().to_string()
        );
        assert!(
            snap_root(&wf).is_dir() && !snap_list(&wf).is_empty(),
            "保存点要跟着复制过来"
        );
        assert_eq!(hist_list(&store, &anchor).len(), 1, "历史要跟着复制过来");
        assert_eq!(tree_bytes(&cast_dir(&sr)), before, "文笔库一个字节都不许动");
        assert!(sf.is_file(), "文笔库的表不许被搬走");
    }

    #[test]
    fn 已有工坊表时二次解析不读也不写文笔库() {
        let (nr, sr) = fresh("idempotent");
        book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书丙.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert!(cast_file(&store, &anchor).is_file());
        // 把文笔库那份改掉再解析：工坊内容既不被盖掉也不被回写
        let mut changed = cast_of(&["人物甲", "人物乙", "人物丙"]);
        changed["people"][0]["age"] = json!("31岁");
        save(&sr, &src, &changed).unwrap();
        let (store2, anchor2) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert_eq!((store2, anchor2), (store.clone(), anchor.clone()));
        let w = load(&store, &anchor).unwrap();
        assert_eq!(arr(&w, "people").len(), 2, "工坊表不许被文笔库的新内容盖掉");
        assert_eq!(s(&w["people"][0], "age"), "20岁");
        assert_eq!(
            people_n(load(&sr, &src).as_ref()),
            3,
            "解析也不许把工坊表回写文笔库"
        );
        // 文笔库表目录整个没了，工坊侧解析照旧：日常解析不依赖文笔库
        std::fs::remove_dir_all(cast_dir(&sr)).unwrap();
        let (store3, anchor3) = ensure(&nr, &sr, "测试书甲").expect("工坊已有表，不该依赖文笔库");
        assert_eq!(people_n(load(&store3, &anchor3).as_ref()), 2);
        assert_eq!((store3, anchor3), (store, anchor));
    }

    #[test]
    fn 工坊侧写表不碰文笔库那份() {
        let (nr, sr) = fresh("isolate-a");
        book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书丁.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲"])).unwrap();
        let before = std::fs::read(&sf).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let mut c2 = load(&store, &anchor).unwrap();
        c2["people"][1]["age"] = json!("27岁");
        save(&store, &anchor, &c2).unwrap();
        assert_eq!(
            std::fs::read(&sf).unwrap(),
            before,
            "工坊写表不许动文笔库那份"
        );
        assert_eq!(people_n(load(&sr, &src).as_ref()), 1);
        assert_eq!(people_n(load(&store, &anchor).as_ref()), 2);
    }

    #[test]
    fn 文笔库侧写表不碰工坊那份() {
        let (nr, sr) = fresh("isolate-b");
        book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书戊.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        save(&sr, &src, &cast_of(&["人物甲"])).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = cast_file(&store, &anchor);
        let before = std::fs::read(&wf).unwrap();
        save(&sr, &src, &cast_of(&["人物甲", "人物乙", "人物丙"])).unwrap();
        assert_eq!(
            std::fs::read(&wf).unwrap(),
            before,
            "文笔库写表不许动工坊那份"
        );
        assert_eq!(
            people_n(load(&store, &anchor).as_ref()),
            1,
            "复制过来的就是当时那份"
        );
        assert_eq!(people_n(load(&sr, &src).as_ref()), 3);
    }

    #[test]
    fn 删书时工坊表随书目录进小说回收站而文笔库那份仍在() {
        let (nr, sr) = fresh("delete-book");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书己.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let style_before = tree_bytes(&cast_dir(&sr));
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        hist_save(&store, &anchor, &cast_of(&["人物甲"]), "ch001");
        // 软删＝整个书目录搬进小说回收站（novel_delete 走的就是这一步）
        let trash = nr.join(novel::TRASH).join("测试书甲.20261220-101010");
        novel::move_path(&d, &trash).unwrap();
        let moved = trash.join(SUB_CAST).join(wf.file_name().unwrap());
        assert!(moved.is_file(), "工坊表要随书目录一起进小说回收站");
        assert!(
            trash
                .join(SUB_CAST)
                .join(HIST_SUB)
                .join(style::ckpt_key(&abspath(&anchor)))
                .is_dir(),
            "历史也跟着书走"
        );
        assert!(!wf.exists(), "书目录搬走了，原位自然没表");
        assert!(sf.is_file(), "文笔库那份仍在原地");
        assert_eq!(
            tree_bytes(&cast_dir(&sr)),
            style_before,
            "删书不许改文笔库一个字节"
        );
        // hard 真删＝整个书目录消失，工坊表跟着没，文笔库那份照旧
        let d2 = book_dir_of(&nr, "测试书乙");
        meta_with_src(&nr, "测试书乙", &src);
        let (store2, anchor2) = ensure(&nr, &sr, "测试书乙").unwrap();
        let wf2 = save(&store2, &anchor2, &cast_of(&["人物甲"])).unwrap();
        std::fs::remove_dir_all(&d2).unwrap();
        assert!(!wf2.exists(), "彻底删书连表一起删");
        assert!(sf.is_file(), "文笔库那份不受工坊删书影响");
    }

    #[test]
    fn 工坊表与保存点删除的暂存根落在小说回收站() {
        let (nr, sr) = fresh("trash-root");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书庚.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok, m, ts1) = snap_save(&wf, "点一");
        assert!(ok, "{m}");
        let (ok2, m2, ts2) = snap_save(&wf, "点二");
        assert!(ok2, "{m2}");
        let (dst, msg) = delete_file_in(&store, &wf, false, &nr);
        let dst = PathBuf::from(dst.expect(&msg));
        assert!(
            dst.starts_with(nr.join("回收站")),
            "暂存要在小说回收站：{}",
            dst.display()
        );
        assert!(!dst.starts_with(&d), "不落书目录里：{}", dst.display());
        assert!(
            !sr.join("回收站").exists(),
            "不落文笔库回收站：{}",
            sr.join("回收站").display()
        );
        let back = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok3, m3) = snap_delete_in(&back, &ts2, false, &nr);
        assert!(ok3, "{m3}");
        assert!(
            m3.contains(&nr.join("回收站").display().to_string()),
            "保存点暂存说明要指到小说回收站：{m3}"
        );
        assert!(!snap_list(&back).iter().any(|r| r.ts == ts2));
        let (ok4, m4) = snap_restore_in(&back, &ts1, &nr);
        assert!(ok4, "{m4}");
        assert!(
            nr.join("回收站").join("人物表回退剔除").is_dir(),
            "回退留底也要落小说回收站"
        );
        assert!(
            !sr.join("回收站").exists(),
            "工坊的表操作全程不碰文笔库回收站"
        );
        assert!(sf.is_file(), "删工坊表不动文笔库原件");
    }

    #[test]
    fn 老书只有导入自时迁移后只扫工坊目录也能认出钥匙() {
        let (nr, sr) = fresh("legacy");
        let d = book_dir_of(&nr, "测试书甲");
        let legacy = sr.join("原书堆").join("导入原书辛.txt");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, "正文").unwrap();
        std::fs::write(
            d.join("novel.json"),
            json!({"name": "测试书甲", "idea": "导入自 导入原书辛.txt（GBK 编码，1234 字）"})
                .to_string(),
        )
        .unwrap();
        save(&sr, &legacy, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert_eq!(anchor, abspath(&legacy), "迁移沿用原书路径当钥匙");
        // 把文笔库表目录整个删掉：工坊侧解析只靠自己就能认出同一把钥匙
        std::fs::remove_dir_all(cast_dir(&sr)).unwrap();
        let again = resolve_anchor(&nr, &store, "测试书甲").expect("工坊目录里就该认得出");
        assert_eq!(again, anchor);
        assert_eq!(
            people_n(load(&store, &again).as_ref()),
            2,
            "解析到的正是复制过来那张表"
        );
        assert_eq!(
            s(&load(&store, &again).unwrap(), "book"),
            legacy.display().to_string()
        );
    }

    #[test]
    fn 书目列表不把工坊人物表当章节或字数() {
        let (nr, sr) = fresh("list");
        let d = book_dir_of(&nr, "测试书甲");
        std::fs::create_dir_all(d.join("章节")).unwrap();
        std::fs::write(d.join("章节").join("第001章·开场.md"), "a".repeat(30)).unwrap();
        let src = sr.join("导入原书壬.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        use_env(&nr, &sr);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let rows = novel_list();
        let row = rows.iter().find(|r| r["name"] == "测试书甲").unwrap();
        assert_eq!(row["chapters"], json!(1), "章节数只数 章节/*.md");
        assert_eq!(
            row["words"],
            json!(10),
            "字数＝30 字节÷3，不含人物表那份 json"
        );
        assert_eq!(novel::chapters(&nr, "测试书甲").len(), 1);
    }

    #[test]
    fn 整本书保存点带着工坊人物表一起存一起还原() {
        let (nr, sr) = fresh("snap-book");
        let d = book_dir_of(&nr, "测试书甲");
        std::fs::write(d.join("设定卡.md"), "# 设定卡\n\n世界：测试\n").unwrap();
        std::fs::create_dir_all(d.join("章节")).unwrap();
        std::fs::write(d.join("章节").join("第001章·开场.md"), "正文一\n").unwrap();
        let src = sr.join("导入原书癸.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        use_env(&nr, &sr);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok, msg, ts) = novel_snap_save("测试书甲", "手动", "");
        assert!(ok, "{msg}");
        assert!(msg.contains("人物表"), "存点消息要看得见人物表：{msg}");
        let snap_dir = d.join("保存点").join(&ts);
        assert!(
            snap_dir.join(SUB_CAST).is_dir(),
            "保存点里要有 .人物/：{}",
            snap_dir.display()
        );
        // 存完之后工坊表变了，回档要回到存点那一刻那份
        save(&store, &anchor, &cast_of(&["人物甲"])).unwrap();
        assert_eq!(people_n(load(&store, &anchor).as_ref()), 1);
        let (rok, rmsg) = novel_snap_restore("测试书甲", &ts, false);
        assert!(rok, "{rmsg}");
        assert!(rmsg.contains("人物表"), "{rmsg}");
        assert_eq!(
            people_n(load(&store, &anchor).as_ref()),
            2,
            "回档要把工坊表换回存点那一刻那份"
        );
        assert!(
            d.join(novel::TRASH)
                .join("回退剔除")
                .join(&ts)
                .join("人物表")
                .is_dir(),
            "被换下来的现表要留底"
        );
    }

    /// 工坊表被删（软删/真删）后重新解析：不许再从文笔库复制回来＝删掉的表不复活。
    fn assert_deleted_table_stays_gone(hard: bool) {
        let tag = if hard {
            "no-revive-hard"
        } else {
            "no-revive-soft"
        };
        let (nr, sr) = fresh(tag);
        let _d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书子.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let style_before = tree_bytes(&cast_dir(&sr));
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        assert!(wf.is_file());
        snap_save(&wf, "改前").0;
        hist_save(&store, &anchor, &cast_of(&["人物甲"]), "ch001");
        let (dst, msg) = delete_book(&nr, &sr, "测试书甲", hard, &nr);
        assert!(dst.is_some(), "删表失败：{msg}");
        assert!(!wf.is_file(), "表文件该不在了");
        assert!(
            cast_dir(&store).is_dir(),
            "删表只挪走表，`.人物/` 目录该留着当「已初始化」的事实"
        );
        // 再开这本书：既不复制回来，也不报错说没钥匙
        let (store2, anchor2) = ensure(&nr, &sr, "测试书甲").expect("书目录在就该给出工坊解析结果");
        assert_eq!((store2, anchor2), (store.clone(), anchor.clone()));
        assert!(
            !cast_file(&store, &anchor).is_file(),
            "删掉的工坊表不许从文笔库复活"
        );
        assert_eq!(people_n(load(&store, &anchor).as_ref()), usize::MAX);
        // 不迁移入口同样不给表，且不会顺手造出文件
        let (s3, a3) = ensure_local(&nr, "测试书甲").unwrap();
        assert_eq!((s3, a3), (store.clone(), anchor.clone()));
        assert!(!cast_file(&store, &anchor).is_file());
        assert_eq!(
            tree_bytes(&cast_dir(&sr)),
            style_before,
            "文笔库一个字节都不许动"
        );
        assert!(sf.is_file(), "文笔库那张表是本单迁移的源，删工坊表碰不到它");
    }

    #[test]
    fn 软删工坊表后重新打开不复活() {
        assert_deleted_table_stays_gone(false);
    }

    #[test]
    fn 真删工坊表后重新打开不复活() {
        assert_deleted_table_stays_gone(true);
    }

    #[test]
    fn 人物目录已存在但表不在时不再迁移() {
        let (nr, sr) = fresh("no-migrate-when-inited");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书丑.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let style_before = tree_bytes(&cast_dir(&sr));
        // 工坊初始化过（`.人物/` 在）但从没成功建表
        std::fs::create_dir_all(d.join(SUB_CAST)).unwrap();
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert_eq!(store, d);
        assert!(
            !cast_file(&store, &anchor).is_file(),
            "已初始化就不许复制文笔库那张表"
        );
        let entries: Vec<String> = std::fs::read_dir(d.join(SUB_CAST))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(entries.is_empty(), "目录里不该多出任何文件：{entries:?}");
        assert_eq!(
            tree_bytes(&cast_dir(&sr)),
            style_before,
            "文笔库一个字节都不许动"
        );
    }

    #[test]
    fn 导入用的不迁移入口只给路径不造文件() {
        let (nr, sr) = fresh("local-only");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书寅.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let style_before = tree_bytes(&cast_dir(&sr));
        let (store, anchor) = ensure_local(&nr, "测试书甲").expect("书目录在就该给出钥匙");
        assert_eq!(store, d, "存储根＝书目录");
        assert_eq!(anchor, abspath(&src), "沿用 meta.src 这把钥匙");
        assert!(
            !cast_file(&store, &anchor).is_file(),
            "不迁移入口不许把文笔库那张表复制进来"
        );
        assert!(!d.join(SUB_CAST).exists(), "也不许顺手建出 .人物/ 目录");
        let (fp, cast) = load_book_local(&nr, "测试书甲");
        assert_eq!(fp, Some(cast_file(&store, &anchor)), "读表返回工坊侧路径");
        assert!(cast.is_none(), "工坊没表＝None，而不是拿文笔库那张顶替");
        assert_eq!(
            tree_bytes(&cast_dir(&sr)),
            style_before,
            "文笔库一个字节都不许动"
        );
        assert!(sf.is_file());
    }
}
