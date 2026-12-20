//! 旧版 llama-console.py 3516–4462 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

// ---------------------------------------------------------------- 小工具

/// Python 真值判断（None／False／0／""／[]／{} 为假）。

/// 旧版 `"%s: %s" % (type(exc).__name__, exc)`：把 io::Error 翻成 Python 异常名的样子。
fn os_err(exc: &std::io::Error) -> String {
    let name = match exc.kind() {
        std::io::ErrorKind::PermissionDenied => "PermissionError",
        std::io::ErrorKind::NotFound => "FileNotFoundError",
        std::io::ErrorKind::AlreadyExists => "FileExistsError",
        _ => "OSError",
    };
    format!("{}: {}", name, exc)
}

/// 旧版 `shutil.move(src, dst)`：目标是已存在的目录就挪进去，否则改名；跨盘失败时复制再删。

// ---------------------------------------------------------------- 删书

/// 根回收站里「这本书的旧备份」的形状判据：`<书名>.<时间戳>`，时间戳是 15 位（%Y%m%d-%H%M%S）
/// 或 11 位（%Y%m%d-%H%M）；不按前缀瞎匹配，避免把《甲》的备份和《甲乙》混起来。
fn is_book_trash_name(fname: &str, name: &str) -> bool {
    let prefix = format!("{name}.");
    let Some(tail) = fname.strip_prefix(&prefix) else {
        return false;
    };
    (tail.len() == 15 && tail.as_bytes().get(8) == Some(&b'-'))
        || (tail.len() == 11 && tail.as_bytes().get(4) == Some(&b'-'))
}

/// 两个根回收站位置（回收站本体 ＋ 回收站/未完成）。
fn book_trash_roots() -> [PathBuf; 2] {
    [
        novel_root().join(TRASH),
        novel_root().join(TRASH).join("未完成"),
    ]
}

/// 列出给定回收站根里属于这本书的旧备份项（纯盘上判断，测试打临时目录）。
fn book_trash_matches(roots: &[PathBuf], name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in roots {
        let Ok(rd) = std::fs::read_dir(root) else {
            continue;
        };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            if is_book_trash_name(&fname, name) {
                out.push(e.path());
            }
        }
    }
    out
}

/// 彻底删除作品时，把根回收站里同名书的旧备份一起清掉，避免之后归档/恢复又捡到旧内容。
fn cleanup_book_trash(name: &str) -> usize {
    let mut n = 0usize;
    for p in book_trash_matches(&book_trash_roots(), name) {
        let ok = if p.is_dir() {
            std::fs::remove_dir_all(&p).is_ok()
        } else {
            std::fs::remove_file(&p).is_ok()
        };
        if ok {
            n += 1;
        }
    }
    n
}

/// 根回收站里这本书还有多少个 `<书名>.<时间戳>` 旧备份项（删前查残留用，只读）。
pub fn novel_book_trash_count(name: &str) -> usize {
    book_trash_matches(&book_trash_roots(), name).len()
}

/// 回收站里「这本书的人物表软删备份」的形状是 `人物表.<时间戳>`（同秒冲突带 `-2` 后缀），
/// 书名不在目录名里，只能读 `还原说明.txt` 的「原位置：」行反查归属。
/// 前缀判断走路径分量（`Path::starts_with`）：字符串前缀会让《测试书甲》吃掉《测试书甲乙》的备份。
/// 说明缺失、读不出、没有该行、路径为空——一律跳过不删（无法归属就不动，宁可不删）。
fn cast_trash_matches(trash_root: &Path, novel_root_dir: &Path, name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if name.is_empty() {
        return out;
    }
    let Ok(rd) = std::fs::read_dir(trash_root) else {
        return out;
    };
    let book_dir = novel_root_dir.join(name);
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        if !e.file_name().to_string_lossy().starts_with("人物表.") {
            continue;
        }
        let Ok(note) = std::fs::read_to_string(p.join("还原说明.txt")) else {
            continue;
        };
        // 只取路径行做归属判断，说明正文（书名/人数/关系数）一律不外传
        let loc = match note
            .lines()
            .find_map(|l| l.strip_prefix("原位置："))
            .map(str::trim)
        {
            Some(x) if !x.is_empty() => x,
            _ => continue,
        };
        if Path::new(loc).starts_with(&book_dir) {
            out.push(p);
        }
    }
    out
}

/// 彻底删除作品时，把回收站里这本书的人物表软删备份一并删掉（勾了彻底删除就不留还原余地）。
fn cleanup_cast_trash(name: &str) -> usize {
    let root = novel_root();
    let mut n = 0usize;
    for p in cast_trash_matches(&root.join(TRASH), &root, name) {
        if std::fs::remove_dir_all(&p).is_ok() {
            n += 1;
        }
    }
    n
}

/// 回收站里这本书还有几份人物表软删备份（删前查残留用，只读）。
pub fn novel_cast_trash_count(name: &str) -> usize {
    let root = novel_root();
    cast_trash_matches(&root.join(TRASH), &root, name).len()
}

/// 删书消息后面追一段导入缓存清账：0 条不多余加分隔符，未知归属只提示不清。
fn cache_purge_note(mut msg: String, n: usize, bytes: u64, unknown: usize) -> String {
    if n > 0 {
        msg.push_str(&format!(
            "；导入缓存已清 {} 条（{}）",
            n,
            import_cache_bytes_text(bytes)
        ));
    }
    if unknown > 0 {
        msg.push_str(&format!(
            "；另有 {} 条未知归属的导入缓存没动，可在设置页「导入缓存」里清",
            unknown
        ));
    }
    msg
}

/// 彻底删除的删账消息：四笔账（根回收站旧备份、人物表备份、归属缓存、无法归属旧缓存），
/// 0 项不拼片段，所以全 0 时末尾不会多出一个分隔符。
fn hard_delete_note(
    mut msg: String,
    owned: usize,
    owned_bytes: u64,
    unknown: usize,
    unknown_bytes: u64,
    trash: usize,
    cast_trash: usize,
) -> String {
    if trash > 0 {
        msg.push_str(&format!("；同时清理根回收站里这本书的旧备份 {} 项", trash));
    }
    if cast_trash > 0 {
        msg.push_str(&format!(
            "；回收站里这本书的人物表备份 {} 份一并删掉（不可还原）",
            cast_trash
        ));
    }
    if owned > 0 {
        msg.push_str(&format!(
            "；导入缓存已清 {} 条（{}）",
            owned,
            import_cache_bytes_text(owned_bytes)
        ));
    }
    if unknown > 0 {
        msg.push_str(&format!(
            "；另有 {} 条无法归属的旧缓存（{}）一并清掉——不这么干「使用缓存」还能复活这本书的旧结果，\
别的书若正好用到同一条会重新提取一次（只花时间，不丢书稿）",
            unknown,
            import_cache_bytes_text(unknown_bytes)
        ));
    }
    msg
}

/// 旧版 `novel_delete`：删整本书。默认挪进 <作品目录>/回收站/<书名>.<时间戳>/（几十万字 rm 掉没法交代）；
/// hard=True 是真删（界面上的「彻底移除」勾了就传进来，省得他再去回收站清一遍）。
/// 软删清归属这本书的导入缓存即可（还要还原）；彻底删除连无法归属的旧缓存和回收站里的人物表备份一起清。
pub fn novel_delete(name: &str, hard: bool) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (false, format!("没有《{name}》这本书"));
    }
    // 原书 txt 路径要在书目录被挪走之前取（索引里的 src 靠它对上号）
    let src = novel_meta(name)["src"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    if hard {
        return match std::fs::remove_dir_all(&d) {
            Ok(_) => {
                let cleaned = cleanup_book_trash(name);
                let casts = cleanup_cast_trash(name);
                let (n, bytes, unknown, unknown_bytes) = import_cache_purge_book_total(name, &src);
                let msg = hard_delete_note(
                    format!("已彻底删除 {}（没进回收站）", d.display()),
                    n,
                    bytes,
                    unknown,
                    unknown_bytes,
                    cleaned,
                    casts,
                );
                (true, msg)
            }
            Err(exc) => (false, os_err(&exc)),
        };
    }
    let trash = novel_root().join(TRASH); // 旧版 NOVEL_ROOT / NOVEL_TRASH
    let _ = std::fs::create_dir_all(&trash);
    let dst = trash.join(format!("{}.{}", name, stamp()));
    match move_path(&d, &dst) {
        Ok(_) => {
            let (n, bytes) = import_cache_purge_for(name, &src);
            let msg = cache_purge_note(
                dst.to_string_lossy().to_string(),
                n,
                bytes,
                import_cache_unknown(),
            );
            (true, msg)
        }
        Err(exc) => (false, os_err(&exc)),
    }
}

// ---------------------------------------------------------------- 人名池
// 旧版 NAMES_FILE = f"{HOME}/小说名字池.json"（HOME 是运行时才知道的，所以这里是函数）
pub fn names_file() -> PathBuf {
    home().join("小说名字池.json")
}

// 加在名字前后的虚字，立刻有文人味，又不会撞上任何现成的 IP
pub const _NAME_XU: &str = "之若如";

// 有些档位的池子里混着不像名字的字（孕妇档的「胎」、外号里的「锁」「担」「破」），
// 拿去换字会拼出「白惠胎」「董担松」这种东西，一律不许进候选字表
pub const _NAME_BAD: &str =
    "胎氏锁担破虏砥抱朴辨物故八头野驴咸鱼胖憨傻瘸瞎聋残尸血死杀伤盗匪贼奴隶囚俘寇";

pub const _TITLE_HEAD: &str = "老小大二三阿";

pub const _TITLE_TAIL: [&str; 20] = [
    "太太", "嫂", "先生", "小姐", "郡主", "仙姑", "大爷", "婶子", "婆", "姑", "爷", "娘", "叔",
    "胖子", "和尚", "道士", "掌柜", "老板", "婶", "氏",
];

/// 旧版 `_names_cache = {"mt": 0.0, "d": None, "p": None}`：按 mtime 自动重读的人名池缓存。
struct NamesCache {
    mt: f64,
    d: Option<Value>,
    p: String,
}

static NAMES_CACHE: OnceLock<Mutex<NamesCache>> = OnceLock::new();

/// 旧版 `random.Random(seed)` 的替身：确定性 PRNG（同一种子必得同一串结果）。
pub struct Rng {
    s: u64,
}

impl Rng {
    pub fn new(seed: Option<u64>) -> Rng {
        let s = match seed {
            Some(x) => x.wrapping_add(0x9E37_79B9_7F4A_7C15),
            None => {
                let t = std::time::SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0x1234_5678);
                t ^ ((std::process::id() as u64) << 32) ^ 0x9E37_79B9_7F4A_7C15
            }
        };
        Rng {
            s: if s == 0 { 0x9E37_79B9_7F4A_7C15 } else { s },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 旧版 `rnd.random()`：[0, 1) 的浮点。
    pub fn random(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// 旧版 `rnd.randrange(n)`：[0, n) 的整数。
    pub fn randrange(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    /// 旧版 `rnd.choices(xs, weights=ws)[0]`。
    pub fn choices_weighted(&mut self, weights: &[u64]) -> usize {
        let total: u64 = weights.iter().sum();
        if total == 0 {
            return 0;
        }
        let mut r = self.random() * total as f64;
        for (i, w) in weights.iter().enumerate() {
            if r < *w as f64 {
                return i;
            }
            r -= *w as f64;
        }
        weights.len().saturating_sub(1)
    }

    /// 旧版 `rnd.shuffle(xs)`：原地洗牌。
    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = self.randrange(i + 1);
            xs.swap(i, j);
        }
    }

    /// 旧版 `rnd.sample(xs, k)`：不放回抽 k 个。
    pub fn sample<T: Clone>(&mut self, xs: &[T], k: usize) -> Vec<T> {
        let n = xs.len();
        let k = k.min(n);
        let mut idx: Vec<usize> = (0..n).collect();
        let mut out: Vec<T> = Vec::with_capacity(k);
        for i in 0..k {
            let j = i + self.randrange(n - i);
            idx.swap(i, j);
            out.push(xs[idx[i]].clone());
        }
        out
    }
}

/// 旧版 `names_pool`：读人名池（普通 json，用户可以直接改，按 mtime 自动重读）。没有就返回 None。
pub fn names_pool(path: Option<&str>) -> Option<Value> {
    let p = match path {
        Some(x) if !x.is_empty() => PathBuf::from(x),
        _ => names_file(),
    };
    let pstr = p.to_string_lossy().to_string();
    let mt = std::fs::metadata(&p)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())?;
    let cache = NAMES_CACHE.get_or_init(|| {
        Mutex::new(NamesCache {
            mt: 0.0,
            d: None,
            p: String::new(),
        })
    });
    let mut c = cache.lock().unwrap();
    if c.d.is_none() || c.mt != mt || c.p != pstr {
        let Ok(s) = std::fs::read_to_string(&p) else {
            return None;
        };
        let Ok(d) = serde_json::from_str::<Value>(&s) else {
            return None;
        };
        c.mt = mt;
        c.d = Some(d);
        c.p = pstr;
    }
    c.d.clone()
}

/// 旧版 `names_kinds`：所有档位，形如「女·老婆婆」「男·霸总」。
pub fn names_kinds(pool: Option<&Value>) -> Vec<String> {
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool = pool.or(fallback.as_ref());
    let Some(pool) = pool else {
        return Vec::new();
    };
    if !py_truthy(pool) {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for g in ["女", "男"] {
        if let Some(obj) = pool.get(g).and_then(Value::as_object) {
            for k in obj.keys() {
                out.push(format!("{}·{}", g, k));
            }
        }
    }
    out
}

/// 旧版 `_names_match`：档位名模糊匹配：认「霸总」「女·霸总」「老年 政府」这类说法。
pub fn _names_match(k: &str, kk: &str) -> bool {
    if k.is_empty() {
        return true;
    }
    if kk.contains(k) || k.contains(kk) {
        return true;
    }
    let re = Regex::new(r"[、,，/\s]+").unwrap();
    re.split(k).any(|w| !w.is_empty() && kk.contains(w))
}

/// 旧版 `_names_bucket` 返回的一条：(性别, 档位名, 可发散的名, 只直取的名, 建议姓, 小说素材)。
pub type NamesBucket = (
    String,
    String,
    Vec<String>,
    Vec<String>,
    Vec<String>,
    Vec<Value>,
);

/// 旧版 `_names_bucket`：把一个档位解析成一堆 (性别, 档位名, 可发散的名, 只直取的名, 建议姓, 小说素材)。
/// 「乳名」「外号」和标了「直取」的档位是现成的叫法，拆字变体只会变出胡话，
/// 所以单独放一列，用的时候原样端出去（也不给配姓，小名本来就不带姓）。
/// 「素材」是从真小说里采来的名字，带出处和知名度；知名度高的只当发散种子用。
pub fn _names_bucket(pool: &Value, kind: &str) -> Vec<NamesBucket> {
    let mut g = String::new();
    let mut k = String::new();
    match kind.find('·') {
        Some(idx) => {
            let gs = &kind[..idx];
            let ks = &kind[idx + '·'.len_utf8()..];
            if gs == "女" || gs == "男" {
                g = gs.to_string();
                k = ks.to_string();
            } else {
                g = String::new();
                k = kind.to_string();
            }
        }
        None => {
            g = String::new();
            k = kind.to_string();
        }
    }
    let gg_list: Vec<String> = if !g.is_empty() {
        vec![g.clone()]
    } else {
        vec!["女".to_string(), "男".to_string()]
    };
    let mut hits: Vec<NamesBucket> = Vec::new();
    for gg in &gg_list {
        let Some(obj) = pool.get(gg).and_then(Value::as_object) else {
            continue;
        };
        for (kk, vv) in obj {
            if !_names_match(&k, kk) {
                continue;
            }
            let mut der: Vec<String> = Vec::new();
            let mut ver: Vec<String> = Vec::new();
            let mut sur: Vec<String> = Vec::new();
            let mut mat: Vec<Value> = Vec::new();
            if let Some(vobj) = vv.as_object() {
                let force = py_truthy(vobj.get("直取").unwrap_or(&Value::Null));
                let mut keys: Vec<&String> = vobj.keys().collect();
                keys.sort();
                for key in keys {
                    let key_s: &str = key.as_str();
                    let Some(arr) = vobj.get(key_s).and_then(Value::as_array) else {
                        continue;
                    };
                    if key_s == "配姓" {
                        sur = arr
                            .iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect();
                    } else if key_s == "素材" {
                        for it in arr {
                            let rec: Value;
                            if let Some(s) = it.as_str() {
                                let (nm, rest) = match s.find('｜') {
                                    Some(i) => (&s[..i], &s[i + '｜'.len_utf8()..]),
                                    None => (s, ""),
                                };
                                rec = json!({"名": nm.trim(), "出处": rest.trim(), "知名": "低"});
                            } else if it.is_object()
                                && py_truthy(it.get("名").unwrap_or(&Value::Null))
                            {
                                rec = json!({
                                    "名": it.get("名").cloned().unwrap_or(json!("")),
                                    "出处": it.get("出处").cloned().unwrap_or(json!("")),
                                    "知名": it.get("知名").cloned().unwrap_or(json!("低"))
                                });
                            } else {
                                continue;
                            }
                            // 标了「直取」的档位（熊孩子、小女孩、市井）本来就是小名外号，
                            // 素材也一起原样用，拆字只会拆出「仇娃」这种东西
                            if force {
                                ver.push(
                                    rec.get("名")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_string(),
                                );
                            } else {
                                mat.push(rec);
                            }
                        }
                    } else if force || key_s == "乳名" || key_s == "外号" {
                        for x in arr {
                            if let Some(s) = x.as_str() {
                                ver.push(s.to_string());
                            }
                        }
                    } else {
                        for x in arr {
                            if let Some(s) = x.as_str() {
                                der.push(s.to_string());
                            }
                        }
                    }
                }
            } else if let Some(arr) = vv.as_array() {
                der = arr
                    .iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect();
            }
            if !der.is_empty() || !ver.is_empty() || !mat.is_empty() {
                hits.push((gg.clone(), kk.clone(), der, ver, sur, mat));
            }
        }
    }
    hits
}

/// 旧版 `_names_split`：把一个带姓的全名拆成 (姓, 名)：复姓占两个字，其余占一个。
pub fn _names_split(full: &str, pool: &Value) -> (String, String) {
    if let Some(arr) = pool
        .get("姓氏")
        .and_then(|x| x.get("复姓"))
        .and_then(Value::as_array)
    {
        for s in arr {
            if let Some(s) = s.as_str() {
                if full.starts_with(s) {
                    return (s.to_string(), full[s.len()..].to_string());
                }
            }
        }
    }
    let cs: Vec<char> = full.chars().collect();
    if cs.len() >= 2 {
        (cs[0].to_string(), cs[1..].iter().collect())
    } else {
        (String::new(), full.to_string())
    }
}

/// 旧版 `_names_chars`：收集换字用的候选字。pos='last' 只收双名的末字，'first' 只收首字——
/// 按位置取字拼出来才顺（名字开头和结尾的用字习惯不一样）。
pub fn _names_chars(names: &[String], pos: Option<&str>) -> Vec<char> {
    fn hz(nm: &str) -> Vec<char> {
        nm.chars()
            .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c) && !_NAME_BAD.contains(*c))
            .collect()
    }
    let mut cnt: HashMap<char, usize> = HashMap::new();
    for nm in names {
        let cs = hz(nm);
        if cs.is_empty() {
            continue;
        }
        if pos == Some("last") && cs.len() >= 2 {
            *cnt.entry(*cs.last().unwrap()).or_insert(0) += 1;
        } else if pos == Some("first") && cs.len() >= 2 {
            *cnt.entry(cs[0]).or_insert(0) += 1;
        } else if pos.is_none() {
            let mut seen: HashSet<char> = HashSet::new();
            for c in &cs {
                if seen.insert(*c) {
                    *cnt.entry(*c).or_insert(0) += 1;
                }
            }
        }
    }
    if cnt.is_empty() {
        for nm in names {
            let mut seen: HashSet<char> = HashSet::new();
            for c in hz(nm) {
                if seen.insert(c) {
                    *cnt.entry(c).or_insert(0) += 1;
                }
            }
        }
    }
    // 按出现次数重复放：文/志/秀这种到处都有的字被抽中的机会大，
    // 只在一个怪名字里出现过一次的字（破、虏、砥、担）就很少被拼进去
    let mut out: Vec<char> = Vec::new();
    for (c, k) in &cnt {
        for _ in 0..*k {
            out.push(*c);
        }
    }
    out.sort();
    out
}

/// 旧版 `_names_is_title`：像称呼/绰号而不是本名的（盛老太太、祥林嫂、小林、王胖子、三仙姑、阿箐）。
/// 这类原样端出去，不拆字也不另配姓——拆了就不是那个味儿了。
pub fn _names_is_title(name: &str) -> bool {
    let cs: Vec<char> = name.chars().collect();
    if cs.len() >= 2 && _TITLE_HEAD.contains(cs[0]) {
        return true;
    }
    _TITLE_TAIL.iter().any(|t| name.ends_with(t))
}

/// 旧版 `_names_surname`：按权重从五个姓组里抽一组，再抽一个姓。
pub fn _names_surname(pool: &Value, rnd: &mut Rng) -> String {
    fn strs(v: Option<&Value>) -> Vec<String> {
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }
    let groups = pool.get("姓氏").cloned().unwrap_or_else(|| json!({}));
    let gs = ["现代常见", "现代少见但有质感", "复姓", "乡土", "古风世家"];
    let weights = [62u64, 18, 4, 8, 8];
    let g = gs[rnd.choices_weighted(&weights)];
    let mut arr = strs(groups.get(g));
    if arr.is_empty() {
        arr = strs(groups.get("现代常见"));
    }
    if arr.is_empty() {
        arr = vec!["王".to_string()];
    }
    arr[rnd.randrange(arr.len())].clone()
}

/// 旧版 `_names_seed_given`：拼变体时只能用「正经名字的名」里的字：姓氏、小名、外号一律不算。
/// 早先拿整表去凑字，凑出来过「武孙林」（孙是姓）、「顾玉二」（二来自外号）。
pub fn _names_seed_given(der: &[String], mat: &[Value], pool: &Value) -> Vec<String> {
    let mut out: Vec<String> = der
        .iter()
        .filter(|g| !_names_is_title(g))
        .cloned()
        .collect();
    for m in mat {
        let mname = m.get("名").and_then(Value::as_str).unwrap_or("");
        let (_s, g) = _names_split(mname, pool);
        if !g.is_empty() && !_names_is_title(mname) {
            out.push(g);
        }
    }
    if out.is_empty() { der.to_vec() } else { out }
}

/// 旧版 `_names_variant`：发散一个名：留一字换一字 / 双名砍单 / 单名加字或加虚字。
/// 换字时按位置挑候选（首字换首字、末字换末字），拼出来才像个真名字。
/// 结果一律不超过 3 个字。叠字名（禾禾、壮壮）换一个字就废，返回 None 让上层换一个。
pub fn _names_variant(given: &str, names: &[String], rnd: &mut Rng) -> Option<String> {
    let gc: Vec<char> = given.chars().collect();
    if gc.len() == 2 && gc[0] == gc[1] {
        return None;
    }
    let allc: Vec<char> = _names_chars(names, None)
        .into_iter()
        .filter(|c| !gc.contains(c))
        .collect();
    if allc.is_empty() {
        return None;
    }
    let r = rnd.random();
    if gc.len() == 1 {
        let xu: Vec<char> = _NAME_XU.chars().collect();
        if r < 0.14 {
            let c = xu[rnd.randrange(xu.len())];
            return Some(format!("{}{}", given, c));
        }
        let tail: Vec<char> = _names_chars(names, Some("last"))
            .into_iter()
            .filter(|c| *c != gc[0])
            .collect();
        let head: Vec<char> = _names_chars(names, Some("first"))
            .into_iter()
            .filter(|c| *c != gc[0])
            .collect();
        if r < 0.62 && !tail.is_empty() {
            let c = tail[rnd.randrange(tail.len())];
            return Some(format!("{}{}", given, c));
        }
        if !head.is_empty() {
            let c = head[rnd.randrange(head.len())];
            return Some(format!("{}{}", c, given));
        }
        let cand = if !tail.is_empty() { tail } else { allc };
        let c = cand[rnd.randrange(cand.len())];
        return Some(format!("{}{}", given, c));
    }
    if r < 0.08 {
        // 虚字只往末尾加：林若、玉如像名字；若林、既墨不像
        let xu: Vec<char> = _NAME_XU.chars().collect();
        let c = xu[rnd.randrange(xu.len())];
        return Some(format!("{}{}", gc[0], c));
    }
    if r < 0.24 && gc.len() > 2 {
        let v: String = if rnd.random() < 0.5 {
            gc[..2].iter().collect()
        } else {
            gc[1..].iter().collect()
        };
        return Some(v);
    }
    let i = rnd.randrange(gc.len());
    let pos = if i == 0 {
        Some("first")
    } else if i == gc.len() - 1 {
        Some("last")
    } else {
        None
    };
    let mut cand: Vec<char> = _names_chars(names, pos)
        .into_iter()
        .filter(|c| !gc.contains(c))
        .collect();
    if cand.is_empty() {
        cand = allc;
    }
    let c = cand[rnd.randrange(cand.len())];
    let mut out: String = gc[..i].iter().collect();
    out.push(c);
    out.extend(gc[i + 1..].iter());
    Some(out)
}

/// 旧版 `names_banned` 的默认档位：知名IP人物名、真实名人、网文套路名。
pub const NAMES_BANNED_KINDS: [&str; 3] = ["知名IP人物名", "真实名人", "网文套路名"];

/// 旧版 `names_banned`：不许原样出现的名字：知名 IP 人物、真实名人、以及林凡叶辰那一类网文套路名。
/// 「烂大街」那一档故意不算进来——路人叫张伟才真实。
pub fn names_banned(pool: Option<&Value>, kinds: &[&str]) -> HashSet<String> {
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool_ref = pool.or(fallback.as_ref());
    let pol: Value = pool_ref
        .and_then(|p| p.get("名字政策"))
        .cloned()
        .unwrap_or_else(|| json!({}));
    let mut out: HashSet<String> = HashSet::new();
    for k in kinds {
        if let Some(arr) = pol.get(*k).and_then(Value::as_array) {
            for x in arr {
                if let Some(s) = x.as_str() {
                    out.insert(s.to_string());
                }
            }
        }
    }
    out
}

/// 旧版 `names_pick`：按档位取 n 个名字，返回 [{全名,姓,名,档,来源}]。
/// derive=0 只用池里的原名；1 原名和变体混着给；2（默认）只给发散过的变体。
/// 默认发散是因为本地模型嘴上答应「不照抄」、手上还是会写原名，这一步交给程序做才靠得住。
pub fn names_pick(
    kinds: Option<&[String]>,
    n: usize,
    surname: Option<&str>,
    derive: i64,
    seed: Option<u64>,
    pool: Option<&Value>,
) -> Vec<Value> {
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool_ref = pool.or(fallback.as_ref());
    let Some(pool) = pool_ref else {
        return Vec::new();
    };
    if !py_truthy(pool) {
        return Vec::new();
    }
    let mut rnd = Rng::new(seed);
    let banned = names_banned(Some(pool), &NAMES_BANNED_KINDS);
    let kind_list: Vec<String> = match kinds {
        Some(k) if !k.is_empty() => k.to_vec(),
        _ => names_kinds(Some(pool)),
    };
    let mut hits: Vec<NamesBucket> = Vec::new();
    for kind in &kind_list {
        for h in _names_bucket(pool, kind) {
            if !hits.contains(&h) {
                hits.push(h);
            }
        }
    }
    if hits.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut tries = 0usize;
    let mut used_seed: HashSet<String> = HashSet::new();
    while out.len() < n && tries < n * 80 {
        tries += 1;
        let (gg, kk, der, ver, sur, mat) = hits[rnd.randrange(hits.len())].clone();
        let seedg = _names_seed_given(&der, &mat, pool);
        let r = rnd.random();
        let mut orig = String::new();
        let mut given = String::new();
        let mut src = String::new();
        let mut no_sur = false;
        // 三条来路：现成的小名/外号（原样用）、小说素材（知名度高的只当发散种子）、
        // 池内名（按 derive 决定要不要发散）
        if !ver.is_empty() && (r < 0.22 || (der.is_empty() && mat.is_empty())) {
            given = ver[rnd.randrange(ver.len())].clone();
            src = "小名/外号直取".to_string();
            no_sur = true;
        } else if !mat.is_empty() && (r < 0.55 || der.is_empty()) {
            let m = mat[rnd.randrange(mat.len())].clone();
            let mname = m
                .get("名")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if used_seed.contains(&mname) {
                continue;
            }
            used_seed.insert(mname.clone());
            let mfrom = m
                .get("出处")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let where_ = if !mfrom.is_empty() {
                format!("（{}）", mfrom)
            } else {
                String::new()
            };
            let (_ms, mgiven) = _names_split(&mname, pool);
            if mgiven.is_empty() {
                continue;
            }
            let fame = m
                .get("知名")
                .and_then(Value::as_str)
                .unwrap_or("低")
                .to_string();
            if _names_is_title(&mname) || mgiven.chars().count() >= 3 {
                // 称呼绰号（盛老太太、小林），或者少数民族/外国语式的长名（交库托坎、
                // 唐泽雪穗）：拆字只会拆出胡话，原样端出去。
                // 但知名度高的（霓凰郡主）原样搬过去读者立刻出戏，宁可不要这个种子
                if fame == "高" || fame == "中" {
                    continue;
                }
                given = mname.clone();
                src = format!("小说素材「{}」{}·原样用", mname, where_);
                no_sur = true;
            } else if mgiven.chars().count() < 2 {
                // 单字名配个姓就成了「盖二」「唐闹」，池子里不缺人，跳过
                continue;
            } else {
                let cond = fame == "高"
                    || if derive >= 2 {
                        rnd.random() < 0.65
                    } else if derive == 1 {
                        rnd.random() < 0.35
                    } else {
                        false
                    };
                if cond {
                    let mut found: Option<String> = None;
                    for _ in 0..12 {
                        let v = _names_variant(&mgiven, &seedg, &mut rnd);
                        if let Some(v) = v {
                            if v != mgiven
                                && v.chars().count() <= 2
                                && !banned.contains(&v)
                                && !seen.contains(&v)
                            {
                                found = Some(v);
                                break;
                            }
                        }
                    }
                    match found {
                        Some(v) => {
                            given = v;
                            src = format!("由「{}」发散{}", mname, where_);
                            orig = mgiven.clone();
                        }
                        None => continue,
                    }
                    no_sur = false;
                } else {
                    // 中低知名度的素材、或者只有一个字的（娃、苦根里的根）：名留着姓换掉，
                    // 读者不会认出是哪本书，单字名硬拆只会拆出胡话
                    given = mgiven.clone();
                    src = format!("小说素材「{}」{}·换了姓", mname, where_);
                    no_sur = false;
                }
            }
        } else if !der.is_empty() {
            given = der[rnd.randrange(der.len())].clone();
            src = "池内直取".to_string();
            no_sur = false;
            if _names_is_title(&given) || given.chars().count() >= 3 {
                // 池子里混着的外号（老好人、一把刀、太极手）：原样用，不配姓也不拆字
                no_sur = true;
            } else if derive != 0 && (derive >= 2 || rnd.random() < 0.5) {
                let mut found: Option<String> = None;
                for _ in 0..12 {
                    let v = _names_variant(&given, &seedg, &mut rnd);
                    if let Some(v) = v {
                        if v != given
                            && v.chars().count() <= 2
                            && !banned.contains(&v)
                            && !seen.contains(&v)
                        {
                            found = Some(v);
                            break;
                        }
                    }
                }
                match found {
                    Some(v) => {
                        src = format!("由「{}」发散", given);
                        orig = given.clone();
                        given = v;
                    }
                    None => continue,
                }
            }
        } else {
            continue;
        }
        let sn: String;
        let full: String;
        if no_sur {
            sn = String::new();
            full = given.clone();
        } else {
            // sn = surname or (sur[] if sur and rnd.random() < 0.75 else _names_surname(pool, rnd))
            let surname_given = matches!(surname, Some(s) if !s.is_empty());
            let mut sn_v: String = if surname_given {
                surname.unwrap_or("").to_string()
            } else if !sur.is_empty() && rnd.random() < 0.75 {
                sur[rnd.randrange(sur.len())].clone()
            } else {
                _names_surname(pool, &mut rnd)
            };
            // 全名压到三个字以内：复姓配双名会拼出「慕容李瑶」这种四个字的
            let one: Vec<String> = pool
                .get("姓氏")
                .and_then(|x| x.get("现代常见"))
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect::<Vec<String>>()
                })
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| vec!["王".to_string()]);
            if !surname_given
                && (sn_v.chars().count() + given.chars().count() > 3 || given.starts_with(&sn_v))
            {
                // 全名压到三个字以内；姓和名的第一个字撞上会拼出「阙阙亭」
                sn_v = one[rnd.randrange(one.len())].clone();
            }
            sn = sn_v.clone();
            full = format!("{}{}", sn_v, given);
        }
        if seen.contains(&full) || banned.contains(&full) || banned.contains(&given) {
            continue;
        }
        seen.insert(full.clone());
        out.push(json!({"全名": full, "姓": sn, "名": given, "原": orig,
                        "档": format!("{}·{}", gg, kk), "来源": src}));
    }
    out
}

/// 旧版 `names_family`：取一家子：同姓（父子父女兄弟姐妹必须同姓），每人一个档位。
/// kinds 是 [(档位, 人数)] 或直接是档位列表，每人一条。
pub fn names_family(
    kinds: &Value,
    count: usize,
    surname: Option<&str>,
    seed: Option<u64>,
    pool: Option<&Value>,
) -> Vec<Value> {
    let _ = count;
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool_ref = pool.or(fallback.as_ref());
    let Some(pool) = pool_ref else {
        return Vec::new();
    };
    if !py_truthy(pool) {
        return Vec::new();
    }
    let mut rnd = Rng::new(seed);
    let sn: String = match surname {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => _names_surname(pool, &mut rnd),
    };
    let mut flat: Vec<String> = Vec::new();
    if let Some(arr) = kinds.as_array() {
        for k in arr {
            if let Some(ka) = k.as_array() {
                if let Some(name) = ka.first().and_then(Value::as_str) {
                    let cnt = ka.get(1).and_then(Value::as_u64).unwrap_or(0) as usize;
                    for _ in 0..cnt {
                        flat.push(name.to_string());
                    }
                }
            } else if let Some(s) = k.as_str() {
                flat.push(s.to_string());
            }
        }
    }
    let mut out: Vec<Value> = Vec::new();
    for kind in flat {
        let s = rnd.randrange(1usize << 30) as u64;
        let got = names_pick(Some(&[kind]), 1, Some(&sn), 2, Some(s), Some(pool));
        out.extend(got);
    }
    out
}

/// 旧版 `names_foreign`：译名素材：俄/日/欧美小说里的中译人名，写异域、混血、翻译腔人物时用。
/// 这些不做拆字发散——音译名一拆就是胡话，原样用，最多换个姓。
pub fn names_foreign(
    n: usize,
    gender: Option<&str>,
    seed: Option<u64>,
    pool: Option<&Value>,
) -> Vec<Value> {
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool_ref = pool.or(fallback.as_ref());
    let tra: Value = pool_ref
        .and_then(|p| p.get("译名素材"))
        .cloned()
        .unwrap_or_else(|| json!({}));
    let gender = gender.unwrap_or("");
    let keys: Vec<&str> = ["女", "男"]
        .into_iter()
        .filter(|g| tra.get(*g).is_some() && (gender.is_empty() || *g == gender))
        .collect();
    let mut items: Vec<(String, Value)> = Vec::new();
    for g in &keys {
        if let Some(arr) = tra.get(*g).and_then(Value::as_array) {
            for x in arr {
                items.push((g.to_string(), x.clone()));
            }
        }
    }
    let mut rnd = Rng::new(seed);
    rnd.shuffle(&mut items);
    let mut out: Vec<Value> = Vec::new();
    for (g, it) in items {
        let nm = it.get("名").cloned().unwrap_or(json!(""));
        out.push(json!({
            "全名": nm,
            "姓": "",
            "名": it.get("名").cloned().unwrap_or(json!("")),
            "原": "",
            "档": format!("{}·译名", g),
            "知名": it.get("知名").cloned().unwrap_or(json!("低")),
            "来源": format!("译名素材（{}）", it.get("出处").and_then(Value::as_str).unwrap_or(""))
        }));
        if out.len() >= n {
            break;
        }
    }
    out
}

/// 旧版 `names_block`：写进提示词的【人名池】块：每档几个已经发散过的候选全名 + 变法示范 + 硬规矩。
/// 没有名字池文件就返回空串，提示词跟以前一模一样。
pub fn names_block(
    kinds: Option<&[String]>,
    per_kind: usize,
    max_chars: usize,
    seed: Option<u64>,
    pool: Option<&Value>,
) -> String {
    let fallback: Option<Value> = if pool.is_none() {
        names_pool(None)
    } else {
        None
    };
    let pool_ref = pool.or(fallback.as_ref());
    let Some(pool) = pool_ref else {
        return String::new();
    };
    if !py_truthy(pool) {
        return String::new();
    }
    let mut rnd = Rng::new(seed);
    let mut lines: Vec<String> = Vec::new();
    let mut used: usize = 0;
    let mut demos: Vec<String> = Vec::new();
    let kind_list: Vec<String> = match kinds {
        Some(k) if !k.is_empty() => k.to_vec(),
        _ => names_kinds(Some(pool)),
    };
    for kind in kind_list {
        let s_seed = rnd.randrange(1usize << 30) as u64;
        let got = names_pick(Some(&[kind]), per_kind, None, 2, Some(s_seed), Some(pool));
        if got.is_empty() {
            continue;
        }
        let dang = got[0].get("档").and_then(Value::as_str).unwrap_or("");
        let fulls: Vec<String> = got
            .iter()
            .map(|x| {
                x.get("全名")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            })
            .collect();
        let s = format!("· {}：{}", dang, fulls.join("、"));
        if used + s.chars().count() > max_chars {
            break;
        }
        lines.push(s.clone());
        used += s.chars().count() + 1;
        for x in &got {
            let orig = x.get("原").and_then(Value::as_str).unwrap_or("");
            if !orig.is_empty() && demos.len() < 2 {
                demos.push(format!(
                    "{}→{}",
                    orig,
                    x.get("名").and_then(Value::as_str).unwrap_or("")
                ));
            }
        }
    }
    let mut txt = format!(
        "【人名池】新出场的人物只能从下面的候选里挑名字，或者照这些名字的用字风格自己再变一个；\
不许用你顺手的林凡、叶辰、苏晴、萧炎那一套网文套路名。\n{}",
        lines.join("\n")
    );
    if !demos.is_empty() {
        txt += &format!("\n· 变法示范（留一个字、换一个字）：{}", demos.join("，"));
    }
    let common: Vec<String> = pool
        .get("名字政策")
        .and_then(|x| x.get("烂大街"))
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if !common.is_empty() {
        let k = 8usize.min(common.len());
        let sampled = rnd.sample(&common, k);
        txt += &format!(
            "\n· 路人甲乙丙丁直接用这些常见名就行，真实：{}。\
主角本人别用，主角关系圈里最多留一两个（他爸叫张伟这种）。",
            sampled.join("、")
        );
    }
    let rules: Vec<String> = pool
        .get("规则")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .take(4)
                .filter_map(|x| x.as_str().map(|s| s.trim_end_matches('。').to_string()))
                .collect()
        })
        .unwrap_or_default();
    if !rules.is_empty() {
        txt += &format!("\n· 规矩：{}。", rules.join("；"));
    }
    format!("{}\n\n", txt)
}

// ---------------------------------------------------------------- 故事线／全书计划的提示词格式

pub const NOVEL_PLOT_FMT: &str = "【故事线】\n按下面四个小标题写，标题各占一行，不要写别的：\n\
主线：一句话讲清楚这本书到底在追什么。\n\
已发生：每章一行，格式「第N章：谁做了什么 → 导致什么」，只记事实和因果，不评论；\
超过 30 章就把最早的合并成一行「第1～N章：……」。\n\
在跑的线索：每条一行，格式「[未回收] 或 [已回收] 线索内容（第N章埋 / 第N章收）」，\
伏笔、约定、悬念、仇恨、身份秘密都算线索，回收了的也要留着标清楚。\n\
下一章接点：上一章停在哪一刻——什么场景、什么时间、谁在场、最后一个动作或最后一句话是什么、\
下一章开头该顺着哪个动作往下写。这一节最重要，写具体，别写「继续推进剧情」这种空话。";

// 大纲不是一句"共 X 章"，而是三块：全书计划（写到第几章、怎么收尾）、滚动的章节计划
// （接下来 10 章每章干什么）、已写章节（每章一行内容摘要）。没有总章数，模型就会
// 一直往下编、永远不收线——用户导入一本续写时尤其明显。
pub const NOVEL_PLAN_FMT: &str = "【全书计划】\n按下面三行写，行首的标签照抄：\n\
总章数：只写一个阿拉伯数字，例如「总章数：45」。不要写算式、不要抄这句说明。\
按每章 2000～4000 字估，一般 40～120 章\n\
结局：一句话讲清楚最后一章怎么收——最大的那条伏笔怎么揭晓、主角落到什么下场\n\
分卷：按作者明确写出的分卷范围/卷数指令（如分卷行、共N卷/三卷/3卷）拆分；作者没写卷数时，按剧情阶段和全书节奏合理拆卷，蓝图关键阶段只作内容参考，不得机械把每个关键阶段拆成一卷；每卷一行，格式「第一卷（第1-20章）：这一卷要干什么」，\
卷号后面必须写章号区间，区间连起来正好盖到总章数；作者明确写出的分卷章节范围必须原样沿用，蓝图关键阶段的参考章号不等于分卷边界\n\
【章节计划】\n按【全书计划】的分卷范围，从下一章开始排本卷的章节计划，每章一行任务单，行里用｜分开三段，格式照抄：\n\
第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜\
情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：结尾留什么悬念\n\
· 事件排 3～5 场，按先后顺序，每场约 12～20 个字、最多不超过 25 字，只写\"谁做了什么\"；内容多就概括重点，程序不会替你截断，\
不许写心理评述、不许写\"继续推进\"这种空话；\n\
· 情绪**按场编号、一场一条，编号跟事件一一对应**，每条写这一场里各个人物的情绪变化，格式「人物：起始情绪→结束情绪」，多个人物用「；」隔开（例：1.周伯：平静→严肃；小陈：轻松→紧张 2.周伯：严肃→缓和；小陈：紧张→释然 3.…）；\
必须用「→」写出从什么过渡到什么，不能只写一个固定心情，也不要整章只写一条弧线，每条不超过 100 字，\
第一场那个要接得住上一章停下的那一刻；\
不许整章只写一条弧线——程序要拿它一场一场对账，看文里这一场演的到底是不是这个；\n\
· 时间定位由你按剧情判定：每章事件开头要写清相对上一章的时间——跨天/跨周/跨年就写明过了多久（如「三天后」「半年后」「次年」），若紧接上一章同一时段就写明承接（如「同日下午」「接着上一场」），不要大量章挤在同一天却无交代；人物年龄随故事时间增长，同一人物年龄只增不减，不同人物的年龄/身份/阶段不得互换或串写；\n\
· 钩子就是这一章最后一句要留下的悬念，一句话；\n\
· 只排本卷的章节范围，不跨卷、不少排；如果这一卷包含全书最后一章，最后一章那行末尾加上「（结局章）」。\
没有分卷时，先按剧情阶段和总章数把全书拆成卷（每卷章数按剧情阶段定，不要固定每卷 10 章），再按卷排。";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 回收站备份名的形状判据() {
        assert!(is_book_trash_name("测试书甲.20261220-090311", "测试书甲"));
        assert!(is_book_trash_name("测试书甲.1220-090311", "测试书甲"));
        assert!(!is_book_trash_name("测试书甲.md", "测试书甲"));
        assert!(!is_book_trash_name("测试书甲.备份", "测试书甲"));
        assert!(!is_book_trash_name("测试书甲.2026122-09031", "测试书甲"));
        // 书名相近的另一本书不许串进来
        assert!(!is_book_trash_name(
            "测试书甲乙.20261220-090311",
            "测试书甲"
        ));
        assert!(!is_book_trash_name("测试书.20261220-0903", "测试书甲"));
    }

    #[test]
    fn 临时回收站只数这本书的旧备份项() {
        let base = std::env::temp_dir().join(format!("sb-trashcnt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let trash = base.join(TRASH);
        let sub = trash.join("未完成");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(trash.join("测试书甲.20261220-090311")).unwrap();
        std::fs::write(trash.join("测试书甲.1220-090311"), "x").unwrap();
        std::fs::write(trash.join("测试书甲.md"), "x").unwrap();
        std::fs::write(trash.join("测试书乙.20261220-090311"), "x").unwrap();
        std::fs::create_dir_all(sub.join("测试书甲.1221-101122")).unwrap();
        let roots = [trash.clone(), sub.clone()];
        assert_eq!(book_trash_matches(&roots, "测试书甲").len(), 3);
        assert_eq!(book_trash_matches(&roots, "测试书乙").len(), 1);
        assert_eq!(book_trash_matches(&roots, "没有这本书").len(), 0);
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// 造一份回收站里的人物表软删备份目录（照 cast::store::delete_file_in 的落盘形状）。
    fn put_cast_trash(trash: &Path, dir: &str, orig: Option<&str>) -> PathBuf {
        let d = trash.join(dir);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("人物表.json"),
            r#"{"人物":[{"姓名":"人物甲","年龄":20,"性别":"男"}]}"#,
        )
        .unwrap();
        if let Some(loc) = orig {
            let note = format!(
                "这是《占位书名》那张人物表被删掉时的原地文件（此刻）。\n\n\
原位置：{loc}\n原书：占位书名\n表里有 1 个人、0 条关系。\n"
            );
            std::fs::write(d.join("还原说明.txt"), note).unwrap();
        }
        d
    }

    #[test]
    fn 人物表备份按原位置分量前缀归属() {
        let base = std::env::temp_dir().join(format!("sb-casttrash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let novel = base.join("小说");
        let style = base.join("文笔库");
        let trash = novel.join(TRASH);
        std::fs::create_dir_all(&trash).unwrap();
        let mine = put_cast_trash(
            &trash,
            "人物表.20261220-090311",
            Some(
                &novel
                    .join("测试书甲")
                    .join(".人物/人物表.json")
                    .display()
                    .to_string(),
            ),
        );
        // 前缀陷阱：《测试书甲》不许吃掉《测试书甲乙》的备份
        put_cast_trash(
            &trash,
            "人物表.20261220-090312",
            Some(
                &novel
                    .join("测试书乙")
                    .join(".人物/人物表.json")
                    .display()
                    .to_string(),
            ),
        );
        // 文笔库那份的备份永远不该被工坊侧删书带走
        put_cast_trash(
            &trash,
            "人物表.20261220-090313",
            Some(&style.join(".人物/人物表.json").display().to_string()),
        );
        put_cast_trash(&trash, "人物表.20261220-090314", None);
        put_cast_trash(&trash, "人物表.20261220-090315", Some(""));
        std::fs::create_dir_all(trash.join("人物表.20261220-090316")).unwrap();
        std::fs::write(
            trash.join("人物表.20261220-090316/还原说明.txt"),
            "这行没有原位置标签\n",
        )
        .unwrap();
        // 同名的散文件（不是目录）不参与归属
        std::fs::write(trash.join("人物表.20261220-090317"), "x").unwrap();
        let got = cast_trash_matches(&trash, &novel, "测试书甲");
        assert_eq!(got, vec![mine.clone()]);
        // 返回值只有路径，说明正文与表内容不许带出去
        assert!(!format!("{got:?}").contains("人物甲"));
        assert_eq!(cast_trash_matches(&trash, &novel, "测试书乙").len(), 1);
        assert_eq!(cast_trash_matches(&trash, &novel, "没有这本书").len(), 0);
        assert_eq!(cast_trash_matches(&trash, &novel, "").len(), 0);
        assert_eq!(
            cast_trash_matches(&base.join("不存在"), &novel, "测试书甲").len(),
            0
        );
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn 删书目录不会带走回收站里的人物表备份() {
        // 这条是「彻底删书要单独清人物表备份」的盘上依据：备份在小说根回收站，不在书目录里
        let base = std::env::temp_dir().join(format!("sb-castkeep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let novel = base.join("小说");
        let trash = novel.join(TRASH);
        std::fs::create_dir_all(novel.join("测试书甲")).unwrap();
        let bak = put_cast_trash(
            &trash,
            "人物表.20261220-090320",
            Some(
                &novel
                    .join("测试书甲")
                    .join(".人物/人物表.json")
                    .display()
                    .to_string(),
            ),
        );
        std::fs::remove_dir_all(novel.join("测试书甲")).unwrap();
        assert!(bak.is_dir());
        assert_eq!(cast_trash_matches(&trash, &novel, "测试书甲").len(), 1);
        std::fs::remove_dir_all(&bak).unwrap();
        assert_eq!(cast_trash_matches(&trash, &novel, "测试书甲").len(), 0);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn 彻底删账消息零项不多加分隔符() {
        let base = "已彻底删除 /tmp/小说/测试书甲（没进回收站）".to_string();
        let nothing = hard_delete_note(base.clone(), 0, 0, 0, 0, 0, 0);
        assert_eq!(nothing, base);
        let only_owned = hard_delete_note(base.clone(), 3, 2048, 0, 0, 0, 0);
        assert!(only_owned.contains("导入缓存已清 3 条"));
        assert!(!only_owned.contains("无法归属"));
        assert!(!only_owned.contains("人物表备份"));
        let only_unknown = hard_delete_note(base.clone(), 0, 0, 31, 10240, 0, 2);
        assert!(only_unknown.contains("31 条无法归属的旧缓存"));
        assert!(only_unknown.contains("重新提取一次"));
        assert!(only_unknown.contains("不丢书稿"));
        assert!(only_unknown.contains("人物表备份 2 份"));
        assert!(only_unknown.contains("不可还原"));
        assert!(!only_unknown.contains("导入缓存已清"));
        let all = hard_delete_note(base, 1, 10, 2, 20, 3, 4);
        for frag in [
            "旧备份 3 项",
            "人物表备份 4 份",
            "已清 1 条",
            "2 条无法归属",
        ] {
            assert!(all.contains(frag), "缺片段：{frag}");
        }
    }
}
