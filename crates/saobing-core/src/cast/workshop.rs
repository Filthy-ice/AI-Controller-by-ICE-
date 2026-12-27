//! cast::workshop
//!
//! 小说工坊自己那份人物表的存储根＝**书目录**（`<小说根>/<书名>/.人物/`），
//! 与文笔库那份彻底分开：工坊链路的解析**只认工坊本地信息，任何时候都不读、不复制文笔库目录**。
//! 工坊没有表时只给引导文案（去点「给这本书建人物表…」）；旧版「开册一次性迁移文笔库表」已删（QCK-253）。
//! 勾「忽略缓存，重新提取」重导入时，现存的工坊主表与保存点先由 [`stash_for_rebuild`] **挪**进历史（只挪不删）。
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

/// 工坊没有主表时的引导文案（开册／读表都走这里；不再从文笔库复制任何东西）。
fn guide_no_cast(name: &str) -> String {
    format!(
        "《{name}》工坊还没有自己的人物表：点『给这本书建人物表…』整本扫建；\
登记的原书 txt 不在时会明确报错，不会拿文笔库旧表顶替"
    )
}

/// 解析工坊存储根与表钥匙。工坊没有主表时**只给引导文案，绝不从文笔库复制**（QCK-253 砍掉迁移）；
/// 已有 `.人物/` 同样不复制（用户删掉的表不许复活）。纯读取、零副作用、不碰文笔库。
pub fn ensure_report(
    novel_root: &Path,
    _style_root: &Path,
    name: &str,
) -> (Option<(PathBuf, PathBuf)>, Option<String>) {
    let Some(store) = store_root(novel_root, name) else {
        return (
            None,
            Some(format!("《{name}》的书目录不存在，工坊人物表没处放")),
        );
    };
    let Some(anchor) = resolve_anchor(novel_root, &store, name) else {
        return (None, Some(format!("《{name}》找不到工坊人物表的钥匙")));
    };
    if cast_file(&store, &anchor).is_file() {
        // 工坊已有表：纯读取。
        return (Some((store, anchor)), None);
    }
    (Some((store, anchor)), Some(guide_no_cast(name)))
}

/// 勾「忽略缓存，重新提取」重导入前的留底：把工坊现存的**主表 json** 与**保存点整树**
/// **挪**（rename，不是复制）进这本书自己的历史目录 `<书目录>/.人物/历史/<钥匙>/`，随后整本重扫建新表。
///
/// - 主表落成 `重扫前主表.<ts>.json`，符合 [`hist_list`] 的正则，历史界面能列能还原；
/// - 保存点整树落成 `保存点.<ts>/`；
/// - 同一目录追加 `还原说明.txt`（原位置／原书／条数＋两条 mv 还原命令）；
/// - `.人物/` 目录本身保留（「已初始化＝不再迁移」的事实靠它）；
/// - **只挪不删**，且**全程不碰文笔库**。
/// 工坊没有主表＝返回 `None`，且不建任何目录。返回可拼进导入说明的短句。
pub fn stash_for_rebuild(store: &Path, anchor: &Path, name: &str) -> Option<String> {
    let fp = cast_file(store, anchor);
    if !fp.is_file() {
        return None;
    }
    let cast = load_file(&fp).unwrap_or_else(|| json!({}));
    let (people_n, edges_n) = (arr(&cast, "people").len(), arr(&cast, "edges").len());
    let hr = hist_root(store, anchor);
    if let Err(e) = std::fs::create_dir_all(&hr) {
        return Some(format!(
            "⚠ 历史目录建不出来（{e}），《{name}》的旧表原样留在 {} 没挪",
            fp.display()
        ));
    }
    let ts = stamp();
    let mut json_dst = hr.join(format!("重扫前主表.{ts}.json"));
    let mut k = 2usize;
    while json_dst.exists() {
        json_dst = hr.join(format!("重扫前主表.{ts}-{k}.json"));
        k += 1;
    }
    if let Err(e) = move_path(&fp, &json_dst) {
        return Some(format!(
            "⚠ 旧表没挪动（{e}），还在 {}；本轮重扫会盖在它上面",
            fp.display()
        ));
    }
    let snap_src = snap_root(&fp);
    let mut moved_snap: Option<PathBuf> = None;
    let mut snap_warn = String::new();
    if snap_src.is_dir() {
        let mut dst = hr.join(format!("保存点.{ts}"));
        let mut k = 2usize;
        while dst.exists() {
            dst = hr.join(format!("保存点.{ts}-{k}"));
            k += 1;
        }
        match move_path(&snap_src, &dst) {
            Ok(()) => moved_snap = Some(dst),
            Err(e) => snap_warn = format!("；保存点没挪动（{e}），还在 {}", snap_src.display()),
        }
    }
    // CHG-008 T-005：势力子目录（`势力/`）整树随主表挪历史，重扫同轮由建表逻辑重建
    let fac_dir = faction_file(&fp)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let mut moved_fac: Option<PathBuf> = None;
    let mut fac_warn = String::new();
    if fac_dir.is_dir() {
        let mut dst = hr.join(format!("势力.{ts}"));
        let mut k = 2usize;
        while dst.exists() {
            dst = hr.join(format!("势力.{ts}-{k}"));
            k += 1;
        }
        match move_path(&fac_dir, &dst) {
            Ok(()) => moved_fac = Some(dst),
            Err(e) => {
                fac_warn = format!("；势力子树没挪动（{e}），还在 {}", fac_dir.display());
            }
        }
    }
    // CHG-012 T-005：物品子目录（`物品/`）整树随主表挪历史，重扫同轮由物品提取重建
    let it_dir = items_file(&fp)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let mut moved_it: Option<PathBuf> = None;
    let mut it_warn = String::new();
    if it_dir.is_dir() {
        let mut dst = hr.join(format!("物品.{ts}"));
        let mut k = 2usize;
        while dst.exists() {
            dst = hr.join(format!("物品.{ts}-{k}"));
            k += 1;
        }
        match move_path(&it_dir, &dst) {
            Ok(()) => moved_it = Some(dst),
            Err(e) => {
                it_warn = format!("；物品子树没挪动（{e}），还在 {}", it_dir.display());
            }
        }
    }
    let book = {
        let b = s(&cast, "book");
        if b.is_empty() {
            "（表里没记）".to_string()
        } else {
            b
        }
    };
    let snap_line = match &moved_snap {
        Some(d) => format!(
            "保存点整树也在：{}\n    mv \"{}\" \"{}\"",
            d.display(),
            d.display(),
            snap_src.display()
        ),
        None => "（这本书没有保存点目录）".to_string(),
    };
    let fac_line = match &moved_fac {
        Some(d) => format!(
            "势力子树也在：{}\n    mv \"{}\" \"{}\"",
            d.display(),
            d.display(),
            fac_dir.display()
        ),
        None if fac_dir.is_dir() => "（势力子树没挪动）".to_string(),
        None => "（这本书没有势力子树）".to_string(),
    };
    let it_line = match &moved_it {
        Some(d) => format!(
            "物品子树也在：{}\n    mv \"{}\" \"{}\"",
            d.display(),
            d.display(),
            it_dir.display()
        ),
        None if it_dir.is_dir() => "（物品子树没挪动）".to_string(),
        None => "（这本书没有物品子树）".to_string(),
    };
    stash_note(
        &hr,
        &format!(
            "这是《{name}》勾「忽略缓存，重新提取」时被挪开的旧人物表（{}）。\n\n\
原位置：{}\n原书：{}\n表里有 {} 个人、{} 条关系。\n\n\
要还原就把它搬回原位置（界面里点「刷新书目」就能看到）：\n    mv \"{}\" \"{}\"\n{}\n{}\n{}\n\n",
            stamp_human(),
            fp.display(),
            book,
            people_n,
            edges_n,
            json_dst.display(),
            fp.display(),
            snap_line,
            fac_line,
            it_line
        ),
    );
    Some(format!(
        "旧表 {people_n} 人 / {edges_n} 条关系已挪进历史（{}，可还原）{}{}{}",
        json_dst
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default(),
        snap_warn,
        fac_warn,
        it_warn
    ))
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
pub fn read_table(store: &Path, anchor: &Path, _name: &str) -> (PathBuf, Option<Value>) {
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

    /// 开册（工坊无表）时**不再**从文笔库复制任何东西：只给引导文案，且文笔库一个字节都不动。
    #[test]
    fn 开册不再迁移_工坊无表只给引导文案且文笔库一个字节没动() {
        let (nr, sr) = fresh("no-migrate");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书乙.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let sf = save(&sr, &src, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok, m, _ts) = snap_save(&sf, "旧点");
        assert!(ok, "{m}");
        hist_save(&sr, &src, &cast_of(&["人物甲"]), "import");
        let before = tree_bytes(&cast_dir(&sr));
        let mt_before: Vec<(String, std::time::SystemTime)> = std::fs::read_dir(cast_dir(&sr))
            .unwrap()
            .flatten()
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    e.metadata().unwrap().modified().unwrap(),
                )
            })
            .collect();
        assert!(!before.is_empty(), "文笔库该有表＋保存点＋历史");
        let (pair, guide) = ensure_report(&nr, &sr, "测试书甲");
        let (store, anchor) = pair.expect("书目录在就该给出工坊解析结果");
        assert_eq!(store, d);
        assert_eq!(anchor, abspath(&src), "钥匙仍是 meta.src");
        assert!(
            !cast_file(&store, &anchor).is_file(),
            "开册不许把文笔库那张表复制进工坊"
        );
        assert!(
            !d.join(SUB_CAST).exists(),
            "工坊没表时连 `.人物/` 都不该被造出来：{}",
            d.join(SUB_CAST).display()
        );
        let g = guide.expect("无表该给引导文案");
        assert!(g.contains("给这本书建人物表"), "{g}");
        assert!(g.contains("不会拿文笔库旧表顶替"), "{g}");
        assert!(g.contains("原书 txt 不在"), "{g}");
        let (fp, cast) = load_book(&nr, &sr, "测试书甲");
        assert!(fp.is_some(), "路径还是给的：{}", fp.unwrap().display());
        assert!(cast.is_none(), "读表＝没表，而不是顶替成文笔库那张");
        assert_eq!(tree_bytes(&cast_dir(&sr)), before, "文笔库一个字节都不许动");
        let mt_after: Vec<(String, std::time::SystemTime)> = std::fs::read_dir(cast_dir(&sr))
            .unwrap()
            .flatten()
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    e.metadata().unwrap().modified().unwrap(),
                )
            })
            .collect();
        assert_eq!(mt_after.len(), mt_before.len());
        for (n, t) in &mt_before {
            let got = mt_after.iter().find(|(m2, _)| m2 == n).expect(n);
            assert_eq!(&got.1, t, "文笔库 {n} 的 mtime 不许变");
        }
        assert!(sf.is_file(), "文笔库的表不许被搬走");
    }

    #[test]
    fn 已有工坊表时二次解析不读也不写文笔库() {
        let (nr, sr) = fresh("idempotent");
        book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书丙.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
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
        let wf = save(&store, &anchor, &cast_of(&["人物甲"])).unwrap();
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
            "工坊那份就是工坊自己建的那份"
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
    fn 老书只有导入自时工坊建表后只扫工坊目录也能认出钥匙() {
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
        let (store, first) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert!(
            !cast_file(&store, &abspath(&legacy)).is_file(),
            "开册不再把文笔库那张复制进来"
        );
        // 工坊自己按原书路径建过表之后，「导入自」这把钥匙才在工坊目录里认得出
        save(&store, &legacy, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let anchor = resolve_anchor(&nr, &store, "测试书甲").expect("工坊目录里就该认得出");
        assert_eq!(anchor, abspath(&legacy), "钥匙就是「导入自」认出的原书路径");
        assert_ne!(first, anchor, "没建表前只会落在自建书名的兜底钥匙上");
        // 把文笔库表目录整个删掉：工坊侧解析只靠自己就能认出同一把钥匙
        std::fs::remove_dir_all(cast_dir(&sr)).unwrap();
        let again = resolve_anchor(&nr, &store, "测试书甲").expect("工坊目录里就该认得出");
        assert_eq!(again, anchor);
        assert_eq!(
            people_n(load(&store, &again).as_ref()),
            2,
            "解析到的正是工坊自己建的那张表"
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

    /// 勾「忽略缓存」重导入前：主表 json＋保存点整树**挪**进历史，历史列表能列到，能 mv 还原，
    /// `.人物/` 保留（不再迁移的守卫靠它），文笔库一个字节不动。
    #[test]
    fn 重扫前旧表连保存点一起挪进历史且可还原() {
        let (nr, sr) = fresh("stash-rebuild");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书卯.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let style_before = tree_bytes(&cast_dir(&sr));
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲", "人物乙"])).unwrap();
        let (ok, m, _ts) = snap_save(&wf, "改前");
        assert!(ok, "{m}");
        assert!(!snap_list(&wf).is_empty(), "先备好一份保存点");
        let snap_dir = snap_root(&wf);
        let note = stash_for_rebuild(&store, &anchor, "测试书甲").expect("有表就该给出说明");
        assert!(note.contains("2 人 / 1 条关系"), "{note}");
        assert!(note.contains("挪进历史"), "{note}");
        assert!(!wf.is_file(), "主表该被挪走：{}", wf.display());
        assert!(
            !snap_dir.exists(),
            "保存点整树该跟着挪走：{}",
            snap_dir.display()
        );
        assert!(d.join(SUB_CAST).is_dir(), "`.人物/` 要留着当已初始化");
        let rows = hist_list(&store, &anchor);
        let hit = rows
            .iter()
            .find(|(lb, _, _)| lb == "重扫前主表")
            .expect("历史界面要能列到挪开的那张表");
        assert_eq!(people_n(load_file(&hit.2).as_ref()), 2, "列到的正是旧主表");
        let hr = hist_root(&store, &anchor);
        let kept: Vec<String> = std::fs::read_dir(&hr)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            kept.iter().any(|n| n.starts_with("保存点.")),
            "保存点目录要在历史里：{kept:?}"
        );
        let snap_moved = hr.join(
            kept.iter()
                .find(|n| n.starts_with("保存点."))
                .unwrap()
                .as_str(),
        );
        let points: Vec<String> = std::fs::read_dir(&snap_moved)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(!points.is_empty(), "保存点目录跟着挪进历史：{points:?}");
        assert!(
            snap_moved.join(&points[0]).join("人物表.json").is_file(),
            "保存点整树结构不变：{}",
            snap_moved.display()
        );
        let txt = std::fs::read_to_string(hr.join("还原说明.txt")).expect("还原说明");
        assert!(txt.contains("mv \""), "说明要给出 mv 还原命令：{txt}");
        assert!(
            txt.contains(&wf.display().to_string()),
            "说明要给原位置：{txt}"
        );
        assert!(
            txt.contains(&src.display().to_string()),
            "说明要给原书：{txt}"
        );
        assert!(txt.contains("2 个人、1 条关系"), "说明要给条数：{txt}");
        // 只挪不删：搬回原位就是原来那张表
        move_path(&hit.2, &wf).unwrap();
        assert_eq!(people_n(load(&store, &anchor).as_ref()), 2);
        assert_eq!(
            tree_bytes(&cast_dir(&sr)),
            style_before,
            "挪旧表全程不碰文笔库"
        );
    }

    #[test]
    fn 工坊没主表时挪移不给结果也不建任何目录() {
        let (nr, sr) = fresh("stash-empty");
        let d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书辰.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        assert!(stash_for_rebuild(&store, &anchor, "测试书甲").is_none());
        assert!(!d.join(SUB_CAST).exists(), "没表就不该造出 `.人物/`");
    }

    /// CHG-008 T-005：重扫时 `势力/` 子目录整树（含势力保存点）随主表挪历史，还原说明追加势力行。
    #[test]
    fn 重扫把势力子树整棵挪进历史并追加还原说明() {
        let (nr, sr) = fresh("stash-faction");
        let _d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书卯二.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲"])).unwrap();
        let mut facs = json!({
            "kind": "factions",
            "factions": [{"name": "势力甲", "aliases": [], "type": "门派", "parent": "", "desc": ""}],
            "fedges": [],
            "note": "",
        });
        let ffp = faction_save(&wf, &mut facs).unwrap();
        let (ok, m, _ts) = snap_save(&ffp, "势力改前");
        assert!(ok, "{m}");
        let fac_dir = ffp.parent().unwrap().to_path_buf();
        let note = stash_for_rebuild(&store, &anchor, "测试书甲").expect("有表就该给出说明");
        assert!(note.contains("挪进历史"), "{note}");
        assert!(
            !fac_dir.exists(),
            "势力子目录该整棵挪走：{}",
            fac_dir.display()
        );
        let hr = hist_root(&store, &anchor);
        let kept: Vec<String> = std::fs::read_dir(&hr)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        let fac_name = kept
            .iter()
            .find(|n| n.starts_with("势力."))
            .expect("势力子树要进历史目录");
        let fac_moved = hr.join(fac_name);
        assert!(
            fac_moved.join(wf.file_name().unwrap()).is_file(),
            "势力表文件同名随树挪：{fac_moved:?}"
        );
        let txt = std::fs::read_to_string(hr.join("还原说明.txt")).unwrap();
        assert!(txt.contains("势力子树也在"), "还原说明要追加势力行：{txt}");
        assert!(
            txt.contains(&fac_dir.display().to_string()),
            "势力行要给原位置：{txt}"
        );
    }

    /// CHG-008 T-005：逐文件挪的删表路径必须带上势力表与它的独立保存点树；hard 一并清账。
    #[test]
    fn 删工坊表时势力子树随挪_hard连势力一起清() {
        let (nr, sr) = fresh("del-faction-soft");
        let _d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书卯三.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲"])).unwrap();
        let mut facs = json!({"kind": "factions", "factions": [], "fedges": [], "note": ""});
        let ffp = faction_save(&wf, &mut facs).unwrap();
        let (ok, m, _ts) = snap_save(&ffp, "势力改前");
        assert!(ok, "{m}");
        let (dst, msg) = delete_file_in(&store, &wf, false, &nr);
        let dst = PathBuf::from(dst.expect(&msg));
        assert!(!wf.is_file(), "主表已挪：{msg}");
        assert!(!ffp.is_file(), "势力表该随主表一起挪走");
        assert!(
            dst.join("势力").join(ffp.file_name().unwrap()).is_file(),
            "势力表落回收站势力子目录：{dst:?}"
        );
        assert!(
            !snap_root(&ffp).exists(),
            "势力保存点树要挪走：{}",
            snap_root(&ffp).display()
        );
        assert!(
            std::fs::read_dir(dst.join("势力保存点")).is_ok(),
            "势力保存点整树随挪（内含 ts 目录）：{dst:?}"
        );
        let txt = std::fs::read_to_string(dst.join("还原说明.txt")).unwrap();
        assert!(txt.contains("势力表也在"), "还原说明要带势力行：{txt}");
        // hard：势力表与其保存点树一并清账
        let (nr2, sr2) = fresh("del-faction-hard");
        let _d2 = book_dir_of(&nr2, "测试书乙");
        let src2 = sr2.join("导入原书卯四.txt");
        std::fs::write(&src2, "正文").unwrap();
        meta_with_src(&nr2, "测试书乙", &src2);
        let (store2, anchor2) = ensure(&nr2, &sr2, "测试书乙").unwrap();
        let wf2 = save(&store2, &anchor2, &cast_of(&["人物甲"])).unwrap();
        let ffp2 = faction_save(&wf2, &mut facs.clone()).unwrap();
        assert!(snap_save(&ffp2, "留底").0, "势力保存点先备好");
        let (dst2, msg2) = delete_file_in(&store2, &wf2, true, &nr2);
        assert!(dst2.is_some(), "hard 应成功：{msg2}");
        assert!(!ffp2.is_file(), "hard 连势力表一起真删");
        assert!(!snap_root(&ffp2).exists(), "hard 连势力保存点树一起真删");
    }

    /// CHG-012 T-005：删表入口物品账同进退——软删随挪＋还原说明，hard 连账带保存点树清账。
    #[test]
    fn 删工坊表时物品子树随挪_hard连物品账一起清() {
        let (nr, sr) = fresh("del-items-soft");
        let _d = book_dir_of(&nr, "测试书甲");
        let src = sr.join("导入原书卯三.txt");
        std::fs::write(&src, "正文").unwrap();
        meta_with_src(&nr, "测试书甲", &src);
        let (store, anchor) = ensure(&nr, &sr, "测试书甲").unwrap();
        let wf = save(&store, &anchor, &cast_of(&["人物甲"])).unwrap();
        let its = json!({"kind": "items", "items": [{"name": "物品甲", "cat": "器物", "qty0": 1, "holders": ["人物甲"], "pos": "贯穿", "rank": 1, "events": []}]});
        let ifp = items_save(&wf, &its).unwrap();
        let (ok, m, _ts) = snap_save(&ifp, "物品改前");
        assert!(ok, "{m}");
        let (dst, msg) = delete_file_in(&store, &wf, false, &nr);
        let dst = PathBuf::from(dst.expect(&msg));
        assert!(!ifp.is_file(), "物品账该随主表一起挪走：{msg}");
        assert!(
            dst.join("物品").join(ifp.file_name().unwrap()).is_file(),
            "物品账落回收站物品子目录：{dst:?}"
        );
        assert!(!snap_root(&ifp).exists(), "物品保存点树要挪走");
        assert!(
            std::fs::read_dir(dst.join("物品保存点")).is_ok(),
            "物品保存点整树随挪：{dst:?}"
        );
        let txt = std::fs::read_to_string(dst.join("还原说明.txt")).unwrap();
        assert!(txt.contains("物品账也在"), "还原说明要带物品行：{txt}");
        // hard：物品账与其保存点树一并清账
        let (nr2, sr2) = fresh("del-items-hard");
        let _d2 = book_dir_of(&nr2, "测试书乙");
        let src2 = sr2.join("导入原书卯四.txt");
        std::fs::write(&src2, "正文").unwrap();
        meta_with_src(&nr2, "测试书乙", &src2);
        let (store2, anchor2) = ensure(&nr2, &sr2, "测试书乙").unwrap();
        let wf2 = save(&store2, &anchor2, &cast_of(&["人物甲"])).unwrap();
        let ifp2 = items_save(&wf2, &its).unwrap();
        assert!(snap_save(&ifp2, "留底").0, "物品保存点先备好");
        let (dst2, msg2) = delete_file_in(&store2, &wf2, true, &nr2);
        assert!(dst2.is_some(), "hard 应成功：{msg2}");
        assert!(!ifp2.is_file(), "hard 连物品账一起真删");
        assert!(!snap_root(&ifp2).exists(), "hard 连物品保存点树一起真删");
    }

    /// CHG-008 T-005：`scan_book_field` 只扫顶层 `*.json`，势力子目录与其内文件一律不误认。
    #[test]
    fn 扫钥匙不误认势力子目录() {
        let (nr, sr) = fresh("scan-not-faction");
        let store = book_dir_of(&nr, "测试书甲");
        let cd = cast_dir(&store);
        std::fs::create_dir_all(cd.join("势力")).unwrap();
        let src = sr.join("导入原书卯五.txt");
        let base = src.file_name().unwrap().to_string_lossy().to_string();
        std::fs::write(
            cd.join("势力").join("甲.json"),
            json!({"kind": "factions", "book": src.display().to_string(), "factions": [], "fedges": [], "note": "x"}).to_string(),
        )
        .unwrap();
        assert_eq!(
            scan_book_field(&cd, &base),
            None,
            "势力子目录里的 book 对上也不许认（钥匙只认顶层人物表）"
        );
    }
}
