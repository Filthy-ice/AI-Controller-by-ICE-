//! 人物表（文笔库 `.人物/`）与人物关系：小说工坊与文笔库共用。
//! 口径照旧版 `llama-console.py:16371-18914`（12-15 现文件 `0ff66ad8`）。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

use crate::novel;
use crate::style;

pub const SUB_CAST: &str = ".人物";
pub const SNAP_SUB: &str = "保存点";
pub const HIST_SUB: &str = "历史";
/// 表的口径号：1＝一人只存一个身份、边不分头；2＝多身份＋边带角色头
pub const SCHEMA: u64 = 2;
pub const DEIXIS: &str = "这那他它该此某哪";

pub fn generic() -> &'static HashSet<&'static str> {
    static G: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        [
            "她", "他", "它", "我", "你", "您", "俩人", "两人", "二人", "对方",
            "那人", "那个人", "这个女人", "那个男人", "这女人", "那女人", "男人",
            "女人", "女孩", "男孩", "姑娘", "少年", "少女", "少妇", "人妻",
        ]
        .into_iter()
        .collect()
    })
}

pub fn kin() -> &'static HashSet<&'static str> {
    static K: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        [
            "爸爸", "妈妈", "父亲", "母亲", "女儿", "儿子", "丈夫", "妻子", "老婆",
            "老公", "哥哥", "姐姐", "弟弟", "妹妹", "爷爷", "奶奶", "公公", "婆婆",
            "儿媳", "女婿", "叔叔", "阿姨", "舅舅", "姑姑", "嫂子", "小姨",
        ]
        .into_iter()
        .collect()
    })
}

pub fn cast_dir(style_root: &Path) -> PathBuf {
    style_root.join(SUB_CAST)
}

pub fn abspath(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stamp() -> String {
    let out = std::process::Command::new("date").arg("+%Y%m%d-%H%M%S").output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

fn stamp_human() -> String {
    let out = std::process::Command::new("date").arg("+%Y-%m-%d %H:%M:%S").output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[])
}

fn str_arr(v: &Value, k: &str) -> Vec<String> {
    arr(v, k).iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect()
}

fn i64_of(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn pretty_write(path: &Path, v: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    let text = serde_json::to_string_pretty(v).map_err(|e| format!("序列化失败：{e}"))?;
    std::fs::write(&tmp, text).map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))
}

// ---------------------------------------------------------------- 称呼判定

/// 旧版 `_cast_short`：去空白截前 n 个字。
pub fn cast_short(s: &str, n: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    t.chars().take(n).collect()
}

/// 旧版 `_cast_is_generic`：空、整词在通用表里、指示词＋通用词（那个女人／这少妇）。
pub fn is_generic(name: &str) -> bool {
    let n = cast_short(name, 12);
    if n.is_empty() || generic().contains(n.as_str()) {
        return true;
    }
    let chars: Vec<char> = n.chars().collect();
    if chars.len() >= 3 && DEIXIS.contains(chars[0]) {
        let rest: String = chars[1..].iter().collect();
        let rest_after: String = chars[2..].iter().collect();
        if generic().contains(rest.as_str()) || generic().contains(rest_after.as_str())
            || kin().contains(rest.as_str()) || kin().contains(rest_after.as_str())
        {
            return true;
        }
    }
    false
}

/// 旧版 `_cast_is_kin`：「爸爸／妈妈／女儿」这类关系称呼。
pub fn is_kin(name: &str) -> bool {
    kin().contains(cast_short(name, 12).as_str())
}

/// 旧版 `style_cast_kin_notes`：表里靠关系称呼撑起来的那几行，把歧义报出来。
pub fn kin_notes(cast: &Value, text: &str) -> Vec<String> {
    let mut notes = Vec::new();
    for p in people(cast) {
        let mut terms: Vec<String> = vec![s(p, "name")];
        terms.extend(str_arr(p, "aliases"));
        let kin_terms: Vec<String> = terms.into_iter().filter(|t| !t.is_empty() && is_kin(t)).collect();
        if kin_terms.is_empty() {
            continue;
        }
        let hits: i64 = if !text.is_empty() {
            kin_terms.iter().map(|t| text.matches(t.as_str()).count() as i64).sum()
        } else {
            i64_of(p, "hits")
        };
        notes.push(format!(
            "「{}」是按字面匹配的称呼，全书出现 {} 次——书里要是有第二个同样叫这个的，\
这些段落都会算他在场；要么在那行改成书里的姓名，要么删掉这行",
            kin_terms.join("、"),
            hits
        ));
    }
    notes
}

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
    let mut m = cast.as_object().cloned().unwrap_or_default();
    let ap = abspath(path);
    m.insert("book".into(), json!(ap.display().to_string()));
    m.insert("key".into(), json!(style::ckpt_key(&ap)));
    m.insert("title".into(), json!(path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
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
    let mut m = cast.as_object().cloned().unwrap_or_default();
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
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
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
                Path::new(&bk).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()
            } else {
                fname.clone()
            }
        };
        let key = {
            let k = s(&cast, "key");
            if k.is_empty() { fname.trim_end_matches(".json").to_string() } else { k }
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
            done: sc.get("done").map(|v| v.as_bool().unwrap_or(false)).unwrap_or(false),
            schema: sc.get("schema").cloned().unwrap_or(Value::Null),
            mtime: mt,
            book: bk,
        });
    }
    out.sort_by(|a, b| b.mtime.cmp(&a.mtime));
    out
}

fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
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

/// 旧版 `style_cast_delete_file`：默认挪进 `文笔库/回收站/人物表.<ts>/` ＋还原说明；hard 真删。
/// 返回 (Some(dst 或 "" 表示真删), 说明)；失败是 (None, 原因)。
pub fn delete_file(style_root: &Path, fn_path: &Path, hard: bool) -> (Option<String>, String) {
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
        let anchor = s(&cast, "book");
        if !anchor.trim().is_empty() {
            let hr = hist_root(style_root, Path::new(anchor.trim()));
            if hr.is_dir() {
                let _ = std::fs::remove_dir_all(&hr);
            }
        }
        return (
            Some(String::new()),
            format!(
                "《{title}》的整张人物表已彻底删除（连同保存点和历史档，没进回收站）。\
这本书的段落现在不再按人筛，检索照旧只按标签走；要恢复就重扫一次。"
            ),
        );
    }
    let base = style_root.join("回收站").join(format!("人物表.{}", stamp()));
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
            if b.is_empty() { "（表里没记）".to_string() } else { b }
        },
        arr(&cast, "people").len(),
        arr(&cast, "edges").len(),
        moved.display(),
        fn_path.display()
    );
    let _ = std::fs::write(dst.join("还原说明.txt"), note);
    (
        Some(dst.display().to_string()),
        format!(
            "《{title}》的整张人物表已经挪进 {}（不是真删，回收站里有还原说明）。\
这本书的段落现在不再按人筛，检索照旧只按标签走；要恢复这张表就把它搬回 .人物/，或者重扫一次。",
            dst.display()
        ),
    )
}

fn title_of(fn_path: &Path, cast: Option<&Value>) -> String {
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
    fn_path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------------------------------------------------------------- 保存点

/// 旧版 `_cast_snap_root`：`.人物/保存点/<表文件哈希>/`
pub fn snap_root(fn_path: &Path) -> PathBuf {
    let dir = fn_path.parent().unwrap_or_else(|| Path::new("."));
    dir.join(SNAP_SUB).join(style::ckpt_key(&abspath(fn_path)))
}

/// 旧版 `cast_snap_save` → (成功?, 说明, ts)。
pub fn snap_save(fn_path: &Path, title: &str) -> (bool, String, String) {
    if !fn_path.is_file() {
        return (false, format!("表文件已经不在：{}", fn_path.display()), String::new());
    }
    let Some(cast) = load_file(fn_path) else {
        return (false, format!("表文件读不出来（{}），没存成", fn_path.display()), String::new());
    };
    let ts0 = stamp();
    let root = snap_root(fn_path);
    let mut dst = root.join(&ts0);
    let mut n = 2;
    while dst.exists() {
        dst = root.join(format!("{}-{n}", ts0));
        n += 1;
    }
    if let Err(e) = std::fs::create_dir_all(&dst).and_then(|_| std::fs::copy(fn_path, dst.join("人物表.json")).map(|_| ())) {
        return (false, format!("{e}"), String::new());
    }
    let ts = dst.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    let sc = cast.get("scan").cloned().unwrap_or_else(|| json!({}));
    let man = json!({
        "ts": ts,
        "title": title.trim(),
        "at": stamp_human(),
        "people": arr(&cast, "people").len(),
        "edges": arr(&cast, "edges").len(),
        "chars": sc.get("chars").and_then(Value::as_u64).unwrap_or(0),
        "offset": sc.get("offset").and_then(Value::as_u64).unwrap_or(0),
        "done": sc.get("done").and_then(Value::as_bool).unwrap_or(false),
        "book": s(&cast, "book"),
        "key": s(&cast, "key"),
    });
    if let Err(e) = std::fs::write(dst.join("manifest.json"), serde_json::to_string_pretty(&man).unwrap_or_default()) {
        return (false, format!("保存点目录建好了但清单写不了：{e}"), ts);
    }
    let t = title.trim();
    let label = if t.is_empty() { "（未命名）".to_string() } else { format!("「{t}」") };
    (
        true,
        format!("人物表保存点 {ts}{label}：{} 人 / {} 条关系", man["people"], man["edges"]),
        ts,
    )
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
    let Ok(rd) = std::fs::read_dir(&root) else { return Vec::new() };
    let mut names: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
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
        let ppl = man.get("people").and_then(Value::as_i64).unwrap_or(arr(&cast, "people").len() as i64);
        let edg = man.get("edges").and_then(Value::as_i64).unwrap_or(arr(&cast, "edges").len() as i64);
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
    let snap = snap_root(fn_path).join(ts);
    let tf = snap.join("人物表.json");
    if !tf.is_file() {
        return (false, format!("人物表保存点 {ts} 已经不在了（被清掉过？重新存一个）"));
    }
    let Some(cast) = load_file(&tf) else {
        return (false, format!("保存点 {ts} 里的人物表读不出来，没回退"));
    };
    let mut rep: Vec<String> = Vec::new();
    let mut keep = String::new();
    if fn_path.is_file() {
        let bak = style_root.join("回收站").join("人物表回退剔除").join(format!(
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
        let tail = if keep.is_empty() { String::new() } else { format!("；回退前的表留底在 {keep}") };
        return (false, format!("回退中途出错（{e}）{tail}"));
    }
    rep.push(format!(
        "人物表换回 {} 人 / {} 条关系",
        arr(&cast, "people").len(),
        arr(&cast, "edges").len()
    ));
    (true, format!("人物表已回到保存点 {ts}。{}", rep.join("；")))
}

/// 旧版 `cast_snap_delete`：默认挪进 `文笔库/回收站/人物表保存点/` ＋还原说明；hard 真删。
pub fn snap_delete(style_root: &Path, fn_path: &Path, ts: &str, hard: bool) -> (bool, String) {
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
    let safe = if safe.is_empty() { "表".to_string() } else { safe };
    let base = style_root.join("回收站").join("人物表保存点").join(format!("{safe}.{ts}"));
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
    (true, format!("保存点 {ts} 已挪进回收站（{}），不是真删", dst.display()))
}

// ---------------------------------------------------------------- 回退用历史

/// 旧版 `_cast_hist_root`：`.人物/历史/<表文件哈希>/`
pub fn hist_root(style_root: &Path, anchor: &Path) -> PathBuf {
    cast_dir(style_root).join(HIST_SUB).join(style::ckpt_key(&abspath(anchor)))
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
    let Ok(rd) = std::fs::read_dir(&root) else { return Vec::new() };
    let re = Regex::new(r"^(.+)\.(\d{8}-\d{6})(?:-(\d+))?\.json$").unwrap();
    let mut rows: Vec<((String, u64), String, PathBuf)> = Vec::new();
    for e in rd.flatten() {
        let fname = e.file_name().to_string_lossy().into_owned();
        if let Some(c) = re.captures(&fname) {
            let ts = c[2].to_string();
            let seq = c.get(3).and_then(|m| m.as_str().parse::<u64>().ok()).unwrap_or(1);
            rows.push(((ts, seq), c[1].to_string(), e.path()));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter().map(|((ts, _n), lb, p)| (lb, ts, p)).collect()
}

/// 旧版 `cast_hist_pick`：这个标签最早的那一份。
pub fn hist_pick(style_root: &Path, anchor: &Path, label: &str) -> Option<PathBuf> {
    hist_list(style_root, anchor).into_iter().find(|(lb, _, _)| lb == label).map(|(_, _, p)| p)
}

fn stash_note(stash: &Path, txt: &str) {
    let _ = std::fs::create_dir_all(stash);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(stash.join("还原说明.txt")) {
        use std::io::Write;
        let _ = f.write_all(txt.as_bytes());
    }
}

/// 旧版 `cast_restore_snap`：把 fn 还原成 snap_path 那一份；现在这张先挪进 stash。
pub fn restore_snap(fn_path: &Path, snap_path: &Path, stash: &Path, why: &str) -> (bool, String) {
    let Some(snap) = load_file(snap_path) else {
        return (false, format!("回退用的那一份读不出来（{}），人物表没动", snap_path.display()));
    };
    let had = load_file(fn_path).unwrap_or_else(|| json!({}));
    let mut moved = String::new();
    let mut moved_path: Option<PathBuf> = None;
    if fn_path.is_file() {
        let _ = std::fs::create_dir_all(stash);
        let base_name = fn_path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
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
                if moved.is_empty() { "（原来没有表）" } else { &moved },
                fn_path.display()
            ),
        );
        return (
            true,
            format!(
                "人物表撤掉了（还原到的那时候这本书还没建表）{}",
                if moved.is_empty() { String::new() } else { format!("；原来那张在 {moved}") }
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
            if moved.is_empty() { "（原来没有表）" } else { &moved },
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
            if moved.is_empty() { String::new() } else { format!("；被换下来的那张在 {moved}") }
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
    let Some(a) = anchor(novel_root, style_root, name) else { return String::new() };
    let label = format!("ch{n:03}");
    let Some(snap) = hist_pick(style_root, &a, &label) else { return String::new() };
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

// ---------------------------------------------------------------- 人、别称、身份、关系

/// 旧版 `style_cast_people`
pub fn people(cast: &Value) -> Vec<&Value> {
    arr(cast, "people").iter().collect()
}

/// 旧版 `style_cast_aliases`：名字本身＋书里别的叫法（去空白、≥2 字、去重）。
/// 没标 `generic: true` 的默认滤掉通用称呼。
pub fn aliases(p: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut raw: Vec<String> = vec![s(p, "name")];
    raw.extend(str_arr(p, "aliases"));
    for a in raw {
        let a: String = a.chars().filter(|c| !c.is_whitespace()).collect();
        if a.chars().count() >= 2 && !out.contains(&a) {
            out.push(a);
        }
    }
    if p.get("generic").and_then(Value::as_bool).unwrap_or(false) {
        return out;
    }
    out.into_iter().filter(|a| !generic().contains(a.as_str())).collect()
}

/// 旧版 `style_cast_generic_skipped`
pub fn generic_skipped(cast: &Value) -> Vec<String> {
    let mut back: Vec<String> = Vec::new();
    for p in people(cast) {
        let mut raw: Vec<String> = vec![s(p, "name")];
        raw.extend(str_arr(p, "aliases"));
        for a in raw {
            let a: String = a.chars().filter(|c| !c.is_whitespace()).collect();
            if a.chars().count() >= 2 && generic().contains(a.as_str()) {
                let nm = s(p, "name");
                back.push(format!("{a}（属于 {}）", if nm.is_empty() { "?" } else { &nm }));
            }
        }
    }
    back.sort();
    back.dedup();
    back
}

/// 旧版 `style_cast_who`：这一段里出现了谁的称呼（纯字面匹配）。→ (人名, 匹配到的称呼)
pub fn who(text: &str, cast: &Value) -> (Vec<String>, Vec<String>) {
    let t = style::norm(text);
    let mut who_names: Vec<String> = Vec::new();
    let mut hit: Vec<String> = Vec::new();
    for p in people(cast) {
        for a in aliases(p) {
            if !a.is_empty() && t.contains(a.as_str()) {
                let nm = {
                    let n = s(p, "name");
                    if n.is_empty() { a.clone() } else { n }
                };
                if !who_names.contains(&nm) {
                    who_names.push(nm);
                }
                if !hit.contains(&a) {
                    hit.push(a.clone());
                }
                break;
            }
        }
    }
    (who_names, hit)
}

/// 旧版 `_cast_klist`：身份可以写好几个（按 、，,；;｜/／\n 拆，不含空白）。
pub fn klist(raw: &str) -> Vec<String> {
    let sep = Regex::new(r"[、，,；;｜/／\n]+").unwrap();
    let han = Regex::new(r"[\u{4e00}-\u{9fff}]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for x in sep.split(raw) {
        let p: String = x.chars().filter(|c| !c.is_whitespace()).collect::<String>().chars().take(8).collect();
        if !p.is_empty() && p != "不明" && han.is_match(&p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out.truncate(5);
    out
}

/// 旧版 `_cast_groups`：并组那一步交回的是 [[标准名, [写法…]], …]。
pub fn groups(text: &str) -> Vec<Value> {
    let t = Regex::new(r"(?s)```(?:json)?|```").unwrap().replace_all(text, "").trim().to_string();
    let Some(i) = t.find('[') else { return Vec::new() };
    let Some(j) = t.rfind(']') else { return Vec::new() };
    if j <= i {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(&t[i..=j]) {
        Ok(Value::Array(a)) => a,
        _ => Vec::new(),
    }
}

/// 旧版 `style_person_kinds`：表里 kinds ＋ 他在各条关系里充当的角色。
pub fn person_kinds(cast: &Value, name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in people(cast) {
        if s(p, "name") != name {
            continue;
        }
        let mut ks: Vec<String> = str_arr(p, "kinds");
        if ks.is_empty() {
            let k = s(p, "kind");
            if !k.is_empty() {
                ks.push(k);
            }
        }
        for k in ks {
            let k: String = k.chars().filter(|c| !c.is_whitespace()).collect();
            if !k.is_empty() && k != "不明" && !out.contains(&k) {
                out.push(k);
            }
        }
    }
    for e in all_edges(cast) {
        if s(&e, "a") == name {
            let ar = cast_short(&s(&e, "ar"), 8);
            if !out.contains(&ar) {
                out.push(ar);
            }
        }
        if s(&e, "b") == name {
            let br = cast_short(&s(&e, "br"), 8);
            if !out.contains(&br) {
                out.push(br);
            }
        }
    }
    out.into_iter().filter(|x| !x.is_empty()).collect()
}

/// 旧版 `_cast_derive_roles`：中间人—两头两条边能不能推出一头关系。
pub fn derive_roles(mrx: &str, rx: &str, mry: &str, ry: &str) -> Option<(String, String, String)> {
    let is_child = |x: &str| x == "儿子" || x == "女儿";
    let is_parent = |x: &str| x == "父亲" || x == "母亲";
    if is_child(rx) && is_child(ry) && is_parent(mrx) && is_parent(mry) {
        if rx == "女儿" && ry == "女儿" {
            return Some(("姐妹".into(), "姐妹".into(), "姐妹".into()));
        }
        if rx == "儿子" && ry == "儿子" {
            return Some(("兄弟".into(), "兄弟".into(), "兄弟".into()));
        }
        return Some(("兄弟姐妹".into(), "兄弟姐妹".into(), "兄弟姐妹".into()));
    }
    if is_parent(rx) && is_child(mrx) && is_parent(mry) && is_child(ry) {
        let mat = mrx == "女儿";
        let x2 = match (rx, mat) {
            ("父亲", false) => "爷爷",
            ("母亲", false) => "奶奶",
            ("父亲", true) => "外公",
            ("母亲", true) => "外婆",
            _ => unreachable!(),
        };
        let y2 = match (ry, mat) {
            ("儿子", false) => "孙子",
            ("女儿", false) => "孙女",
            ("儿子", true) => "外孙",
            ("女儿", true) => "外孙女",
            _ => unreachable!(),
        };
        return Some(("祖孙".into(), x2.into(), y2.into()));
    }
    if is_parent(rx) && is_child(mrx) && (mry == "丈夫" || mry == "妻子") && (ry == "丈夫" || ry == "妻子") {
        if mry == "妻子" {
            return Some(("岳婿".into(), if rx == "父亲" { "岳父".into() } else { "岳母".into() }, "女婿".into()));
        }
        return Some(("婆媳".into(), if rx == "父亲" { "公公".into() } else { "婆婆".into() }, "儿媳".into()));
    }
    None
}

/// 旧版 `style_cast_derive`：两跳关系（A—M—B），只推角色组合说得死的那几类。
pub fn derive(cast: &Value) -> Vec<Value> {
    let people_names: Vec<String> = people(cast).into_iter().map(|p| s(p, "name")).filter(|n| !n.is_empty()).collect();
    let names: HashSet<String> = people_names.iter().cloned().collect();
    let mut order: Vec<String> = Vec::new();
    let mut links: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
    let push_link = |m: &str, t: (String, String, String), order: &mut Vec<String>, links: &mut HashMap<String, Vec<(String, String, String)>>| {
        if !links.contains_key(m) {
            order.push(m.to_string());
        }
        links.entry(m.to_string()).or_default().push(t);
    };
    for e in arr(cast, "edges") {
        let a = s(e, "a");
        let b = s(e, "b");
        if !names.contains(&a) || !names.contains(&b) || a == b {
            continue;
        }
        let ar = cast_short(&s(e, "ar"), 8);
        let br = cast_short(&s(e, "br"), 8);
        push_link(&b, (a.clone(), ar.clone(), br.clone()), &mut order, &mut links);
        push_link(&a, (b.clone(), br, ar), &mut order, &mut links);
    }
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for m in &order {
        let Some(ls) = links.get(m) else { continue };
        for i in 0..ls.len() {
            let (a, ra, rm1) = (&ls[i].0, &ls[i].1, &ls[i].2);
            for j in i + 1..ls.len() {
                let (b, rb, rm2) = (&ls[j].0, &ls[j].1, &ls[j].2);
                if a == b {
                    continue;
                }
                let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
                let key = (m.clone(), pair);
                if seen.contains(&key) {
                    continue;
                }
                let got = derive_roles(rm1, ra, rm2, rb).map(|(r, x, y)| (r, x, y)).or_else(|| {
                    derive_roles(rm2, rb, rm1, ra).map(|(r, x, y)| (r, y, x))
                });
                let Some((rel, ar2, br2)) = got else { continue };
                seen.insert(key);
                out.push(json!({"a": a, "ar": ar2, "b": b, "br": br2, "rel": rel, "via": m, "derived": 2}));
            }
        }
    }
    out
}

/// 旧版 `style_cast_all_edges`：直接边在前，推出来的在后。
pub fn all_edges(cast: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = arr(cast, "edges").to_vec();
    out.extend(derive(cast));
    out
}

/// 旧版 `style_cast_rel_rows`：关系表里跟这个词有关的边 → [(A 的称呼组, B 的称呼组)]。
pub fn rel_rows(cast: &Value, rel: &str) -> Vec<(Vec<String>, Vec<String>)> {
    let w = style::norm(rel);
    let mut idx: HashMap<String, Vec<String>> = HashMap::new();
    for p in people(cast) {
        let nm = s(p, "name");
        if nm.is_empty() {
            continue;
        }
        let mut al = aliases(p);
        if al.is_empty() {
            al.push(nm.clone());
        }
        idx.insert(nm, al);
    }
    let mut rows = Vec::new();
    for e in all_edges(cast) {
        let r = style::norm(&s(&e, "rel"));
        if w.is_empty() || r.is_empty() || (!r.contains(w.as_str()) && !w.contains(r.as_str())) {
            continue;
        }
        let a = s(&e, "a");
        let b = s(&e, "b");
        if let (Some(x), Some(y)) = (idx.get(&a), idx.get(&b)) {
            rows.push((x.clone(), y.clone()));
        }
    }
    rows
}

/// 旧版 `style_cast_kinds`：身份（人妻／少女／母亲…）落到人名。
pub fn kinds(cast: &Value, kinds_want: &[String]) -> Vec<String> {
    let want: Vec<String> = kinds_want
        .iter()
        .map(|k| k.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .filter(|k| !k.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    for p in people(cast) {
        let raw_name = s(p, "name");
        let nm = if !raw_name.is_empty() {
            raw_name.clone()
        } else {
            aliases(p).into_iter().next().unwrap_or_default()
        };
        if nm.is_empty() {
            continue;
        }
        let ks: Vec<String> = person_kinds(cast, &raw_name).into_iter().map(|x| style::norm(&x)).collect();
        let hit = want.iter().any(|w| {
            !w.is_empty() && ks.iter().any(|k| !k.is_empty() && (k.contains(w.as_str()) || w.contains(k.as_str())))
        });
        if hit && !out.contains(&nm) {
            out.push(nm);
        }
    }
    out
}

/// 旧版 `_cast_roster_line`：把册子里已有的人名和别称拼成一句，喂给认人的模型。
pub fn roster_line(cast: &Value, limit: usize) -> String {
    let mut items: Vec<String> = Vec::new();
    for p in people(cast) {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let mut als: Vec<String> = Vec::new();
        for a in str_arr(p, "aliases") {
            let a = cast_short(&a, 12);
            if !a.is_empty() && a != nm && !als.contains(&a) {
                als.push(a);
            }
        }
        if als.is_empty() {
            items.push(nm);
        } else {
            items.push(format!("{nm}（{}）", als.into_iter().take(8).collect::<Vec<_>>().join("、")));
        }
        if items.len() >= limit {
            break;
        }
    }
    if items.is_empty() {
        return String::new();
    }
    format!(
        "这本书的人物表里已经有这些人：{}。同一个人就算这一段里写法不一样，也照册子里的写法报，别当新的人再报一遍。",
        items.join("；")
    )
}

// ---------------------------------------------------------------- 工坊这本书的人物表

/// 旧版 `style_cast_book_src`：工坊这本书对应的原始 txt（novel.json 的 src；老书按「导入自 …」找）。
pub fn book_src(novel_root: &Path, style_root: &Path, name: &str) -> Option<PathBuf> {
    let meta = novel::meta(novel_root, name);
    let p = meta.get("src").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if !p.is_empty() {
        return Some(abspath(Path::new(&p)));
    }
    let idea = meta.get("idea").and_then(Value::as_str).unwrap_or("");
    let re = Regex::new(r"导入自\s*([^（(\n]+)").unwrap();
    let base = re.captures(idea).map(|c| c[1].trim().to_string())?;
    let rd = std::fs::read_dir(cast_dir(style_root)).ok()?;
    let mut names: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    for fn_name in names {
        if !fn_name.ends_with(".json") {
            continue;
        }
        let cast = load_file(&cast_dir(style_root).join(&fn_name)).unwrap_or_else(|| json!({}));
        let book = s(&cast, "book");
        if !book.is_empty() && Path::new(&book).file_name().map(|x| x.to_string_lossy().into_owned()).as_deref() == Some(base.as_str()) {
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
pub fn novel_cast_load(novel_root: &Path, style_root: &Path, name: &str) -> (Option<PathBuf>, Option<Value>) {
    let Some(a) = anchor(novel_root, style_root, name) else { return (None, None) };
    let mut cast = load(style_root, &a);
    if let Some(c) = cast.as_mut() {
        let d = novel::book_dir(novel_root, name);
        fill_sex(c, &novel::read(&d.join("人物状态.md")));
    }
    (Some(a), cast)
}

/// 旧版 `novel_cast_save`
pub fn novel_cast_save(novel_root: &Path, style_root: &Path, name: &str, cast: &Value) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的目录，人物表没处放"));
    };
    match save(style_root, &a, cast) {
        Ok(_) => (
            true,
            format!("《{name}》人物表已存：{} 人 / {} 条关系", arr(cast, "people").len(), arr(cast, "edges").len()),
        ),
        Err(e) => (false, e),
    }
}

// ---------------------------------------------------------------- 并表、称呼方向兜底

/// 旧版 `cast_union`：同名的人合一行（别称/身份/依据取并集），关系按「关系词＋两头」去重。
/// 只增不减。旧边同对甲乙同对角色时继承 aa。
pub fn union(base: &Value, extra: &Value) -> Value {
    let mut people: HashMap<String, Value> = HashMap::new();
    let mut people_order: Vec<String> = Vec::new();
    for src in [base, extra] {
        for p in children_people(src) {
            let nm = cast_short(&s(&p, "name"), 12);
            if nm.is_empty() {
                continue;
            }
            if !people.contains_key(&nm) {
                people.insert(
                    nm.clone(),
                    json!({"name": nm, "sex": "", "aliases": [], "kinds": [], "age": "", "cues": [], "n": 0}),
                );
                people_order.push(nm.clone());
            }
            let q = people.get_mut(&nm).unwrap();
            let n0 = q.get("n").and_then(Value::as_i64).unwrap_or(0);
            q["n"] = json!(n0 + i64_of(&p, "n"));
            for al in str_arr(&p, "aliases") {
                if !al.is_empty() && !q["aliases"].as_array().unwrap().iter().any(|x| x.as_str() == Some(al.as_str())) {
                    q["aliases"].as_array_mut().unwrap().push(json!(al));
                }
            }
            let mut ks: Vec<String> = str_arr(&p, "kinds");
            if ks.is_empty() {
                let k = s(&p, "kind");
                if !k.is_empty() {
                    ks.push(k);
                }
            }
            for kd in ks {
                if !kd.is_empty() && !q["kinds"].as_array().unwrap().iter().any(|x| x.as_str() == Some(kd.as_str())) {
                    q["kinds"].as_array_mut().unwrap().push(json!(kd));
                }
            }
            if !q["kinds"].as_array().unwrap().is_empty() {
                q["kind"] = q["kinds"][0].clone();
            }
            for c in str_arr(&p, "cues") {
                if !c.is_empty()
                    && !q["cues"].as_array().unwrap().iter().any(|x| x.as_str() == Some(c.as_str()))
                    && q["cues"].as_array().unwrap().len() < 3
                {
                    q["cues"].as_array_mut().unwrap().push(json!(c));
                }
            }
            if !s(&p, "age").is_empty() && s(q, "age").is_empty() {
                q["age"] = p["age"].clone();
            }
            let sx = s(&p, "sex").trim().to_string();
            if (sx == "男" || sx == "女") && s(q, "sex").trim().is_empty() {
                q["sex"] = json!(sx);
            }
            for k2 in ["kin", "hits", "generic", "at"] {
                if let Some(v) = p.get(k2) {
                    if !v.is_null() && q.get(k2).map(|q2| q2.is_null()).unwrap_or(true) {
                        q[k2] = v.clone();
                    }
                }
            }
        }
    }
    let mut edges_map: HashMap<String, Value> = HashMap::new();
    let mut edges_order: Vec<String> = Vec::new();
    for src in [base, extra] {
        for e in arr(src, "edges") {
            let a = cast_short(&s(e, "a"), 12);
            let b = cast_short(&s(e, "b"), 12);
            let rel = cast_short(&s(e, "rel"), 8);
            if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
                continue;
            }
            let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
            let k = format!("{rel}|{pair}");
            if !edges_map.contains_key(&k) {
                let ar = s(e, "ar");
                let br = s(e, "br");
                let mut carry_aa: Vec<Value> = Vec::new();
                let mut carry_ba: Vec<Value> = Vec::new();
                for qv in edges_map.values() {
                    if s(qv, "a") == a && s(qv, "b") == b && s(qv, "ar") == ar && s(qv, "br") == br {
                        carry_aa = arr(qv, "aa").to_vec();
                        carry_ba = arr(qv, "ba").to_vec();
                        break;
                    }
                }
                let mut nv = json!({"a": a, "b": b, "rel": rel, "n": 0, "cues": [], "ar": ar, "br": br, "aa": carry_aa, "ba": carry_ba});
                if let Some(at) = e.get("at") {
                    if !at.is_null() {
                        nv["at"] = at.clone();
                    }
                }
                edges_map.insert(k.clone(), nv);
                edges_order.push(k.clone());
            }
            let q = edges_map.get_mut(&k).unwrap();
            let n0 = q.get("n").and_then(Value::as_i64).unwrap_or(0);
            q["n"] = json!(n0 + i64_of(e, "n"));
            for k2 in ["ar", "br", "at"] {
                let ev = s(e, k2);
                if !ev.is_empty() && s(q, k2).is_empty() {
                    q[k2] = e[k2].clone();
                }
            }
            for fld in ["aa", "ba"] {
                for t in str_arr(e, fld) {
                    let cur = q.get(fld).and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                    let has = q.get(fld).and_then(Value::as_array).map(|a| a.iter().any(|x| x.as_str() == Some(t.as_str()))).unwrap_or(false);
                    if !t.is_empty() && !has && cur < 4 {
                        if q.get(fld).is_none() {
                            q[fld] = json!([]);
                        }
                        q[fld].as_array_mut().unwrap().push(json!(t));
                    }
                }
            }
            for c in str_arr(e, "cues") {
                let cur = q["cues"].as_array().map(|a| a.len()).unwrap_or(0);
                let has = q["cues"].as_array().map(|a| a.iter().any(|x| x.as_str() == Some(c.as_str()))).unwrap_or(false);
                if !c.is_empty() && !has && cur < 3 {
                    q["cues"].as_array_mut().unwrap().push(json!(c));
                }
            }
        }
    }
    let mut out = base.as_object().cloned().unwrap_or_default();
    let mut ppl: Vec<Value> = people_order.iter().filter_map(|k| people.remove(k)).collect();
    ppl.sort_by(|x, y| i64_of(y, "n").cmp(&i64_of(x, "n")));
    let mut eds: Vec<Value> = edges_order.iter().filter_map(|k| edges_map.remove(k)).collect();
    eds.sort_by(|x, y| i64_of(y, "n").cmp(&i64_of(x, "n")));
    out.insert("people".into(), Value::Array(ppl));
    out.insert("edges".into(), Value::Array(eds));
    let mut sus: Vec<Value> = Vec::new();
    for src in [base, extra] {
        for it in arr(src, "未核") {
            if !sus.contains(it) {
                sus.push(it.clone());
            }
        }
    }
    if !sus.is_empty() || !arr(base, "未核").is_empty() {
        sus.truncate(60);
        out.insert("未核".into(), Value::Array(sus));
    }
    Value::Object(out)
}

fn children_people(src: &Value) -> Vec<Value> {
    arr(src, "people").to_vec()
}

/// 旧版 `_cast_clean_aa`：称呼那一栏只收称呼（≤8 字、无数字/引号标点/说明词）。
pub fn clean_aa(vals: &[String]) -> Vec<String> {
    let bad = Regex::new(r"[「」『』。，；：、（）]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for v in vals {
        let s0 = cast_short(v, 12);
        if s0.is_empty() || s0.chars().count() > 8 || s0.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        if bad.is_match(&s0) || s0.contains("卡写") || s0.contains("卡上") {
            continue;
        }
        if !out.contains(&s0) {
            out.push(s0);
        }
    }
    out.truncate(2);
    out
}

/// 旧版 `cast_fix_rank_and_dup`：①排行按年龄摆正 ②同一种「人-角色」关系只留一条。
/// 规则收口：伯父/伯母对侄子的关系词统一成「伯侄」（叔父/婶婶→叔侄）；
/// 依据句明写「留下一个儿子/女儿 X」的边改成父子/父女（或母子/母女）。
pub fn fix_relation_words(edges: &mut Vec<Value>, sex_of: &HashMap<String, String>) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    for x in edges.iter_mut() {
        if !x.is_object() {
            continue;
        }
        let a_nm = s(x, "a");
        let b_nm = s(x, "b");
        let ar = s(x, "ar");
        let br = s(x, "br");
        let mut rel = s(x, "rel");
        let old_rel = rel.clone();
        let cues = str_arr(x, "cues");
        let mut fixed_child = false;
        // 找「留下一个儿子/女儿」前面的最后一个人名，确认主语就是 edge 的甲
        let subject_before = |cue: &str, pos: usize| -> Option<String> {
            let pre = &cue[..pos];
            let mut best: Option<(usize, String)> = None;
            for nm in sex_of.keys() {
                if let Some(k) = pre.rfind(nm.as_str()) {
                    let take = best.as_ref().map(|(bp, _)| k > *bp).unwrap_or(true);
                    if take {
                        best = Some((k, nm.clone()));
                    }
                }
            }
            best.map(|(_, n)| n)
        };
        for cue in &cues {
            if let Some(pos) = cue.find("留下一个儿子") {
                if subject_before(cue, pos).as_deref() != Some(a_nm.as_str()) {
                    continue;
                }
                let tail = &cue[pos..];
                if tail.contains(&b_nm) || sex_of.get(&b_nm).map(|x| x == "男").unwrap_or(false) {
                    if rel == "叔侄" || rel == "伯侄" || rel == "父子" || rel.is_empty() {
                        let a_male = sex_of.get(&a_nm).map(|x| x == "男").unwrap_or(true);
                        x["ar"] = json!(if a_male { "父亲" } else { "母亲" });
                        x["br"] = json!("儿子");
                        x["rel"] = json!(if a_male { "父子" } else { "母子" });
                        rel = s(x, "rel");
                        fixed_child = true;
                        break;
                    }
                }
            }
            if let Some(pos) = cue.find("留下一个女儿") {
                if subject_before(cue, pos).as_deref() != Some(a_nm.as_str()) {
                    continue;
                }
                let tail = &cue[pos..];
                if tail.contains(&b_nm) || sex_of.get(&b_nm).map(|x| x == "女").unwrap_or(false) {
                    if rel == "叔侄" || rel == "伯侄" || rel == "父女" || rel.is_empty() {
                        let a_male = sex_of.get(&a_nm).map(|x| x == "男").unwrap_or(true);
                        x["ar"] = json!(if a_male { "父亲" } else { "母亲" });
                        x["br"] = json!("女儿");
                        x["rel"] = json!(if a_male { "父女" } else { "母女" });
                        rel = s(x, "rel");
                        fixed_child = true;
                        break;
                    }
                }
            }
        }
        if fixed_child {
            notes.push(format!("按依据改 {a_nm}-{}-{b_nm}（原 {old_rel}）", s(x, "rel")));
            continue;
        }
        let lc2: Vec<char> = rel.chars().collect();
        let tail2: String = if lc2.len() >= 2 { lc2[lc2.len() - 2..].iter().collect() } else { String::new() };
        if matches!(tail2.as_str(), "兄妹" | "姐弟" | "兄弟" | "姐妹") {
            let pfx = if ar.starts_with('堂') || br.starts_with('堂') {
                Some("堂")
            } else if ar.starts_with('表') || br.starts_with('表') {
                Some("表")
            } else {
                None
            };
            if let Some(pf) = pfx {
                let want = format!("{pf}{tail2}");
                if rel != want && (rel.starts_with('堂') || rel.starts_with('表') || lc2.len() == 2) {
                    rel = want;
                }
            }
        }
        let has_bo = |w: &str| ar.contains(w) || br.contains(w) || w.contains(&ar) || w.contains(&br);
        if rel == "叔侄" && (has_bo("伯") || has_bo("大娘") || has_bo("大伯")) {
            rel = "伯侄".to_string();
        } else if rel == "伯侄" && (has_bo("叔") || has_bo("婶")) {
            rel = "叔侄".to_string();
        }
        if rel != old_rel {
            x["rel"] = json!(rel);
            notes.push(format!("关系词对齐 {a_nm}-{}-{b_nm}（原 {old_rel}）", s(x, "rel")));
        }
    }
    notes
}

/// 角色跟年龄明显颠倒的祖孙/父母边：把「外婆/祖父」这类角色放回年长的一头。
pub fn fix_ancestor_roles_by_age(edges: &mut Vec<Value>, ages: &HashMap<String, f64>) -> Vec<String> {
    let ancestor_roles = ["父亲", "母亲", "爸爸", "妈妈", "爹", "娘", "祖父", "祖母", "爷爷", "奶奶", "外公", "外婆", "外祖父", "外祖母"];
    let desc_roles = ["儿子", "女儿", "孙子", "孙女", "外孙", "外孙女"];
    let is_anc = |r: &str| ancestor_roles.iter().any(|x| r == *x || r.starts_with(x));
    let is_desc = |r: &str| desc_roles.iter().any(|x| r == *x || r.ends_with(x));
    let mut notes = Vec::new();
    for e in edges.iter_mut() {
        let a = s(e, "a");
        let b = s(e, "b");
        let ar = s(e, "ar");
        let br = s(e, "br");
        let (Some(&aa), Some(&bb)) = (ages.get(&a), ages.get(&b)) else { continue };
        if (aa - bb).abs() < 1.0 {
            continue;
        }
        let a_anc = is_anc(&ar) && is_desc(&br);
        let b_anc = is_anc(&br) && is_desc(&ar);
        if (a_anc && aa < bb) || (b_anc && bb < aa) {
            e["ar"] = json!(br);
            e["br"] = json!(ar);
            notes.push(format!("角色按年龄摆正 {}-{}-{}", a, s(e, "rel"), b));
        }
    }
    notes
}

fn cast_age_map(cast: &Value) -> HashMap<String, f64> {
    let mut ages: HashMap<String, f64> = HashMap::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name");
        let ag = s(p, "age");
        let digits: String = ag.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
        if !nm.is_empty() {
            if let Ok(n) = digits.parse::<f64>() {
                ages.insert(nm, n);
            }
        }
    }
    ages
}

pub fn fix_rank_and_dup(out: &mut Vec<Value>, ages: &HashMap<String, f64>) -> Vec<String> {
    fix_rank_and_dup_sex(out, ages, &HashMap::new())
}

/// 带性别表的排行修正：排行角色必须跟本人真实性别和年龄一致（堂兄/堂妹 不能性别写反或大小写反）。
pub fn fix_rank_and_dup_sex(
    out: &mut Vec<Value>,
    ages: &HashMap<String, f64>,
    sexes: &HashMap<String, String>,
) -> Vec<String> {
    let rank_parts = |role: &str| -> Option<(String, bool, bool)> {
        let chars: Vec<char> = role.trim().chars().collect();
        let last = *chars.last()?;
        let (older, male) = match last {
            '兄' | '哥' => (true, true),
            '弟' => (false, true),
            '姐' => (true, false),
            '妹' => (false, false),
            _ => return None,
        };
        let prefix: String = chars[..chars.len() - 1].iter().collect();
        Some((prefix, older, male))
    };
    let mut fixed: Vec<String> = Vec::new();
    for x in out.iter_mut() {
        let a_nm = s(x, "a");
        let b_nm = s(x, "b");
        let ar = s(x, "ar");
        let br = s(x, "br");
        let (Some((pa, oa, ma_role)), Some((pb, ob, mb_role))) = (rank_parts(&ar), rank_parts(&br)) else {
            continue;
        };
        let (Some(&aa), Some(&bb)) = (ages.get(&a_nm), ages.get(&b_nm)) else { continue };
        if (aa - bb).abs() < 0.5 {
            continue;
        }
        let a_older = aa > bb;
        let sex_male = |nm: &str, role_male: bool| -> bool {
            sexes
                .get(nm)
                .map(|x| x == "男")
                .unwrap_or(role_male)
        };
        let a_male = sex_male(&a_nm, ma_role);
        let b_male = sex_male(&b_nm, mb_role);
        let elder_role = if oa { Some(ar.clone()) } else if ob { Some(br.clone()) } else { None };
        let young_role = if !oa { Some(ar.clone()) } else if !ob { Some(br.clone()) } else { None };
        let role_gender_matches = |role: &str, male: bool| -> bool {
            role.chars().last().map(|c| matches!(c, '兄' | '哥' | '弟') == male).unwrap_or(false)
        };
        let mut want_a;
        let mut want_b;
        if a_older {
            want_a = elder_role.clone().filter(|r| role_gender_matches(r, a_male)).unwrap_or_else(|| {
                let suffix = if a_male { if pa.contains('兄') { "兄" } else { "哥" } } else { "姐" };
                format!("{pa}{suffix}")
            });
            want_b = young_role.clone().filter(|r| role_gender_matches(r, b_male)).unwrap_or_else(|| {
                let suffix = if b_male { "弟" } else { "妹" };
                format!("{pb}{suffix}")
            });
        } else {
            want_a = young_role.clone().filter(|r| role_gender_matches(r, a_male)).unwrap_or_else(|| {
                let suffix = if a_male { "弟" } else { "妹" };
                format!("{pa}{suffix}")
            });
            want_b = elder_role.clone().filter(|r| role_gender_matches(r, b_male)).unwrap_or_else(|| {
                let suffix = if b_male { if pb.contains('兄') { "兄" } else { "哥" } } else { "姐" };
                format!("{pb}{suffix}")
            });
        }
        let rel_old = s(x, "rel");
        let lc: Vec<char> = rel_old.chars().collect();
        let tail2: String = if lc.len() >= 2 { lc[lc.len() - 2..].iter().collect() } else { String::new() };
        let rel_new = if matches!(tail2.as_str(), "兄妹" | "姐弟" | "兄弟" | "姐妹") {
            let pfx: String = lc[..lc.len() - 2].iter().collect();
            let (om, ym) = if a_older { (a_male, b_male) } else { (b_male, a_male) };
            let tail = if om {
                if ym { "兄弟" } else { "兄妹" }
            } else if ym {
                "姐弟"
            } else {
                "姐妹"
            };
            format!("{pfx}{tail}")
        } else {
            rel_old.clone()
        };
        if want_a != ar || want_b != br || rel_new != rel_old {
            x["ar"] = json!(want_a);
            x["br"] = json!(want_b);
            x["rel"] = json!(rel_new);
            fixed.push(format!(
                "排行摆正 {}-{}-{}（{} {}岁，{} {}岁）",
                a_nm, rel_new, b_nm, a_nm, aa, b_nm, bb
            ));
        }
        let _ = (&mut want_a, &mut want_b);
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut ded: Vec<Value> = Vec::new();
    for x in out.iter() {
        let a = s(x, "a");
        let b = s(x, "b");
        let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
        let mut roles = vec![format!("{a}:{}", s(x, "ar")), format!("{b}:{}", s(x, "br"))];
        roles.sort();
        let key = format!("{pair}##{}", roles.join("|"));
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        ded.push(x.clone());
    }
    if ded.len() != out.len() {
        fixed.push(format!("去掉同一种人-角色关系的重复 {} 条", out.len() - ded.len()));
    }
    *out = ded;
    fixed
}

/// 旧版 `cast_fix_aa_dir`：称呼方向的机械兜底（称呼指向甲自己、却不是乙的叫法 → 挪到乙→甲那条边）。
pub fn fix_aa_dir(edges: &mut Vec<Value>, people_v: &Value) -> Vec<String> {
    let mut names: HashMap<String, HashSet<String>> = HashMap::new();
    for p in arr(people_v, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let entry = names.entry(nm.clone()).or_default();
        entry.insert(nm);
        for al in str_arr(p, "aliases") {
            let al = cast_short(&al, 12);
            if !al.is_empty() {
                entry.insert(al);
            }
        }
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    for p in arr(people_v, "people") {
        let sx = s(p, "sex").trim().to_string();
        if sx == "男" || sx == "女" {
            let nm = cast_short(&s(p, "name"), 12);
            if !nm.is_empty() {
                sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
            }
            for al in str_arr(p, "aliases") {
                let al = cast_short(&al, 12);
                if !al.is_empty() {
                    sex_of.entry(al).or_insert_with(|| sx.clone());
                }
            }
        }
    }
    let sex_as = |nm: &str| -> Option<&'static str> {
        match sex_of.get(nm).map(|x| x.as_str()) {
            Some("男") => Some("男"),
            Some("女") => Some("女"),
            _ => None,
        }
    };
    let mut notes: Vec<String> = Vec::new();
    for i in 0..edges.len() {
        let aa: Vec<String> = str_arr(&edges[i], "aa").into_iter().filter(|t| !t.is_empty()).collect();
        if aa.is_empty() {
            continue;
        }
        let a = s(&edges[i], "a");
        let b = s(&edges[i], "b");
        let (Some(a_set), Some(b_set)) = (names.get(&a), names.get(&b)) else { continue };
        let ga: Option<&'static str> = role_gender(&s(&edges[i], "ar")).or_else(|| sex_as(&a));
        let gb: Option<&'static str> = role_gender(&s(&edges[i], "br")).or_else(|| sex_as(&b));
        let mut keep: Vec<String> = Vec::new();
        let mut back: Vec<String> = Vec::new();
        let mut bad_gender: Vec<String> = Vec::new();
        for t in aa {
            if a_set.contains(&t) && !b_set.contains(&t) {
                back.push(t);
                continue;
            }
            if let Some(gt) = role_gender(&t) {
                if let Some(gbv) = gb {
                    if gbv != gt {
                        let a_match = ga.map(|g| g == gt).unwrap_or(true);
                        if a_match {
                            back.push(t);
                        } else {
                            bad_gender.push(t);
                        }
                        continue;
                    }
                }
            }
            keep.push(t);
        }
        if !bad_gender.is_empty() {
            let rel = s(&edges[i], "rel");
            notes.push(format!(
                "{a}-{}-{b} 摘掉跟乙性别对不上的称呼「{}」",
                if rel.is_empty() { "?" } else { &rel },
                bad_gender.join("、")
            ));
        }
        if back.is_empty() && bad_gender.is_empty() {
            continue;
        }
        let keep4: Vec<String> = keep.iter().take(4).cloned().collect();
        edges[i]["aa"] = json!(keep4);
        if back.is_empty() {
            continue;
        }
        let mut rest: Vec<String> = Vec::new();
        for t in back {
            let mut tgt: Option<usize> = None;
            for j in 0..edges.len() {
                if j != i && s(&edges[j], "a") == b && s(&edges[j], "b") == a {
                    let has = str_arr(&edges[j], "aa").iter().any(|x| *x == t);
                    let cur = edges[j].get("aa").and_then(Value::as_array).map(|x| x.len()).unwrap_or(0);
                    if !has && cur < 4 {
                        tgt = Some(j);
                        break;
                    }
                }
            }
            if let Some(j) = tgt {
                if edges[j].get("aa").is_none() {
                    edges[j]["aa"] = json!([]);
                }
                edges[j]["aa"].as_array_mut().unwrap().push(json!(t));
                notes.push(format!("{b}称{a}「{t}」挪到{}那条", {
                    let r = s(&edges[j], "rel");
                    if r.is_empty() { "?".to_string() } else { r }
                }));
            } else {
                rest.push(t);
            }
        }
        if !rest.is_empty() && keep.is_empty() {
            let rel_old = s(&edges[i], "rel");
            let ar_old = s(&edges[i], "ar");
            let br_old = s(&edges[i], "br");
            edges[i]["a"] = json!(b);
            edges[i]["b"] = json!(a);
            edges[i]["ar"] = json!(br_old);
            edges[i]["br"] = json!(ar_old);
            let r4: Vec<String> = rest.iter().take(4).cloned().collect();
            edges[i]["aa"] = json!(r4);
            notes.push(format!("{b}称{a}「{}」（这条关系整条翻了过来）", rest.join("、")));
            let _ = rel_old;
        } else if !rest.is_empty() {
            let rel = s(&edges[i], "rel");
            notes.push(format!(
                "{a}-{}-{b} 摘掉挂反的称呼「{}」",
                if rel.is_empty() { "?" } else { &rel },
                rest.join("、")
            ));
        }
    }
    notes
}

// ---------------------------------------------------------------- 卡片块、亲属词、性别闸、模型侧

pub const KIN_COMPOUND: [&str; 14] = [
    "父子", "父女", "母子", "母女", "兄弟", "姐妹", "兄妹", "姐弟", "祖孙", "夫妻", "婆媳", "翁婿", "叔侄", "姑侄",
];
pub const KIN_NEEDS_SON: [&str; 8] = ["爷爷", "奶奶", "祖父", "祖母", "婆婆", "公婆", "儿媳", "婆媳"];
pub const KIN_NEEDS_DAUGHTER: [&str; 11] = [
    "外公", "外婆", "姥爷", "姥姥", "外祖父", "外祖母", "岳父", "岳母", "丈人", "丈母娘", "女婿",
];

pub fn novel_kin_candidates(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for w in KIN_COMPOUND {
        let n = text.matches(w).count();
        if n > 0 {
            out.push((w.to_string(), n));
        }
    }
    out
}

/// 旧版 `_cast_kin_words`：把人物表里的关系词摊平成一段字。
pub fn cast_kin_words(cast: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        if !p.is_object() {
            continue;
        }
        let mut ks = str_arr(p, "kinds");
        if ks.is_empty() && !s(p, "kind").is_empty() {
            ks.push(s(p, "kind"));
        }
        for k in ks {
            if !k.is_empty() {
                out.push(k);
            }
        }
        for a in str_arr(p, "aliases") {
            if !a.is_empty() {
                out.push(a);
            }
        }
    }
    for e in arr(cast, "edges") {
        if !e.is_object() {
            continue;
        }
        for k in ["rel", "aa", "ar", "bb", "br"] {
            match e.get(k) {
                Some(Value::String(x)) if !x.is_empty() => out.push(x.clone()),
                Some(Value::Array(a)) => {
                    for x in a {
                        if let Some(x) = x.as_str() {
                            if !x.is_empty() {
                                out.push(x.to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out.join("\n")
}

/// 只收男女说得死的角色词。
pub fn role_gender(role: &str) -> Option<&'static str> {
    Some(match role.trim() {
        "父亲" | "爸爸" | "爹" | "儿子" | "哥哥" | "弟弟" | "兄弟" | "丈夫" | "老公" | "爷爷"
        | "祖父" | "外公" | "姥爷" | "外祖父" | "外孙" | "孙子" | "公公" | "岳父" | "丈人"
        | "女婿" | "舅舅" | "叔叔" | "叔父" | "伯伯" | "伯父" | "大伯" | "二叔" | "少爷" | "男主人" | "先生" | "男友"
        | "侄子" | "外甥" | "姐夫" | "妹夫" | "兄长" | "堂哥" | "表哥" | "堂弟" | "表弟" | "孙子"
        | "堂叔" | "表叔" | "堂伯" | "表伯" | "堂舅" | "表舅" | "堂侄" | "表侄" | "叔" | "伯" | "舅" | "侄" | "甥" | "孙" | "堂兄" | "表兄" | "哥哥"
        | "伯祖父" | "叔祖父" | "堂祖父" | "侄孙" | "外孙" | "外公" | "岳父" | "公公" | "亲家公" => "男",
        "母亲" | "妈妈" | "娘" | "女儿" | "姐姐" | "妹妹" | "姐妹" | "妻子" | "老婆" | "奶奶"
        | "祖母" | "外婆" | "姥姥" | "外祖母" | "外孙女" | "孙女" | "婆婆" | "岳母" | "丈母娘"
        | "儿媳" | "阿姨" | "姑姑" | "姑妈" | "姨妈" | "婶婶" | "婶母" | "伯母" | "女主人" | "太太" | "小姐" | "夫人" | "女士" | "姑娘" | "媳妇" | "女友"
        | "侄女" | "外甥女" | "嫂子" | "弟媳" | "堂姐" | "表姐" | "堂妹" | "表妹"
        | "堂姑" | "表姑" | "堂姨" | "表姨" | "堂侄女" | "表侄女" | "堂孙女" | "伯祖母" | "姑" | "姨" | "嫂" | "婶" | "姨" | "婆" => "女",
        _ => return None,
    })
}

pub struct CardBlocks {
    pub blocks: Vec<(String, String)>,
    pub order: Vec<String>,
}

impl CardBlocks {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.blocks.iter().find(|(n, _)| n == k).map(|(_, b)| b.as_str())
    }
}

fn cb_put(cb: &mut CardBlocks, name: &str, block: String) {
    if let Some(b) = cb.blocks.iter_mut().find(|(n, _)| n == name) {
        b.1 = block;
    } else {
        cb.order.push(name.to_string());
        cb.blocks.push((name.to_string(), block));
    }
}

/// 旧版 `_card_blocks`：人物状态卡拆成 {姓名: 整块} ＋ 顺序。
pub fn card_blocks(txt: &str) -> CardBlocks {
    let mut cb = CardBlocks { blocks: Vec::new(), order: Vec::new() };
    let re = Regex::new(r"^##\s+(.*)$").unwrap();
    let mut parts: Vec<Vec<String>> = Vec::new();
    let mut started = false;
    for ln in txt.split('\n') {
        if let Some(c) = re.captures(ln) {
            parts.push(vec![c[1].to_string()]);
            started = true;
        } else if started {
            if let Some(p) = parts.last_mut() {
                p.push(ln.to_string());
            }
        }
    }
    let any_field_re = Regex::new(r"^\s*-\s*[^\s：:]+[：:]").unwrap();
    for p in parts {
        let name: String = p[0].trim().chars().take(20).collect();
        if name.is_empty() {
            continue;
        }
        let body = p[1..].join("\n").trim_end().to_string();
        if !body.lines().any(|l| any_field_re.is_match(l)) {
            continue;
        }
        let block = format!("## {name}\n{body}");
        cb_put(&mut cb, &name, block);
    }
    let field_re = Regex::new(r"^-\s*(性别|身份|位置|状态|目标|关系|姓名|名字)[：:]").unwrap();
    for ln in txt.split('\n') {
        let t = ln.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if field_re.is_match(t) {
            continue;
        }
        let cells: Vec<&str> = t.split(['｜', '|']).collect();
        if cells.len() < 2 {
            continue;
        }
        let name = cells[0].trim().trim_start_matches(['-', '*', '·', '、', ' ']).to_string();
        if name.is_empty() || name.chars().count() > 20 {
            continue;
        }
        let block = ln.trim().trim_start_matches(['-', '*', '·', '、', ' ']).trim().to_string();
        cb_put(&mut cb, &name, block);
    }
    cb
}

fn extract_json_array(t: &str) -> Vec<Value> {
    let Some(i) = t.find('[') else { return Vec::new() };
    let Some(j) = t.rfind(']') else { return Vec::new() };
    if j <= i {
        return Vec::new();
    }
    serde_json::from_str::<Value>(&t[i..=j]).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn extract_json_object(t: &str) -> Value {
    let Some(i) = t.find('{') else { return json!({}) };
    let Some(j) = t.rfind('}') else { return json!({}) };
    if j <= i {
        return json!({});
    }
    serde_json::from_str::<Value>(&t[i..=j]).unwrap_or_else(|_| json!({}))
}

fn semantic_opts() -> novel::ChatOpts {
    novel::ChatOpts { remote_think: Some(true), ..Default::default() }
}

fn chat_plain(port: u16, model: &str, prompt: &str, max_tokens: u64, temperature: f64) -> Result<novel::Chat, String> {
    novel::chat_opt(port, prompt, novel::SYS_PROMPT, max_tokens, temperature, model, semantic_opts())
}

fn chat_text(r: &novel::Chat) -> String {
    if r.think_only { String::new() } else { r.text.trim().to_string() }
}

/// 旧版 `_cast_card_alias`：人物状态卡上的写法跟人物表里哪一行是同一个人 → {卡上写法: 表里名字}。
pub fn card_alias(people: &Value, fresh: &[String], port: u16, model: &str) -> HashMap<String, String> {
    let mut rows: Vec<String> = Vec::new();
    let mut canon: HashMap<String, String> = HashMap::new();
    for p in arr(people, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        for a in &als {
            canon.entry(a.clone()).or_insert_with(|| nm.clone());
        }
        if als.is_empty() {
            rows.push(nm);
        } else {
            rows.push(format!("{nm}（{}）", als.iter().take(3).cloned().collect::<Vec<_>>().join("、")));
        }
    }
    if rows.is_empty() {
        return HashMap::new();
    }
    let prompt = format!(
        "下面是同一本小说的两批名字。\n\
一批是人物表里已经有的行，一批是人物状态卡上写着的块标题。\n\
任务：把**确定是同一个人**的表里名字和卡上标题配成一组。\n\
必须遵守：\n\
1. 只按名字判断。看不出来就别配，宁可不配也别配错——配错了会把两个人合成一个。\n\
2. 「妈妈」和「女儿」是两个人，别因为书里关系近就配成一组。\n\
3. 只输出 JSON 数组，形如 [[\"林雪\", [\"林雪（王姨之女）\"]], …]；\n\
   一组里表里的名字只能有一个。没有可配的就输出 []。\n\n\
【人物表里已有的】\n{}\n\n【人物状态卡上的】\n{}",
        rows.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n"),
        fresh.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n")
    );
    let Ok(r) = chat_plain(port, model, &prompt, 512, 0.1) else { return HashMap::new() };
    let mut alias: HashMap<String, String> = HashMap::new();
    for g in groups(&r.text) {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let std = match canon.get(&cast_short(a[0].as_str().unwrap_or(""), 12)) {
            Some(x) => x.clone(),
            None => continue,
        };
        let xs: Vec<String> = if let Some(arr2) = a[1].as_array() {
            arr2.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()
        } else {
            vec![a[1].as_str().unwrap_or("").to_string()]
        };
        for x in xs {
            let xn = cast_short(&x, 12);
            if !xn.is_empty() && fresh.contains(&xn) && !alias.contains_key(&xn) {
                alias.insert(xn, std.clone());
            }
        }
    }
    alias
}

const CARD_NOW_ASK: &str = "下面是同一本小说的人物表里已有的行，和人物状态卡上这几块——卡上有、表里还没有这些人。\n\
逐块判一次：这个人**现在**该不该摆进人物表？__WHEN__\n\
规矩：\n\
- 看卡上那一块写的是已经发生的事、还是还没发生的计划。书里已经出场过、或者紧接着就要出场的，进表。\n\
- 卡上写明还没出生、还没登场、只是往后的计划的（将来才成的亲、将来才有的孩子、结局才发生的变动），先不进表。关系表是摆给作者看「现在这本是什么样」的：把三十章以后才登场的人摆进去，作者看一张表会以为她已经在书里了。\n\
- 拿不准就写「进表」：表里少一个人，比多摆一个还没出场的人难受。\n\
- 只输出 JSON 数组，形如 [[\"王芳\", \"先不进\", \"一句话依据\"], [\"小美\", \"进表\", \"\"]]；卡上有几块就列几条，一条不落。第二个字段只能写「进表」或「先不进」。\n\n\
【人物表里已有的】\n__ROWS__\n\n【人物状态卡上、表里还没有的】\n__WANT__";

/// 旧版 `_cast_card_now`：卡上这几块（表里还没有的人）现在该不该进人物表。
pub fn card_now(
    plist: &Value,
    fresh: &[String],
    blocks: &CardBlocks,
    port: u16,
    model: &str,
    no: Option<u64>,
) -> (Option<HashMap<String, bool>>, String) {
    let mut rows: Vec<String> = Vec::new();
    for p in arr(plist, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        if als.is_empty() {
            rows.push(nm);
        } else {
            rows.push(format!("{nm}（{}）", als.iter().take(3).cloned().collect::<Vec<_>>().join("、")));
        }
    }
    let mut want: Vec<String> = Vec::new();
    for t in fresh {
        let nm = cast_short(t, 12);
        if nm.is_empty() {
            continue;
        }
        let blk = blocks
            .get(t)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let blk: String = blk.trim().chars().take(300).collect();
        want.push(format!("- {}", if blk.is_empty() { nm } else { blk }));
    }
    if want.is_empty() {
        return (None, String::new());
    }
    let when = match no {
        Some(n) => format!("这本书刚写完第 {n} 章。"),
        None => String::new(),
    };
    let prompt = CARD_NOW_ASK
        .replace("__WHEN__", &when)
        .replace("__ROWS__", &if rows.is_empty() { "（表里还没有人）".to_string() } else { rows.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n") })
        .replace("__WANT__", &want.join("\n"));
    let r = match chat_plain(port, model, &prompt, 900, 0.1) {
        Ok(r) => r,
        Err(e) => return (None, format!("该不该进表这一步没跑成（{e}），卡上的人全按老办法补进表")),
    };
    let t = chat_text(&r);
    let arr = extract_json_array(&t);
    let mut verdict: HashMap<String, bool> = HashMap::new();
    for g in arr {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let nm = cast_short(a[0].as_str().unwrap_or(""), 12);
        if !nm.is_empty() {
            let vtxt = match &a[1] {
                Value::String(x) => x.clone(),
                other => other.to_string(),
            };
            verdict.insert(nm, !vtxt.contains('不'));
        }
    }
    if verdict.is_empty() {
        let show: String = if t.is_empty() { "（空）".to_string() } else { t.chars().take(60).collect() };
        return (None, format!("该不该进表这一步模型没答出东西，卡上的人全按老办法补进表（它交回的是：{show}）"));
    }
    let silent: Vec<String> = fresh
        .iter()
        .map(|x| cast_short(x, 12))
        .filter(|x| !x.is_empty() && !verdict.contains_key(x))
        .collect();
    let mut say = String::new();
    if !silent.is_empty() {
        say += &format!("模型没表态的 {} 这一轮先没进表", silent.iter().take(6).cloned().collect::<Vec<_>>().join("、"));
    }
    (Some(verdict), say)
}

/// 旧版 `_cast_card_sync`：人物状态卡上他手加的人，自动进人物表。
/// → (说明, 新表, 这一轮判下来没进表的名单)
pub fn card_sync(cast: &Value, port: Option<u16>, model: &str, card_txt: &str, no: Option<u64>) -> (String, Value, Vec<String>) {
    let cb = card_blocks(card_txt);
    let titles = &cb.order;
    if titles.is_empty() {
        return (String::new(), cast.clone(), Vec::new());
    }
    let mut plist: Vec<Value> = arr(cast, "people").to_vec();
    let mut rows: HashMap<String, usize> = HashMap::new();
    let mut canon: HashMap<String, String> = HashMap::new();
    for (i, p) in plist.iter().enumerate() {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        rows.entry(nm).or_insert(i);
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                canon.entry(an).or_insert_with(|| cast_short(&s(p, "name"), 12));
            }
        }
    }
    let mut fresh: Vec<String> = titles.iter().filter(|t| !canon.contains_key(&cast_short(t, 12))).cloned().collect();
    if fresh.is_empty() {
        return (String::new(), cast.clone(), Vec::new());
    }
    let (verdict, vsay) = match port {
        Some(pt) => card_now(&json!({"people": plist}), &fresh, &cb, pt, model, no),
        None => (None, String::new()),
    };
    let mut held: Vec<String> = Vec::new();
    if let Some(v) = &verdict {
        let mut keep = Vec::new();
        for t in fresh {
            let nm = cast_short(&t, 12);
            if nm.is_empty() {
                continue;
            }
            if v.get(&nm).copied().unwrap_or(false) {
                keep.push(t);
            } else {
                held.push(nm);
            }
        }
        fresh = keep;
    }
    if fresh.is_empty() {
        let mut say = String::new();
        if !held.is_empty() {
            say += &format!("人物状态卡上的 {} 这一轮没进人物表（模型判的：还没出场／只是计划）", held.iter().take(6).cloned().collect::<Vec<_>>().join("、"));
        }
        if !vsay.is_empty() {
            say += &if say.is_empty() { vsay.clone() } else { format!("；{vsay}") };
        }
        return (say, cast.clone(), held);
    }
    let alias_of = match port {
        Some(pt) => card_alias(&json!({"people": plist}), &fresh, pt, model),
        None => HashMap::new(),
    };
    let mut added: Vec<String> = Vec::new();
    let mut updated: Vec<String> = Vec::new();
    for t in &fresh {
        let nm = cast_short(t, 12);
        if nm.is_empty() {
            continue;
        }
        let hit_idx = alias_of.get(&nm).and_then(|std| rows.get(std)).copied();
        match hit_idx {
            None => {
                plist.push(json!({"name": nm, "n": 0, "aliases": [], "kinds": []}));
                rows.insert(nm.clone(), plist.len() - 1);
                added.push(nm);
            }
            Some(idx) => {
                let std = cast_short(&s(&plist[idx], "name"), 12);
                let mut als = str_arr(&plist[idx], "aliases");
                if nm != std && !als.iter().any(|x| cast_short(x, 12) == nm) {
                    als.push(nm.clone());
                    plist[idx]["aliases"] = json!(als);
                    updated.push(format!("{nm}→{std}"));
                }
            }
        }
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(plist));
    let mut say = String::new();
    if !added.is_empty() {
        say += &format!("人物状态卡上的 {} 已补进人物表（表里原来没有这个人）", added.join("、"));
    }
    if !updated.is_empty() {
        say += &format!("；{} 表里已经有这个人，没另加一行，只把卡上的写法挂成别称", updated.join("、"));
    }
    if !held.is_empty() {
        say += &format!("；人物状态卡上的 {} 这一轮没进人物表（模型判的：还没出场／只是计划）", held.iter().take(6).cloned().collect::<Vec<_>>().join("、"));
    }
    if !vsay.is_empty() {
        say += &if say.is_empty() { vsay.clone() } else { format!("；{vsay}") };
    }
    (say, Value::Object(out), held)
}

const RECONCILE_Q: &str = "这是人物表里现有的关系（刚才从这一章正文里扫出来的，可能扫错、也可能扫漏）：\n__CUR__\n\n这是人物状态卡上每个人末尾那行「关系」，那是这本书里已经写定的事实，**以卡为准**：\n__CARD__\n\n__HELD__做两件事：\n【一】对上面**每一条**编号判一次对错。表里那条 a-rel-b 的意思是「甲在这条关系里是 ar、乙是 br」。跟卡对不上就算错，错的给出按卡应该有的 rel／ar／br（**a 和 b 照原来那条的顺序填，只改关系和两个角色**，不要把两头对调——对调是另一回事，只有卡上明写反了才调）。\n【二】卡上写明、而表里一条都对不上的关系，列进「补」。\n**补这一项要逐块点数**：卡上一个人末尾那行列了几个称谓，表里就得有关于这个人的几条边（表里已经有的不算在「补」里）。12-12 实测不点数就会漏——卡上林雪那行写了「母亲王姨」，表里却没有王姨和林雪之间的边，模型改完小夏那条姐妹就算完事、把该补的忘了。\n这几条规矩：\n- **ar／br 填称谓，不要填名字**：写「丈夫」「妻子」「父亲」「女儿」「姐妹」「外祖母」这种角色词。名字那一栏是 a 和 b，已经给了，不要在 ar／br 里再写一遍。\n- 卡上甲的「关系」里写了乙是什么称谓，那条边就是甲乙之间这层关系；写「父亲(外祖父)林远」这种带括号的，两个都是乙对甲的身份，两层都要有。\n- 写「大姐(母亲)小夏」要分两半看：括号里的「母亲」是乙对甲的身份，一条边；括号外的「大姐」是**乙在兄弟姐妹里的排行**——乙是甲的姐姐，那就 br 填「大姐」、ar 填「小妹」（a 是甲、b 是乙）。别写反这一头：12-12 实测写反过，表里出来「林晴-姐妹-小夏 ar=大姐 br=小妹」，而小夏比林晴大许多，排行却被写反了。\n- **括号里那一半永远是真实身份，必出一条边；括号外那一半要先看它是什么词**：是排行词（大姐／小妹／哥哥／二姐）按上面那条出排行边；也是身份词、而且书里真有两层（林远对林晴：既是父亲又是外祖父）才出两条边；**括号外那个词只是甲平时怎么喊乙的话，就不要再出一条边，把它放进 aa**。12-12 实测：卡上「母亲(外祖母)王姨」被读成两条边，出来「王姨-母女-林晴」，而真正该出的「小夏-母女-林晴」（「大姐(母亲)小夏」括号那一半）反而没了——林晴的妈是小夏，王姨只是被她喊妈妈。\n- 表里有、卡上没提的**一律判「对」**，不要动它——卡只写他关心的那几层，没写不等于不成立（主仆、情人这类卡上不写、正文里确实有的关系照样留）。\n- 同一个人跟自己不算一条关系。\n- 关系两头的性别必须对得上：父亲/儿子/兄弟是男的，母亲/女儿/姐妹是女的（性别看上面每块括号里那个）；刚出生的婴儿之间只能是姐妹／兄妹，不可能是母女／父子。\n- **排行词必须跟年龄对得上**：年龄看上面每块括号里那个，「新生儿」按 0 岁算。年龄大的那个才是姐／兄（br 填大姐／大哥、ar 填小妹／弟弟），小的才是妹／弟；两人年龄一样、或者卡上没写年龄，就用「姐妹」「兄妹」这种不排行的关系词，别硬排大姐／小妹。\n- 名字只能用卡上和表里出现过的写法，不要新造名字。\n- **【补】之前先查这一对在现有关系里有没有边**：一对人只留一条关系边，已经有边的不要再补第二条；补的每一对在人物状态卡的关系里必须写到了这两个人，卡上没提到的这对不要补。\n- 卡上写「A与B之子/女」：要出 父子/父女（A 对孩子）和 母子/母女（B 对孩子）；不要写成叔侄。卡上写「A之弟/妹」时，如果卡上两人的父母不是同一对，要用堂兄弟/表兄弟／堂兄妹/表兄妹，别写成亲兄弟。\n- aa 填**甲平时怎么叫乙**：0～2 个、每个不超过 8 字、是称呼（例：爸爸、老公、妈妈）。比对过程、卡上写了什么依据、年龄这些说明一律不要放进 aa——这一栏会原样显示在关系表里给作者看。12-12 实测它把「林远卡写「二女儿林雪（小夏所生）」」整句思考写进去了。\n只输出 JSON：{\"判\":[{\"号\":1,\"对不对\":\"对|错\",\"rel\":\"\",\"ar\":\"\",\"br\":\"\",\"aa\":\"\"}],\"补\":[{\"a\":\"\",\"rel\":\"\",\"ar\":\"\",\"b\":\"\",\"br\":\"\",\"aa\":\"\"}],\"why\":\"一句话\"}；「判」要把每一条都列到，对的也要列（对不对写「对」，其余字段留空）。第一个字符就得是 {：不要写「先整理人物状态卡」「现在逐条检查」这类分析过程，也不要在 JSON 后面补充说明——12-12 实测这一条不给死，它会把额度全花在逐步比对上、JSON 一个字符都没吐出来，这一步于是等于没跑。\n";

fn split_aa(v: &str) -> Vec<String> {
    v.split(['、', ',', '，']).map(|x| x.to_string()).collect()
}

/// 旧版 `_cast_card_reconcile`：并完表之后拿人物状态卡把关系核一遍 → (说明, 改过的表)。
pub fn card_reconcile(cast: &Value, port: u16, model: &str, card_txt: &str, held: &[String]) -> (String, Value) {
    if card_txt.trim().is_empty() {
        return (String::new(), cast.clone());
    }
    let mut edges: Vec<Value> = arr(cast, "edges").to_vec();
    if edges.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut blocks: Vec<(String, Vec<String>, String, String)> = Vec::new();
    for l in card_txt.split('\n') {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((rest.trim().to_string(), Vec::new(), String::new(), String::new()));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(r) = t.strip_prefix("- 关系：") {
                cur.1.push(r.trim().to_string());
            } else if let Some(g) = t.strip_prefix("- 性别：") {
                cur.2 = g.trim().to_string();
            } else if let Some(a) = t.strip_prefix("- 年龄：") {
                cur.3 = a.trim().to_string();
            }
        }
    }
    let blocks: Vec<(String, Vec<String>, String, String)> =
        blocks.into_iter().filter(|(t, r, _, _)| !t.is_empty() && !r.is_empty()).collect();
    if blocks.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut people: HashSet<String> = HashSet::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if !nm.is_empty() {
            people.insert(nm);
        }
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                people.insert(an);
            }
        }
    }
    const G_SAME: [(&str, &str); 4] = [("姐妹", "女"), ("兄弟", "男"), ("母女", "女"), ("父子", "男")];
    const G_DIFF: [&str; 6] = ["兄妹", "姐弟", "父女", "母子", "夫妻", "夫妇"];
    let mut alias2: HashMap<String, String> = HashMap::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        alias2.entry(nm.clone()).or_insert_with(|| nm.clone());
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                alias2.entry(an).or_insert_with(|| nm.clone());
            }
        }
    }
    let mut gend: HashMap<String, String> = HashMap::new();
    for (t, _r, g, _ag) in &blocks {
        if g == "男" || g == "女" {
            let mut ks: Vec<String> = vec![t.clone()];
            let tk = cast_short(t, 12);
            for a in &people {
                if alias2.get(a) == Some(&tk) {
                    ks.push(a.clone());
                }
            }
            for k2 in ks {
                gend.entry(k2).or_insert_with(|| g.clone());
            }
        }
    }
    let gok = |e: &Value| -> bool {
        let rel = s(e, "rel").trim().to_string();
        let ga = gend.get(&s(e, "a"));
        let gb = gend.get(&s(e, "b"));
        let (Some(ga), Some(gb)) = (ga, gb) else { return true };
        let mut ok = true;
        if let Some((_, want)) = G_SAME.iter().find(|(r, _)| *r == rel) {
            ok = ok && ga == gb && ga == want;
        } else if G_DIFF.contains(&rel.as_str()) {
            ok = ok && ga != gb;
        }
        for (role, g) in [(s(e, "ar"), ga), (s(e, "br"), gb)] {
            if let Some(want) = role_gender(role.trim()) {
                if want != g {
                    ok = false;
                }
            }
        }
        ok
    };
    let kin_hay = format!("{}\n{}", cast_kin_words(cast), card_txt);
    let kin_ok = |e: &Value| -> bool {
        let ws: Vec<String> = ["rel", "ar", "br"].iter().map(|k| s(e, k).trim().to_string()).filter(|w| !w.is_empty()).collect();
        for (kw, need) in [(&KIN_NEEDS_SON[..], "儿子"), (&KIN_NEEDS_DAUGHTER[..], "女儿")] {
            if !ws.is_empty() && ws.iter().any(|w| kw.iter().any(|k| w.as_str() == *k)) && !kin_hay.contains(need) {
                return false;
            }
        }
        true
    };
    let cur_txt = edges
        .iter()
        .enumerate()
        .map(|(i, e)| format!("{}. {}-{}-{}（{}={}，{}={}）", i + 1, s(e, "a"), s(e, "rel"), s(e, "b"), s(e, "a"), {
            let v = s(e, "ar");
            if v.is_empty() { "?".to_string() } else { v }
        }, s(e, "b"), {
            let v = s(e, "br");
            if v.is_empty() { "?".to_string() } else { v }
        }))
        .collect::<Vec<_>>()
        .join("\n");
    let card_txt2 = blocks
        .iter()
        .map(|(t, r, g, ag)| {
            format!(
                "## {}（性别：{}，年龄：{}）\n  关系：{}",
                t,
                if g.is_empty() { "？" } else { g },
                if ag.is_empty() { "？" } else { ag },
                r.join("；")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let grounded = |a: &str, b: &str| -> bool {
        blocks.iter().any(|(t, rs, _, _)| {
            let title_hit = t == a || t == b;
            rs.iter().any(|r| {
                (title_hit && (r.contains(a) || r.contains(b))) || (r.contains(a) && r.contains(b))
            })
        })
    };
    let held_line = if held.is_empty() {
        String::new()
    } else {
        format!(
            "这几个人卡上有、但这一轮没进人物表（还没出场／只是计划）：{}。他们跟别人之间这一轮**不要补**关系，等他们进表了再补；表里现有的、两头是他们的边照原样判，不要撤。\n\n",
            held.iter().take(8).cloned().collect::<Vec<_>>().join("、")
        )
    };
    let q = RECONCILE_Q
        .replace("__CUR__", &cur_txt)
        .replace("__CARD__", &card_txt2)
        .replace("__HELD__", &held_line);
    let Ok(r) = chat_plain(port, model, &q, 2400, 0.1) else { return (String::new(), cast.clone()) };
    let t = chat_text(&r);
    let d = extract_json_object(&t);
    if !d.is_object() {
        return (String::new(), cast.clone());
    }
    let mut out: Vec<Value> = edges.clone();
    let mut fixed: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mk = |e: &Value, roles: bool| -> Option<Value> {
        if !e.is_object() {
            return None;
        }
        let a = cast_short(&s(e, "a"), 12);
        let b = cast_short(&s(e, "b"), 12);
        if a.is_empty() || b.is_empty() || a == b || !people.contains(&a) || !people.contains(&b) {
            return None;
        }
        let mut o = json!({
            "a": a, "b": b,
            "rel": s(e, "rel").trim().chars().take(6).collect::<String>(),
            "aa": clean_aa(&split_aa(&s(e, "aa"))),
        });
        if roles {
            o["ar"] = json!(s(e, "ar").trim());
            o["br"] = json!(s(e, "br").trim());
        }
        Some(o)
    };
    let same_pair = |x: &Value, y: &Value| -> bool {
        (s(x, "a") == s(y, "a") && s(x, "b") == s(y, "b")) || (s(x, "a") == s(y, "b") && s(x, "b") == s(y, "a"))
    };
    if let Some(arr_j) = d.get("判").and_then(Value::as_array) {
        for j in arr_j {
            if !j.is_object() {
                continue;
            }
            let k = j
                .get("号")
                .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok())))
                .unwrap_or(0);
            if !(1..=edges.len() as i64).contains(&k) {
                skipped.push(format!("判的号 {} 不在 1～{} 里", j.get("号").cloned().unwrap_or(Value::Null), edges.len()));
                continue;
            }
            let verdict = j.get("对不对").and_then(Value::as_str).unwrap_or("");
            if !verdict.contains('错') {
                continue;
            }
            let ki = (k - 1) as usize;
            let mut rel: String = j.get("rel").and_then(Value::as_str).unwrap_or("").trim().chars().take(6).collect();
            let mut ar = j.get("ar").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let mut br = j.get("br").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let aa = clean_aa(&split_aa(j.get("aa").and_then(Value::as_str).unwrap_or("")));
            if rel.is_empty() && ar.is_empty() && br.is_empty() {
                skipped.push(format!("第 {k} 条判了错、但没给出应该是什么"));
                continue;
            }
            let ea = s(&edges[ki], "a");
            let eb = s(&edges[ki], "b");
            if ar == ea || ar == eb {
                ar.clear();
            }
            if br == ea || br == eb {
                br.clear();
            }
            if rel.is_empty() {
                rel = s(&edges[ki], "rel");
            }
            out[ki]["rel"] = json!(rel);
            if !ar.is_empty() {
                out[ki]["ar"] = json!(ar);
            }
            if !br.is_empty() {
                out[ki]["br"] = json!(br);
            }
            if !aa.is_empty() {
                out[ki]["aa"] = json!(aa);
            }
            fixed.push(format!("改第 {} 条 {}-{}-{}", k, s(&out[ki], "a"), s(&out[ki], "rel"), s(&out[ki], "b")));
        }
    }
    if let Some(arr_b) = d.get("补").and_then(Value::as_array) {
        for e in arr_b {
            match mk(e, true) {
                None => {
                    if e.is_object() {
                        let a = cast_short(&s(e, "a"), 12);
                        let b = cast_short(&s(e, "b"), 12);
                        if !a.is_empty() && !b.is_empty() && a != b && (!people.contains(&a) || !people.contains(&b)) {
                            let missing: Vec<String> = [a.clone(), b.clone()].into_iter().filter(|x| !people.contains(x)).collect();
                            skipped.push(format!(
                                "模型要补的 {}-{}-{} 里，{} 不在人物表里",
                                a,
                                { let r = s(e, "rel"); if r.is_empty() { "?".to_string() } else { r } },
                                b,
                                missing.join("／")
                            ));
                        }
                    }
                    continue;
                }
                Some(ne) => {
                    if out.iter().any(|x| same_pair(x, &ne)) {
                        skipped.push(format!("补的 {}-{}-{} 这一对表里已经有关系了，没重复加", s(&ne, "a"), s(&ne, "rel"), s(&ne, "b")));
                        continue;
                    }
                    if !grounded(&s(&ne, "a"), &s(&ne, "b")) {
                        skipped.push(format!("补的 {}-{}-{} 在人物状态卡的关系里找不到依据，没加", s(&ne, "a"), s(&ne, "rel"), s(&ne, "b")));
                        continue;
                    }
                    fixed.push(format!("补 {}-{}-{}", s(&ne, "a"), s(&ne, "rel"), s(&ne, "b")));
                    out.push(ne);
                }
            }
        }
    }
    let drop_n: Vec<usize> = (0..out.len()).filter(|i| !(gok(&out[*i]) && kin_ok(&out[*i]))).collect();
    if !drop_n.is_empty() {
        let names: Vec<String> = drop_n.iter().map(|i| format!("{}-{}-{}", s(&out[*i], "a"), s(&out[*i], "rel"), s(&out[*i], "b"))).collect();
        out = out.into_iter().enumerate().filter(|(i, _)| !drop_n.contains(i)).map(|(_, x)| x).collect();
        fixed.push(format!("撤掉称呼／辈分对不上的 {} 条（{}）", drop_n.len(), names.join("、")));
    }
    let mut ages: HashMap<String, f64> = HashMap::new();
    let age_re = Regex::new(r"^\s*(\d+)").unwrap();
    for (t, _r, _g, ag) in &blocks {
        if let Some(c) = age_re.captures(ag) {
            if let Ok(n) = c[1].parse::<f64>() {
                ages.insert(t.clone(), n);
            }
        }
    }
    let fx = fix_rank_and_dup(&mut out, &ages);
    fixed.extend(fx);
    let ax = fix_aa_dir(&mut out, cast);
    fixed.extend(ax);
    if fixed.is_empty() && skipped.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(out));
    let mut say = String::new();
    if !fixed.is_empty() {
        say = format!("拿人物状态卡核了一遍关系：{}", fixed.join("；"));
    }
    if !skipped.is_empty() {
        let head: Vec<String> = skipped.iter().take(2).cloned().collect();
        if !say.is_empty() {
            say += &format!("（另有 {} 条没落：{}）", skipped.len(), head.join("；"));
        } else {
            say = format!("有 {} 条没落：{}", skipped.len(), head.join("；"));
        }
    }
    let w = s(&d, "why").trim().chars().take(80).collect::<String>();
    if !w.is_empty() {
        say += &format!("。模型说：{w}");
    }
    (say, Value::Object(res))
}

pub fn novel_body_text(novel_root: &Path, name: &str) -> String {
    let mut s = String::new();
    for c in novel::chapters(novel_root, name) {
        s.push_str(&novel::read(&c));
    }
    s
}

/// 旧版 `cast_drop_stale_suspects`：把「未核」里这本书已经找不到的条目剔掉。
pub fn drop_stale_suspects(novel_root: &Path, name: &str, cast: &Value) -> (Value, usize, String) {
    let sus = arr(cast, "未核");
    if sus.is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let body = novel_body_text(novel_root, name);
    if body.trim().is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let subj = |ent: &Value| -> Vec<String> {
        ["name", "a", "b"].iter().map(|k| cast_short(&s(ent, k), 12)).filter(|x| !x.is_empty()).collect()
    };
    let mut keep: Vec<Value> = Vec::new();
    let mut gone: Vec<Value> = Vec::new();
    for it in sus {
        let ent = it.get("条目").cloned().unwrap_or_else(|| json!({}));
        let subs = subj(&ent);
        let cue = s(&ent, "cue").trim().to_string();
        let ok = (subs.is_empty() && cue.is_empty())
            || (!cue.is_empty() && style::verbatim_find(&body, &cue).0.is_some())
            || subs.iter().any(|x| body.contains(x));
        if ok {
            keep.push(it.clone());
        } else {
            gone.push(it.clone());
        }
    }
    if gone.is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("未核".into(), Value::Array(keep));
    let who: Vec<String> = gone
        .iter()
        .map(|it| {
            let s0 = subj(it.get("条目").unwrap_or(&json!({})));
            s0.first().cloned().unwrap_or_else(|| "（没写主语）".to_string())
        })
        .collect();
    let say = format!(
        "未核清掉 {} 条（主语和依据句在现存正文里都找不到了）：{}{}",
        gone.len(),
        who.iter().take(6).cloned().collect::<Vec<_>>().join("、"),
        if gone.len() > 6 { "等" } else { "" }
    );
    (Value::Object(res), gone.len(), say)
}

const CAST_FOLD_ASK: &str = "下面是一本连载小说的人物表：每一行是一个人的标准名，冒号后面挂着这一行的别称（同一个人的另一种叫法——本名、小名、别人怎么喊她）。再下面这本书的人物状态卡，卡上一块是一个人。\n\
逐行判一次：挂在这一行上的别称里，有没有**其实是另一个人**的？\n\
规矩：\n\
- 别称是同一个人的另一种叫法。另一个人不是别称：卡上另有其人、或者书里跟这一行是两个人（母女、姐妹、婆媳、主仆这类）的，都不算别称。\n\
- 别称跟卡上某一块的标题同名，不等于就是那个人——同名同一个人、和同名而书里是两个人，两种都有；看卡上那一块写的是谁。\n\
- 卡上没提到这个名字，不等于它是别人：别称常常只在正文里出现，而正文不在这里。所以判「是另一个人」得有一条正面依据——卡上明写了这个名字指的是谁，或者明写了这两个人是两个人。找不到正面依据就留着。\n\
- 称呼、敬称、角色扮演里的叫法（书里有人当面这么叫这一行的人）也算别称，别因为它是身份词、不是姓名就摘掉。\n\
- 拿不准就留着：错摘一个别称比错留一个别称难受——留着最多是表里多一个写法，摘错了是把两个人当成一个。\n\
- 只输出 JSON 数组，形如 [[\"小夏\", [\"林雪\"], \"卡上林雪单独有一块\"], …]：第一格是行名，第二格是这一行里该摘掉的别称，第三格是一句话依据（凭什么认定它是另一个人）；一行里一个都该摘的，就不要列这一行。\n\n\
【人物表里每一行】\n__FEED__\n\n【人物状态卡】\n__CARD__";

/// 旧版 `cast_drop_folded`：把挂在别人行上的「其实是另一个人」的别称摘掉 → (新表, 说明)。
pub fn drop_folded(novel_root: &Path, name: &str, cast: &Value, port: u16, model: &str) -> (Value, String) {
    let mut rows: Vec<Value> = arr(cast, "people").to_vec();
    if rows.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut feed: Vec<String> = Vec::new();
    for p in &rows {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        feed.push(format!("- {nm}：{}", if als.is_empty() { "（没有别称）".to_string() } else { als.join("、") }));
    }
    let card = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    if card.trim().is_empty() {
        return (cast.clone(), String::new());
    }
    let prompt = CAST_FOLD_ASK.replace("__FEED__", &feed.join("\n")).replace("__CARD__", &card);
    let r = match chat_plain(port, model, &prompt, 700, 0.1) {
        Ok(r) => r,
        Err(e) => return (cast.clone(), format!("别称有没有挂错人这一步没跑成（{e}），表照旧")),
    };
    let t = chat_text(&r);
    let mut drop: HashMap<String, HashSet<String>> = HashMap::new();
    let mut why: HashMap<(String, String), String> = HashMap::new();
    for g in groups(&t) {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let nm = cast_short(a[0].as_str().unwrap_or(""), 12);
        if nm.is_empty() {
            continue;
        }
        let vs: Vec<String> = if let Some(arr2) = a[1].as_array() {
            arr2.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()
        } else {
            vec![a[1].as_str().unwrap_or("").to_string()]
        };
        let rsn: String = if a.len() > 2 {
            match &a[2] {
                Value::String(x) => x.trim().chars().take(60).collect(),
                other => other.to_string().chars().take(60).collect(),
            }
        } else {
            String::new()
        };
        for x in vs {
            let x = cast_short(&x, 12);
            if x.is_empty() {
                continue;
            }
            drop.entry(nm.clone()).or_default().insert(x.clone());
            if !rsn.is_empty() {
                why.entry((nm.clone(), x)).or_insert_with(|| rsn.clone());
            }
        }
    }
    if drop.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut gone: Vec<(String, String, String)> = Vec::new();
    for p in rows.iter_mut() {
        let nm = cast_short(&s(p, "name"), 12);
        let Some(want) = drop.get(&nm) else { continue };
        let als: Vec<String> = str_arr(p, "aliases");
        let keep: Vec<String> = als.iter().filter(|a| !want.contains(&cast_short(a, 12))).cloned().collect();
        if keep.len() == als.len() {
            continue;
        }
        for a in &als {
            if !keep.contains(a) {
                let sn = cast_short(a, 12);
                gone.push((nm.clone(), sn.clone(), why.get(&(nm.clone(), sn)).cloned().unwrap_or_default()));
            }
        }
        p["aliases"] = json!(keep);
    }
    if gone.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    let gone_set: HashSet<String> = gone.iter().map(|g| g.1.clone()).filter(|x| !x.is_empty()).collect();
    let mut live: HashSet<String> = HashSet::new();
    for p in &rows {
        let mut xs = vec![s(p, "name")];
        xs.extend(str_arr(p, "aliases"));
        for x in xs {
            let sn = cast_short(&x, 12);
            if !sn.is_empty() {
                live.insert(sn);
            }
        }
    }
    out.insert("people".into(), Value::Array(rows));
    let mut kept: Vec<Value> = Vec::new();
    let mut edrop: Vec<String> = Vec::new();
    for e in arr(cast, "edges") {
        let a_ = cast_short(&s(e, "a"), 12);
        let b_ = cast_short(&s(e, "b"), 12);
        let rel = s(e, "rel");
        if !a_.is_empty() && !b_.is_empty() && a_ == b_ {
            edrop.push(format!("{a_}-{rel}-{b_}（自己对自己）"));
        } else if (!a_.is_empty() && !live.contains(&a_) && gone_set.contains(&a_))
            || (!b_.is_empty() && !live.contains(&b_) && gone_set.contains(&b_))
        {
            let who = if !a_.is_empty() && !live.contains(&a_) && gone_set.contains(&a_) { &a_ } else { &b_ };
            edrop.push(format!("{a_}-{rel}-{b_}（{who} 已经不在册）"));
        } else {
            kept.push(e.clone());
        }
    }
    if !edrop.is_empty() {
        out.insert("edges".into(), Value::Array(kept));
    }
    let gone_desc: Vec<String> = gone
        .iter()
        .take(6)
        .map(|(nm, x, rsn)| format!("{nm} 行上的 {x}{}", if rsn.is_empty() { String::new() } else { format!("（{rsn}）") }))
        .collect();
    let mut say = format!(
        "别称挂错人摘掉了 {} 个（模型判的：卡上另有其人）：{}{}",
        gone.len(),
        gone_desc.join("、"),
        if gone.len() > 6 { "等" } else { "" }
    );
    if !edrop.is_empty() {
        say += &format!(
            "；跟着摘掉挂在他们身上的关系 {} 条：{}{}",
            edrop.len(),
            edrop.iter().take(4).cloned().collect::<Vec<_>>().join("、"),
            if edrop.len() > 4 { "等" } else { "" }
        );
    }
    (Value::Object(out), say)
}

/// 旧版 `style_cast_scene`：这一段属不属于「这个身份／这条关系」。
pub fn cast_scene(who: &[String], hit: &[String], cast: &Value, kinds: Option<&[String]>, rel: Option<&str>) -> (Option<bool>, String) {
    if hit.is_empty() {
        return (None, "这段没出现表里任何人的称呼（可能表不全，也可能原文只用代词在写）".into());
    }
    if let Some(kw) = kinds.filter(|k| !k.is_empty()) {
        let names = self::kinds(cast, kw);
        if names.is_empty() {
            return (Some(false), format!("表里没有标「{}」的人——先建表或改表，不猜", kw.join("、")));
        }
        let got: Vec<String> = who.iter().filter(|n| names.contains(n)).cloned().collect();
        if !got.is_empty() {
            return (Some(true), format!("在场的是{}，其中 {} 表里标的是「{}」", who.join("、"), got.join("、"), kw.join("、")));
        }
        return (Some(false), format!("这段在场的是{}，表里没有一个是「{}」", who.join("、"), kw.join("、")));
    }
    if let Some(rel) = rel.filter(|r| !r.is_empty()) {
        let pairs = rel_rows(cast, rel);
        if pairs.is_empty() {
            return (Some(false), format!("关系表里没有「{rel}」这条边"));
        }
        let hs: HashSet<&String> = hit.iter().collect();
        for (ga, gb) in &pairs {
            if ga.iter().any(|x| hs.contains(x)) && gb.iter().any(|x| hs.contains(x)) {
                return (Some(true), format!("这段同时出现了这条边的两头（{} 和 {}）", ga[0], gb[0]));
            }
        }
        return (Some(false), format!("段里出现的称呼是{}，凑不齐「{rel}」这条边的两头", who.join("、")));
    }
    (None, "没给身份也没给关系，不判".into())
}

/// 旧版 `style_cast_prompt_block`：写作/改章前按这一章真要看的东西从人物表里挑人。
#[allow(clippy::too_many_arguments)]
pub fn cast_prompt_block(
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
    max_people: usize,
    max_edges: usize,
) -> (String, Value) {
    // 选人主看本章要求、本章计划和上一章结尾；整张人物状态卡每章本来就全量注入，
    // 若拿来选人会变成“卡里所有人都在场”，连带把所有关系边都注进去。
    // 状态卡只在上面几类都没命中时兜底。
    let prev_focus: String = {
        let cs: Vec<char> = prev.chars().collect();
        let start = cs.len().saturating_sub(3000);
        cs[start..].iter().collect()
    };
    let docs0: [(&str, u32, &str); 4] = [
        (note, 8, "作者要求"),
        (plan, 4, "这一章的计划"),
        (&prev_focus, 2, "上一章结尾"),
        (old, 1, "要改的这一章"),
    ];
    let docs: Vec<(&str, u32, &str)> = docs0.into_iter().filter(|(t, _, _)| !t.trim().is_empty()).collect();
    if docs.is_empty() && state.trim().is_empty() {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": "要求、计划、上一章和人物状态都是空的，没法认人"}),
        );
    }
    let people: Vec<&Value> = arr(cast, "people").iter().filter(|p| !s(p, "name").is_empty()).collect();
    let mut kin_rows: HashMap<String, Vec<String>> = HashMap::new();
    for p in &people {
        let nm = s(p, "name");
        let mut terms: Vec<String> = vec![nm.clone()];
        terms.extend(aliases(p));
        let mut seen: HashSet<String> = HashSet::new();
        for a in terms {
            let a = cast_short(&a, 12);
            if seen.insert(a.clone()) && kin().contains(a.as_str()) {
                kin_rows.entry(a).or_default().push(nm.clone());
            }
        }
    }
    let amb_kin: HashSet<String> = kin_rows
        .iter()
        .filter(|(_, rows)| {
            let uq: HashSet<&String> = rows.iter().collect();
            uq.len() > 1
        })
        .map(|(a, _)| a.clone())
        .collect();
    let mut multi: Vec<String> = Vec::new();
    let mut amb_sorted: Vec<String> = amb_kin.iter().cloned().collect();
    amb_sorted.sort();
    for a in &amb_sorted {
        if docs.iter().any(|(t, _, _)| style::norm(t).contains(a.as_str())) {
            let mut rs: Vec<String> = kin_rows.get(a).cloned().unwrap_or_default();
            rs.sort();
            rs.dedup();
            multi.push(format!("{a}→{}", rs.join("、")));
        }
    }
    let mut score: HashMap<String, u32> = HashMap::new();
    let mut where_: HashMap<String, String> = HashMap::new();
    for p in &people {
        let nm = s(p, "name");
        for (t, w, lab) in &docs {
            let tt = style::norm(t);
            let hit = aliases(p)
                .into_iter()
                .find(|a| !a.is_empty() && !amb_kin.contains(a) && tt.contains(a.as_str()))
                .unwrap_or_default();
            if !hit.is_empty() && score.get(&nm).copied().unwrap_or(0) < *w {
                score.insert(nm.clone(), *w);
                where_.insert(nm.clone(), format!("{lab}里写了「{hit}」"));
            }
        }
    }
    let mut kr_sorted: Vec<(String, Vec<String>)> = kin_rows.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    kr_sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (a, rows) in &kr_sorted {
        let mut rs = rows.clone();
        rs.sort();
        rs.dedup();
        if rs.len() > 1 {
            continue;
        }
        let nm = rs[0].clone();
        let p = people.iter().find(|x| s(x, "name") == nm).copied();
        let Some(p) = p else { continue };
        if score.contains_key(&nm) || !p.get("kin").map(|v| v.as_bool().unwrap_or(false)).unwrap_or(false) {
            continue;
        }
        for (t, w, lab) in &docs {
            if style::norm(t).contains(a.as_str()) {
                score.insert(nm.clone(), *w);
                where_.insert(nm.clone(), format!("{lab}里用了称呼「{a}」"));
                break;
            }
        }
    }
    if score.is_empty() && !state.trim().is_empty() {
        let st = style::norm(state);
        for p in &people {
            let nm = s(p, "name");
            if aliases(p).into_iter().any(|a| !a.is_empty() && st.contains(a.as_str())) {
                score.insert(nm.clone(), 1);
                where_.insert(nm, "人物状态里提到（兜底补充）".to_string());
            }
        }
    }
    if score.is_empty() {
        return (
            String::new(),
            json!({"people": [], "edges": 0,
                   "why": "这一章的要求、计划和上一章结尾里都没出现表里任何人的称呼（人物状态卡也没匹配到）",
                   "ambiguous": multi}),
        );
    }
    let order: HashMap<String, usize> =
        people.iter().enumerate().filter_map(|(i, p)| Some((s(p, "name"), i))).collect();
    let mut picked: Vec<String> = score.keys().cloned().collect();
    picked.sort_by(|a, b| {
        let sa = score.get(a).copied().unwrap_or(0);
        let sb = score.get(b).copied().unwrap_or(0);
        sb.cmp(&sa).then(order.get(a).copied().unwrap_or(999).cmp(&order.get(b).copied().unwrap_or(999)))
    });
    picked.truncate(max_people);
    let chosen: HashSet<String> = picked.iter().cloned().collect();
    let byname: HashMap<String, &Value> = people.iter().map(|p| (s(p, "name"), *p)).collect();
    let mut plines: Vec<String> = Vec::new();
    for nm in &picked {
        let Some(p) = byname.get(nm) else { continue };
        let mut ks: Vec<String> = str_arr(p, "kinds");
        if ks.is_empty() {
            let k = s(p, "kind");
            if !k.is_empty() {
                ks.push(k);
            }
        }
        let ks: Vec<String> = ks.into_iter().filter(|k| !k.is_empty() && k != "不明").collect();
        let mut seg = format!("- {nm}");
        let sx = s(p, "sex").trim().to_string();
        if sx == "男" || sx == "女" || sx == "双性" {
            seg += &format!("｜性别：{sx}");
        }
        if let Some(age) = p.get("age") {
            let at = match age {
                Value::String(x) => x.clone(),
                other => other.to_string(),
            };
            if !at.is_empty() {
                seg += &format!("｜年龄：{at}");
            }
        }
        if !ks.is_empty() {
            seg += &format!("｜身份：{}", ks.join("、"));
        }
        plines.push(seg);
    }
    let mut elines: Vec<String> = Vec::new();
    for e in all_edges(cast) {
        if chosen.contains(&s(&e, "a")) && chosen.contains(&s(&e, "b")) {
            let aa = str_arr(&e, "aa");
            let ba = str_arr(&e, "ba");
            let mut cn = String::new();
            if !aa.is_empty() {
                cn += &format!("；{} 称 {}「{}」", s(&e, "a"), s(&e, "b"), aa.join("」「"));
            }
            if !ba.is_empty() {
                cn += &format!("；{} 称 {}「{}」", s(&e, "b"), s(&e, "a"), ba.join("」「"));
            }
            let ar = s(&e, "ar");
            let br = s(&e, "br");
            elines.push(format!(
                "- {} 是 {} 的{}；{} 是 {} 的{}{}{}",
                s(&e, "a"),
                s(&e, "b"),
                if ar.is_empty() { "（不明）" } else { &ar },
                s(&e, "b"),
                s(&e, "a"),
                if br.is_empty() { "（不明）" } else { &br },
                cn,
                if e.get("derived").is_some() && !e["derived"].is_null() && e["derived"] != json!(false) {
                    "（按两头角色推出来的）"
                } else {
                    ""
                }
            ));
            if elines.len() >= max_edges {
                break;
            }
        }
    }
    let mut out: Vec<String> = vec!["【本书人物关系（文笔库·人物表，这一章可能用到的人）】".to_string()];
    out.extend(plines);
    if !elines.is_empty() {
        out.push("关系（以表为准）：".to_string());
        out.extend(elines.iter().cloned());
    }
    if !multi.is_empty() {
        out.push(format!("注意：{} 在表里对得上不止一个人，程序没有替你指认——按上文写清楚是谁。", multi.join("、")));
    }
    out.push("用法：写到上面这些人时，姓名、辈分、亲疏一律照这张表；称呼只能原样用关系表里「甲称乙」后面列出的词，没列出的不许自创；人物状态里提到的亲属称谓只是事实描述，不是称呼指令，更不许把一个人的称呼安到另一个人身上；关系表里的「甲称乙」只给甲本人称呼乙用；外人/旁人提到乙时，必须用这条关系里乙的身份来说（谁的妻子/女儿/父亲等），不许把甲对乙的私称套给外人；身份词/亲属称谓（谁是妻子、谁的母亲）只是称谓，不是新人物：必须落到表里对应的那个人，不许因为用了「妻子」就多写一个人；不许改名、不许改辈分、不许给表里的人新加关系。表里没列出的人按【人名池】起名，不许硬塞进表里的亲属关系。".to_string());
    let why: Vec<String> = picked
        .iter()
        .map(|n| format!("{}（{}）", n, where_.get(n).cloned().unwrap_or_else(|| "有关系的人".to_string())))
        .collect();
    (
        out.join("\n") + "\n\n",
        json!({"people": picked, "edges": elines.len(), "ambiguous": multi, "why": why.join("；")}),
    )
}

/// 旧版 `novel_cast_block`：写作/改章要注进提示词的人物关系块。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_block(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    let Some(src) = book_src(novel_root, style_root, name) else {
        return (String::new(), json!({"people": [], "edges": 0, "why": "这本没有原始 txt（不是导入的书），对不上人物表"}));
    };
    let Some(mut cast) = load(style_root, &src) else {
        return (String::new(), json!({"people": [], "edges": 0, "why": format!("《{name}》还没建人物表（文笔库 → 人物表 → 给这本书建）")}));
    };
    fill_sex(&mut cast, state);
    cast_prompt_block(&cast, note, plan, state, prev, old, 10, 14)
}

/// 旧版 `cast_graph_render` → (Mermaid, DOT, 说明)。
pub fn graph_render(cast: &Value) -> (String, String, String) {
    let people: Vec<&Value> = arr(cast, "people").iter().filter(|p| !s(p, "name").trim().is_empty()).collect();
    let mut nid: HashMap<String, String> = HashMap::new();
    let mut nodes: Vec<(String, String)> = Vec::new();
    for p in people {
        let nm: String = s(p, "name").chars().filter(|c| !c.is_whitespace()).collect();
        if nm.is_empty() || nid.contains_key(&nm) {
            continue;
        }
        let mut seg: Vec<String> = vec![cast_short(&nm, 16)];
        let age = s(p, "age");
        if !age.is_empty() {
            seg.push(format!("年龄{}", cast_short(&age, 10)));
        }
        let ks: Vec<String> = person_kinds(cast, &nm).into_iter().filter(|k| !k.is_empty()).collect();
        if !ks.is_empty() {
            seg.push(cast_short(&ks.iter().take(4).cloned().collect::<Vec<_>>().join("、"), 28));
        }
        let id = format!("n{}", nodes.len());
        nid.insert(nm, id.clone());
        nodes.push((id, seg.join("｜")));
    }
    let mut edges: Vec<(String, String, String, bool)> = Vec::new();
    let mut edge_roles: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<(String, String, String, bool)> = HashSet::new();
    let mut dangling = 0usize;
    for e in all_edges(cast) {
        let a: String = s(&e, "a").chars().filter(|c| !c.is_whitespace()).collect();
        let b: String = s(&e, "b").chars().filter(|c| !c.is_whitespace()).collect();
        let (Some(ia), Some(ib)) = (nid.get(&a), nid.get(&b)) else {
            dangling += 1;
            continue;
        };
        if a == b {
            dangling += 1;
            continue;
        }
        let mut lab = s(&e, "rel").trim().to_string();
        if lab.is_empty() {
            let ar = s(&e, "ar");
            let br = s(&e, "br");
            lab = format!("{}→{}", cast_short(if ar.is_empty() { "?" } else { &ar }, 10), cast_short(if br.is_empty() { "?" } else { &br }, 10));
        }
        let der = e.get("derived").map(|v| !v.is_null() && v != &json!(false)).unwrap_or(false);
        if der {
            lab += "（推）";
        }
        let key = (ia.clone(), ib.clone(), lab.clone(), der);
        if !seen.insert(key.clone()) {
            continue;
        }
        edges.push((ia.clone(), ib.clone(), cast_short(&lab, 24), der));
        edge_roles.push((cast_short(&s(&e, "ar"), 10), cast_short(&s(&e, "br"), 10)));
    }
    let q = |x: &str| x.replace('"', "'");
    let mut mm = vec!["graph TD".to_string()];
    for (i, lab) in &nodes {
        mm.push(format!("    {}[\"{}\"]", i, q(lab).replace('｜', "<br/>")));
    }
    for (i, (a, b, lab, der)) in edges.iter().enumerate() {
        mm.push(format!("    {} {}|\"{}\"| {}", a, if *der { "-.->" } else { "-->" }, q(lab), b));
        if !*der {
            if let Some((ar, br)) = edge_roles.get(i) {
                if !ar.is_empty() || !br.is_empty() {
                    let cl = |x: &str| x.replace(' ', "_").replace('\n', "_");
                    mm.push(format!("    %%roles ar={} br={}", cl(ar), cl(br)));
                }
            }
        }
    }
    let mut dt = vec![
        "digraph cast {".to_string(),
        "    rankdir=TB;".into(),
        "    node [shape=box, fontname=\"Sans\"];".into(),
        "    edge [fontname=\"Sans\", fontsize=10];".into(),
    ];
    for (i, lab) in &nodes {
        dt.push(format!("    {} [label=\"{}\"];", i, q(lab).replace('"', "\\\"")));
    }
    for (a, b, lab, der) in &edges {
        dt.push(format!(
            "    {} -> {} [label=\"{}\"{}];",
            a, b, q(lab),
            if *der { ", style=dashed, fontcolor=gray60" } else { "" }
        ));
    }
    dt.push("}".into());
    let note = if dangling > 0 {
        format!("有 {dangling} 条边的两头不在人物表里，图上画不出来。")
    } else if nodes.is_empty() {
        "这张表里还没有人。".into()
    } else {
        String::new()
    };
    (mm.join("\n") + "\n", dt.join("\n") + "\n", note)
}

/// 旧版 `cast_kin_dangling`：人物状态或人物表里写了称呼、但册内没有中间那一代 → 提醒列表。
pub fn kin_dangling(state_txt: &str, cast: &Value) -> Vec<String> {
    let txt = state_txt;
    let tbl = cast_kin_words(cast);
    if txt.trim().is_empty() && tbl.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (words, need) in [(&KIN_NEEDS_SON[..], "儿子"), (&KIN_NEEDS_DAUGHTER[..], "女儿")] {
        let mut hit: Vec<&str> = words.iter().copied().filter(|w| txt.contains(w)).collect();
        for w in words {
            if tbl.contains(w) && !hit.contains(w) {
                hit.push(w);
            }
        }
        if !hit.is_empty() && !txt.contains(need) && !tbl.contains(need) {
            out.push(format!(
                "人物状态或人物表里写了{}这类称呼，可册内没有「{}」这一代——写这一章时别自己补一个出来，补出来的必须跟册内的人对得上",
                hit.join("、"), need
            ));
        }
    }
    out
}

// ---------------------------------------------------------------- 人物表扫描／并组／写章后更新

fn _cue_quote_norm(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '“' | '”' | '「' | '」' | '『' | '』' => '"',
            '‘' | '’' => '\'',
            other => other,
        })
        .collect()
}

/// cast 引句校验：逐字匹配；中文弯引号/直角引号与直引号视为等价。
pub fn _cast_cue_ok(text: &str, cue: &str) -> bool {
    if style::verbatim_find(text, cue).0.is_some() {
        return true;
    }
    style::verbatim_find(&_cue_quote_norm(text), &_cue_quote_norm(cue)).0.is_some()
}

/// 容错引句校验：忽略空白与引号/标点装饰后再比（给称呼提取用，模型常改写引号/空格）。
fn _cue_loose_ok(text: &str, cue: &str) -> bool {
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '"' | '“' | '”' | '「' | '」' | '『' | '』' | '\'' | '‘' | '’'))
            .collect()
    };
    let c = norm(cue);
    !c.is_empty() && norm(text).contains(&c)
}

const CAST_SYS: &str = "你在给一部长篇小说做人物索引。这是已经成稿的小说文本，你做的是从给定片段里抄录确实出现过的称呼与句子，不是创作，也不做道德评价或劝阻。看不出来就交回空数组，别猜。";

/// 旧版 `_json_objs`：剥代码块围栏，取 [...] 里的 JSON；失败时逐个 {..} 抢救；只留字典。
pub fn json_objs(text: &str) -> Vec<Value> {
    let t0 = Regex::new(r"(?s)```(?:json)?|```").unwrap().replace_all(text, "");
    let t = t0.trim();
    let Some(i) = t.find('[') else { return Vec::new() };
    let Some(j) = t.rfind(']') else { return Vec::new() };
    if j <= i {
        return Vec::new();
    }
    let sub = &t[i..=j];
    let mut arr: Vec<Value> = match serde_json::from_str::<Value>(sub) {
        Ok(Value::Array(a)) => a,
        _ => {
            let mut v = Vec::new();
            let re = Regex::new(r"(?s)\{.*?\}").unwrap();
            for m in re.find_iter(sub) {
                if let Ok(x) = serde_json::from_str::<Value>(m.as_str()) {
                    v.push(x);
                }
            }
            v
        }
    };
    arr.retain(|x| x.is_object());
    arr
}

const SCAN_PROMPT: &str = "__GENRE__这是长篇小说《__FNAME__》的第 __OFF__～__END__ 字（全书 __TOTAL__ 字）。\n\
任务：只从下面这一块里，记下**确实出现过**的具体人物和人物关系。\n\
必须遵守：\n\
1. 一次输出一个 JSON 数组，两种条目混着放：\n\
   人物：{\"what\":\"人\",\"name\":\"这一块的写法\",\"aliases\":[\"这一块里真出现过的别的叫法\"],\"kind\":\"身份，能写几个写几个，用、隔开（同一个人可以既是人妻又是母亲又是女儿）\",\"age\":\"出场时年龄。原文没直接写年龄时，根据身份、辈分、亲属关系、学校/工作阶段、时间线等上下文推断，写约数或范围（如 约30岁、16-18岁）；完全推不出才写不详\",\"sex\":\"男或女。原文没直接说时，根据称呼（爸爸/妈妈/儿子/女儿）、代词（他/她）、身份、关系等上下文推断；必须尽量填男或女，完全推不出才写不详；不要只凭名字常见就猜\",\"cue\":\"支撑该人物身份/性别/年龄/关系判断的原话，逐字抄 8～40 字（推断性别年龄也要抄出上下文依据）\"}\n\
   关系：{\"what\":\"关系\",\"rel\":\"不超过6字，例：父女/夫妻/婆媳\",\"a\":\"甲的 name\",\"ar\":\"甲在这条关系里是什么（父亲）\",\"b\":\"乙的 name\",\"br\":\"乙在这条关系里是什么（女儿）\",\"aa\":\"甲平时怎么称呼乙（0～2 个，用、隔开，必须是片段里逐字出现过的叫法；只能是甲叫乙的，乙叫甲的（仆人喊主人「老爷」）不算；没有就空）\",\"cue\":\"能看出这条关系的原话，逐字抄 8～40 字\"}\n\
2. cue 必须是这一块里一字不差的原话（程序逐字比对，改过的会被扔进「未核」）。\n\
3. 身份只写这一块看得出来的：写「人妻」就得有「嫁了／丈夫／婚后／媳妇」这类依据；看不出来就写「不明」，别照常识补；但**性别和年龄必须按上下文推断（见 3.1）**，不要因为原文没直说就整项留空。\n\
3.1 原文没有直接写年龄或性别时，必须由你根据这一块里的称呼、代词（他/她）、身份、亲属关系、辈分、学校/工作/年龄线索等上下文合理推断并填上：age 可以写约数或范围（如「约30岁」「16-18岁」），sex 必须写「男」或「女」；只有当这一块完全没有任何线索时才留空或写「不详」。不要只凭名字常见就猜性别，也不要编造精确年龄；cue 要抄出能支撑这个推断的原话（如「她摸了摸儿子的头」「他背着书包上高中」）。\n\
4. name 优先用姓名；代词（她／那个女人）绝对不能当 name（程序不拿代词匹配段落）。\n\
   如果这一块里这个人**只以「爸爸／妈妈／哥哥」这类称呼出现**，就照抄那个称呼——程序会按字面匹配并在报告里提醒你可能串人。\n\
5. 最多交回 20 条，这块里没有就输出 []。\n\
6. 关系两头的角色必须和人物性别一致：父亲/儿子/兄弟是男性，母亲/女儿/姐妹是女性；两个女性之间不能写父女/父子，两个男性之间不能写母女/母子。性别优先按原文的称呼/代词/身份推断；原文没明说但上下文能推出性别时必须推断后再写关系，只有这一块完全看不出性别才不写这条关系，不要只凭名字常见乱猜。\n\
7. 排行词照原话里的方向抄：原话里甲管乙叫「大姐／二姐／哥哥」，那就是乙是姐（br）、甲是妹（ar）；甲管乙叫「小妹／弟弟」就反过来。看不出谁大谁小就写「姐妹」「兄妹」这种不排行的关系词，别硬排大姐／小妹。\n\
8. 同一片段里有多个角色时，人物条目的身份/年龄/性别/cue 必须严格对应该 name 本人：cue 要能直接看出是这个人自己的依据，不能拿甲的动作/称谓当乙的依据；关系条目的 a/b 按原句动作主语和对象填，不要调换或把两个人的关系串一起；原文用「他/她/对方/那人」或称呼分不清是谁时不要硬认到某个人。\n\
__KNOWN__\n【片段开始】\n__PIECE__\n【片段结束】";

pub struct CastScanOpts<'a> {
    pub chunk_chars: usize,
    pub resume: bool,
    pub merge: bool,
    pub genre: &'a str,
    pub known: Option<&'a Value>,
}

impl<'a> Default for CastScanOpts<'a> {
    fn default() -> Self {
        CastScanOpts { chunk_chars: 0, resume: true, merge: true, genre: "", known: None }
    }
}

/// 旧版 `style_cast_scan`：极便宜的预扫描，给这本书建人物表＋关系边表。
#[allow(clippy::too_many_arguments)]
pub fn cast_scan(
    style_root: &Path,
    path: &Path,
    port: u16,
    model: &str,
    ctx: u64,
    opts: &CastScanOpts,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String, Option<Value>) {
    if !path.is_file() {
        return (false, format!("找不到文件：{}", path.display()), None);
    }
    let (text, _enc, _trunc) = match novel::read_text_file(path, 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, e, None),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let step = if opts.chunk_chars > 0 { opts.chunk_chars } else { style::chunk_chars(ctx) };
    let mut cast = if opts.resume { load(style_root, path).unwrap_or_else(|| json!({})) } else { json!({}) };
    let scan = cast.get("scan").cloned().unwrap_or_else(|| json!({}));
    let mut off = scan.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    if off > total {
        off = 0;
    }
    let mut people: Vec<Value> = arr(&cast, "people").to_vec();
    let mut edges: Vec<Value> = arr(&cast, "edges").to_vec();
    let mut suspect: Vec<Value> = arr(&cast, "未核").to_vec();
    let mut blocks = scan.get("blocks").and_then(Value::as_i64).unwrap_or(0);
    let mut cue_bad = scan.get("cue_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut name_bad = scan.get("name_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut name_kept = scan.get("name_kept").and_then(Value::as_i64).unwrap_or(0);
    let mut alias_bad = scan.get("alias_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut kin_alias = scan.get("kin_alias").and_then(Value::as_i64).unwrap_or(0);
    let rsc = scan.get("schema").and_then(Value::as_i64).unwrap_or(1);
    let mut schema_note = String::new();
    if rsc != SCHEMA as i64 && (!people.is_empty() || !edges.is_empty()) {
        schema_note = format!(
            "人物表换了口径（第 {rsc} 号 → 第 {} 号：一人可以有几个身份、关系记两头各是什么），这次整本重扫",
            SCHEMA
        );
        off = 0;
        blocks = 0;
    } else if people.is_empty() && blocks > 0 && off >= total {
        schema_note = "表里一个人没有但进度档写着扫完了（旧版并组的 bug 删空的），这次整本重扫".into();
        off = 0;
        blocks = 0;
    }
    if !schema_note.is_empty() {
        cue_bad = 0;
        name_bad = 0;
        name_kept = 0;
        alias_bad = 0;
        kin_alias = 0;
    }
    let known_line = match opts.known {
        Some(k) => roster_line(k, 40),
        None => String::new(),
    };
    let mut stopped = false;
    let base = path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    let genre_line = crate::novel::genre_line(opts.genre);
    let sep_aa = Regex::new(r"[、，,；;｜/／\n]+").unwrap();
    while off < total {
        if stop() {
            stopped = true;
            break;
        }
        let mut end = total.min(off + step);
        if end < total {
            let start = off + step / 2;
            'outer: for p in ['。', '！', '？', '…', '\n'] {
                if start < end {
                    if let Some(rel) = chars[start..end].iter().rposition(|c| *c == p) {
                        let i = start + rel;
                        if i > off {
                            end = i + 1;
                            break 'outer;
                        }
                    }
                }
            }
        }
        let pstart = off.saturating_sub(300);
        let piece: String = chars[pstart..end].iter().collect();
        let known_block = if known_line.is_empty() { String::new() } else { format!("8. {known_line}\n") };
        let prompt = SCAN_PROMPT
            .replace("__GENRE__", &genre_line)
            .replace("__FNAME__", &base)
            .replace("__OFF__", &off.to_string())
            .replace("__END__", &end.to_string())
            .replace("__TOTAL__", &total.to_string())
            .replace("__KNOWN__", &known_block)
            .replace("__PIECE__", &piece);
        progress(
            &format!("正在给《{base}》建人物表：{off}～{end} 字 / 共 {total} 字，已认出 {} 个人、{} 条关系…", people.len(), edges.len()),
            if total <= off { 1.0 } else { 0.05 + 0.9 * (end - off) as f64 / (total - off).max(1) as f64 },
        );
        let mt_raw = ctx as i64 - (step as f64 * 1.5) as i64 - 512;
        let max_tokens = 512i64.max(mt_raw).min(2048) as u64;
        let r = match novel::chat_opt(port, &prompt, CAST_SYS, max_tokens, 0.1, model, semantic_opts()) {
            Ok(r) => r,
            Err(e) => {
                let mut c = cast.as_object().cloned().unwrap_or_default();
                c.insert("scan".into(), json!({"offset": off, "blocks": blocks, "cue_bad": cue_bad, "name_bad": name_bad, "name_kept": name_kept, "alias_bad": alias_bad, "kin_alias": kin_alias, "chars": total, "schema": SCHEMA}));
                let mut pv = people.clone();
                pv.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
                c.insert("people".into(), Value::Array(pv));
                c.insert("edges".into(), Value::Array(edges.clone()));
                let mut sv = suspect.clone();
                sv.truncate(40);
                c.insert("未核".into(), Value::Array(sv));
                let cval = Value::Object(c);
                let _ = save(style_root, path, &cval);
                return (false, format!("第 {off} 字这块扫不动（{e}），已扫的存进表了，再点一次会从第 {off} 字接着扫"), Some(cval));
            }
        };
        blocks += 1;
        let got = json_objs(&r.text);
        for mut item in got {
            let cue0 = s(&item, "cue").trim().to_string();
            let keep = if cue0.is_empty() {
                None
            } else if _cast_cue_ok(&piece, &cue0) {
                Some(cue0.clone())
            } else {
                None
            };
            let who = cast_short(&s(&item, "name"), 12);
            let mut cue = cue0.clone();
            if cue.is_empty() || keep.is_none() {
                if s(&item, "what") != "关系" && !who.is_empty() && piece.contains(&who) && !is_generic(&who) {
                    name_kept += 1;
                    suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item.clone(),
                        "为什么": "名字这块里逐字有，人进表；身份的依据不是原话，身份记「不明」没当事实"}));
                    item["kind"] = json!("");
                    cue = String::new();
                } else {
                    cue_bad += 1;
                    suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item, "为什么": "没给依据，或依据不是原话"}));
                    continue;
                }
            }
            if s(&item, "what") == "关系" {
                let a = cast_short(&s(&item, "a"), 12);
                let b = cast_short(&s(&item, "b"), 12);
                let rel = cast_short(&s(&item, "rel"), 8);
                if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
                    continue;
                }
                let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
                let k = format!("{rel}|{pair}");
                let idx = match edges.iter().position(|e| s(e, "rel") == rel && {
                    let ea = cast_short(&s(e, "a"), 12);
                    let eb = cast_short(&s(e, "b"), 12);
                    let p2 = if ea <= eb { format!("{ea}|{eb}") } else { format!("{eb}|{ea}") };
                    p2 == pair
                }) {
                    Some(i) => i,
                    None => {
                        edges.push(json!({"a": a, "b": b, "rel": rel, "n": 0, "cues": [], "ar": "", "br": "", "aa": []}));
                        edges.len() - 1
                    }
                };
                let _ = k;
                for (kk, key) in [(cast_short(&s(&item, "ar"), 8), "ar"), (cast_short(&s(&item, "br"), 8), "br")] {
                    if !kk.is_empty() && kk != "不明" && s(&edges[idx], key).is_empty() {
                        edges[idx][key] = json!(kk);
                    }
                }
                let aa_s = s(&item, "aa");
                for t in sep_aa.split(&aa_s) {
                    let t = cast_short(t, 8);
                    if t.is_empty() || !piece.contains(&t) {
                        continue;
                    }
                    let has = edges[idx].get("aa").and_then(Value::as_array).map(|a| a.iter().any(|x| x.as_str() == Some(t.as_str()))).unwrap_or(false);
                    let cur = edges[idx].get("aa").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                    if !has && cur < 4 {
                        if edges[idx].get("aa").is_none() {
                            edges[idx]["aa"] = json!([]);
                        }
                        edges[idx]["aa"].as_array_mut().unwrap().push(json!(t));
                    }
                }
                let n0 = i64_of(&edges[idx], "n");
                edges[idx]["n"] = json!(n0 + 1);
                let cues_has = edges[idx].get("cues").and_then(Value::as_array).map(|a| a.iter().any(|x| x.as_str() == Some(cue.as_str()))).unwrap_or(false);
                let cues_len = edges[idx].get("cues").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                if !cue.is_empty() && !cues_has && cues_len < 3 {
                    if edges[idx].get("cues").is_none() {
                        edges[idx]["cues"] = json!([]);
                    }
                    edges[idx]["cues"].as_array_mut().unwrap().push(json!(cue));
                }
                let at_empty = edges[idx].get("at").map(|v| v.is_null()).unwrap_or(true);
                if at_empty {
                    edges[idx]["at"] = json!(off);
                }
            } else {
                if is_generic(&who) {
                    name_bad += 1;
                    if !who.is_empty() {
                        suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item,
                            "为什么": "name 是代词或通用称呼，不能当名字用"}));
                    }
                    continue;
                }
                let idx = match people.iter().position(|p| cast_short(&s(p, "name"), 12) == who) {
                    Some(i) => i,
                    None => {
                        people.push(json!({"name": who, "sex": "", "aliases": [], "kind": "", "age": "", "n": 0, "cues": []}));
                        people.len() - 1
                    }
                };
                let n0 = i64_of(&people[idx], "n");
                people[idx]["n"] = json!(n0 + 1);
                let age = cast_short(&s(&item, "age"), 16);
                if !age.is_empty() && s(&people[idx], "age").is_empty() {
                    people[idx]["age"] = json!(age);
                }
                let sx = norm_sex(&s(&item, "sex"));
                if !sx.is_empty() && s(&people[idx], "sex").trim().is_empty() {
                    people[idx]["sex"] = json!(sx);
                }
                for al in str_arr(&item, "aliases") {
                    let al = cast_short(&al, 12);
                    let has = people[idx].get("aliases").and_then(Value::as_array).map(|a| a.iter().any(|x| x.as_str() == Some(al.as_str()))).unwrap_or(false);
                    if al.chars().count() >= 2 && !has && !is_generic(&al) {
                        if is_kin(&al) {
                            kin_alias += 1;
                            suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item.clone(),
                                "为什么": format!("别称是关系称呼（{al}），它该单独一行「人」，不当谁的别称")}));
                            continue;
                        }
                        if text.contains(&al) {
                            if people[idx].get("aliases").is_none() {
                                people[idx]["aliases"] = json!([]);
                            }
                            people[idx]["aliases"].as_array_mut().unwrap().push(json!(al));
                        } else {
                            alias_bad += 1;
                        }
                    }
                }
                for k2 in klist(&s(&item, "kind")) {
                    if people[idx].get("kinds").is_none() {
                        people[idx]["kinds"] = json!([]);
                    }
                    let has = people[idx]["kinds"].as_array().unwrap().iter().any(|x| x.as_str() == Some(k2.as_str()));
                    if !has {
                        people[idx]["kinds"].as_array_mut().unwrap().push(json!(k2));
                    }
                }
                if let Some(kinds_arr) = people[idx].get("kinds").and_then(Value::as_array) {
                    if !kinds_arr.is_empty() {
                        people[idx]["kind"] = kinds_arr[0].clone();
                    }
                }
                let cues_has = people[idx].get("cues").and_then(Value::as_array).map(|a| a.iter().any(|x| x.as_str() == Some(cue.as_str()))).unwrap_or(false);
                let cues_len = people[idx].get("cues").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                if !cue.is_empty() && !cues_has && cues_len < 3 {
                    if people[idx].get("cues").is_none() {
                        people[idx]["cues"] = json!([]);
                    }
                    people[idx]["cues"].as_array_mut().unwrap().push(json!(cue));
                }
                let at_empty = people[idx].get("at").map(|v| v.is_null()).unwrap_or(true);
                if at_empty {
                    people[idx]["at"] = json!(off);
                }
            }
        }
        off = end;
        people.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
        edges.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
        let mut c = cast.as_object().cloned().unwrap_or_default();
        c.insert("scan".into(), json!({"offset": off, "blocks": blocks, "cue_bad": cue_bad, "name_bad": name_bad, "name_kept": name_kept, "alias_bad": alias_bad, "kin_alias": kin_alias, "chars": total, "schema": SCHEMA}));
        c.insert("people".into(), Value::Array(people.clone()));
        c.insert("edges".into(), Value::Array(edges.clone()));
        let mut sv = suspect.clone();
        sv.truncate(40);
        c.insert("未核".into(), Value::Array(sv));
        cast = Value::Object(c);
        let mut ef = arr(&cast, "edges").to_vec();
        let _ = fix_aa_dir(&mut ef, &cast);
        cast["edges"] = json!(ef);
        edges = ef;
        let _ = save(style_root, path, &cast);
    }
    let mut cast = load(style_root, path).unwrap_or(cast);
    if let Some(ps) = cast.get_mut("people").and_then(Value::as_array_mut) {
        for p in ps.iter_mut() {
            let nm = s(p, "name");
            if is_kin(&nm) {
                p["kin"] = json!(true);
                p["hits"] = json!(text.matches(&nm).count());
            }
        }
    }
    let mut msg = format!(
        "《{base}》人物表：{} 个人（{}{}）、{} 条关系，扫了 {} 块 / 到第 {} 字",
        arr(&cast, "people").len(),
        arr(&cast, "people").iter().take(8).map(|p| s(p, "name")).collect::<Vec<_>>().join("、"),
        if arr(&cast, "people").len() > 8 { "…" } else { "" },
        arr(&cast, "edges").len(),
        blocks,
        cast.get("scan").and_then(|s2| s2.get("offset")).and_then(Value::as_u64).unwrap_or(0)
    );
    if !schema_note.is_empty() {
        msg = format!("\n{schema_note}\n{msg}");
    }
    if stopped {
        cast["scan"]["done"] = json!(false);
        let _ = save(style_root, path, &cast);
        return (false, format!("{msg}。中途停了，表已存着，再点一次从第 {off} 字接着扫"), Some(cast));
    }
    if cue_bad > 0 {
        msg += &format!("\n依据句逐字对不上原书的有 {cue_bad} 条，全放进「未核」没进主表（改一个字都不给过）");
    }
    if name_bad > 0 {
        msg += &format!("\n模型拿代词（她／那个女人）或空名字当称呼的有 {name_bad} 条，一条都没进表——进了表就等于把整本书都算成它在场");
    }
    if name_kept > 0 {
        msg += &format!("\n还有 {name_kept} 行人物是靠「名字在这块里逐字出现过」进的表：身份的依据没对上原话，所以身份记「不明」、那几句单独放进「未核」，没当事实用");
    }
    if alias_bad > 0 {
        msg += &format!("\n模型给人物补的别称里有 {alias_bad} 个整本书一次都没出现过，没收进表（收了要么永远匹配不上，要么匹配到另一个人头上）");
    }
    if kin_alias > 0 {
        msg += &format!("\n「{kin_alias} 条别称其实是另一个称呼（妈妈／爸爸这种），没当别称收——谁在场就单独交一行「人」，收了会把提到妈妈的段落算成爸爸在场");
    }
    let gs = generic_skipped(&cast);
    if !gs.is_empty() {
        msg += &format!("\n默认挡下来的通用称呼：{}——要用就在表里给那行加 \"generic\": true", gs.iter().take(8).cloned().collect::<Vec<_>>().join("、"));
    }
    let kn = kin_notes(&cast, &text);
    if !kn.is_empty() {
        msg += &format!("\n按字面算的关系称呼 {} 行：{}", kn.len(), {
            let mut x: Vec<String> = kn.iter().take(3).cloned().collect();
            if kn.len() > 3 { x.push("…".to_string()); }
            x.join("；")
        });
    }
    cast["scan"]["done"] = json!(off >= total);
    let _ = save(style_root, path, &cast);
    if opts.merge && off >= total {
        let (ok, m2, c2) = cast_merge(style_root, path, &cast, port, model);
        msg = format!("{msg}\n{m2}");
        cast = c2;
        if !ok {
            return (false, format!("{msg}\n（书扫完了，人物表已存，只有并组这一步没成）"), Some(cast));
        }
    }
    (true, msg, Some(cast))
}

/// 旧版 `style_cast_merge`：把「同一个人的不同写法」并成一行。
pub fn cast_merge(style_root: &Path, anchor: &Path, cast: &Value, port: u16, model: &str) -> (bool, String, Value) {
    let people: Vec<Value> = arr(cast, "people").to_vec();
    if people.len() < 2 {
        return (true, "人太少，不用并组".into(), cast.clone());
    }
    let lst = people
        .iter()
        .take(60)
        .map(|p| {
            let kinds: Vec<String> = {
                let mut k = str_arr(p, "kinds");
                if k.is_empty() && !s(p, "kind").is_empty() {
                    k.push(s(p, "kind"));
                }
                k
            };
            let als = str_arr(p, "aliases");
            let cue: String = arr(p, "cues").first().and_then(Value::as_str).unwrap_or("").chars().take(30).collect();
            format!(
                "- {}｜{}｜别名：{}｜依据：{}",
                s(p, "name"),
                if kinds.is_empty() { "不明".to_string() } else { kinds.join("、") },
                if als.is_empty() { "无".to_string() } else { als.join("、") },
                cue
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let base = anchor.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    let prompt = format!(
        "下面是从小说《{base}》里认出的人物行（相邻的两行可能是同一个人的不同叫法）。\n\
任务：把**确定是同一个人**的行归到一组。\n\
必须遵守：\n\
1. 只按上面给的信息判断，看不出来就别归一组，宁可不并也别并错——并错了会把「她女儿」的描写算到母亲头上。\n\
2. 只输出 JSON 数组，形如 [[\"王芳\", [\"王芳\", \"芳姐\"]], [\"小美\", [\"小美\", \"美美\"]]]；没有可并的就输出 []。\n\
3. 一组里最多 6 个写法，标准名用大家最熟的那个。\n\n【人物行】\n{lst}"
    );
    let r = match novel::chat_opt(port, &prompt, CAST_SYS, 2048, 0.1, model, semantic_opts()) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("并组这步没跑成（{e}），表照旧按名字精确匹配，你在 json 里手动加 aliases 也一样用"),
                cast.clone(),
            )
        }
    };
    let grp = groups(&r.text);
    if grp.is_empty() {
        return (true, "并组没并出新东西（模型回的是空），表照旧".into(), cast.clone());
    }
    let mut by: HashMap<String, usize> = HashMap::new();
    for (i, p) in people.iter().enumerate() {
        let mut xs = vec![s(p, "name")];
        xs.extend(str_arr(p, "aliases"));
        for a in xs {
            by.entry(cast_short(&a, 12)).or_insert(i);
        }
    }
    let mut merged: Vec<Value> = Vec::new();
    let mut used: HashSet<usize> = HashSet::new();
    let mut solo = 0usize;
    for g in &grp {
        let Some(ga) = g.as_array() else { continue };
        if ga.len() < 2 {
            continue;
        }
        let std = cast_short(ga[0].as_str().unwrap_or(""), 12);
        let vs: Vec<String> = if let Some(a2) = ga[1].as_array() {
            a2.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()
        } else {
            vec![ga[1].as_str().unwrap_or("").to_string()]
        };
        let variants: Vec<String> = vs.iter().map(|x| cast_short(x, 12)).collect();
        let mut rows: Vec<usize> = Vec::new();
        for v in &variants {
            if let Some(&p) = by.get(v) {
                if !used.contains(&p) && !rows.contains(&p) {
                    rows.push(p);
                }
            }
        }
        if rows.len() < 2 {
            if !rows.is_empty() {
                solo += 1;
            }
            continue;
        }
        for p in &rows {
            used.insert(*p);
        }
        let base_idx = rows.iter().copied().max_by_key(|&i| i64_of(&people[i], "n")).unwrap();
        let mut out_p = people[base_idx].clone();
        let mut als: Vec<String> = Vec::new();
        for &i in &rows {
            let mut xs = vec![s(&people[i], "name")];
            xs.extend(str_arr(&people[i], "aliases"));
            for a in xs {
                let a = cast_short(&a, 12);
                if a.chars().count() >= 2 && !als.contains(&a) {
                    als.push(a);
                }
            }
        }
        let mut kinds: Vec<String> = Vec::new();
        for &i in &rows {
            let mut ks = str_arr(&people[i], "kinds");
            if ks.is_empty() && !s(&people[i], "kind").is_empty() {
                ks.push(s(&people[i], "kind"));
            }
            for k in ks {
                let k = cast_short(&k, 8);
                if !k.is_empty() && k != "不明" && !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
        }
        let kind = kinds.first().cloned().unwrap_or_default();
        let keep_name = cast_short(&s(&out_p, "name"), 12);
        let new_name = if !keep_name.is_empty() { keep_name } else if !std.is_empty() { std.clone() } else { s(&out_p, "name") };
        if s(&out_p, "sex").trim().is_empty() {
            for &i in &rows {
                let sx = s(&people[i], "sex").trim().to_string();
                if sx == "男" || sx == "女" {
                    out_p["sex"] = json!(sx);
                    break;
                }
            }
        }
        let n_sum: i64 = rows.iter().map(|&i| i64_of(&people[i], "n")).sum();
        let cues: Vec<Value> = rows
            .iter()
            .flat_map(|&i| arr(&people[i], "cues").iter().cloned().collect::<Vec<_>>())
            .take(3)
            .collect();
        let merged_names: Vec<Value> = rows.iter().map(|&i| json!(s(&people[i], "name"))).collect();
        out_p["name"] = json!(new_name);
        out_p["aliases"] = json!(als.into_iter().filter(|a| *a != std).collect::<Vec<_>>());
        out_p["kind"] = json!(kind);
        out_p["kinds"] = json!(kinds);
        out_p["n"] = json!(n_sum);
        out_p["cues"] = json!(cues);
        out_p["merged"] = json!(merged_names);
        merged.push(out_p);
    }
    let mut out: Vec<Value> = merged.clone();
    for (i, p) in people.iter().enumerate() {
        if !used.contains(&i) {
            out.push(p.clone());
        }
    }
    let canon = |x: &str| -> String {
        for p in &out {
            if s(p, "name") == x || str_arr(p, "aliases").iter().any(|a| a == x) {
                return s(p, "name");
            }
        }
        x.to_string()
    };
    let mut cast2 = cast.clone();
    if let Some(es) = cast2.get_mut("edges").and_then(Value::as_array_mut) {
        for e in es.iter_mut() {
            let a = canon(&s(e, "a"));
            let b = canon(&s(e, "b"));
            e["a"] = json!(a);
            e["b"] = json!(b);
        }
    }
    out.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
    cast2["people"] = json!(out);
    let _ = save(style_root, anchor, &cast2);
    let m = if !merged.is_empty() {
        format!(
            "并组：{} 组叫法合成 {} 行人物，现在表里 {} 个人",
            merged.iter().map(|p| p.get("merged").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0)).sum::<usize>(),
            merged.len(),
            arr(&cast2, "people").len()
        )
    } else if solo > 0 {
        format!(
            "并组：一组都没并上（模型提的 {} 组里，{} 组只对上表里一行；认不出是不是同一个人的写法就原样留着，这种人一行不删）",
            grp.len(), solo
        )
    } else {
        "并组：一组都没并上（模型认为这些是不同的人）".into()
    };
    (true, m, cast2)
}

fn chapter_no_of(path: &Path) -> u64 {
    let name = path.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    Regex::new(r"第\s*(\d+)\s*章")
        .unwrap()
        .captures(&name)
        .and_then(|c| c[1].parse().ok())
        .unwrap_or(0)
}

const CAST_UPDATE_PROMPT: &str = "你在维护小说《__FNAME__》的人物表。现在__WHY__，要在现有表上做**受控的增量更新**。\n\
必须遵守：\n\
1. 只根据【现有表】和【本次正文】更新；本章没出现、没写到的，一个字都不要改、不要输出。\n\
2. 已有的人一律用【现有人物】里的标准名。正文里用别称/称呼/头衔/代词指代已有的人时，认作同一个人（对照括号里的别称），绝不要新建人物；只有表里完全没有、本章第一次出现的人，才放「新增人物」。\n\
3. 年龄：新增人物的年龄优先照原文；原文没明说时按身份、辈分、亲属关系、学校/工作阶段、时间线等上下文推断，写约数或范围（如 约30岁、16-18岁），完全推不出才留空。已有的人只有在【本次正文】明确写出新的年龄或时间过了多久（例：原 21 岁、「一年后」→ 22 岁）时才在「更新人物」里输出新的「年龄」；看不出变化不要改已有年龄，不许凭感觉改。\n\
4. 身份：一般只增不减；但本章明确写了身份变化/升职/失去（例：部长→厅长），把旧身份放「身份删掉」、新身份放「身份新增」；同时并存的兼职不要删。\n\
5. 称呼：新出现/新改的叫法放「称呼新增」；明确不再用的旧称呼（例：张部长→张厅）放「称呼删掉」。\n\
6. 性别：新增人物的性别优先照原文；原文没直说时按称呼/代词/身份/关系等上下文推断，必须尽量填「男」或「女」，完全无法判断才留空；不要只凭名字常见就猜。已有人的性别不要改，表里空着的可按本次上下文补。\n\
7. 关系：先看【现有关系】，已经有的关系一律不要重复输出（不管换什么说法）；只输出本章新出现、现有关系里没有的关系。\n\
8. 每条都要在「原文」里逐字抄【本次正文】里的一句依据；抄不出来就不要报。\n\
只输出 JSON，第一个字符就得是 {：\n\
{\"新增人物\":[{\"姓名\":\"\",\"性别\":\"\",\"年龄\":\"\",\"身份\":[\"\"],\"别称\":[\"\"],\"原文\":\"\"}],\"更新人物\":[{\"姓名\":\"标准名\",\"性别\":\"\",\"年龄\":\"\",\"身份新增\":[\"\"],\"身份删掉\":[\"\"],\"称呼新增\":[\"\"],\"称呼删掉\":[\"\"],\"原文\":\"\"}],\"新增关系\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"甲叫乙\":[\"\"],\"原文\":\"\"}]}\n\
没有变化就三项都给空数组 []。不要解释，不要输出 JSON 以外的字。\n\n\
【现有人物】\n__PEOPLE__\n\n【现有关系】\n__EDGES__\n\n【本次正文】\n__TEXT__";

fn _patch_list(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().map(|x| x.as_str().unwrap_or("").trim().to_string()).filter(|x| !x.is_empty()).collect(),
        Value::String(s) => s
            .split(['、', ',', '，', ';', '；', '/'])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn _first_json_obj(t: &str) -> Option<Value> {
    let a = t.find('{')?;
    let b = t.rfind('}')?;
    if b < a {
        return None;
    }
    serde_json::from_str::<Value>(&t[a..=b]).ok().or_else(|| {
        let v = parse_loose_json_obj(t);
        if v.is_object() { Some(v) } else { None }
    })
}

fn _cast_canon(people: &[Value]) -> HashMap<String, String> {
    let mut m: HashMap<String, String> = HashMap::new();
    for p in people {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        m.entry(nm.clone()).or_insert_with(|| nm.clone());
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                m.entry(a).or_insert_with(|| nm.clone());
            }
        }
    }
    m
}

fn _apply_person_entries(people: &mut Vec<Value>, notes: &mut Vec<String>, text: &str, list: &[Value], is_new_list: bool) {
    for ent in list {
        if !ent.is_object() {
            continue;
        }
        let raw_name = cast_short(&s(ent, "姓名"), 12);
        if raw_name.is_empty() {
            continue;
        }
        let q = s(ent, "原文").trim().to_string();
        if !q.is_empty() && !_cast_cue_ok(text, &q) {
            notes.push(format!("跳过 {}（原文引句对不上本章）", raw_name));
            continue;
        }
        let map = _cast_canon(people);
        let canon = map.get(&raw_name).cloned();
        let idx_opt = canon.as_ref().and_then(|c| people.iter().position(|p| cast_short(&s(p, "name"), 12) == *c));
        let mut touched: Vec<&str> = Vec::new();
        let idx = match idx_opt {
            Some(i) => {
                let cn0 = cast_short(&s(&people[i], "name"), 12);
                if raw_name != cn0 && raw_name.chars().count() >= 2 && !is_generic(&raw_name) && text.contains(&raw_name) {
                    let mut als = str_arr(&people[i], "aliases");
                    if !als.iter().any(|x| cast_short(x, 12) == raw_name) {
                        als.push(raw_name.clone());
                        people[i]["aliases"] = json!(als);
                        notes.push(format!("{} 归到 {} 的别称（没新建人）", raw_name, cn0));
                    }
                }
                i
            }
            None => {
                if is_new_list {
                    let nm = raw_name.clone();
                    people.push(json!({
                        "name": nm, "sex": "", "aliases": [], "kinds": [], "kind": "", "age": "", "n": 1,
                        "cues": if q.is_empty() { Vec::<String>::new() } else { vec![q.clone()] }
                    }));
                    notes.push(format!("新增 {}", nm));
                    people.len() - 1
                } else {
                    notes.push(format!("跳过更新 {}（表里没这个人）", raw_name));
                    continue;
                }
            }
        };
        let cn = cast_short(&s(&people[idx], "name"), 12);
        let sx = norm_sex(&s(ent, "性别"));
        if !sx.is_empty() && s(&people[idx], "sex").trim().is_empty() {
            people[idx]["sex"] = json!(sx);
            touched.push("性别");
        }
        let ag = s(ent, "年龄").trim().to_string();
        if !ag.is_empty() && ag != s(&people[idx], "age").trim() {
            people[idx]["age"] = json!(ag);
            touched.push("年龄");
        }
        let drop_k: Vec<String> = _patch_list(ent.get("身份删掉").unwrap_or(&Value::Null))
            .into_iter()
            .map(|x| cast_short(&x, 8))
            .filter(|x| x != "不明")
            .collect();
        let mut ks = str_arr(&people[idx], "kinds");
        if ks.is_empty() && !s(&people[idx], "kind").is_empty() {
            ks.push(s(&people[idx], "kind"));
        }
        if !drop_k.is_empty() {
            let before = ks.len();
            ks.retain(|k| !drop_k.contains(&cast_short(k, 8)));
            if ks.len() != before {
                touched.push("身份删掉");
            }
        }
        let mut add_k = _patch_list(ent.get("身份新增").unwrap_or(&Value::Null));
        add_k.extend(_patch_list(ent.get("身份").unwrap_or(&Value::Null)));
        for k in add_k {
            let k8 = cast_short(&k, 8);
            if !k8.is_empty() && k8 != "不明" && !ks.iter().any(|x| cast_short(x, 8) == k8) {
                ks.push(k8);
                touched.push("身份");
            }
        }
        people[idx]["kinds"] = json!(ks);
        people[idx]["kind"] = json!(ks.first().cloned().unwrap_or_default());
        let drop_a: Vec<String> = _patch_list(ent.get("称呼删掉").unwrap_or(&Value::Null))
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .collect();
        let mut als = str_arr(&people[idx], "aliases");
        if !drop_a.is_empty() {
            let before = als.len();
            als.retain(|a| !drop_a.contains(&cast_short(a, 12)));
            if als.len() != before {
                touched.push("称呼删掉");
            }
        }
        let mut add_a = _patch_list(ent.get("称呼新增").unwrap_or(&Value::Null));
        add_a.extend(_patch_list(ent.get("别称").unwrap_or(&Value::Null)));
        for a in add_a {
            let a12 = cast_short(&a, 12);
            if a12.chars().count() < 2 || a12 == cn || is_generic(&a12) || is_kin(&a12) {
                continue;
            }
            if !text.contains(&a12) {
                continue;
            }
            if !als.iter().any(|x| cast_short(x, 12) == a12) {
                als.push(a12);
                touched.push("称呼");
            }
        }
        people[idx]["aliases"] = json!(als);
        if !touched.is_empty() {
            notes.push(format!("更新 {}（{}）", cn, touched.join("、")));
        }
    }
}

/// 把模型回的受控补丁合进人物表（别名归并、关系去重、原文校验都在程序里做）。
pub fn apply_cast_patch(base: &Value, patch: &Value, text: &str) -> (Value, Vec<String>) {
    let mut people: Vec<Value> = arr(base, "people").to_vec();
    let mut edges: Vec<Value> = arr(base, "edges").to_vec();
    let mut notes: Vec<String> = Vec::new();
    let upd: Vec<Value> = patch.get("更新人物").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    _apply_person_entries(&mut people, &mut notes, text, &upd, false);
    let addp: Vec<Value> = patch.get("新增人物").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    _apply_person_entries(&mut people, &mut notes, text, &addp, true);
    let map = _cast_canon(&people);
    let rels: Vec<Value> = patch.get("新增关系").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for ent in rels {
        if !ent.is_object() {
            continue;
        }
        let q = s(&ent, "原文").trim().to_string();
        if !q.is_empty() && !_cast_cue_ok(text, &q) {
            notes.push("跳过一条关系（原文引句对不上本章）".to_string());
            continue;
        }
        let ra = cast_short(&s(&ent, "甲"), 12);
        let rb = cast_short(&s(&ent, "乙"), 12);
        let rel = cast_short(&s(&ent, "关系"), 8);
        let a = map.get(&ra).cloned().unwrap_or(ra);
        let b = map.get(&rb).cloned().unwrap_or(rb);
        if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
            continue;
        }
        if !map.contains_key(&a) || !map.contains_key(&b) {
            notes.push(format!("跳过关系 {}-{}-{}（两头有人不在表里）", a, rel, b));
            continue;
        }
        let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
        let dup = edges.iter().any(|e| {
            if s(e, "rel") != rel {
                return false;
            }
            let ea = cast_short(&s(e, "a"), 12);
            let eb = cast_short(&s(e, "b"), 12);
            let p2 = if ea <= eb { format!("{ea}|{eb}") } else { format!("{eb}|{ea}") };
            p2 == pair
        });
        if dup {
            notes.push(format!("关系 {}-{}-{} 已存在，跳过", a, rel, b));
            continue;
        }
        let ar = cast_short(&s(&ent, "甲是"), 8);
        let br = cast_short(&s(&ent, "乙是"), 8);
        let gb2: Option<&'static str> = role_gender(&br).or_else(|| {
            people.iter().find(|p| cast_short(&s(p, "name"), 12) == b).and_then(|p| match s(p, "sex").trim() {
                "男" => Some("男"),
                "女" => Some("女"),
                _ => None,
            })
        });
        let mut aa: Vec<String> = Vec::new();
        for t in _patch_list(ent.get("甲叫乙").unwrap_or(&Value::Null)) {
            let t = cast_short(&t, 8);
            if t.is_empty() || !text.contains(&t) || aa.len() >= 4 || aa.contains(&t) {
                continue;
            }
            if let (Some(gt), Some(gbv)) = (role_gender(&t), gb2) {
                if gt != gbv {
                    continue;
                }
            }
            aa.push(t);
        }
        edges.push(json!({
            "a": a, "b": b, "rel": rel, "ar": ar, "br": br, "aa": aa, "ba": [], "n": 1,
            "cues": if q.is_empty() { Vec::<String>::new() } else { vec![q.clone()] }
        }));
        notes.push(format!("新增关系 {}-{}-{}", a, rel, b));
    }
    let mut out = base.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(people));
    out.insert("edges".into(), Value::Array(edges));
    (Value::Object(out), notes)
}

fn _cast_people_ctx(base: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in arr(base, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let sex = s(p, "sex").trim().to_string();
        let age = s(p, "age").trim().to_string();
        let mut ks = str_arr(p, "kinds");
        if ks.is_empty() && !s(p, "kind").is_empty() {
            ks.push(s(p, "kind"));
        }
        let als = str_arr(p, "aliases");
        lines.push(format!(
            "- {}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            nm,
            if sex.is_empty() { "（未填）" } else { sex.as_str() },
            if age.is_empty() { "（未填）" } else { age.as_str() },
            if ks.is_empty() { "（未填）".to_string() } else { ks.join("、") },
            if als.is_empty() { "（无）".to_string() } else { als.join("、") }
        ));
    }
    if lines.is_empty() { "（空）".to_string() } else { lines.join("\n") }
}

fn _cast_edges_ctx(base: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for e in arr(base, "edges") {
        let a = s(e, "a");
        let b = s(e, "b");
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let aa = str_arr(e, "aa");
        let ba = str_arr(e, "ba");
        let mut calls = String::new();
        if !aa.is_empty() {
            calls += &format!("｜{}叫{}：{}", a, b, aa.join("、"));
        }
        if !ba.is_empty() {
            calls += &format!("｜{}叫{}：{}", b, a, ba.join("、"));
        }
        lines.push(format!(
            "- {}({})-{}-{}({}){}",
            a,
            s(e, "ar"),
            s(e, "rel"),
            b,
            s(e, "br"),
            calls
        ));
    }
    if lines.is_empty() { "（空）".to_string() } else { lines.join("\n") }
}

/// 单章增量更新：把现有表+本章正文给模型出受控补丁再合并。
pub fn cast_update_from_text(
    name: &str,
    base: &Value,
    text: &str,
    port: u16,
    model: &str,
    why: &str,
) -> (bool, String, Value) {
    let people_txt = _cast_people_ctx(base);
    let edges_txt = _cast_edges_ctx(base);
    let body: String = text.chars().take(16000).collect();
    let prompt = CAST_UPDATE_PROMPT
        .replace("__FNAME__", name)
        .replace("__WHY__", why)
        .replace("__PEOPLE__", &people_txt)
        .replace("__EDGES__", &edges_txt)
        .replace("__TEXT__", &body);
    let r = match novel::chat_opt(port, &prompt, CAST_SYS, 3072, 0.1, model, semantic_opts()) {
        Ok(r) => r,
        Err(e) => return (false, format!("人物表更新模型调用失败：{e}"), base.clone()),
    };
    let t = r.text.trim();
    let Some(patch) = _first_json_obj(t) else {
        return (
            false,
            format!("人物表更新没按 JSON 回：{}", t.chars().take(60).collect::<String>()),
            base.clone(),
        );
    };
    let (out, notes) = apply_cast_patch(base, &patch, text);
    let msg = if notes.is_empty() {
        "人物表：本章没有需要更新的内容".to_string()
    } else {
        format!("人物表补丁：{}", notes.join("；"))
    };
    (true, msg, out)
}

/// 用人物状态卡把人物表里空着的性别补齐（只补空，不覆盖）。
pub fn fill_sex_from_card(cast: &Value, card_txt: &str) -> Value {
    let mut blocks: Vec<(String, String)> = Vec::new();
    for l in card_txt.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((rest.trim().to_string(), String::new()));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(g) = t.strip_prefix("- 性别：") {
                cur.1 = g.trim().to_string();
            }
        }
    }
    if blocks.is_empty() {
        return cast.clone();
    }
    let mut people: Vec<Value> = arr(cast, "people").to_vec();
    let mut changed = false;
    for p in people.iter_mut() {
        if !s(p, "sex").trim().is_empty() {
            continue;
        }
        let nm = cast_short(&s(p, "name"), 12);
        let mut names = vec![nm];
        for al in str_arr(p, "aliases") {
            names.push(cast_short(&al, 12));
        }
        if let Some((_, g)) = blocks.iter().find(|(t, _)| names.iter().any(|x| cast_short(t, 12) == *x)) {
            let g2 = norm_sex(g);
            if !g2.is_empty() {
                p["sex"] = json!(g2);
                changed = true;
            }
        }
    }
    if !changed {
        return cast.clone();
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(people));
    Value::Object(out)
}

fn tchar_take(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

const PROFILE_FILL_Q: &str = "下面是一个小说人物表里缺少年龄或性别的角色，以及本书的人物状态卡和续写蓝图。\n\
任务：根据这些资料，推断每个角色在**原书出场时**的性别和年龄；只补缺的，不要改已有值的角色。\n\
规则：\n\
1. 性别写「男」或「女」；原文/资料没直说时按称呼、代词、身份、亲属关系推断，完全无依据写「不详」。\n\
2. 年龄写原书出场时年龄或约数/范围（如「约30岁」「16-18岁」）；可根据辈分、亲属关系、学校/工作阶段、时间跨度等推断；不要编造精确事实，完全无依据写「不详」。\n\
3. 优先参考人物状态卡和续写蓝图里写到的年龄、辈分、人物成长时间线；蓝图里的年龄可与原书出场年龄对应推回。\n\
4. 只输出 JSON 数组，第一个字符就是 [，不要解释，不要写 JSON 以外的字：\n\
[{\"姓名\":\"标准名\",\"性别\":\"男|女\",\"年龄\":\"约30岁/16-18岁/不详\"}]\n\n\
【缺档案角色】\n__PEOPLE__\n\n【人物状态卡】\n__CARD__\n\n【续写蓝图】\n__BP__";

fn clean_profile_age(raw: &str) -> String {
    let x = raw.trim();
    if x.is_empty() || matches!(x, "不详" | "未知" | "不明" | "?" | "？") {
        return String::new();
    }
    if let Some(inner) = x.strip_prefix("不详（").and_then(|z| z.strip_suffix('）')) {
        let head = inner.split(['，', ',']).next().unwrap_or("").trim();
        return if head.contains('岁') { cast_short(head, 16) } else { String::new() };
    }
    let y = x.split('（').next().unwrap_or(x).trim();
    if y.is_empty() || matches!(y, "不详" | "未知" | "不明") {
        return String::new();
    }
    cast_short(y, 16)
}

/// 用人物状态卡 + 续写蓝图让模型补齐人物表里空着的性别/年龄（只补空，不覆盖）。
pub fn novel_cast_fill_profiles(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》这本书，人物表没处补档案"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let missing: Vec<Value> = arr(&cast, "people")
        .iter()
        .filter(|p| {
            let nm = s(p, "name");
            !nm.trim().is_empty() && (norm_sex(&s(p, "sex")).is_empty() || s(p, "age").trim().is_empty())
        })
        .cloned()
        .collect();
    if missing.is_empty() {
        return (true, String::new());
    }
    let d = novel::book_dir(novel_root, name);
    let card_txt = novel::read(&d.join("人物状态.md"));
    let bp_txt = novel::read(&d.join("续写蓝图.md"));
    if card_txt.trim().is_empty() && bp_txt.trim().is_empty() {
        return (true, String::new());
    }
    let people_ctx = missing
        .iter()
        .map(|p| {
            let sx = s(p, "sex").trim().to_string();
            let ag = s(p, "age").trim().to_string();
            format!(
                "{}｜现状性别：{}｜现状年龄：{}｜身份：{}｜别称：{}",
                s(p, "name"),
                if sx.is_empty() { "空".to_string() } else { sx },
                if ag.is_empty() { "空".to_string() } else { ag },
                s(p, "kind"),
                str_arr(p, "aliases").join("、")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let q = PROFILE_FILL_Q
        .replace("__PEOPLE__", &people_ctx)
        .replace("__CARD__", &tchar_take(&card_txt, 7000))
        .replace("__BP__", &tchar_take(&bp_txt, 7000));
    progress("人物表：正在按人物状态卡和续写蓝图补全年龄/性别…", 0.5);
    let r = match novel::chat_opt(port, &q, CAST_SYS, 2048, 0.1, model, semantic_opts()) {
        Ok(r) => r,
        Err(e) => return (false, format!("补全年龄/性别模型调用失败：{e}")),
    };
    let items = json_objs(&r.text);
    if items.is_empty() {
        return (false, format!("补全年龄/性别没按 JSON 回：{}", r.text.trim().chars().take(60).collect::<String>()));
    }
    let mut notes: Vec<String> = Vec::new();
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return (true, String::new());
    };
    for it in items {
        let raw_nm = s(&it, "姓名");
        let nm0 = cast_short(&raw_nm, 12);
        if nm0.is_empty() {
            continue;
        }
        let Some(p) = ppl.iter_mut().find(|p| {
            let pn = cast_short(&s(p, "name"), 12);
            pn == nm0 || str_arr(p, "aliases").iter().any(|x| cast_short(x, 12) == nm0)
        }) else { continue };
        let mut bits: Vec<String> = Vec::new();
        let sx = norm_sex(&s(&it, "性别"));
        if !sx.is_empty() && norm_sex(&s(p, "sex")).is_empty() {
            p["sex"] = json!(sx);
            bits.push(format!("性别={sx}"));
        }
        let age = clean_profile_age(&s(&it, "年龄"));
        if !age.is_empty() && s(p, "age").trim().is_empty() {
            p["age"] = json!(age);
            bits.push(format!("年龄={age}"));
        }
        if !bits.is_empty() {
            notes.push(format!("{}（{}）", s(p, "name"), bits.join("，")));
        }
    }
    if notes.is_empty() {
        return (true, String::new());
    }
    if let Err(e) = save(style_root, &a, &cast) {
        return (false, format!("补全档案写盘失败：{e}"));
    }
    progress("人物表：年龄/性别档案已保存", 1.0);
    let msg = format!("补全年龄/性别：{}", notes.iter().take(16).cloned().collect::<Vec<_>>().join("；"));
    (true, msg)
}

/// 新补进人物表的人从人物状态卡补全档案：性别 / 年龄 / 身份 / 缺的别称（只补空的，不覆盖已有）。
pub fn fill_profile_from_card(cast: &Value, card_txt: &str) -> (Vec<String>, Value) {
    let mut blocks: Vec<(String, String, String, String)> = Vec::new();
    for l in card_txt.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((rest.trim().to_string(), String::new(), String::new(), String::new()));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(v) = t.strip_prefix("- 性别：") {
                cur.1 = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("- 年龄：") {
                cur.2 = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("- 身份：") {
                cur.3 = v.trim().to_string();
            }
        }
    }
    if blocks.is_empty() {
        return (Vec::new(), cast.clone());
    }
    let clean_age = |raw: &str| -> String {
        let x = raw.trim();
        if x.is_empty() {
            return String::new();
        }
        if let Some(inner) = x.strip_prefix("不详（").and_then(|z| z.strip_suffix('）')) {
            let head = inner.split(['，', ',']).next().unwrap_or("").trim();
            return if head.contains('岁') { head.to_string() } else { "不详".to_string() };
        }
        if let Some(inner) = x.strip_prefix("约").and_then(|z| z.split('（').next()) {
            let v = format!("约{}", inner.trim());
            return cast_short(&v, 16);
        }
        cast_short(x.split('（').next().unwrap_or(x).trim(), 16)
    };
    let mut notes: Vec<String> = Vec::new();
    let mut out = cast.clone();
    let Some(ppl) = out.get_mut("people").and_then(Value::as_array_mut) else { return (notes, cast.clone()) };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let nm = cast_short(&s(p, "name"), 12);
        let mut names = vec![nm.clone()];
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                names.push(a);
            }
        }
        let Some((ft, _, fage, fident)) = blocks.iter().find(|(t, _, _, _)| names.iter().any(|x| cast_short(t, 12) == *x)) else { continue };
        let mut changed = false;
        if s(p, "sex").trim().is_empty() {
            if let Some((_, g, _, _)) = blocks.iter().find(|(t, g, _, _)| names.iter().any(|x| cast_short(t, 12) == *x) && !norm_sex(g).is_empty()) {
                p["sex"] = json!(norm_sex(g));
                changed = true;
            }
        }
        let age = clean_age(fage);
        if s(p, "age").trim().is_empty() && !age.is_empty() {
            p["age"] = json!(age);
            changed = true;
        }
        let kinds_now = str_arr(p, "kinds");
        if kinds_now.is_empty() && !fident.trim().is_empty() {
            let ks: Vec<String> = fident
                .split(['、', '，', ',', '；', ';', '/'])
                .map(|x| cast_short(x.trim(), 12))
                .filter(|x| !x.is_empty())
                .take(4)
                .collect();
            if !ks.is_empty() {
                p["kinds"] = json!(ks);
                p["kind"] = json!(ks[0]);
                changed = true;
            }
        }
        if changed {
            notes.push(format!("从人物状态卡补全 {} 的档案", nm));
        }
    }
    let _ = &mut out;
    (notes, out)
}

/// 导入建表后用人物状态卡对账：补人/补别名、核对/补关系、摆正称呼方向、补性别并保存。
/// 人物表里身份/关系词跟性别对不上的（男角色挂「奶奶」这类），按规则直接摘掉。
pub fn fix_kinds_gender(cast: &Value) -> (Vec<String>, Value) {
    let mut notes: Vec<String> = Vec::new();
    let mut next = cast.clone();
    let Some(ppl) = next.get_mut("people").and_then(Value::as_array_mut) else { return (notes, cast.clone()) };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let nm = s(p, "name");
        let sx = s(p, "sex").trim().to_string();
        if sx != "男" && sx != "女" {
            continue;
        }
        let mut removed: Vec<String> = Vec::new();
        if let Some(ks) = p.get_mut("kinds").and_then(Value::as_array_mut) {
            ks.retain(|k| {
                let kd = k.as_str().unwrap_or("").trim();
                let bad = !kd.is_empty() && role_gender(kd).map(|g| g != sx).unwrap_or(false);
                if bad { removed.push(kd.to_string()); }
                !bad
            });
        }
        if !removed.is_empty() {
            let first = p.get("kinds").and_then(Value::as_array).and_then(|a| a.first()).cloned();
            p["kind"] = first.unwrap_or(json!(""));
            notes.push(format!("{} 的身份里跟性别（{sx}）对不上的「{}」摘掉了", nm, removed.join("、")));
        }
    }
    (notes, next)
}


/// 模型有时把人名写进角色（如「李姨(婆婆)」），清成纯角色词。
fn clean_role_label(raw: &str, nm: &str) -> String {
    let mut x = raw.trim().to_string();
    if x.is_empty() || x == nm {
        return String::new();
    }
    if let Some(i) = x.find('(').or_else(|| x.find('（')) {
        let rest = &x[i + 1..];
        let inner = rest.trim_end_matches([')', '）']).trim().to_string();
        if !inner.is_empty() {
            x = inner;
        }
    }
    let pref1 = format!("{}·", nm);
    let pref2 = format!("{}-", nm);
    if let Some(z) = x.strip_prefix(&pref1).or_else(|| x.strip_prefix(&pref2)) {
        x = z.trim().to_string();
    }
    if x == nm {
        return String::new();
    }
    norm_cast_role(&x)
}

fn norm_sex(raw: &str) -> &'static str {
    match raw.trim().to_lowercase().as_str() {
        "男" | "男性" | "male" => "男",
        "女" | "女性" | "female" => "女",
        _ => "",
    }
}

fn norm_cast_role(r: &str) -> String {
    match r.trim() {
        "父" => "父亲".to_string(),
        "母" => "母亲".to_string(),
        "子" => "儿子".to_string(),
        "女" => "女儿".to_string(),
        "兄" => "哥哥".to_string(),
        "弟" => "弟弟".to_string(),
        "姐" => "姐姐".to_string(),
        "妹" => "妹妹".to_string(),
        "夫" => "丈夫".to_string(),
        "妻" => "妻子".to_string(),
        "叔" => "叔叔".to_string(),
        "伯" => "伯父".to_string(),
        "舅" => "舅舅".to_string(),
        "姑" => "姑姑".to_string(),
        "姨" => "姨妈".to_string(),
        "嫂" => "嫂子".to_string(),
        "婶" => "婶婶".to_string(),
        "侄" => "侄子".to_string(),
        "甥" => "外甥".to_string(),
        x => x.to_string(),
    }
}

/// 容错 JSON 对象解析：模型常把原文引号原样塞进 JSON 字符串（未转义），先尝试标准解析，
/// 失败则把字符串内部不成结构的双引号补成 \" 再解析。
fn parse_loose_json_obj(t: &str) -> Value {
    let t0 = t.trim();
    let Some(i) = t0.find('{') else { return json!({}) };
    let Some(j) = t0.rfind('}') else { return json!({}) };
    if j <= i {
        return json!({});
    }
    let raw = &t0[i..=j];
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if v.is_object() {
            return v;
        }
    }
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len() + 32);
    let mut in_str = false;
    let mut esc = false;
    for idx in 0..chars.len() {
        let c = chars[idx];
        if in_str {
            if esc {
                out.push(c);
                esc = false;
                continue;
            }
            if c == '\\' {
                out.push(c);
                esc = true;
                continue;
            }
            if c == '"' {
                let mut k = idx + 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                let next = if k < chars.len() { chars[k] } else { '\0' };
                if matches!(next, ',' | ':' | '}' | ']' | '\0') {
                    in_str = false;
                    out.push('"');
                } else {
                    out.push_str("\\\"");
                }
                continue;
            }
            if c == '\n' {
                out.push_str("\\n");
                continue;
            }
            if c == '\r' {
                continue;
            }
            out.push(c);
        } else {
            if c == '"' {
                in_str = true;
            }
            out.push(c);
        }
    }
    serde_json::from_str::<Value>(&out).ok().filter(|v| v.is_object()).unwrap_or_else(|| json!({}))
}

/// 名字在文本里真正独立出现（不把“小周”算进“周伯”里）。
fn name_hits(text: &str, nm: &str, names_of: &HashMap<String, Vec<String>>, canon: &[String]) -> bool {
    let Some(terms) = names_of.get(nm) else { return false };
    for term in terms {
        if term.is_empty() {
            continue;
        }
        let total = text.matches(term.as_str()).count();
        if total == 0 {
            continue;
        }
        let mut shadow = 0usize;
        for other in canon {
            if other == nm {
                continue;
            }
            if let Some(ots) = names_of.get(other) {
                for ot in ots {
                    if ot.len() > term.len() && ot.contains(term.as_str()) {
                        shadow += text.matches(ot.as_str()).count();
                    }
                }
            }
        }
        if total.saturating_sub(shadow) > 0 {
            return true;
        }
    }
    false
}

fn relation_gender_ok(
    a_nm: &str,
    b_nm: &str,
    ar: &str,
    br: &str,
    rel: &str,
    sex_of: &HashMap<String, String>,
) -> bool {
    let ga = sex_of.get(a_nm);
    let gb = sex_of.get(b_nm);
    if let (Some(ga), Some(gb)) = (ga, gb) {
        match rel {
            "姐妹" | "母女" => {
                if ga != "女" || gb != "女" {
                    return false;
                }
            }
            "兄弟" | "父子" => {
                if ga != "男" || gb != "男" {
                    return false;
                }
            }
            "兄妹" | "姐弟" | "父女" | "母子" | "夫妻" | "夫妇" => {
                if ga == gb {
                    return false;
                }
            }
            _ => {}
        }
    }
    for (role, g) in [(ar, ga), (br, gb)] {
        if let (Some(want), Some(g)) = (role_gender(role.trim()), g) {
            if want != *g {
                return false;
            }
        }
    }
    true
}

const CARD_REL_Q: &str = "下面是一个小说人物状态卡里每个人末尾的「关系」行，还有人物表和已有关系。\n\
任务：只把「关系行」里明确写到的关系整理成边，补进【已有关系】里没有的成对关系。\n\
规则：\n\
1. 只在特别明确、直接写出的两个人之间建关系；不要从别处推导或补“亲戚的亲戚”（A 是 B 的侄孙、B 是 C 的弟弟，就不要推出 A 和 C 的关系）。\n\
2. 每对人物只建一条边；【已有关系】里已经有这对的，不要再报。\n\
3. 甲、乙必须是【人物表】里的标准名，或卡上的别称能对到标准名；不要把“父亲/母亲/儿子/女儿”当人名。\n\
4. 甲是/乙是填角色称谓（父亲/母亲/儿子/女儿/丈夫/妻子/兄长/弟弟/姐姐/妹妹/伯父/侄子/侄孙等）；关系词不超过 6 字（父子/父女/母子/母女/夫妻/兄弟/姐妹/姐弟/兄妹/祖孙/叔侄/伯侄/堂兄弟/堂姐妹/师生/同学/同事等），必须和角色、人物性别对得上。\n\
5. 每条要给「依据」：从关系行里直接抄一小段原文（如「阿明之母」「小周堂弟」），要能在卡里逐字找到。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"依据\":\"\"}]}；没有可补的就输出 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【人物状态卡关系行】\n__CARD__";

/// 把人物状态卡「关系」行里明确写到的关系交给模型整理，补进人物表；必须卡内成对出现 + 有卡内依据。
fn fill_card_relations(cast: &Value, card_txt: &str, port: u16, model: &str) -> (String, Value) {
    let mut blocks: Vec<(String, Vec<String>, String, String)> = Vec::new();
    for l in card_txt.split('\n') {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((rest.trim().to_string(), Vec::new(), String::new(), String::new()));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(r) = t.strip_prefix("- 关系：") {
                cur.1.push(r.trim().to_string());
            } else if let Some(g) = t.strip_prefix("- 性别：") {
                cur.2 = g.trim().to_string();
            } else if let Some(a) = t.strip_prefix("- 年龄：") {
                cur.3 = a.trim().to_string();
            }
        }
    }
    let cblocks: Vec<(String, Vec<String>, String, String)> =
        blocks.into_iter().filter(|(t, r, _, _)| !t.is_empty() && !r.is_empty()).collect();
    if cblocks.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                canon.entry(al.clone()).or_insert_with(|| nm.clone());
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
        people_desc.push(format!(
            "{}（性别：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if als.is_empty() { "无".to_string() } else { als.join("、") }
        ));
    }
    let mut pairs: HashSet<String> = HashSet::new();
    let mut out: Vec<Value> = arr(cast, "edges").to_vec();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in &out {
        let ea = s(e, "a");
        let eb = s(e, "b");
        if ea.is_empty() || eb.is_empty() {
            continue;
        }
        let pair = if ea <= eb { format!("{ea}|{eb}") } else { format!("{eb}|{ea}") };
        pairs.insert(pair);
        edge_desc.push(format!("{}-{}-{}", ea, s(e, "rel"), eb));
    }
    let app_in = |text: &str, nm: &str| -> bool { name_hits(text, nm, &names_of, &canon_list) };
    let card_lines: Vec<String> = cblocks
        .iter()
        .map(|(t, rs, g, ag)| format!("## {}（性别：{}，年龄：{}）\n  关系：{}", t, if g.is_empty() { "？" } else { g }, if ag.is_empty() { "？" } else { ag }, rs.join("；")))
        .collect();
    let edges_txt = if edge_desc.is_empty() { "（无）".to_string() } else { edge_desc.join("\n") };
    let q = CARD_REL_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edges_txt)
        .replace("__CARD__", &card_lines.join("\n"));
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 3000, 0.1, model, opts) else {
        return (String::new(), cast.clone());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (String::new(), cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (String::new(), cast.clone());
    }
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for item in d.get("补").and_then(Value::as_array).cloned().unwrap_or_default() {
        if !item.is_object() {
            continue;
        }
        let raw_a = s(&item, "甲").trim().to_string();
        let raw_b = s(&item, "乙").trim().to_string();
        let a_nm = canon.get(&raw_a).cloned().unwrap_or_default();
        let b_nm = canon.get(&raw_b).cloned().unwrap_or_default();
        if a_nm.is_empty() || b_nm.is_empty() || a_nm == b_nm {
            skipped.push(format!("{raw_a}-{raw_b} 不在人物表里"));
            continue;
        }
        let rel: String = s(&item, "关系").trim().chars().take(6).collect();
        if rel.is_empty() {
            skipped.push(format!("{a_nm}-{b_nm} 没写关系词"));
            continue;
        }
        let pair = if a_nm <= b_nm { format!("{a_nm}|{b_nm}") } else { format!("{b_nm}|{a_nm}") };
        if pairs.contains(&pair) {
            continue;
        }
        let ground = cblocks.iter().any(|(t, rs, _, _)| {
            let hay = format!("{} {}", t, rs.join(" "));
            app_in(&hay, &a_nm) && app_in(&hay, &b_nm)
        });
        if !ground {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 卡上关系行里没同时写到两人"));
            continue;
        }
        let quote = s(&item, "依据").trim().to_string();
        if quote.is_empty() || !_cast_cue_ok(card_txt, &quote) {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不是卡上原话"));
            continue;
        }
        let ar0 = clean_role_label(&s(&item, "甲是"), &a_nm);
        let br0 = clean_role_label(&s(&item, "乙是"), &b_nm);
        let ar = if ar0 == a_nm || ar0 == b_nm { String::new() } else { ar0 };
        let br = if br0 == a_nm || br0 == b_nm { String::new() } else { br0 };
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 性别/角色对不上"));
            continue;
        }
        out.push(json!({
            "a": a_nm, "ar": ar, "rel": rel,
            "b": b_nm, "br": br, "aa": [], "ba": [],
            "n": 1, "cues": [],
        }));
        pairs.insert(pair);
        added.push(format!("{}-{}-{}", a_nm, rel, b_nm));
    }
    if added.is_empty() {
        if skipped.is_empty() {
            return (String::new(), cast.clone());
        }
        return (format!("卡关系整理：模型提的 {} 条没过校验（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；")), cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(out));
    let mut note = format!("卡关系整理补 {} 条（{}）", added.len(), added.join("；"));
    if !skipped.is_empty() {
        note += &format!("；另有 {} 条没过（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
    }
    (note, Value::Object(res))
}

const REL_FILL_Q: &str = "你在核对小说《__FNAME__》人物表里缺的关系。下面给了【人物表】【已有关系】【候选人物对】——每个候选对都附了一段同时提到这两个人的原文。\n\
任务：逐对判断原文里有没有**直接**明确写出这两个人的关系。有就给出关系三要素，没有就标\"有\":false。\n\
硬规则：\n\
1. 只判直接关系；原文没有直接写这两个人的关系就判 false；不要通过中间人推导（A是B的亲戚、B是C的亲戚，不要推A和C），不要因为同住/同姓/一起吃饭就补关系。\n\
2. 甲、乙只能是候选对里的标准名；原文用别称/称呼（如母亲、弟弟、闺女、表哥、小满）时对到标准名。\n\
3. 有关系的「依据」必须逐字抄原文段落里的一句（4～40字），这句里要同时出现这两个人的名字或别称；抄不出来就判 false。\n\
4. 关系不超过6字（父子/父女/母子/母女/夫妻/兄弟/姐妹/姐弟/兄妹/祖孙/叔侄/伯侄/堂兄弟/堂姐妹/堂兄妹/表兄弟/师生/同学/同事/朋友等）；甲是/乙是要跟关系词和人物性别对得上；关系写反就把甲、乙对调或写对方向。\n\
5. 每个候选对都要给一条结果，不能漏；没有关系的标 false。甲、乙要原样用候选对里给的标准名；本批有几对就必须有对应条数的结果。\n\
6. 原文里出现「叫/喊/称呼 + 亲属称谓」算直接关系：如「小陈对小晴说：丫头，叫外婆」→ 小晴与赵姨（外婆）是祖孙；「小满，叫爷爷」但后面纠正「该叫伯公」→ 小满对周伯是伯孙/侄孙关系（伯公），不是祖父；原文写「表哥/堂哥」的按原文写表兄弟/堂兄弟。\n\
7. 「A的弟弟B留下一个儿子C」→ B 与 C 是父子/父女，不是叔侄（A 与 C 才是叔侄）；堂兄妹/表兄妹按人物表年龄写清谁兄谁姐、谁弟谁妹：年纪大的当哥/姐。\n\
只输出 JSON，第一个字符就得是 {：{\"结果\":[{\"甲\":\"\",\"乙\":\"\",\"有\":true,\"关系\":\"\",\"甲是\":\"\",\"乙是\":\"\",\"依据\":\"\"}]}。没有关系的项写 {\"甲\":\"\",\"乙\":\"\",\"有\":false}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【候选人物对与原文】\n__PAIRS__";

/// 按原文做「缺关系核对」：程序只挑出同一段里同时出现的候选人物对，是否有直接关系/是什么关系全交给模型判；
/// 结果必须有原文逐字依据、两人名都在依据句里、性别角色对得上，才并进人物表。
pub fn novel_cast_fill_relations(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        return (true, String::new());
    }
    let ppl = arr(&cast, "people").to_vec();
    if ppl.is_empty() {
        return (true, String::new());
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    let mut canon_list: Vec<String> = Vec::new();
    for p in &ppl {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
        let kinds = str_arr(p, "kinds").join("、");
        let age = s(p, "age");
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if age.is_empty() { "？" } else { &age },
            if kinds.is_empty() { "？" } else { &kinds },
            if als.is_empty() { "无".to_string() } else { als.join("、") }
        ));
    }
    let mut pairs: HashSet<String> = HashSet::new();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in arr(&cast, "edges") {
        let ea = s(e, "a");
        let eb = s(e, "b");
        if ea.is_empty() || eb.is_empty() {
            continue;
        }
        let pair = if ea <= eb { format!("{ea}|{eb}") } else { format!("{eb}|{ea}") };
        pairs.insert(pair);
        edge_desc.push(format!("{}-{}-{}", ea, s(e, "rel"), eb));
    }
    let app_in = |text: &str, nm: &str| -> bool { name_hits(text, nm, &names_of, &canon_list) };
    // 程序只做候选组装：同一段里同时提到两个已有表里的人 → 该对候选；是否有关系由模型判。
    let rel_kw = Regex::new(r"父|母|儿|女|妻|夫|哥|弟|姐|妹|爷|奶|伯|叔|姑|舅|姨|孙|嫂|媳|婿|表哥|表姐|堂|老师|同学|同事|朋友|结婚|生下|生下|生了|孩子|儿子|女儿").unwrap();
    let mut cand: Vec<(String, String, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for para in book_text.split('\n') {
        let t = para.trim();
        if t.chars().count() < 4 {
            continue;
        }
        let mut here: Vec<String> = Vec::new();
        for nm in &canon_list {
            if !here.contains(nm) && app_in(t, nm) {
                here.push(nm.clone());
            }
        }
        if here.len() < 2 {
            continue;
        }
        let snippet: String = t.chars().take(360).collect();
        for i in 0..here.len() {
            for j in (i + 1)..here.len() {
                let (x, y) = (&here[i], &here[j]);
                let pair = if x <= y { format!("{x}|{y}") } else { format!("{y}|{x}") };
                if pairs.contains(&pair) || seen.contains(&pair) {
                    continue;
                }
                if !rel_kw.is_match(&snippet) {
                    continue;
                }
                seen.insert(pair);
                cand.push((x.clone(), y.clone(), snippet.clone()));
            }
        }
    }
    if cand.is_empty() {
        return (true, String::new());
    }
    if cand.len() > 120 {
        cand.truncate(120);
    }
    let cand_names: HashSet<String> = canon_list.iter().cloned().collect();
    let mut out: Vec<Value> = arr(&cast, "edges").to_vec();
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut nres = 0usize;
    let edges_txt = if edge_desc.is_empty() { "（无）".to_string() } else { edge_desc.join("\n") };
    let mut round_pairs = cand.clone();
    for _round in 0..2 {
        if round_pairs.is_empty() {
            break;
        }
        let mut next_unanswered: Vec<(String, String, String)> = Vec::new();
        for chunk in round_pairs.chunks(6) {
            let pairs_txt = chunk
                .iter()
                .enumerate()
                .map(|(i, (x, y, snip))| format!("{}. {} — {}｜原文：{}", i + 1, x, y, snip))
                .collect::<Vec<_>>()
                .join("\n");
            let q = format!("（本批共 {} 对候选，结果里要有 {} 条）\n{}", chunk.len(), chunk.len(), REL_FILL_Q
                .replace("__FNAME__", name)
                .replace("__PEOPLE__", &people_desc.join("\n"))
                .replace("__EDGES__", &edges_txt)
                .replace("__PAIRS__", &pairs_txt));
            let max_tok = (900 + chunk.len() as u64 * 160).min(3600);
            let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
            let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts) else {
                skipped.push("模型调用失败".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            };
            if r.think_only || r.text.trim().is_empty() {
                skipped.push("模型空输出".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            }
            let d = parse_loose_json_obj(r.text.trim());
            if !d.is_object() {
                skipped.push("模型没吐出 JSON".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            }
            let results = d.get("结果").and_then(Value::as_array).cloned().unwrap_or_default();
            nres += results.len();
            let mut answered: HashSet<String> = HashSet::new();
            for item in &results {
                if !item.is_object() {
                    continue;
                }
                let an = s(item, "甲").trim().to_string();
                let bn = s(item, "乙").trim().to_string();
                let key = if an <= bn { format!("{an}|{bn}") } else { format!("{bn}|{an}") };
                if chunk.iter().any(|(x, y, _)| {
                    let ck = if x <= y { format!("{x}|{y}") } else { format!("{y}|{x}") };
                    ck == key
                }) {
                    answered.insert(key);
                }
            }
            for (x, y, _) in chunk {
                let ck = if x <= y { format!("{x}|{y}") } else { format!("{y}|{x}") };
                if !answered.contains(&ck) {
                    next_unanswered.push((x.clone(), y.clone(), "".to_string()));
                    if let Some(orig) = cand.iter().find(|(ox, oy, _)| (ox == x && oy == y) || (ox == y && oy == x)) {
                        if let Some(pos) = next_unanswered.len().checked_sub(1) {
                            next_unanswered[pos] = orig.clone();
                        }
                    }
                }
            }
            for item in results {
            if !item.is_object() {
                continue;
            }
            let has = match item.get("有") {
                Some(Value::Bool(b)) => *b,
                Some(Value::String(x)) => matches!(x.trim(), "是" | "true" | "有" | "有直接关系"),
                _ => false,
            };
            if !has {
                continue;
            }
            let a_nm = s(&item, "甲").trim().to_string();
            let b_nm = s(&item, "乙").trim().to_string();
            if !cand_names.contains(&a_nm) || !cand_names.contains(&b_nm) || a_nm == b_nm {
                skipped.push(format!("{a_nm}-{b_nm} 不在人物表里"));
                continue;
            }
            let pair = if a_nm <= b_nm { format!("{a_nm}|{b_nm}") } else { format!("{b_nm}|{a_nm}") };
            if pairs.contains(&pair) {
                continue;
            }
            if !chunk.iter().any(|(x, y, _)| (x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm)) {
                skipped.push(format!("{a_nm}-{b_nm} 不在候选对里"));
                continue;
            }
            let rel: String = s(&item, "关系").trim().chars().take(6).collect();
            if rel.is_empty() {
                skipped.push(format!("{a_nm}-{b_nm} 没写关系词"));
                continue;
            }
            let ar0 = norm_cast_role(&s(&item, "甲是"));
            let br0 = norm_cast_role(&s(&item, "乙是"));
            let ar = if ar0 == a_nm || ar0 == b_nm { String::new() } else { ar0 };
            let br = if br0 == a_nm || br0 == b_nm { String::new() } else { br0 };
            if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
                skipped.push(format!("{a_nm}-{rel}-{b_nm} 性别/角色对不上"));
                continue;
            }
            let quote = s(&item, "依据").trim().to_string();
            if quote.chars().count() < 4 || !_cast_cue_ok(&book_text, &quote) {
                skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不是逐字原话"));
                continue;
            }
            let snip_ok = chunk.iter().any(|(x, y, snip)| {
                ((x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm)) && _cast_cue_ok(snip, &quote)
            });
            if !snip_ok {
                skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不在候选原文段里"));
                continue;
            }
            if !app_in(&quote, &a_nm) || !app_in(&quote, &b_nm) {
                skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据句里没有同时出现两个人"));
                continue;
            }
            let aa: Vec<String> = clean_aa(&_patch_list(&item.get("甲叫乙").cloned().unwrap_or(Value::Null)))
                .into_iter()
                .filter(|t| book_text.contains(t.as_str()))
                .collect();
            out.push(json!({
                "a": a_nm, "ar": ar, "rel": rel,
                "b": b_nm, "br": br, "aa": aa, "ba": [],
                "n": 1, "cues": [quote],
            }));
            pairs.insert(pair);
            added.push(format!("{}-{}-{}", a_nm, rel, b_nm));
        }
        }
        round_pairs = next_unanswered;
    }
    let stat = format!("候选 {} 对/模型判了 {} 条", cand.len(), nres);
    if added.is_empty() {
        if skipped.is_empty() {
            return (true, format!("补关系：{stat}，没补出新关系"));
        }
        return (true, format!("补关系：{stat}，{} 条没过校验（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；")));
    }
    cast["edges"] = json!(out);
    let _ = save(style_root, &a, &cast);
    let mut note = format!("按原文补关系 {} 条（{}）", added.len(), added.join("；"));
    note += &format!("；{stat}");
    if !skipped.is_empty() {
        note += &format!("；{} 条没过校验（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
    }
    (true, note)
}

const CALL_FILL_Q: &str = "你在补全小说《__FNAME__》人物关系表里的「甲称呼乙」（谁平时怎么叫谁）。\n\
下面给了【人物表】【关系表】【原文】。\n\
任务：找出原文里明确写到的、人物表里的人与人物表里的人之间互相怎么称呼，输出成称呼条目。\n\
硬规则：\n\
1. 称呼人、被称人只能是【人物表】里的标准名；原文用别称/代词时对到标准人。\n\
2. 只收原文里明确出现的称呼（如 明仔/强子/丫头/老陈/芳芳/大伯/大娘/表哥/外婆/爷爷/妈/爸/闺女 等），称呼词必须在「原文」引句里逐字出现；引句要逐字抄原文（4～40字）。\n\
3. 旁白/外人叫的职衔（周厂长/周工/周经理/陈医生/陈主任/赵总/林护士/王老师/小周/小林等）不算两人之间的称呼，不要收。\n\
3.1 「被称人」是被这个称呼指的那个人，不是说话的人：例「小陈对小晴说：丫头，叫外婆」里，外婆指的是赵姨，不是小陈；「小晴喊了一声外婆，赵姨答应」里称呼人是小晴、被称人是赵姨。被称人不在人物表里就不要收。\n\
4. 每个称呼人只收他主动叫被称人的叫法；称呼人和被称人不能是同一个人；每人每对最多2个。对白里提到的名字/小名也算称呼（如「跟浩浩说一声」→ 小陈或小晴提张浩的小名浩浩）。\n\
5. 原文没直接写、猜的、推断的都不要。\n\
只输出 JSON，第一个字符就得是 {：{\"称呼\":[{\"称呼人\":\"\",\"被称人\":\"\",\"叫法\":[\"\"],\"原文\":\"\"}]}；没有就 {\"称呼\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";

fn kin_call_fits(term: &str, target_role: &str, target_extra: &str) -> bool {
    let t = term.trim();
    if t.is_empty() || target_extra.contains(t) {
        return true;
    }
    let allowed: &[&str] = match t {
        "妈" | "妈妈" | "母亲" | "娘" => &["母亲", "妈妈", "娘"],
        "爸" | "爸爸" | "父亲" | "爹" => &["父亲", "爸爸", "爹"],
        "闺女" | "女儿" => &["女儿", "闺女"],
        "儿子" => &["儿子"],
        "爷爷" | "祖父" => &["祖父", "爷爷"],
        "奶奶" | "祖母" => &["祖母", "奶奶"],
        "外公" | "外祖父" => &["外祖父", "外公"],
        "外婆" | "外祖母" => &["外祖母", "外婆"],
        "哥哥" | "哥" | "兄" | "兄长" => &["哥哥", "兄长", "大哥"],
        "姐姐" | "姐" => &["姐姐", "大姐"],
        "弟弟" | "弟" => &["弟弟"],
        "妹妹" | "妹" => &["妹妹"],
        "丈夫" | "老公" => &["丈夫", "老公"],
        "妻子" | "老婆" => &["妻子", "老婆"],
        "大伯" | "伯父" | "伯伯" => &["伯父", "大伯"],
        "大娘" | "伯母" => &["伯母", "大娘"],
        "叔叔" | "叔父" => &["叔叔", "叔父"],
        "阿姨" | "姨妈" => &["姨妈", "阿姨"],
        "姑姑" => &["姑姑"],
        "舅舅" => &["舅舅"],
        "表哥" | "表兄" => &["表哥", "表兄"],
        "表姐" => &["表姐"],
        "堂哥" | "堂兄" => &["堂哥", "堂兄", "堂弟"],
        "堂姐" => &["堂姐"],
        "媳妇" | "儿媳" => &["儿媳", "媳妇"],
        "女婿" => &["女婿"],
        "孙子" => &["孙子"],
        "孙女" => &["孙女"],
        "侄子" => &["侄子"],
        "侄女" => &["侄女"],
        "侄孙" => &["侄孙"],
        "嫂子" => &["嫂子", "儿媳", "妻子"],
        "岳父" => &["岳父"],
        "岳母" => &["岳母"],
        "公公" => &["公公"],
        "婆婆" => &["婆婆"],
        "女婿" => &["女婿"],
        "儿媳" | "媳妇" => &["儿媳", "媳妇"],
        "侄子" => &["侄子"],
        "侄女" => &["侄女"],
        "孙子" => &["孙子"],
        "孙女" => &["孙女"],
        "大哥" | "哥哥" | "哥" | "兄" => &["哥哥", "大哥", "兄长"],
        "大姐" | "姐姐" | "姐" => &["姐姐", "大姐"],
        _ => return false,
    };
    allowed.iter().any(|k| target_role.trim() == *k)
}

fn is_narration_role_word(t: &str) -> bool {
    matches!(
        t.trim(),
        "儿子" | "女儿" | "妻子" | "丈夫" | "父亲" | "母亲" | "老伴" | "岳父" | "岳母"
            | "公公" | "婆婆" | "儿媳" | "女婿" | "媳妇" | "侄子" | "侄女" | "孙子" | "孙女"
            | "兄弟" | "姐妹" | "哥哥" | "姐姐" | "弟弟" | "妹妹"
    )
}

fn is_relation_call_word(t: &str) -> bool {
    let x = t.trim();
    if x.is_empty() {
        return false;
    }
    if role_gender(x).is_some() || is_kin(x) {
        return true;
    }
    matches!(
        x,
        "大伯" | "大娘" | "外公" | "外婆" | "爷爷" | "奶奶" | "表哥" | "表姐" | "表弟" | "表妹"
            | "堂哥" | "堂姐" | "堂弟" | "堂妹" | "闺女" | "儿子" | "女儿" | "爸爸" | "妈妈"
            | "爸" | "妈" | "哥哥" | "姐姐" | "弟弟" | "妹妹" | "叔叔" | "阿姨" | "伯伯"
            | "伯父" | "伯母" | "姑姑" | "舅舅" | "姨妈" | "孙子" | "孙女" | "老公" | "老婆"
            | "丈夫" | "妻子" | "媳妇" | "儿媳" | "女婿" | "嫂子" | "弟媳"
    )
}

const CALL_REL_Q: &str = "下面是小说的人物表、已有关系、原文。\n\
原文里，甲叫乙一个称呼（见“原文里的称呼”）。请判断甲和乙之间是什么关系，输出一条关系边。\n\
规则：\n\
1. 甲、乙用人物表标准名；关系词不超过6字；甲是/乙是填角色称谓（例：外孙女/外祖母、婆婆/儿媳、侄媳/伯母、外孙女/外祖父），必须跟性别一致。\n\
2. 只根据人物表/已有关系/原文判断，拿不准就用最常见直接关系；不要新造人物。\n\
3. 只输出 JSON，第一个字符就得是 {：{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\"}；不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【原文】\n__QUOTE__\n\n【原文里的称呼】\n__CALL__";

fn infer_relation_for_call(
    people_desc: &str,
    edges_v: &[Value],
    sex_of: &HashMap<String, String>,
    ca: &str,
    cb: &str,
    calls: &[String],
    quote: &str,
    port: u16,
    model: &str,
) -> Option<Value> {
    let edges_txt: Vec<String> = edges_v
        .iter()
        .map(|e| format!("{}({})-{}-{}({})", s(e, "a"), s(e, "ar"), s(e, "rel"), s(e, "b"), s(e, "br")))
        .collect();
    let q = CALL_REL_Q
        .replace("__PEOPLE__", people_desc)
        .replace("__EDGES__", &if edges_txt.is_empty() { "（无）".to_string() } else { edges_txt.join("\n") })
        .replace("__QUOTE__", quote)
        .replace("__CALL__", &format!("{} 叫 {}「{}」", ca, cb, calls.join("」「")));
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let r = novel::chat_opt(port, &q, novel::SYS_PROMPT, 220, 0.1, model, opts).ok()?;
    if r.think_only || r.text.trim().is_empty() {
        return None;
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return None;
    }
    let ma = s(&d, "甲").trim().to_string();
    let mb = s(&d, "乙").trim().to_string();
    let (ar, br) = if ma == ca && mb == cb {
        (clean_role_label(&s(&d, "甲是"), ca), clean_role_label(&s(&d, "乙是"), cb))
    } else if ma == cb && mb == ca {
        (clean_role_label(&s(&d, "乙是"), ca), clean_role_label(&s(&d, "甲是"), cb))
    } else {
        return None;
    };
    let rel: String = s(&d, "关系").trim().chars().take(6).collect();
    if rel.is_empty() || !relation_gender_ok(ca, cb, &ar, &br, &rel, sex_of) {
        return None;
    }
    // 让另一个审校提示词复核这条待补关系（防止把婆媳推成妯娌、把无直接关系推成学生）
    let vq = format!(
        "下面给人物表、已有关系，以及一条待补关系。请判断这条关系是否正确：\n- 关系词和甲乙角色必须准确，且能从人物表/已有关系/原文成立；\n- 只有通过已有关系链或原文明确成立的才判对；靠字面称呼猜的、绕远亲的判错。\n只输出 JSON {{\"对\":true/false,\"原因\":\"\"}}；若错但能改成正确的关系/角色，可加 \"关系\":\"\",\"甲是\":\"\",\"乙是\":\"\"。\n\n【人物表】\n{}\n\n【已有关系】\n{}\n\n【待补关系】\n{}({})-{}-{}({})｜原文：{}｜称呼：{} 叫 {}「{}」",
        people_desc,
        if edges_txt.is_empty() { "（无）".to_string() } else { edges_txt.join("\n") },
        ca,
        ar,
        rel,
        cb,
        br,
        quote,
        ca,
        cb,
        calls.join("」「")
    );
    let vr = novel::chat_opt(port, &vq, novel::SYS_PROMPT, 220, 0.1, model, opts).ok()?;
    if vr.think_only || vr.text.trim().is_empty() {
        return None;
    }
    let vd = parse_loose_json_obj(vr.text.trim());
    if !vd.is_object() {
        return None;
    }
    let ok = match vd.get("对") {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(x)) => matches!(x.trim(), "对" | "true" | "是" | "正确"),
        _ => false,
    };
    let (mut fa, mut fr, mut fb) = (ar, rel, br);
    if !ok {
        let nrel: String = s(&vd, "关系").trim().chars().take(6).collect();
        let nar = clean_role_label(&s(&vd, "甲是"), ca);
        let nbr = clean_role_label(&s(&vd, "乙是"), cb);
        if nrel.is_empty() {
            return None;
        }
        if !relation_gender_ok(ca, cb, &nar, &nbr, &nrel, sex_of) {
            return None;
        }
        fa = nar;
        fr = nrel;
        fb = nbr;
    }
    Some(json!({
        "a": ca, "ar": fa, "rel": fr,
        "b": cb, "br": fb, "aa": [], "ba": [],
        "n": 1, "cues": [quote],
    }))
}

const EDGE_CALL_Q: &str = "下面给小说的人物表、关系表（每条带编号）和原文。\n\
请逐条检查每条关系：甲平时怎么称呼乙（甲叫乙）、乙平时怎么称呼甲（乙叫甲）。\n\
规则：\n\
1. 只收原文里明确出现、是两人之间直接叫的称呼（例：明仔/强子/丫头/老陈/芳芳/大伯/大娘/王老师/妈/爸/外婆/闺女/小雅/浩浩）；旁白/外人叫的职衔不收？如果是人物表里某个人对另一个人叫的职衔（如小周叫李姨王老师）要收。\n\
2. 每条关系都要输出一行，不能漏；某一方向没有称呼就写 -。\n\
3. 原文依据逐字抄原文 4～40 字，要能看出这个称呼；没有称呼就依据写 -。\n\
4. 只输出竖线行，不要 JSON、不要解释、不要代码块：编号|甲叫乙（多个用、隔开，或-）|乙叫甲（或-）|原文\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";

/// 从整本原文提取「甲怎么称呼乙」，并按关系表方向写进 aa；同时把人物别称里的纯亲属称呼摘掉。
pub fn novel_cast_fill_calls(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        return (true, String::new());
    }
    let mut ppl = arr(&cast, "people").to_vec();
    if ppl.is_empty() {
        return (true, String::new());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in &ppl {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let als = str_arr(p, "aliases");
        let sx = s(p, "sex").trim().to_string();
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                canon.entry(al.clone()).or_insert_with(|| nm.clone());
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
        let kinds = str_arr(p, "kinds").join("、");
        people_desc.push(format!(
            "{}（性别：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if kinds.is_empty() { "？" } else { &kinds },
            if als.is_empty() { "无".to_string() } else { als.join("、") }
        ));
    }
    let mut edges_v = arr(&cast, "edges").to_vec();
    let edge_desc: Vec<String> = edges_v
        .iter()
        .map(|e| format!("{}-{}-{}（aa={}）", s(e, "a"), s(e, "rel"), s(e, "b"), str_arr(e, "aa").join("、")))
        .collect();
    let text = if book_text.chars().count() > 12000 { book_text.chars().take(12000).collect::<String>() } else { book_text.clone() };
    let q = CALL_FILL_Q
        .replace("__FNAME__", name)
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &if edge_desc.is_empty() { "（无）".to_string() } else { edge_desc.join("\n") })
        .replace("__TEXT__", &text);
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 2600, 0.1, model, opts) else {
        return (false, "补称呼：模型调用失败".to_string());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (false, "补称呼：模型空输出".to_string());
    }
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let jd = parse_loose_json_obj(r.text.trim());
    if !jd.is_object() {
        return (false, "补称呼：模型没吐出 JSON".to_string());
    }
    let lines: Vec<String> = jd
        .get("称呼")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|it| {
                    let ca = s(it, "称呼人");
                    let cb = s(it, "被称人");
                    if ca.is_empty() || cb.is_empty() {
                        return None;
                    }
                    let terms = _patch_list(it.get("叫法").unwrap_or(&Value::Null));
                    if terms.is_empty() {
                        return None;
                    }
                    Some(format!("{}|{}|{}|{}", ca, cb, terms.join("、"), s(it, "原文")))
                })
                .collect()
        })
        .unwrap_or_default();
    for raw in lines.iter() {
        let line = raw.trim().trim_matches('`').trim();
        if line.is_empty() || line == "无" || line.starts_with("```") || line.starts_with("称呼人|") {
            continue;
        }
        let cols: Vec<String> = line.splitn(4, |c| c == '|' || c == '｜').map(|x| x.trim().to_string()).collect();
        if cols.len() < 4 {
            continue;
        }
        let ca_raw = cols[0].trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '、' || c == ' ').trim().to_string();
        let cb_raw = cols[1].trim().to_string();
        let mut ca = canon.get(&ca_raw).cloned().unwrap_or_default();
        let mut cb = canon.get(&cb_raw).cloned().unwrap_or_default();
        if ca.is_empty() || cb.is_empty() || ca == cb {
            skipped.push(format!("{ca_raw}→{cb_raw} 不在人物表里"));
            continue;
        }
        let quote = cols[3].trim().to_string();
        if quote.chars().count() < 4 || (!_cast_cue_ok(&book_text, &quote) && !_cue_loose_ok(&book_text, &quote)) {
            skipped.push(format!("{ca}→{cb} 原文依据不是逐字原话"));
            continue;
        }
        let mut terms: Vec<String> = Vec::new();
        for t in cols[2].split(['、', ',', '，', ';', '；', '/', '／']) {
            let t = cast_short(t.trim(), 12);
            if t.is_empty() || t.chars().count() > 8 {
                continue;
            }
            if !_cast_cue_ok(&quote, &t) && !quote.contains(&t) && !_cue_loose_ok(&quote, &t) {
                skipped.push(format!("{ca}→{cb} 称呼「{t}」不在依据句里"));
                continue;
            }
            if names_of.keys().any(|nm| nm == &t) {
                skipped.push(format!("{ca}→{cb}「{t}」是人名不是称呼，没挂"));
                continue;
            }
            if is_narration_role_word(&t) {
                skipped.push(format!("{ca}→{cb}「{t}」是叙述身份词不是称呼，没挂"));
                continue;
            }
            if !is_relation_call_word(&t) {
                let target_has = names_of.get(&cb).map(|v| v.iter().any(|x| x == &t || x.contains(&t) || t.contains(x))).unwrap_or(false);
                let other_has = names_of.iter().any(|(nm, v)| nm != &cb && v.iter().any(|x| x == &t || x.contains(&t) || t.contains(x)));
                if other_has && !target_has {
                    skipped.push(format!("{ca}→{cb} 称呼「{t}」是别人的小名，没挂"));
                    continue;
                }
            }
            if !terms.contains(&t) {
                terms.push(t);
            }
            if terms.len() >= 2 {
                break;
            }
        }
        if terms.is_empty() {
            continue;
        }
        // 即使关系表里还没有这两人的边，昵称/称呼也先挂进被称人的别称（只挂非亲属称呼）
        for t in &terms {
            if t.is_empty() || is_relation_call_word(t) {
                continue;
            }
            let target_has = names_of.get(&cb).map(|v| v.iter().any(|x| x == t || x.contains(t) || t.contains(x))).unwrap_or(false);
            let other_has = names_of.iter().any(|(nm, v)| nm != &cb && v.iter().any(|x| x == t || x.contains(t) || t.contains(x)));
            if target_has || other_has {
                continue;
            }
            if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == cb) {
                let mut als = str_arr(p, "aliases");
                if !als.iter().any(|x| x == t) {
                    als.push(t.clone());
                    p["aliases"] = json!(als);
                    names_of.entry(cb.clone()).or_default().push(t.clone());
                }
            }
        }
        let owned = |nm: &str, t: &str| -> bool {
            names_of.get(nm).map(|v| v.iter().any(|x| x == t || x.contains(t) || t.contains(x))).unwrap_or(false)
        };
        let ca_owns = terms.iter().any(|t| owned(&ca, t));
        let cb_owns = terms.iter().any(|t| owned(&cb, t));
        if ca_owns && !cb_owns {
            std::mem::swap(&mut ca, &mut cb);
        }
        let idx_fw = edges_v.iter().position(|e| s(e, "a") == ca && s(e, "b") == cb);
        let idx_rv = edges_v.iter().position(|e| s(e, "a") == cb && s(e, "b") == ca);
        let (idx, is_fwd) = if let Some(i) = idx_fw {
            (i, true)
        } else if let Some(i) = idx_rv {
            (i, false)
        } else {
            skipped.push(format!("{ca}→{cb} 关系表里没有这条关系"));
            continue;
        };
        let field = if is_fwd { "aa" } else { "ba" };
        let target_role = if is_fwd { s(&edges_v[idx], "br") } else { s(&edges_v[idx], "ar") };
        let target_extra: String = ppl
            .iter()
            .find(|p| s(p, "name") == cb)
            .map(|p| str_arr(p, "aliases").join("｜"))
            .unwrap_or_default();
        let mut cur = str_arr(&edges_v[idx], field);
        let mut newly: Vec<String> = Vec::new();
        for t in terms {
            if is_relation_call_word(&t) && !kin_call_fits(&t, &target_role, &target_extra) {
                skipped.push(format!("{ca}→{cb} 称呼「{t}」跟乙的角色对不上，没挂"));
                continue;
            }
            if !cur.iter().any(|x| x == &t) {
                cur.push(t.clone());
                newly.push(t.clone());
                added.push(format!("{ca}→{cb}「{t}」"));
            }
        }
        if cur.len() > 4 {
            cur.truncate(4);
        }
        if !newly.is_empty() {
            edges_v[idx][field] = json!(cur);
            for t in newly {
                if t.is_empty() || is_relation_call_word(&t) {
                    continue;
                }
                let already = names_of.get(&cb).map(|v| v.iter().any(|x| *x == t)).unwrap_or(false) || t == cb || t == ca;
                if !already {
                    if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == cb) {
                        let mut als = str_arr(p, "aliases");
                        if !als.iter().any(|x| *x == t) {
                            als.push(t);
                            p["aliases"] = json!(als);
                        }
                    }
                }
            }
        }
    }
    // 同一个称呼同时挂在两个人别称下：按它作为「甲称呼乙」落在谁头上的次数判归属，只留一个主人
    {
        let mut tc: HashMap<String, HashMap<String, usize>> = HashMap::new();
        for e in &edges_v {
            let b_nm = s(e, "b");
            let a_nm = s(e, "a");
            for t in str_arr(e, "aa") {
                *tc.entry(t).or_default().entry(b_nm.clone()).or_insert(0) += 1;
            }
            for t in str_arr(e, "ba") {
                *tc.entry(t).or_default().entry(a_nm.clone()).or_insert(0) += 1;
            }
        }
        let all_people: Vec<String> = ppl.iter().map(|p| s(p, "name")).filter(|x| !x.is_empty()).collect();
        let mut drop_pairs: Vec<(String, String)> = Vec::new();
        for t in tc.keys() {
            let owners: Vec<String> = all_people
                .iter()
                .filter(|nm| names_of.get(*nm).map(|v| v.iter().any(|x| x == t)).unwrap_or(false))
                .cloned()
                .collect();
            if owners.len() > 1 {
                let best = owners
                    .iter()
                    .max_by_key(|nm| {
                        let c = tc.get(t).and_then(|m| m.get(*nm)).copied().unwrap_or(0);
                        (c, if **nm == *t { 1usize } else { 0 })
                    })
                    .cloned()
                    .unwrap_or_default();
                for o in owners {
                    if o != best {
                        drop_pairs.push((o, t.clone()));
                    }
                }
            }
        }
        for (o, t) in drop_pairs {
            if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == o) {
                let mut als = str_arr(p, "aliases");
                als.retain(|x| x != &t);
                p["aliases"] = json!(als);
            }
            if let Some(v) = names_of.get_mut(&o) {
                v.retain(|x| x != &t);
            }
        }
    }
    // 清掉挂在别的边上的错称呼：某词是别人（不是乙）的别称、又不在乙的别称里 → 摘掉
    let mut dropped_aa: Vec<String> = Vec::new();
    {
        let b_info: HashMap<String, Vec<String>> = ppl
            .iter()
            .map(|p| (s(p, "name"), {
                let mut v = str_arr(p, "aliases");
                v.extend(str_arr(p, "kinds"));
                v
            }))
            .collect();
        for e in edges_v.iter_mut() {
            let a_nm = s(e, "a");
            let b_nm = s(e, "b");
            for (field, caller, target, target_role) in [
                ("aa", a_nm.clone(), b_nm.clone(), s(e, "br")),
                ("ba", b_nm.clone(), a_nm.clone(), s(e, "ar")),
            ] {
                let mut arr_v = str_arr(e, field);
                if arr_v.is_empty() {
                    continue;
                }
                let t_terms = b_info.get(&target).cloned().unwrap_or_default();
                let t_has = |t: &str| t == target || t_terms.iter().any(|x| x == t || x.contains(t) || t.contains(x));
                let target_extra = b_info
                    .get(&target)
                    .map(|v| {
                        let als: Vec<String> = v
                            .iter()
                            .filter(|x| !x.starts_with("kind:"))
                            .cloned()
                            .collect();
                        let _ = als;
                        String::new()
                    })
                    .unwrap_or_default();
                let _ = target_extra;
                let target_extra: String = ppl
                    .iter()
                    .find(|p| s(p, "name") == target)
                    .map(|p| str_arr(p, "aliases").join("｜"))
                    .unwrap_or_default();
                arr_v.retain(|t| {
                    if t == &caller {
                        return true;
                    }
                    if names_of.keys().any(|nm| nm == t) {
                        dropped_aa.push(format!("{caller}→{target}「{t}」(人名不是称呼)"));
                        return false;
                    }
                    if is_relation_call_word(t) {
                        if kin_call_fits(t, &target_role, &target_extra) {
                            return true;
                        }
                        dropped_aa.push(format!("{caller}→{target}「{t}」(角色不符)"));
                        return false;
                    }
                    if t_has(t) {
                        return true;
                    }
                    let belongs_other = names_of.iter().any(|(nm, terms)| {
                        nm != &target && nm != &caller && terms.iter().any(|x| x == t || x.contains(t.as_str()))
                    });
                    if belongs_other {
                        dropped_aa.push(format!("{caller}→{target}「{t}」"));
                        false
                    } else {
                        true
                    }
                });
                e[field] = json!(arr_v);
            }
        }
    }
    // 把人别称里纯亲属称呼摘掉；只摘已经成功记进某条关系 aa 的词，避免模型失败时丢信息
    let mut aa_all: HashSet<String> = HashSet::new();
    for e in &edges_v {
        for fld in ["aa", "ba"] {
            for t in str_arr(e, fld) {
                aa_all.insert(t);
            }
        }
    }
    let mut cleaned: Vec<Value> = Vec::new();
    let mut removed_aliases: Vec<String> = Vec::new();
    for p in ppl {
        let mut p = p;
        let nm = s(&p, "name");
        if let Some(als) = p.get("aliases").and_then(Value::as_array).cloned() {
            let keep: Vec<Value> = als
                .into_iter()
                .filter_map(|x| {
                    let t = x.as_str().map(|z| z.trim().to_string()).unwrap_or_default();
                    if t.is_empty() {
                        None
                    } else if is_relation_call_word(&t) && aa_all.contains(&t) {
                        removed_aliases.push(format!("{}「{}」", nm, t));
                        None
                    } else {
                        Some(json!(t))
                    }
                })
                .collect();
            p["aliases"] = Value::Array(keep);
        }
        cleaned.push(p);
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("people".into(), Value::Array(cleaned));
    res.insert("edges".into(), Value::Array(edges_v));
    cast = Value::Object(res);
    let _ = save(style_root, &a, &cast);
    let mut say = String::new();
    if !added.is_empty() {
        say = format!("按原文补关系称呼 {} 个（{}）", added.len(), added.join("；"));
    } else {
        say = "关系称呼：没有新增".to_string();
    }
    if !removed_aliases.is_empty() {
        say += &format!("；别称里摘掉亲属称呼 {} 个（{}）", removed_aliases.len(), removed_aliases.iter().take(8).cloned().collect::<Vec<_>>().join("、"));
    }
    if !dropped_aa.is_empty() {
        say += &format!("；摘掉挂错人的关系称呼 {} 个（{}）", dropped_aa.len(), dropped_aa.iter().take(5).cloned().collect::<Vec<_>>().join("、"));
    }
    if !skipped.is_empty() {
        say += &format!("；{} 条没落（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
    }
    (true, say)
}

const REL_CLOSURE_Q: &str = "下面是一个小说的人物表、已有关系，以及按已有关系能连到、但表里还没有直接关系的人物对（附最短关系链）。\n\
请逐对判断：这两个人之间是否存在明确、说得死的直接亲属/姻亲/师生/同事关系（例：外婆-外孙女、婆媳、伯婆-侄孙、堂姐弟）？\n\
规则：\n\
1. 甲、乙必须是候选对里的标准名；关系词不超过6字；甲是/乙是填角色称谓（外婆/外孙女/婆婆/儿媳/伯祖母/侄孙等），必须跟人物性别一致。\n\
2. 只能根据给定的关系链和人物表能 100% 确定的才补；拿不准、只是远亲或绕很多层的不补；每对最多一条。\n\
3. 已有关系里已经有的这一对不要重复报。\n\
4. 「依据」写清推导链（例：赵姨是小陈母亲，小晴是小陈女儿→外婆/外孙女）或原文原话。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"依据\":\"\"}]}；没有就 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【候选人物对与关系链】\n__PAIRS__";

const REL_VERIFY_Q: &str = "下面给小说人物表、已有关系，以及另一个人提议补的关系。\n\
请逐条核对：只有能从人物表和已有关系严格推出、关系词/角色/称谓都正确、不绕远亲的才判「对」；\n\
凡是角色写错（例：把堂嫂写成伯母）、关系推错、绕很多层/不明确、称谓跟性别不一致、或属于家长/同事/家委会这类通过别人认识的关系，都判「错」。\n\
规则：只依据给定的人物表和已有关系，不确定就判错；不要改关系，不要新增关系。\n\
只输出 JSON，第一个字符就得是 {：{\"结果\":[{\"号\":1,\"对\":true,\"原因\":\"\"}]}，每条都要列；不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【待核对关系】\n__PROPS__";

/// 根据已有关系链让模型判「还缺哪些直接关系」：程序只生成 2~3 跳的候选对，判不判、是什么关系全归模型；
/// 严格校验：两人都在表里、这对还没有边、角色性别对得上。
fn complete_relations_via_paths(cast: &Value, port: u16, model: &str) -> (Vec<String>, Value) {
    let people: Vec<String> = arr(cast, "people").iter().map(|p| s(p, "name")).filter(|x| !x.is_empty()).collect();
    if people.len() < 2 {
        return (Vec::new(), cast.clone());
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name");
        if nm.is_empty() {
            continue;
        }
        let sx = s(p, "sex");
        if sx == "男" || sx == "女" {
            sex_of.insert(nm.clone(), sx.clone());
        }
        let kinds = str_arr(p, "kinds").join("、");
        let age = s(p, "age");
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if age.is_empty() { "？" } else { &age },
            if kinds.is_empty() { "？" } else { &kinds }
        ));
    }
    let mut edges = arr(cast, "edges").to_vec();
    let mut adj: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut existing: HashSet<String> = HashSet::new();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in &edges {
        let a = s(e, "a");
        let b = s(e, "b");
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let pair = if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") };
        existing.insert(pair);
        edge_desc.push(format!("{}-{}-{}", a, s(e, "rel"), b));
        let lab = format!("{}({})-{}->{}({})", a, s(e, "ar"), s(e, "rel"), b, s(e, "br"));
        adj.entry(a.clone()).or_default().push((b.clone(), lab.clone()));
        adj.entry(b.clone()).or_default().push((a.clone(), lab));
    }
    // BFS 找 2~3 跳内还没直接连边的候选对
    let mut cands: Vec<(usize, String, String, Vec<String>)> = Vec::new();
    let mut best_dist: HashMap<String, usize> = HashMap::new();
    for src in &people {
        let mut q: Vec<(String, Vec<String>)> = vec![(src.clone(), Vec::new())];
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(src.clone());
        let mut qi = 0usize;
        while qi < q.len() {
            let (cur, path) = q[qi].clone();
            qi += 1;
            if path.len() >= 3 {
                continue;
            }
            for (nxt, lab) in adj.get(&cur).cloned().unwrap_or_default() {
                if seen.contains(&nxt) {
                    continue;
                }
                let mut np = path.clone();
                np.push(lab.clone());
                if nxt != *src {
                    let pair = if src < &nxt { format!("{}|{}", src, nxt) } else { format!("{}|{}", nxt, src) };
                    if !existing.contains(&pair) {
                        let d = np.len();
                        let key = format!("{pair}|{d}");
                        if !best_dist.contains_key(&key) {
                            best_dist.insert(key, d);
                            cands.push((d, src.clone(), nxt.clone(), np.clone()));
                        }
                    }
                }
                seen.insert(nxt.clone());
                q.push((nxt, np));
            }
        }
    }
    // 只保留每个无序对的最短路径
    let mut picked: HashMap<String, (usize, String, String, Vec<String>)> = HashMap::new();
    for c in cands {
        let pair = if c.1 < c.2 { format!("{}|{}", c.1, c.2) } else { format!("{}|{}", c.2, c.1) };
        if picked.get(&pair).map(|x| x.0 <= c.0).unwrap_or(false) {
            continue;
        }
        if c.0 <= 3 {
            picked.insert(pair, c);
        }
    }
    let mut list: Vec<(usize, String, String, Vec<String>)> = picked.into_values().collect();
    list.sort_by_key(|x| x.0);
    if list.is_empty() {
        return (Vec::new(), cast.clone());
    }
    if list.len() > 30 {
        list.truncate(30);
    }
    let pairs_txt: Vec<String> = list
        .iter()
        .enumerate()
        .map(|(i, (_, a, b, path))| format!("{}. {} — {}｜关系链：{}", i + 1, a, b, path.join("；")))
        .collect();
    let edge_txt = if edge_desc.is_empty() { "（无）".to_string() } else { edge_desc.join("\n") };
    let q = REL_CLOSURE_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_txt)
        .replace("__PAIRS__", &pairs_txt.join("\n"));
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 2200, 0.1, model, opts) else {
        return (Vec::new(), cast.clone());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (Vec::new(), cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (Vec::new(), cast.clone());
    }
    let mut props: Vec<(String, String, String, String, String, String)> = Vec::new();
    let mut seen_p: HashSet<String> = HashSet::new();
    for it in d.get("补").and_then(Value::as_array).cloned().unwrap_or_default() {
        if !it.is_object() {
            continue;
        }
        let a_nm = s(&it, "甲").trim().to_string();
        let b_nm = s(&it, "乙").trim().to_string();
        if a_nm == b_nm || !people.contains(&a_nm) || !people.contains(&b_nm) {
            continue;
        }
        let pair = if a_nm <= b_nm { format!("{a_nm}|{b_nm}") } else { format!("{b_nm}|{a_nm}") };
        if existing.contains(&pair) || seen_p.contains(&pair) {
            continue;
        }
        if !list.iter().any(|(_, x, y, _)| (x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm)) {
            continue;
        }
        let rel: String = s(&it, "关系").trim().chars().take(6).collect();
        if rel.is_empty() {
            continue;
        }
        let ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        let basis = s(&it, "依据").trim().to_string();
        if basis.is_empty() {
            continue;
        }
        seen_p.insert(pair.clone());
        props.push((a_nm, ar, rel, b_nm, br, basis));
    }
    if props.is_empty() {
        return (Vec::new(), cast.clone());
    }
    // 二审：另一个审校提示词逐条复核，只留判「对」的
    let prop_lines: Vec<String> = props
        .iter()
        .enumerate()
        .map(|(i, (a, ar, rel, b, br, why))| format!("{}. {}({})-{}-{}({})｜依据：{}", i + 1, a, ar, rel, b, br, why))
        .collect();
    let vq = REL_VERIFY_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_txt)
        .replace("__PROPS__", &prop_lines.join("\n"));
    let opts2 = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let keep: HashSet<usize> = match novel::chat_opt(port, &vq, novel::SYS_PROMPT, 1500, 0.1, model, opts2) {
        Ok(vr) => {
            let vd = if vr.think_only { json!({}) } else { parse_loose_json_obj(vr.text.trim()) };
            let mut set = HashSet::new();
            for item in vd.get("结果").and_then(Value::as_array).cloned().unwrap_or_default() {
                let no = item
                    .get("号")
                    .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok())))
                    .unwrap_or(0);
                let ok = match item.get("对") {
                    Some(Value::Bool(b)) => *b,
                    Some(Value::String(x)) => matches!(x.trim(), "对" | "true" | "是" | "正确"),
                    _ => false,
                };
                if ok && no >= 1 && (no as usize) <= props.len() {
                    set.insert((no - 1) as usize);
                }
            }
            set
        }
        Err(_) => HashSet::new(),
    };
    let mut added: Vec<String> = Vec::new();
    for (i, (a_nm, ar, rel, b_nm, br, basis)) in props.into_iter().enumerate() {
        if !keep.contains(&i) {
            continue;
        }
        let pair = if a_nm <= b_nm { format!("{a_nm}|{b_nm}") } else { format!("{b_nm}|{a_nm}") };
        if existing.contains(&pair) {
            continue;
        }
        edges.push(json!({
            "a": a_nm, "ar": ar, "rel": rel,
            "b": b_nm, "br": br, "aa": [], "ba": [],
            "n": 1, "cues": [],
            "why": basis,
        }));
        existing.insert(pair);
        added.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    if added.is_empty() {
        return (Vec::new(), cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (vec![format!("按关系链补关系 {} 条（{}）", added.len(), added.join("；"))], Value::Object(res))
}

const REL_REPAIR_Q: &str = "下面是一个小说的人物关系表（每条：甲-关系-乙，甲是/乙是角色，依据）和小说原文。\n\
请逐条核对现有关系跟原文是否一致，只修**明显错的**：关系词或角色称谓跟原文事实不符的。常见例子：原文写「A的弟弟B早年去世，留下一个儿子C」——B 与 C 是父子，不是叔侄（A 与 C 才是叔侄）；原文写清谁大谁小/谁兄谁弟，表里写反的改对；原文写儿媳/侄媳，表里写侄女的改对；原文/表里双方角色都是同事的，关系要写同事不是朋友。\n\
规则：\n\
1. 甲乙两人的名字和方向不要改，只改「甲是」「乙是」「关系」。\n\
2. 与原文不冲突的一律不动；拿不准就不改；不要新增或删除行。\n\
3. 每条修正必须给原文依据：逐字抄原文 4～40 字；没有依据不要改。\n\
4. 关系词不超过6字；角色/关系要跟人物性别一致。\n\
只输出 JSON，第一个字符就得是 {：{\"修正\":[{\"号\":1,\"甲是\":\"\",\"乙是\":\"\",\"关系\":\"\",\"依据\":\"\"}]}；全对就 {\"修正\":[]}。不要解释，不要输出 JSON 以外的字。\n\n\
【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";

/// 对照原文修正已有关系里明显写错的关系词/角色称谓（不改甲乙名字与方向）。
fn repair_relations_from_text(cast: &Value, book_text: &str, port: u16, model: &str) -> (Vec<String>, Value) {
    let mut edges = arr(cast, "edges").to_vec();
    if edges.is_empty() || book_text.trim().is_empty() {
        return (Vec::new(), cast.clone());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                canon.entry(al.clone()).or_insert_with(|| nm.clone());
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
    }
    let text: String = if book_text.chars().count() > 12000 { book_text.chars().take(12000).collect() } else { book_text.to_string() };
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let mut notes: Vec<String> = Vec::new();
    let idxs: Vec<usize> = (0..edges.len()).collect();
    for chunk in idxs.chunks(8) {
        let edge_lines: Vec<String> = chunk
            .iter()
            .map(|&i| {
                let e = &edges[i];
                let cues = str_arr(e, "cues");
                format!(
                    "{}. {}-{}-{}（甲是：{}；乙是：{}；依据：{}）",
                    i + 1,
                    s(e, "a"),
                    s(e, "rel"),
                    s(e, "b"),
                    s(e, "ar"),
                    s(e, "br"),
                    cues.first().cloned().unwrap_or_default()
                )
            })
            .collect();
        let q = REL_REPAIR_Q.replace("__EDGES__", &edge_lines.join("\n")).replace("__TEXT__", &text);
        let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 1800, 0.1, model, opts) else {
            continue;
        };
        if r.think_only || r.text.trim().is_empty() {
            continue;
        }
        let d = parse_loose_json_obj(r.text.trim());
        if !d.is_object() {
            continue;
        }
        for it in d.get("修正").and_then(Value::as_array).cloned().unwrap_or_default() {
            if !it.is_object() {
                continue;
            }
            let k = it
                .get("号")
                .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok())))
                .unwrap_or(0);
            if k < 1 || k as usize > edges.len() {
                continue;
            }
            let idx = (k - 1) as usize;
            if !chunk.contains(&idx) {
                continue;
            }
            let a_nm = s(&edges[idx], "a");
            let b_nm = s(&edges[idx], "b");
            let old_rel = s(&edges[idx], "rel");
            let old_ar = s(&edges[idx], "ar");
            let old_br = s(&edges[idx], "br");
            let mut ar = norm_cast_role(&s(&it, "甲是"));
            let mut br = norm_cast_role(&s(&it, "乙是"));
            let mut rel: String = s(&it, "关系").trim().chars().take(6).collect();
            if ar == a_nm || ar == b_nm {
                ar.clear();
            }
            if br == a_nm || br == b_nm {
                br.clear();
            }
            if ar.is_empty() {
                ar = old_ar.clone();
            }
            if br.is_empty() {
                br = old_br.clone();
            }
            if rel.is_empty() {
                rel = old_rel.clone();
            }
            if rel == old_rel && ar == old_ar && br == old_br {
                continue;
            }
            let quote = s(&it, "依据").trim().to_string();
            if quote.chars().count() < 4 || !_cast_cue_ok(book_text, &quote) {
                continue;
            }
            if !name_hits(&quote, &a_nm, &names_of, &canon_list) && !name_hits(&quote, &b_nm, &names_of, &canon_list) {
                continue;
            }
            if (!ar.is_empty() && canon.contains_key(&ar)) || (!br.is_empty() && canon.contains_key(&br)) {
                continue;
            }
            if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
                continue;
            }
            edges[idx]["rel"] = json!(rel);
            edges[idx]["ar"] = json!(ar);
            edges[idx]["br"] = json!(br);
            let mut cues = str_arr(&edges[idx], "cues");
            if !cues.iter().any(|x| x == &quote) && cues.len() < 3 {
                cues.push(quote);
            }
            edges[idx]["cues"] = json!(cues);
            notes.push(format!("修第{}条 {a_nm}-{rel}-{b_nm}（原 {old_rel}）", idx + 1));
        }
    }
    if notes.is_empty() {
        return (notes, cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (notes, Value::Object(res))
}

/// 对现有书籍做一轮人物表清洗：修错关系 → 卡片补全 → 档案补齐 → 补缺关系 → 称呼提取/挂错清理。
const REL_REFINE_Q: &str = "下面是一个小说的人物表、现有关系表（带编号和原文依据）、原文、人物状态卡。\n\
这是第 __ROUND__ 轮完善关系（包含关系边和关系里的称呼）。请做三件事：\n\
A. 新增：找出原文明确写到、但关系表里还没有的关系（甲乙都必须是人物表标准名；不要猜远亲）。每条给原文依据：逐字抄原文 4～40 字，引句里必须同时出现这两个人的名字或别称。\n\
B. 修正：逐条检查现有关系的「关系/甲是/乙是」是否跟原文写定的事实矛盾（例：伯父写成叔父、侄媳写成侄女、堂兄弟写成表兄弟、谁大谁小写反、父子写成叔侄）；只列确实错的，给出编号、新值、原文依据（引句里要能看出这两个人）；对的不要动。\n\
C. 删除：只有原文明确否定这条关系时才列，必须给原文依据（逐字4～40字）；拿不准不要列。\n\
规则：甲乙名字和方向不要改（修正只改关系/甲是/乙是）；已有关系里这一对有的不要重复新增；每对最多一条；关系词不超过6字；角色/称谓必须跟性别一致；没有变化就三项都空数组。\n\
只输出 JSON，第一个字符就得是 {：{\"新增\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"原文\":\"\"}],\"修正\":[{\"号\":1,\"甲是\":\"\",\"乙是\":\"\",\"关系\":\"\",\"原文\":\"\"}],\"删除\":[{\"号\":1,\"原文\":\"\"}],\"说明\":\"\"}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【现有关系】\n__EDGES__\n\n【原文】\n__TEXT__\n\n【人物状态卡】\n__CARD__";

fn refine_relations_round(cast: &Value, book_text: &str, card_txt: &str, round: usize, port: u16, model: &str) -> (String, bool, Value) {
    let mut edges = arr(cast, "edges").to_vec();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        if sx == "男" || sx == "女" {
            sex_of.insert(nm.clone(), sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.insert(nm.clone(), all);
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            s(p, "age"),
            str_arr(p, "kinds").join("、"),
            als.join("、")
        ));
    }
    let edge_lines: Vec<String> = edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            format!(
                "{}. {}({})-{}-{}({})｜依据：{}",
                i + 1,
                s(e, "a"),
                s(e, "ar"),
                s(e, "rel"),
                s(e, "b"),
                s(e, "br"),
                str_arr(e, "cues").first().cloned().unwrap_or_default()
            )
        })
        .collect();
    let text: String = if book_text.chars().count() > 12000 { book_text.chars().take(12000).collect() } else { book_text.to_string() };
    let card_cut: String = if card_txt.chars().count() > 4000 { card_txt.chars().take(4000).collect() } else { card_txt.to_string() };
    let q = REL_REFINE_Q
        .replace("__ROUND__", &round.to_string())
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_lines.join("\n"))
        .replace("__TEXT__", &text)
        .replace("__CARD__", &card_cut);
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 2200, 0.1, model, opts) else {
        return (format!("第{round}轮完善：模型调用失败"), false, cast.clone());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (format!("第{round}轮完善：模型空输出"), false, cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (format!("第{round}轮完善：模型没吐出 JSON"), false, cast.clone());
    }
    let mut pairs: HashSet<String> = HashSet::new();
    for e in &edges {
        let a = s(e, "a");
        let b = s(e, "b");
        if !a.is_empty() && !b.is_empty() {
            pairs.insert(if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") });
        }
    }
    let mut added: Vec<String> = Vec::new();
    let mut fixed: Vec<String> = Vec::new();
    let mut delete_held: Vec<String> = Vec::new();
    for it in d.get("新增").and_then(Value::as_array).cloned().unwrap_or_default() {
        let a_nm = s(&it, "甲").trim().to_string();
        let b_nm = s(&it, "乙").trim().to_string();
        if a_nm == b_nm || !names_of.contains_key(&a_nm) || !names_of.contains_key(&b_nm) {
            continue;
        }
        let pair = if a_nm <= b_nm { format!("{a_nm}|{b_nm}") } else { format!("{b_nm}|{a_nm}") };
        if pairs.contains(&pair) {
            continue;
        }
        let rel: String = s(&it, "关系").trim().chars().take(6).collect();
        let ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if rel.is_empty() || !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        let quote = s(&it, "原文").trim().to_string();
        if quote.chars().count() < 4 || (!_cast_cue_ok(book_text, &quote) && !_cue_loose_ok(book_text, &quote)) {
            continue;
        }
        if !name_hits(&quote, &a_nm, &names_of, &canon_list) || !name_hits(&quote, &b_nm, &names_of, &canon_list) {
            continue;
        }
        edges.push(json!({
            "a": a_nm, "ar": ar, "rel": rel, "b": b_nm, "br": br,
            "aa": [], "ba": [], "n": 1, "cues": [quote]
        }));
        pairs.insert(pair);
        added.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    for it in d.get("修正").and_then(Value::as_array).cloned().unwrap_or_default() {
        let k = it.get("号").and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))).unwrap_or(0);
        if k < 1 || k as usize > edges.len() {
            continue;
        }
        let idx = (k - 1) as usize;
        let a_nm = s(&edges[idx], "a");
        let b_nm = s(&edges[idx], "b");
        let old = (s(&edges[idx], "rel"), s(&edges[idx], "ar"), s(&edges[idx], "br"));
        let mut rel: String = s(&it, "关系").trim().chars().take(6).collect();
        let mut ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let mut br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if rel.is_empty() {
            rel = old.0.clone();
        }
        if ar.is_empty() {
            ar = old.1.clone();
        }
        if br.is_empty() {
            br = old.2.clone();
        }
        if rel == old.0 && ar == old.1 && br == old.2 {
            continue;
        }
        let quote = s(&it, "原文").trim().to_string();
        if quote.chars().count() < 4 || (!_cast_cue_ok(book_text, &quote) && !_cue_loose_ok(book_text, &quote)) {
            continue;
        }
        if !name_hits(&quote, &a_nm, &names_of, &canon_list) || !name_hits(&quote, &b_nm, &names_of, &canon_list) {
            continue;
        }
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        edges[idx]["rel"] = json!(rel);
        edges[idx]["ar"] = json!(ar);
        edges[idx]["br"] = json!(br);
        let mut cues = str_arr(&edges[idx], "cues");
        if !cues.iter().any(|x| x == &quote) && cues.len() < 3 {
            cues.push(quote);
        }
        edges[idx]["cues"] = json!(cues);
        fixed.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    for it in d.get("删除").and_then(Value::as_array).cloned().unwrap_or_default() {
        let k = it.get("号").and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))).unwrap_or(0);
        if k >= 1 && k as usize <= edges.len() {
            let eq = &edges[(k - 1) as usize];
            delete_held.push(format!("第{}条 {}-{}-{}", k, s(eq, "a"), s(eq, "rel"), s(eq, "b")));
        }
    }
    let changed = !added.is_empty() || !fixed.is_empty();
    let mut note = format!("第{round}轮完善关系：新增 {} 条，修正 {} 条", added.len(), fixed.len());
    if !added.is_empty() {
        note += &format!("（新增：{}）", added.join("；"));
    }
    if !fixed.is_empty() {
        note += &format!("（修正：{}）", fixed.join("；"));
    }
    if !delete_held.is_empty() {
        note += &format!("；候选删除 {} 条保留未动（需人工确认）：{}", delete_held.len(), delete_held.iter().take(4).cloned().collect::<Vec<_>>().join("、"));
    }
    if !changed {
        return (note, false, cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (note, true, Value::Object(res))
}

/// 提取关系后的多轮完善：每轮「关系边 + 关系里的称呼」一起完善，新增/修正必须带原文依据；删除只记录不自动执行。
pub fn novel_cast_refine(novel_root: &Path, style_root: &Path, name: &str, port: u16, model: &str, rounds: usize) -> (bool, String) {
    novel_cast_refine_p(novel_root, style_root, name, port, model, rounds, &mut |_, _| {})
}

/// 带进度回调的多轮完善（pc 0..1 表示这整个 refine 阶段的进度）。
pub fn novel_cast_refine_p(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    rounds: usize,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let book_text = novel_body_text(novel_root, name);
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let mut notes: Vec<String> = Vec::new();
    for r in 1..=rounds {
        let Some(cast) = load(style_root, &a) else { break };
        let base_pc = if rounds > 0 { (r - 1) as f64 / rounds as f64 } else { 0.0 };
        progress(&format!("第 {}/{} 轮：正在完善关系边…", r, rounds), base_pc);
        let calls_before = serde_json::to_string(&arr(&cast, "edges").iter().map(|e| (str_arr(e, "aa"), str_arr(e, "ba"))).collect::<Vec<_>>()).unwrap_or_default();
        let (note, changed, mut c2) = refine_relations_round(&cast, &book_text, &card_txt, r, port, model);
        let mut rnote = note;
        if changed {
            // 多轮修正后再过一遍关系词/排行收口，避免把已经对齐的伯侄又改回叔侄
            let mut ef = arr(&c2, "edges").to_vec();
            let mut sexmap: HashMap<String, String> = HashMap::new();
            for p in arr(&c2, "people") {
                let nm = s(p, "name");
                let sx = s(p, "sex");
                if !nm.is_empty() && (sx == "男" || sx == "女") {
                    sexmap.insert(nm, sx);
                }
            }
            let fw = fix_relation_words(&mut ef, &sexmap);
            let ages = cast_age_map(&c2);
            let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
            let fanc = fix_ancestor_roles_by_age(&mut ef, &ages);
            c2["edges"] = json!(ef);
            if !fw.is_empty() || !fr.is_empty() || !fanc.is_empty() {
                rnote += &format!("；收口：{}", [fw, fr, fanc].concat().join("；"));
            }
            let _ = save(style_root, &a, &c2);
        }
        // 同一轮里把「关系里的称呼」也完善（模型看原文补，带依据/角色/归属校验）
        progress(&format!("第 {}/{} 轮：正在完善关系里的称呼…", r, rounds), base_pc + 0.55 / rounds.max(1) as f64);
        let (_, cmsg) = novel_cast_fill_calls(novel_root, style_root, name, port, model);
        let calls_after = load(style_root, &a)
            .map(|c| serde_json::to_string(&arr(&c, "edges").iter().map(|e| (str_arr(e, "aa"), str_arr(e, "ba"))).collect::<Vec<_>>()).unwrap_or_default())
            .unwrap_or_default();
        let calls_changed = calls_after != calls_before;
        if calls_changed && !cmsg.is_empty() {
            rnote += &format!("；称呼：{cmsg}");
        }
        notes.push(rnote);
        progress(&format!("第 {}/{} 轮完善完成", r, rounds), (r as f64 / rounds.max(1) as f64).min(1.0));
        if !changed && !calls_changed {
            break;
        }
    }
    (true, notes.join("；"))
}

const CALL_INFER_Q: &str = "下面是一个小说的完整人物表、关系表（带编号）和原文。\n\
任务：根据人物表（名字、性别、年龄/辈分、身份、别称）和关系表、原文，给关系表里**空着的称呼栏**推理出合理称呼。\n\
规则：\n\
1. 只填标了「（空）」的那一栏；已经有称呼的不要动、不要重复输出；不要新增/删除人物或关系。\n\
2. 年龄用来判断辈分：长辈/晚辈/平辈的称呼必须符合年龄、性别和关系；不确定就留空，不要硬编。\n\
3. 只收真的当称呼用的词：可用原文里出现过的叫法，或按关系/辈分可确定的称呼（爸、妈、爷爷、奶奶、外公、外婆、大伯、大娘、叔叔、阿姨、哥哥、姐姐、弟弟、妹妹、老公、老婆、嫂子、闺女等），或人物表里已有的小名/别称（明仔、强子、丫头、浩浩、小雅等）。\n\
4. 不要填姓名全名本人；不要填“父亲/母亲/儿子/女儿/妻子/丈夫/岳父/岳母/公公/婆婆/老伴”这类叙述身份词。\n\
5. 严禁把职场/社会头衔当亲属间称呼：夫妻/父母子女/亲戚之间不要填「王老师/周厂长/陈医生/陈主任/赵总/林护士/周经理/周工」这类头衔，除非原文明确写出对方就是这么叫的；拿不准就留空。\n\
6. 晚辈对父母/祖辈必须用亲属称呼（爸/妈/爷爷/奶奶/外公/外婆等），不要让小孩/晚辈叫长辈外号或小名；长辈对晚辈可以用小名/别称。\n\
7. 每边最多2个，用、隔开；没有把握就写 []；每条给一句依据（原文或人物表推理）。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"号\":1,\"甲叫乙\":[\"\"],\"乙叫甲\":[\"\"],\"依据\":\"\"}]}；没有空位就 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";

/// 手动按钮「补全空称呼」：完整人物表（含年龄/辈分）+ 现有关系 + 原文 → 本地模型推理空称呼，只填空白。
pub fn novel_cast_infer_calls(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (false, format!("《{name}》还没有人物表"));
    };
    let book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        return (false, format!("《{name}》还没有正文"));
    }
    let mut people_desc: Vec<String> = Vec::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_names: HashSet<String> = HashSet::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        person_names.insert(nm.clone());
        let als = str_arr(p, "aliases");
        let mut all = vec![nm.clone()];
        for al in &als {
            if !al.trim().is_empty() {
                all.push(al.trim().to_string());
            }
        }
        names_of.insert(nm.clone(), all);
        people_desc.push(format!(
            "{}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            nm,
            if s(p, "sex").is_empty() { "（未填）".to_string() } else { s(p, "sex") },
            if s(p, "age").is_empty() { "（未填）".to_string() } else { s(p, "age") },
            if str_arr(p, "kinds").is_empty() { "（未填）".to_string() } else { str_arr(p, "kinds").join("、") },
            if als.is_empty() { "（无）".to_string() } else { als.join("、") }
        ));
    }
    if people_desc.is_empty() {
        return (false, "人物表是空的".to_string());
    }
    let mut edges = arr(&cast, "edges").to_vec();
    let todo: Vec<usize> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| str_arr(e, "aa").is_empty() || str_arr(e, "ba").is_empty())
        .map(|(i, _)| i)
        .collect();
    if todo.is_empty() {
        return (true, "关系表里的称呼都已经填满了，没有空位要补".to_string());
    }
    let text: String = if book_text.chars().count() > 12000 { book_text.chars().take(12000).collect() } else { book_text.clone() };
    let opts = novel::ChatOpts { think: Some(false), remote_think: Some(true), ..Default::default() };
    let mut filled = 0usize;
    let mut notes: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let chunks: Vec<&[usize]> = todo.chunks(8).collect();
    for (ci, chunk) in chunks.iter().enumerate() {
        progress(
            &format!("正在推理空称呼：第 {}/{} 批（{} 条关系）…", ci + 1, chunks.len(), chunk.len()),
            0.05 + 0.9 * ci as f64 / chunks.len().max(1) as f64,
        );
        let lines: Vec<String> = chunk
            .iter()
            .map(|&i| {
                let e = &edges[i];
                let aa = str_arr(e, "aa");
                let ba = str_arr(e, "ba");
                format!(
                    "{}. {}({})-{}-{}({})｜甲叫乙：{}｜乙叫甲：{}",
                    i + 1,
                    s(e, "a"),
                    s(e, "ar"),
                    s(e, "rel"),
                    s(e, "b"),
                    s(e, "br"),
                    if aa.is_empty() { "（空）".to_string() } else { aa.join("、") },
                    if ba.is_empty() { "（空）".to_string() } else { ba.join("、") }
                )
            })
            .collect();
        let q = CALL_INFER_Q
            .replace("__PEOPLE__", &people_desc.join("\n"))
            .replace("__EDGES__", &lines.join("\n"))
            .replace("__TEXT__", &text);
        let max_tok = (1000 + chunk.len() as u64 * 160).min(3000);
        let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts) else {
            skipped.push(format!("第{}批模型调用失败", ci + 1));
            continue;
        };
        if r.think_only || r.text.trim().is_empty() {
            skipped.push(format!("第{}批模型空输出", ci + 1));
            continue;
        }
        let d = parse_loose_json_obj(r.text.trim());
        if !d.is_object() {
            skipped.push(format!("第{}批模型没吐出 JSON", ci + 1));
            continue;
        }
        for it in d.get("补").and_then(Value::as_array).cloned().unwrap_or_default() {
            let k = it.get("号").and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))).unwrap_or(0);
            if k < 1 || k as usize > edges.len() {
                continue;
            }
            let idx = (k - 1) as usize;
            if !chunk.contains(&idx) {
                continue;
            }
            let a_nm = s(&edges[idx], "a");
            let b_nm = s(&edges[idx], "b");
            let basis = s(&it, "依据").trim().to_string();
            for (key, field, target, target_role, caller_role) in [
                ("甲叫乙", "aa", b_nm.clone(), s(&edges[idx], "br"), s(&edges[idx], "ar")),
                ("乙叫甲", "ba", a_nm.clone(), s(&edges[idx], "ar"), s(&edges[idx], "br")),
            ] {
                if !str_arr(&edges[idx], field).is_empty() {
                    continue;
                }
                let target_aliases = names_of.get(&target).cloned().unwrap_or_default();
                let mut got: Vec<String> = Vec::new();
                for t in _patch_list(it.get(key).unwrap_or(&Value::Null)) {
                    let t = cast_short(&t, 12);
                    if t.is_empty() || t.chars().count() > 8 || t == "-" || t == "无" {
                        continue;
                    }
                    if person_names.contains(&t) || is_narration_role_word(&t) {
                        continue;
                    }
                    let is_title = t.contains("老师")
                        || t.contains("厂长")
                        || t.contains("经理")
                        || t.contains("医生")
                        || t.contains("主任")
                        || t.contains("护士")
                        || t.ends_with('总')
                        || t.ends_with('工');
                    if is_title {
                        continue;
                    }
                    let is_kin = is_relation_call_word(&t);
                    let target_is_anc = ["父亲", "母亲", "爸爸", "妈妈", "祖父", "祖母", "爷爷", "奶奶", "外公", "外婆", "外祖父", "外祖母"]
                        .iter()
                        .any(|x| target_role.contains(x));
                    let caller_is_child = ["儿子", "女儿", "孙子", "孙女", "外孙", "外孙女", "侄子", "侄女"]
                        .iter()
                        .any(|x| caller_role.contains(x));
                    if !is_kin && target_is_anc && caller_is_child {
                        continue;
                    }
                    if is_kin {
                        if !kin_call_fits(&t, &target_role, &target_aliases.join("｜")) {
                            continue;
                        }
                    } else {
                        let owns = target_aliases.iter().any(|x| x == &t || x.contains(&t) || t.contains(x));
                        if !owns {
                            continue;
                        }
                    }
                    if !got.contains(&t) {
                        got.push(t);
                    }
                    if got.len() >= 2 {
                        break;
                    }
                }
                if !got.is_empty() {
                    edges[idx][field] = json!(got);
                    filled += 1;
                    notes.push(format!("{}→{}「{}」", if field == "aa" { a_nm.clone() } else { b_nm.clone() }, if field == "aa" { b_nm.clone() } else { a_nm.clone() }, str_arr(&edges[idx], field).join("、")));
                }
            }
            let _ = basis;
        }
    }
    if filled > 0 {
        cast["edges"] = json!(edges);
        let _ = save(style_root, &a, &cast);
    }
    let mut msg = if filled > 0 {
        format!("补全空称呼：补了 {} 个空位（{}）", filled, notes.iter().take(12).cloned().collect::<Vec<_>>().join("；"))
    } else {
        "补全空称呼：没有补出新的称呼".to_string()
    };
    if !skipped.is_empty() {
        msg += &format!("；跳过 {} 批（{}）", skipped.len(), skipped.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
    }
    progress("人物表：称呼已保存", 1.0);
    (true, msg)
}

pub fn novel_cast_cleanup(novel_root: &Path, style_root: &Path, name: &str, port: u16, model: &str) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (false, format!("《{name}》还没有人物表"));
    };
    let book_text = novel_body_text(novel_root, name);
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let _ = &book_text;
    let mut msgs: Vec<String> = Vec::new();
    let (cm, c2) = fill_card_relations(&cast, &card_txt, port, model);
    cast = c2;
    if !cm.is_empty() {
        msgs.push(cm);
    }
    cast = fill_sex_from_card(&cast, &card_txt);
    let (pm, c3) = fill_profile_from_card(&cast, &card_txt);
    cast = c3;
    if !pm.is_empty() {
        msgs.push(pm.join("；"));
    }
    let (kg, c4) = fix_kinds_gender(&cast);
    cast = c4;
    if !kg.is_empty() {
        msgs.push(kg.join("；"));
    }
    let mut ef = arr(&cast, "edges").to_vec();
    let fa = fix_aa_dir(&mut ef, &cast);
    let ages = cast_age_map(&cast);
    let mut sexmap: HashMap<String, String> = HashMap::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name");
        let sx = s(p, "sex");
        if !nm.is_empty() && (sx == "男" || sx == "女") {
            sexmap.insert(nm, sx);
        }
    }
    let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
    let fw = fix_relation_words(&mut ef, &sexmap);
    let fanc = fix_ancestor_roles_by_age(&mut ef, &ages);
    cast["edges"] = json!(ef);
    if !fa.is_empty() {
        msgs.push(format!("称呼方向摆正：{}", fa.join("；")));
    }
    if !fr.is_empty() {
        msgs.push(format!("排行/重复修正：{}", fr.join("；")));
    }
    if !fw.is_empty() {
        msgs.push(format!("关系词修正：{}", fw.join("；")));
    }
    if !fanc.is_empty() {
        msgs.push(format!("角色年龄修正：{}", fanc.join("；")));
    }
    // 清掉角色写成人物名的坏边（修错时可能被模型写进人名当角色）
    {
        let mut names_all: HashSet<String> = HashSet::new();
        for p in arr(&cast, "people") {
            let nm = s(p, "name");
            if !nm.is_empty() {
                names_all.insert(nm);
            }
            for al in str_arr(p, "aliases") {
                names_all.insert(al);
            }
        }
        let mut ef = arr(&cast, "edges").to_vec();
        let before = ef.len();
        ef.retain(|e| {
            let ar = s(e, "ar");
            let br = s(e, "br");
            let bad_ar = !ar.is_empty() && names_all.contains(&ar);
            let bad_br = !br.is_empty() && names_all.contains(&br);
            !(bad_ar || bad_br)
        });
        if ef.len() != before {
            cast["edges"] = json!(ef);
            msgs.push(format!("摘掉角色写成人物名的坏关系 {} 条", before - ef.len()));
        }
    }
    let _ = save(style_root, &a, &cast);
    let (_, fmsg) = novel_cast_fill_relations(novel_root, style_root, name, port, model);
    if !fmsg.is_empty() {
        msgs.push(fmsg);
    }
    let (_, rnmsg) = novel_cast_refine(novel_root, style_root, name, port, model, 2);
    if !rnmsg.is_empty() {
        msgs.push(rnmsg);
    }
    let (_, amsg) = novel_cast_fill_calls(novel_root, style_root, name, port, model);
    if !amsg.is_empty() {
        msgs.push(amsg);
    }
    (true, if msgs.is_empty() { "人物表检查完成，没有要改的".to_string() } else { msgs.join("；") })
}

pub fn novel_cast_reconcile_card(novel_root: &Path, style_root: &Path, name: &str, port: u16, model: &str) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, "找不到这本书的人物表路径".to_string());
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    if card_txt.trim().is_empty() {
        return (true, String::new());
    }
    let mut notes: Vec<String> = Vec::new();
    let (m1, c1, held) = card_sync(&cast, Some(port), model, &card_txt, None);
    cast = c1;
    if !m1.is_empty() {
        notes.push(m1);
    }
    let _ = held;
    let (crm, crc) = fill_card_relations(&cast, &card_txt, port, model);
    cast = crc;
    if !crm.is_empty() {
        notes.push(crm);
    }
    let mut ef = arr(&cast, "edges").to_vec();
    let n = fix_aa_dir(&mut ef, &cast);
    cast["edges"] = json!(ef);
    if !n.is_empty() {
        notes.push(format!("称呼方向摆正：{}", n.join("；")));
    }
    cast = fill_sex_from_card(&cast, &card_txt);
    let (pm, cpm) = fill_profile_from_card(&cast, &card_txt);
    cast = cpm;
    if !pm.is_empty() {
        notes.push(pm.join("；"));
    }
    let (kg, ckg) = fix_kinds_gender(&cast);
    cast = ckg;
    if !kg.is_empty() {
        notes.push(kg.join("；"));
    }
    let _ = save(style_root, &a, &cast);
    (true, notes.join("；"))
}

/// 旧版 `novel_cast_update`：把新写／改写出来的正文读一遍，认出的人和关系并进人物表。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_update(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: Option<u16>,
    model: &str,
    ctx: u64,
    texts: Option<Vec<String>>,
    no: Option<u64>,
    why: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    if stop() {
        return (false, "已取消，人物表没更新".into());
    }
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》所在目录，人物表没更新"));
    };
    let mut no = no;
    let texts: Vec<String> = match texts {
        Some(v) => v.into_iter().filter(|t| !t.trim().is_empty()).collect(),
        None => {
            let chs = novel::chapters(novel_root, name);
            let Some(last) = chs.last() else {
                return (false, format!("《{name}》还没有正文，人物表没更新"));
            };
            if no.is_none() {
                no = Some(chapter_no_of(last));
            }
            let t = novel::read(last);
            if t.trim().is_empty() { Vec::new() } else { vec![t] }
        }
    };
    if texts.is_empty() {
        return (false, "这次没有正文可读，人物表没更新".into());
    }
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let mut base = load(style_root, &a).unwrap_or_else(|| json!({}));
    if !card_txt.trim().is_empty() {
        base = fill_sex_from_card(&base, &card_txt);
    }
    let before_p = arr(&base, "people").len();
    let before_e = arr(&base, "edges").len();
    let mut merged = base.clone();
    let mut bad: Vec<String> = Vec::new();
    let mut done = 0usize;
    for (i, t) in texts.iter().enumerate() {
        if stop() {
            bad.push("已取消".into());
            break;
        }
        if let Some(pt) = port {
            progress(
                &format!("正在把{why}读进人物表（{}/{}）…", i + 1, texts.len()),
                0.05 + 0.30 * (i as f64) / texts.len().max(1) as f64,
            );
            let (ok1, msg1, c1) = cast_update_from_text(name, &merged, t, pt, model, why);
            if ok1 {
                merged = c1;
                done += 1;
            } else {
                bad.push(msg1);
            }
        } else {
            bad.push("没有可用的模型服务".into());
        }
    }
    if stop() {
        return (false, "已取消，人物表没更新".into());
    }
    let mut mg = String::new();
    let mut cs = String::new();
    let mut sm = String::new();
    if done > 0 {
        progress("人物表：合并/去重人物与关系…", 0.38);
        if let Some(n) = no {
            let label = format!("ch{n:03}");
            let _ = hist_save(style_root, &a, &base, &label);
        }
        if arr(&merged, "people").len() > 1 {
            if let Some(pt) = port {
                let (ok2, m2, c2) = cast_merge(style_root, &a, &merged, pt, model);
                mg = m2;
                merged = c2;
                if !ok2 {
                    bad.push(mg.clone());
                }
            }
        }
        if let Some(pt) = port {
            let (m2, fd) = drop_folded(novel_root, name, &merged, pt, model);
            merged = m2;
            if !fd.is_empty() {
                cs = if cs.is_empty() { fd } else { format!("{cs}；{fd}") };
            }
            progress("人物表：正在用人物状态卡对账人…", 0.44);
            let (cs2, m3, held) = card_sync(&merged, port, model, &card_txt, no);
            merged = m3;
            if !cs2.is_empty() {
                cs = if cs.is_empty() { cs2 } else { format!("{cs}；{cs2}") };
            }
            let _ = &held;
            progress("人物表：正在用人物状态卡补关系…", 0.48);
            let (rs, m4) = fill_card_relations(&merged, &card_txt, pt, model);
            merged = m4;
            if !rs.is_empty() {
                cs = if cs.is_empty() { rs } else { format!("{cs}；{rs}") };
            }
        } else {
            let (cs2, m3, held) = card_sync(&merged, port, model, &card_txt, no);
            merged = m3;
            if !cs2.is_empty() {
                cs = if cs.is_empty() { cs2 } else { format!("{cs}；{cs2}") };
            }
            let _ = held;
        }
        let (m5, _n, say2) = drop_stale_suspects(novel_root, name, &merged);
        merged = m5;
        sm = say2;
        let mut ef = arr(&merged, "edges").to_vec();
        let an = fix_aa_dir(&mut ef, &merged);
        merged["edges"] = json!(ef);
        if !an.is_empty() {
            let part = format!("称呼方向摆正：{}", an.iter().take(3).cloned().collect::<Vec<_>>().join("；"));
            cs = if cs.is_empty() { part } else { format!("{cs}；{part}") };
        }
        progress("人物表：正在补齐性别/身份等档案…", 0.54);
        merged = fill_sex_from_card(&merged, &card_txt);
        let (pm, pmv) = fill_profile_from_card(&merged, &card_txt);
        merged = pmv;
        for m in pm {
            cs = if cs.is_empty() { m } else { format!("{cs}；{m}") };
        }
        let (kg, ckg) = fix_kinds_gender(&merged);
        merged = ckg;
        if !kg.is_empty() {
            cs = if cs.is_empty() { kg.join("；") } else { format!("{cs}；{}", kg.join("；")) };
        }
        {
            let mut ef = arr(&merged, "edges").to_vec();
            let ages = cast_age_map(&merged);
            let mut sexmap: HashMap<String, String> = HashMap::new();
            for p in arr(&merged, "people") {
                let nm = s(p, "name");
                let sx = s(p, "sex");
                if !nm.is_empty() && (sx == "男" || sx == "女") {
                    sexmap.insert(nm, sx);
                }
            }
            let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
            let fw = fix_relation_words(&mut ef, &sexmap);
            let fanc = fix_ancestor_roles_by_age(&mut ef, &ages);
            merged["edges"] = json!(ef);
            if !fr.is_empty() {
                cs = if cs.is_empty() { fr.join("；") } else { format!("{cs}；{}", fr.join("；")) };
            }
            if !fw.is_empty() {
                cs = if cs.is_empty() { fw.join("；") } else { format!("{cs}；{}", fw.join("；")) };
            }
        }
        let _ = save(style_root, &a, &merged);
        if let Some(pt) = port {
            progress("人物表：正在按原文补缺失关系…", 0.60);
            let (_, rmsg) = novel_cast_fill_relations(novel_root, style_root, name, pt, model);
            if !rmsg.is_empty() {
                cs = if cs.is_empty() { rmsg } else { format!("{cs}；{rmsg}") };
            }
            let mut rprog = |st: &str, pc: f64| progress(st, 0.65 + 0.27 * pc.clamp(0.0, 1.0));
            let (_, rnmsg) = novel_cast_refine_p(novel_root, style_root, name, pt, model, 2, &mut rprog);
            if !rnmsg.is_empty() {
                cs = if cs.is_empty() { rnmsg } else { format!("{cs}；{rnmsg}") };
            }
            progress("人物表：正在核对关系里的称呼…", 0.94);
            let (_, amsg) = novel_cast_fill_calls(novel_root, style_root, name, pt, model);
            if !amsg.is_empty() {
                cs = if cs.is_empty() { amsg } else { format!("{cs}；{amsg}") };
            }
            progress("人物表：正在自动补全空称呼…", 0.945);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.945 + 0.035 * pc.clamp(0.0, 1.0));
            let (_, imsg) = novel_cast_infer_calls(novel_root, style_root, name, pt, model, &mut iprog);
            if !imsg.is_empty() {
                cs = if cs.is_empty() { imsg } else { format!("{cs}；{imsg}") };
            }
            if let Some(v) = load(style_root, &a) {
                merged = v;
            }
        }
        progress("人物表：已入库", 0.995);
    }
    let mut say = format!(
        "《{name}》人物表：{before_p} 人 / {before_e} 条关系 → {} 人 / {} 条关系",
        arr(&merged, "people").len(),
        arr(&merged, "edges").len()
    );
    if !mg.is_empty() {
        say += &format!("；{mg}");
    }
    if !cs.is_empty() {
        say += &format!("；{cs}");
    }
    if !sm.is_empty() {
        say += &format!("；{sm}");
    }
    for s2 in kin_dangling(&card_txt, &merged) {
        say += &format!("；{s2}");
    }
    if !bad.is_empty() {
        return (false, format!("{say}（没跑完：{}）", bad.iter().take(3).cloned().collect::<Vec<_>>().join("；")));
    }
    (true, say)
}

#[cfg(test)]
mod tests {
    #[test]
    fn 年龄性别提示要求上下文推断() {
        assert!(super::SCAN_PROMPT.contains("3.1 原文没有直接写年龄或性别"));
        assert!(super::SCAN_PROMPT.contains("不要只凭名字常见就猜"));
        assert!(super::CAST_UPDATE_PROMPT.contains("新增人物的年龄优先照原文"));
        assert!(super::CAST_UPDATE_PROMPT.contains("新增人物的性别优先照原文"));
        assert_eq!(super::norm_sex("男性"), "男");
        assert_eq!(super::norm_sex("女性"), "女");
        assert_eq!(super::norm_sex("不详"), "");
    }

    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-cast-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample_cast() -> Value {
        json!({
            "people": [
                {"name": "林远", "aliases": ["老爷", "阿康"], "kinds": ["父亲", "丈夫"], "n": 3},
                {"name": "王姨", "aliases": ["妈妈"], "kinds": ["母亲", "妻子"], "n": 2},
                {"name": "小夏", "aliases": ["夏雪"], "kinds": ["女儿"], "n": 2},
                {"name": "小满", "aliases": [], "kinds": [], "n": 1}
            ],
            "edges": [
                {"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 1},
                {"a": "小夏", "ar": "母亲", "b": "小满", "br": "儿子", "rel": "母子", "n": 1}
            ]
        })
    }

    #[test]
    fn 称呼判定挡通用词和指示词() {
        assert!(is_generic(""));
        assert!(is_generic("她"));
        assert!(is_generic("那个女人"));
        assert!(is_generic("这爸爸"));
        assert!(!is_generic("林远"));
        assert!(is_kin("妈妈"));
        assert!(!is_kin("林远"));
        assert_eq!(cast_short(" 小 夏 雪 ", 12), "小夏雪");
        assert_eq!(cast_short("一二三四五", 12), "一二三四五");
    }

    #[test]
    fn 别称滤通用词_人工放行的保留() {
        let p = json!({"name": "小夏", "aliases": ["夏雪", " 小 夏 ", "她", "这女人"]});
        assert_eq!(aliases(&p), vec!["小夏".to_string(), "夏雪".to_string()]);
        let p2 = json!({"name": "小夏", "aliases": ["这女人"], "generic": true});
        assert_eq!(aliases(&p2), vec!["小夏".to_string(), "这女人".to_string()]);
        let cast = json!({"people": [{"name": "小夏", "aliases": ["这女人"]}]});
        assert_eq!(generic_skipped(&cast), vec!["这女人（属于 小夏）".to_string()]);
    }

    #[test]
    fn 认人按字面_身份按关系推导补全() {
        let cast = sample_cast();
        let (who_names, hit) = who("小夏推开门", &cast);
        assert_eq!(who_names, vec!["小夏"]);
        assert_eq!(hit, vec!["小夏"]);
        let (empty_who, _) = who("屋里没人", &cast);
        assert!(empty_who.is_empty(), "没点到名字不该替它挑一个人");
        // 身份：kind ＋ 边里的角色
        let ks = person_kinds(&cast, "林远");
        assert!(ks.contains(&"父亲".to_string()) && ks.contains(&"丈夫".to_string()), "{ks:?}");
        let nm = kinds(&cast, &["母亲".to_string()]);
        assert!(nm.contains(&"小夏".to_string()), "边里的角色也算身份：{nm:?}");
        assert!(kinds(&cast, &["少女".to_string()]).is_empty(), "对不上就该空");
        assert_eq!(klist("人妻、母亲／女儿，不明"), vec!["人妻", "母亲", "女儿"]);
    }

    #[test]
    fn 两跳关系只推说得死的那几类() {
        let cast = sample_cast();
        let d = derive(&cast);
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0]["a"], "林远");
        assert_eq!(d[0]["b"], "小满");
        assert_eq!(d[0]["rel"], "祖孙");
        assert_eq!(d[0]["ar"], "外公");
        assert_eq!(d[0]["br"], "外孙");
        assert_eq!(d[0]["via"], "小夏");
        assert_eq!(all_edges(&cast).len(), 3);
        // 兄弟姐妹：父亲—中间人—父亲 vs 儿子/女儿
        let got = derive_roles("父亲", "儿子", "父亲", "女儿").unwrap();
        assert_eq!(got, ("兄弟姐妹".into(), "兄弟姐妹".into(), "兄弟姐妹".into()));
        assert!(derive_roles("女儿", "父亲", "儿子", "父亲").is_none(), "推不出的不编");
        // 关系筛：父女边
        let rows = rel_rows(&cast, "父女");
        assert_eq!(rows.len(), 1);
        assert!(rows[0].0.contains(&"林远".to_string()));
        assert!(rows[0].1.contains(&"夏雪".to_string()), "B 的别称也要带上：{:?}", rows[0]);
    }

    #[test]
    fn 并表只增不减_同对甲乙继承称呼() {
        let base = json!({
            "people": [{"name": "林远", "aliases": ["老爷"], "n": 2, "kinds": ["父亲"]}],
            "edges": [{"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 1, "aa": []}],
            "未核": ["甲"]
        });
        let extra = json!({
            "people": [{"name": "林远", "aliases": ["阿康"], "n": 1, "kind": "父亲"},
                       {"name": "小夏", "aliases": [], "n": 1}],
            "edges": [{"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 2,
                       "aa": ["大小姐"]}],
            "未核": ["乙"]
        });
        let out = union(&base, &extra);
        let ppl = arr(&out, "people");
        assert_eq!(ppl.len(), 2);
        let sk = ppl.iter().find(|p| p["name"] == "林远").unwrap();
        assert_eq!(sk["n"], 3);
        assert_eq!(sk["aliases"], json!(["老爷", "阿康"]));
        assert_eq!(sk["kind"], "父亲");
        let eds = arr(&out, "edges");
        assert_eq!(eds.len(), 1);
        assert_eq!(eds[0]["n"], 3);
        assert_eq!(eds[0]["aa"], json!(["大小姐"]));
        assert_eq!(out["未核"], json!(["甲", "乙"]));
    }

    #[test]
    fn 称呼反了的按机械判据挪走或翻面() {
        let people = json!({"people": [
            {"name": "林远", "aliases": ["老爷"]},
            {"name": "王姨", "aliases": ["妈妈"]}
        ]});
        // 没有反方向的边 → 整条翻过来
        let mut edges = vec![json!({"a": "林远", "ar": "丈夫", "b": "王姨", "br": "妻子", "rel": "夫妻", "aa": ["老爷"]})];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["a"], "王姨");
        assert_eq!(edges[0]["b"], "林远");
        assert_eq!(edges[0]["aa"], json!(["老爷"]));
        assert!(notes[0].contains("整条翻了过来"), "{notes:?}");
        // 有反方向的边 → 挪过去
        let mut edges = vec![
            json!({"a": "林远", "ar": "丈夫", "b": "王姨", "br": "妻子", "rel": "夫妻", "aa": ["老爷"]}),
            json!({"a": "王姨", "ar": "主人", "b": "林远", "br": "仆人", "rel": "主仆", "aa": []}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["aa"], json!([]));
        assert_eq!(edges[1]["aa"], json!(["老爷"]));
        assert!(notes[0].contains("挪到主仆那条"), "{notes:?}");
        // 方向本来就对的不能动
        let mut edges = vec![json!({"a": "王姨", "ar": "主人", "b": "林远", "br": "仆人", "rel": "主仆", "aa": ["老爷"]})];
        let notes = fix_aa_dir(&mut edges, &people);
        assert!(notes.is_empty());
        assert_eq!(edges[0]["aa"], json!(["老爷"]));
        // 两头都像的不动
        let both = json!({"people": [{"name": "甲", "aliases": ["小甲"]}, {"name": "乙", "aliases": ["小甲"]}]});
        let mut edges = vec![json!({"a": "甲", "b": "乙", "rel": "朋友", "ar": "", "br": "", "aa": ["小甲"]})];
        let notes = fix_aa_dir(&mut edges, &both);
        assert!(notes.is_empty());
        assert_eq!(edges[0]["aa"], json!(["小甲"]));
    }

    #[test]
    fn 称呼栏不收思考过程_排行按年龄摆正_同角色去重() {
        let got = clean_aa(&[
            "林远卡写「二女儿」".to_string(), "妈妈".to_string(), "小夏30岁".to_string(),
            "爸爸".to_string(), "爸爸".to_string(), "外祖母".to_string(),
        ]);
        assert_eq!(got, vec!["妈妈".to_string(), "爸爸".to_string()]);
        let mut out = vec![
            json!({"a": "林晴", "ar": "大姐", "b": "小夏", "br": "小妹", "rel": "姐妹"}),
            json!({"a": "小夏", "ar": "女儿", "b": "林远", "br": "父亲", "rel": "父女"}),
            json!({"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女"}),
        ];
        let ages: HashMap<String, f64> = [("林晴".to_string(), 0.0), ("小夏".to_string(), 30.0)].into_iter().collect();
        let fixed = fix_rank_and_dup(&mut out, &ages);
        assert_eq!(out.len(), 2, "小夏-林远 与 林远-小夏 是同一件正反两说");
        assert_eq!(out[0]["ar"], "小妹");
        assert_eq!(out[0]["br"], "大姐");
        assert!(fixed.iter().any(|x| x.contains("排行摆正")), "{fixed:?}");
        assert!(fixed.iter().any(|x| x.contains("去掉同一种人-角色关系的重复 1 条")), "{fixed:?}");
    }

    #[test]
    fn 人物表存取_列表_历史与保存点() {
        let style_root = tmp("store");
        let book = style_root.join("某书.txt");
        std::fs::write(&book, "正文").unwrap();
        let cast = sample_cast();
        let fn_path = save(&style_root, &book, &cast).unwrap();
        assert!(fn_path.is_file());
        let back = load(&style_root, &book).unwrap();
        assert_eq!(back["book"], style_root.join("某书.txt").display().to_string());
        assert_eq!(back["key"], style::ckpt_key(&abspath(&book)));
        let rows = list(&style_root);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].people, 4);
        assert_eq!(rows[0].edges, 2);
        assert!(rows[0].exists);
        // 历史档：按标签取最早那份，同秒两份按序号排
        let h1 = hist_save(&style_root, &book, &json!({}), "ch016");
        let _ = hist_save(&style_root, &book, &cast, "ch016");
        let hl = hist_list(&style_root, &book);
        assert_eq!(hl.len(), 2);
        assert_eq!(hl[0].0, "ch016");
        assert!(hl[0].2.display().to_string().contains("ch016."));
        assert_eq!(hist_pick(&style_root, &book, "ch016").unwrap(), PathBuf::from(h1));
        // 保存点：存、列、加还原说明地删
        let (ok, msg, ts) = snap_save(&fn_path, "改前");
        assert!(ok, "{msg}");
        let snaps = snap_list(&fn_path);
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0].ts, ts);
        assert_eq!(snaps[0].title, "改前");
        assert_eq!(snaps[0].people, 4);
        let (ok2, msg2) = snap_restore(&style_root, &fn_path, &ts);
        assert!(ok2, "{msg2}");
        assert!(msg2.contains("4 人 / 2 条关系"), "{msg2}");
        let (ok3, _msg3) = snap_delete(&style_root, &fn_path, &ts, false);
        assert!(ok3);
        assert!(snap_list(&fn_path).is_empty());
        assert!(style_root.join("回收站").read_dir().unwrap().next().is_some());
        // 表目录里的非 json 目录不会被当成一本书
        assert_eq!(list(&style_root).len(), 1);
        // 删表：挪进回收站并写还原说明
        let (dst, msgd) = delete_file(&style_root, &fn_path, false);
        assert!(dst.is_some(), "{msgd}");
        assert!(!fn_path.exists());
        assert!(msgd.contains("整张人物表已经挪进"));
    }

    #[test]
    fn 人物关系注入只注入选中人物之间的边() {
        let cast = json!({
            "people": [
                {"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "30"},
                {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "28"},
                {"name": "王五", "sex": "男", "aliases": [], "kinds": [], "age": "40"}
            ],
            "edges": [
                {"a": "张三", "b": "李四", "rel": "朋友", "ar": "朋友", "br": "朋友"},
                {"a": "张三", "b": "王五", "rel": "同事", "ar": "同事", "br": "同事"}
            ]
        });
        let (blk, info) = cast_prompt_block(&cast, "张三和李四周末见面", "", "张三 李四 王五", "", "", 10, 14);
        assert!(blk.contains("张三") && blk.contains("李四"), "{blk}");
        assert!(!blk.contains("王五"), "状态卡里提到但不能把无关人物全拉进来: {blk}");
        assert!(blk.contains("朋友"), "{blk}");
        assert!(!blk.contains("同事"), "未选中人物之间的边不能注入: {blk}");
        assert_eq!(info["edges"], 1);
    }

    #[test]
    fn 彻底删人物表连保存点和历史一起清() {
        let style_root = std::env::temp_dir().join(format!("sb-cast-delhard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&style_root);
        std::fs::create_dir_all(&style_root).unwrap();
        let book = style_root.join("某书.txt");
        std::fs::write(&book, "x").unwrap();
        let cast = json!({"people": [{"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let fn_path = save(&style_root, &book, &cast).unwrap();
        let (ok, m, _ts) = snap_save(&fn_path, "前");
        assert!(ok, "{m}");
        let _ = hist_save(&style_root, &book, &cast, "import");
        assert!(!snap_root(&fn_path).read_dir().unwrap().next().is_none());
        assert!(!hist_root(&style_root, &book).read_dir().unwrap().next().is_none());
        let (_dst, msg) = delete_file(&style_root, &fn_path, true);
        assert!(msg.contains("彻底删除"), "{msg}");
        assert!(!fn_path.exists());
        assert!(!snap_root(&fn_path).exists());
        assert!(!hist_root(&style_root, &book).exists());
        let _ = std::fs::remove_dir_all(&style_root);
    }

    #[test]
    fn 人物状态认三种格式_性别能灌进表() {
        let new_fmt = "## 林远\n- 性别：男\n- 年龄：46\n- 身份：父亲\n- 位置：主卧\n- 状态：在书房\n\n## 小夏\n- 性别：女\n- 身份：女儿\n";
        let ppl = novel::state_people(new_fmt);
        assert_eq!(ppl.len(), 2);
        assert_eq!(ppl[0]["name"], "林远");
        assert_eq!(ppl[0]["sex"], "男");
        assert_eq!(ppl[0]["age"], "46");
        assert_eq!(ppl[0]["role"], "父亲");
        assert_eq!(ppl[0]["place"], "主卧");
        assert!(ppl[0]["desc"].as_str().unwrap().contains("在书房"));
        let old_fmt = "林远｜男｜父亲｜主卧｜描述一\n小夏｜女儿｜医院\n- 小满（儿子）：在客厅\n";
        let ppl2 = novel::state_people(old_fmt);
        assert_eq!(ppl2[0]["name"], "林远");
        assert_eq!(ppl2[0]["sex"], "男");
        assert_eq!(ppl2[0]["role"], "父亲");
        assert_eq!(ppl2[1]["name"], "小夏");
        assert_eq!(ppl2[1]["role"], "女儿");
        assert_eq!(ppl2[1]["place"], "医院");
        assert_eq!(ppl2[2]["name"], "小满");
        assert_eq!(ppl2[2]["role"], "儿子");
        let mut cast = json!({"people": [{"name": "林远"}, {"name": "小夏", "sex": "女"}, {"name": "别人"}]});
        let n = fill_sex(&mut cast, new_fmt);
        assert_eq!(n, 1, "已经对的不重复算");
        assert_eq!(cast["people"][0]["sex"], "男");
        assert!(cast["people"][2].get("sex").is_none(), "状态里没有的留空不猜");
    }
}

#[cfg(test)]
mod cast_patch_tests {
    use super::*;

    fn base_cast() -> Value {
        json!({
            "people": [
                {"name": "张三", "sex": "", "aliases": ["张部长"], "kinds": ["部长"], "kind": "部长", "age": "21", "n": 2},
                {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1}
            ],
            "edges": [
                {"a": "张三", "ar": "父亲", "b": "李四", "br": "女儿", "rel": "父女", "n": 1, "aa": []}
            ]
        })
    }

    #[test]
    fn patch_updates_age_kinds_aliases_sex_only_as_asked() {
        let base = base_cast();
        let text = "一年后，张三升任厅长，大家改口叫他张厅。李四还是老样子。";
        let patch = json!({
            "更新人物": [
                {"姓名": "张三", "性别": "男", "年龄": "22", "身份新增": ["厅长"], "身份删掉": ["部长"], "称呼新增": ["张厅"], "称呼删掉": ["张部长"], "原文": "一年后，张三升任厅长"},
                {"姓名": "李四", "年龄": "30", "原文": "李四今年三十岁"}
            ],
            "新增人物": [],
            "新增关系": []
        });
        let (out, notes) = apply_cast_patch(&base, &patch, text);
        let p = &out["people"][0];
        assert_eq!(p["age"], "22");
        assert_eq!(p["sex"], "男");
        assert_eq!(p["kinds"], json!(["厅长"]));
        assert_eq!(p["aliases"], json!(["张厅"]));
        // 李四没写年龄变化，给的年龄原话也对不上 → 整条更新被跳过，旧值不变（空）且不会乱改
        assert_eq!(out["people"][1]["age"], "");
        // 已有关系原样一条
        assert_eq!(out["edges"].as_array().unwrap().len(), 1);
        assert!(notes.iter().any(|x| x.contains("跳过 李四")));
    }

    #[test]
    fn patch_reuses_existing_alias_as_person_and_skips_dup_edge() {
        let base = base_cast();
        let text = "张部长推门进来，李四喊了一声。";
        let patch = json!({
            "更新人物": [],
            "新增人物": [
                {"姓名": "张部长", "性别": "男", "年龄": "", "身份": ["部长"], "别称": ["张部长"], "原文": "张部长推门进来"}
            ],
            "新增关系": [
                {"甲": "张部长", "甲是": "父亲", "乙": "李四", "乙是": "女儿", "关系": "父女", "甲叫乙": [], "原文": "张部长推门进来"},
                {"甲": "张三", "甲是": "朋友", "乙": "李四", "乙是": "朋友", "关系": "朋友", "甲叫乙": [], "原文": "张部长推门进来"}
            ]
        });
        let (out, _notes) = apply_cast_patch(&base, &patch, text);
        // 没新建人：还是 2 人；张部长作为别称已在表里
        assert_eq!(out["people"].as_array().unwrap().len(), 2);
        assert_eq!(out["people"][0]["name"], "张三");
        // 关系：父女已存在→跳过；朋友新增 1 条 → 共 2 条
        let es = out["edges"].as_array().unwrap();
        assert_eq!(es.len(), 2);
        assert!(es.iter().any(|e| e["rel"] == "朋友"));
    }

    #[test]
    fn fill_sex_from_card_only_fills_empty() {
        let mut base = base_cast();
        base["people"][0]["sex"] = json!("男");
        base["people"].as_array_mut().unwrap().push(json!({"name": "王五", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}));
        let card = "# 人物状态\n\n## 张三\n- 性别：女\n- 身份：部长\n\n## 王五\n- 性别：男\n";
        let out = fill_sex_from_card(&base, card);
        assert_eq!(out["people"][0]["sex"], "男"); // 已有不覆盖
        assert_eq!(out["people"][2]["sex"], "男"); // 空值补上
    }

    #[test]
    fn fill_profile_from_card_fills_age_and_sex() {
        let base = json!({"people": [
            {"name": "张三", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "王五", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}
        ], "edges": []});
        let card = "# 人物状态\n\n## 张三\n- 性别：男性\n- 年龄：约30岁（推断）\n- 身份：老师\n\n## 王五\n- 性别：女\n- 年龄：16-18岁\n";
        let (_notes, out) = fill_profile_from_card(&base, card);
        assert_eq!(out["people"][0]["sex"], "男");
        assert_eq!(out["people"][0]["age"], "约30岁");
        assert_eq!(out["people"][1]["sex"], "女");
        assert_eq!(out["people"][1]["age"], "16-18岁");
    }

    #[test]
    fn aa_gender_mismatch_flips_or_drops() {
        let people = json!({"people": [
            {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "小明", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}
        ]});
        let mut edges = vec![
            json!({"a": "李四", "ar": "妻子", "b": "张三", "br": "老公", "rel": "夫妻", "aa": ["太太"]}),
            json!({"a": "李四", "ar": "妻子", "b": "张三", "br": "丈夫", "rel": "夫妻", "aa": ["老公"]}),
            json!({"a": "张三", "ar": "父亲", "b": "小明", "br": "儿子", "rel": "父子", "aa": ["太太"]}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["a"], "张三");
        assert_eq!(edges[0]["b"], "李四");
        assert_eq!(edges[0]["aa"], json!(["太太"]));
        assert_eq!(edges[1]["a"], "李四");
        assert_eq!(edges[1]["aa"], json!(["老公"]));
        assert_eq!(edges[2]["aa"], json!([]));
        assert!(notes.iter().any(|x| x.contains("跟乙性别对不上")));
    }

    #[test]
    fn patch_filters_wrong_gender_aa_on_new_edge() {
        let base = base_cast();
        let text = "舞会上，李四喊了一声太太。";
        let patch = json!({
            "更新人物": [], "新增人物": [],
            "新增关系": [
                {"甲": "李四", "甲是": "妻子", "乙": "张三", "乙是": "丈夫", "关系": "舞伴", "甲叫乙": ["太太"], "原文": "舞会上，李四喊了一声太太"}
            ]
        });
        let (out, _) = apply_cast_patch(&base, &patch, text);
        let e = out["edges"].as_array().unwrap().iter().find(|e| e["rel"] == "舞伴").unwrap();
        assert_eq!(e["aa"], json!([]));
    }

    #[test]
    fn cue_quote_normalization_accepts_curly_vs_straight() {
        let text = "周伯拍着儿子的肩膀说：“明仔有出息。”";
        assert!(_cast_cue_ok(text, "周伯拍着儿子的肩膀说：\"明仔有出息。\""));
        assert!(!_cast_cue_ok(text, "周伯拍着儿子的肩膀说：\"明仔没出息。\""));
    }

    #[test]
    fn union_fills_missing_sex() {
        let base = json!({"people": [{"name": "张三", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let extra = json!({"people": [{"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let out = union(&base, &extra);
        assert_eq!(out["people"][0]["sex"], "男");
    }
}
