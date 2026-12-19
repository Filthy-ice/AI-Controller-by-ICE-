//! cast::book
use super::*;

// ---------------------------------------------------------------- 工坊这本书的人物表

/// 旧版 `style_cast_book_src`：工坊这本书对应的原始 txt（novel.json 的 src；老书按「导入自 …」找）。
pub fn book_src(novel_root: &Path, style_root: &Path, name: &str) -> Option<PathBuf> {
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
    let base = re.captures(idea).map(|c| c[1].trim().to_string())?;
    let rd = std::fs::read_dir(cast_dir(style_root)).ok()?;
    let mut names: Vec<String> = rd
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for fn_name in names {
        if !fn_name.ends_with(".json") {
            continue;
        }
        let cast = load_file(&cast_dir(style_root).join(&fn_name)).unwrap_or_else(|| json!({}));
        let book = s(&cast, "book");
        if !book.is_empty()
            && Path::new(&book)
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .as_deref()
                == Some(base.as_str())
        {
            return Some(PathBuf::from(book));
        }
    }
    None
}

/// 旧版 `novel_cast_anchor`：导入的书＝原始 txt；自己新建的书＝书目录里只当钥匙用的 `<name>.txt`。
pub fn anchor(novel_root: &Path, style_root: &Path, name: &str) -> Option<PathBuf> {
    if let Some(src) = book_src(novel_root, style_root, name) {
        return Some(src);
    }
    let d = novel::book_dir(novel_root, name);
    if !d.is_dir() {
        return None;
    }
    Some(d.join(format!("{name}.txt")))
}

/// 旧版 `style_cast_fill_sex`：把人物状态.md 的性别灌进表的人记（只在内存里补，不改盘上的表）。
pub fn fill_sex(cast: &mut Value, state_txt: &str) -> usize {
    if !cast.is_object() {
        return 0;
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    for p in novel::state_people(state_txt) {
        let name = s(&p, "name");
        let sx = s(&p, "sex").trim().to_string();
        if !name.is_empty() && !sx.is_empty() {
            sex_of.insert(name, sx.chars().take(6).collect());
        }
    }
    let mut n = 0;
    if let Some(Value::Array(ppl)) = cast.get_mut("people") {
        for p in ppl.iter_mut() {
            if !p.is_object() {
                continue;
            }
            let nm = s(p, "name");
            if let Some(sx) = sex_of.get(&nm) {
                if s(p, "sex") != *sx {
                    p["sex"] = json!(sx);
                    n += 1;
                }
            }
        }
    }
    n
}

/// 旧版 `novel_cast_load`：返回 (钥匙路径, 表)。没建过表＝(路径, None)。
pub fn novel_cast_load(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
) -> (Option<PathBuf>, Option<Value>) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (None, None);
    };
    let mut cast = load(style_root, &a);
    if let Some(c) = cast.as_mut() {
        let d = novel::book_dir(novel_root, name);
        fill_sex(c, &novel::read(&d.join("人物状态.md")));
        *c = sanitize_relation_gender(c).1;
    }
    (Some(a), cast)
}

/// 旧版 `novel_cast_save`
pub fn novel_cast_save(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    cast: &Value,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的目录，人物表没处放"));
    };
    match save(style_root, &a, cast) {
        Ok(_) => (
            true,
            format!(
                "《{name}》人物表已存：{} 人 / {} 条关系",
                arr(cast, "people").len(),
                arr(cast, "edges").len()
            ),
        ),
        Err(e) => (false, e),
    }
}
