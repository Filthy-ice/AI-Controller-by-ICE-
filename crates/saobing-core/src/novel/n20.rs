//! 小说完结归档：把当前版本以外的历史产物最大压缩进 归档/，并可回档解压还原。
use super::*;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};

pub const ARCHIVE_DIR: &str = "归档";
const MARKER_FILE: &str = ".归档.json";
const MANIFEST_FILE: &str = "archive-manifest.json";
const ARCHIVE_EXT: &str = ".tar.gz";
const HISTORY_DIRS: [&str; 3] = ["保存点", "回收站", ".写前"];

fn safe_book_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
    {
        return Err(format!("书名不合法：{name}"));
    }
    Ok(())
}

fn archive_root(root: &Path) -> PathBuf {
    root.join(ARCHIVE_DIR)
}

fn marker_path(root: &Path, name: &str) -> PathBuf {
    root.join(name).join(MARKER_FILE)
}

pub fn is_archived_at(root: &Path, name: &str) -> bool {
    if safe_book_name(name).is_err() {
        return false;
    }
    marker_path(root, name).is_file()
}

pub fn is_archived(name: &str) -> bool {
    is_archived_at(&novel_root(), name)
}

fn os_err(e: &std::io::Error) -> String {
    format!("{e}")
}

fn dir_size(p: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(rd) = std::fs::read_dir(p) else {
        return 0;
    };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            total += dir_size(&e.path());
        } else if let Ok(m) = e.metadata() {
            total += m.len();
        }
    }
    total
}

fn count_files(p: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(p) else {
        return 0;
    };
    let mut n = 0usize;
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            n += count_files(&e.path());
        } else if ft.is_file() {
            n += 1;
        }
    }
    n
}

fn rel_norm(p: &Path, base: &Path) -> Result<String, String> {
    let r = p
        .strip_prefix(base)
        .map_err(|_| format!("路径不在作品目录内：{}", p.display()))?;
    let mut parts = Vec::new();
    for c in r.components() {
        match c {
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return Err(format!("归档路径不合法：{}", r.display())),
        }
    }
    Ok(parts.join("/"))
}

fn collect_tree(
    base: &Path,
    abs: &Path,
    out: &mut Vec<(String, PathBuf, bool)>,
) -> Result<(), String> {
    let md = std::fs::symlink_metadata(abs)
        .map_err(|e| format!("读不了 {}：{}", abs.display(), os_err(&e)))?;
    if md.is_dir() {
        out.push((rel_norm(abs, base)?, abs.to_path_buf(), true));
        let mut kids: Vec<PathBuf> = std::fs::read_dir(abs)
            .map_err(|e| format!("读不了目录 {}：{}", abs.display(), os_err(&e)))?
            .flatten()
            .map(|e| e.path())
            .collect();
        kids.sort();
        for k in kids {
            collect_tree(base, &k, out)?;
        }
    } else if md.is_file() {
        out.push((rel_norm(abs, base)?, abs.to_path_buf(), false));
    }
    Ok(())
}

fn collect_bak(
    base: &Path,
    dir: &Path,
    out: &mut Vec<(String, PathBuf, bool)>,
    skip_history: bool,
) -> Result<(), String> {
    let mut kids: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("读不了目录 {}：{}", dir.display(), os_err(&e)))?
        .flatten()
        .map(|e| e.path())
        .collect();
    kids.sort();
    for p in kids {
        let Some(fname) = p.file_name().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        let md = std::fs::symlink_metadata(&p)
            .map_err(|e| format!("读不了 {}：{}", p.display(), os_err(&e)))?;
        if md.is_dir() {
            if skip_history && HISTORY_DIRS.contains(&fname.as_str()) {
                continue;
            }
            collect_bak(base, &p, out, skip_history)?;
        } else if md.is_file() && fname.ends_with(".bak") {
            out.push((rel_norm(&p, base)?, p, false));
        }
    }
    Ok(())
}

fn write_octal(dst: &mut [u8], v: u64) {
    for b in dst.iter_mut() {
        *b = b'0';
    }
    if dst.is_empty() {
        return;
    }
    let mut x = v;
    let mut i = dst.len() - 1;
    dst[i] = 0;
    if i == 0 {
        return;
    }
    i -= 1;
    loop {
        dst[i] = b'0' + (x % 8) as u8;
        x /= 8;
        if i == 0 || x == 0 {
            break;
        }
        i -= 1;
    }
}

fn tar_header(name: &str, size: u64, mtime: u64, typeflag: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    let nb = name.as_bytes();
    let n = nb.len().min(100);
    h[..n].copy_from_slice(&nb[..n]);
    write_octal(&mut h[100..108], 0o644);
    write_octal(&mut h[108..116], 0);
    write_octal(&mut h[116..124], 0);
    write_octal(&mut h[124..136], size);
    write_octal(&mut h[136..148], mtime);
    for b in &mut h[148..156] {
        *b = b' ';
    }
    h[156] = typeflag;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    let ck: u32 = h.iter().map(|b| *b as u32).sum();
    let ck_s = format!("{:06o}\0 ", ck);
    h[148..156].copy_from_slice(ck_s.as_bytes());
    h
}

fn write_padded<W: Write>(w: &mut W, data: &[u8]) -> Result<(), String> {
    w.write_all(data).map_err(|e| format!("写归档失败：{e}"))?;
    let rem = data.len() % 512;
    if rem != 0 {
        w.write_all(&vec![0u8; 512 - rem])
            .map_err(|e| format!("写归档失败：{e}"))?;
    }
    Ok(())
}

fn write_entry<W: Write>(
    w: &mut W,
    rel: &str,
    is_dir: bool,
    data: Option<&[u8]>,
    mtime: u64,
) -> Result<(), String> {
    let name = if is_dir {
        format!("{rel}/")
    } else {
        rel.to_string()
    };
    if name.as_bytes().len() > 100 {
        let long = format!("{name}\0");
        let h = tar_header("././@LongLink", long.len() as u64, mtime, b'L');
        w.write_all(&h).map_err(|e| format!("写归档失败：{e}"))?;
        write_padded(w, long.as_bytes())?;
    }
    let (size, typ) = if is_dir {
        (0u64, b'5')
    } else {
        (data.map(|d| d.len()).unwrap_or(0) as u64, b'0')
    };
    let h = tar_header(&name, size, mtime, typ);
    w.write_all(&h).map_err(|e| format!("写归档失败：{e}"))?;
    if !is_dir {
        write_padded(w, data.unwrap_or(&[]))?;
    }
    Ok(())
}

fn parse_octal(bytes: &[u8]) -> u64 {
    let s: String = bytes
        .iter()
        .take_while(|b| **b != 0)
        .map(|b| *b as char)
        .collect();
    let s = s.trim();
    u64::from_str_radix(s, 8).unwrap_or(0)
}

fn skip_bytes<R: Read>(r: &mut R, size: u64) -> Result<(), String> {
    let pad = (512 - (size % 512)) % 512;
    let total = size + pad;
    let mut left = total;
    let mut buf = [0u8; 8192];
    while left > 0 {
        let take = usize::min(left as usize, buf.len());
        let n = r
            .read(&mut buf[..take])
            .map_err(|e| format!("读归档失败：{e}"))?;
        if n == 0 {
            return Err("归档内容不完整".into());
        }
        left -= n as u64;
    }
    Ok(())
}

fn read_exact_or_err<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<(), String> {
    let mut off = 0usize;
    while off < buf.len() {
        let n = r
            .read(&mut buf[off..])
            .map_err(|e| format!("读归档失败：{e}"))?;
        if n == 0 {
            return Err("归档内容不完整".into());
        }
        off += n;
    }
    Ok(())
}

fn next_entry<R: Read>(
    r: &mut R,
    pending_name: &mut Option<String>,
) -> Result<Option<(String, u64, u8)>, String> {
    loop {
        let Some((name, size, typ)) = read_tar_entry_raw(r)? else {
            return Ok(None);
        };
        if typ == b'L' {
            let mut data = vec![0u8; size as usize];
            read_exact_or_err(r, &mut data)?;
            let pad = (512 - (data.len() % 512)) % 512;
            if pad > 0 {
                let mut junk = vec![0u8; pad];
                read_exact_or_err(r, &mut junk)?;
            }
            *pending_name = Some(
                String::from_utf8_lossy(&data)
                    .trim_end_matches('\0')
                    .to_string(),
            );
            continue;
        }
        let name = pending_name.take().unwrap_or(name);
        return Ok(Some((name, size, typ)));
    }
}

fn read_tar_entry_raw<R: Read>(r: &mut R) -> Result<Option<(String, u64, u8)>, String> {
    let mut h = [0u8; 512];
    let mut got = 0usize;
    while got < 512 {
        let n = r
            .read(&mut h[got..])
            .map_err(|e| format!("读归档失败：{e}"))?;
        if n == 0 {
            if got == 0 {
                return Ok(None);
            }
            return Err("归档文件头不完整".into());
        }
        got += n;
    }
    if h.iter().all(|b| *b == 0) {
        return Ok(None);
    }
    let name_end = h[..100].iter().position(|b| *b == 0).unwrap_or(100);
    let name = String::from_utf8_lossy(&h[..name_end]).into_owned();
    let size = parse_octal(&h[124..136]);
    Ok(Some((name, size, h[156])))
}

fn read_manifest_from_archive(path: &Path) -> Result<Value, String> {
    let f = File::open(path).map_err(|e| format!("打不开归档 {}：{}", path.display(), e))?;
    let mut dec = GzDecoder::new(BufReader::new(f));
    let mut pending = None;
    loop {
        let Some((name, size, typ)) = next_entry(&mut dec, &mut pending)? else {
            return Err("归档里没有清单".into());
        };
        if typ == b'0' && name == MANIFEST_FILE {
            if size > 2 * 1024 * 1024 {
                return Err("归档清单过大".into());
            }
            let mut data = vec![0u8; size as usize];
            read_exact_or_err(&mut dec, &mut data)?;
            let v: Value =
                serde_json::from_slice(&data).map_err(|e| format!("归档清单损坏：{e}"))?;
            return Ok(v);
        }
        skip_bytes(&mut dec, size)?;
    }
}

fn safe_rel_path(rel: &str, book: &str) -> Result<PathBuf, String> {
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(format!("归档路径不允许绝对路径：{rel}"));
    }
    let mut parts = Vec::new();
    for c in p.components() {
        match c {
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return Err(format!("归档路径不合法：{rel}")),
        }
    }
    let Some(first) = parts.first() else {
        return Err("归档里有空路径".into());
    };
    if first != book && first != TRASH {
        return Err(format!("归档路径不在本书范围内：{rel}"));
    }
    Ok(parts.iter().fold(PathBuf::new(), |acc, x| acc.join(x)))
}

fn source_summary(items: &[(String, PathBuf, bool)], book: &str) -> Vec<Value> {
    let mut counts: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    for (rel, abs, is_dir) in items {
        if *is_dir {
            continue;
        }
        let label = if let Some(rest) = rel.strip_prefix(&format!("{book}/")) {
            let first = rest.split('/').next().unwrap_or("");
            if HISTORY_DIRS.contains(&first) {
                first.to_string()
            } else if rest.ends_with(".bak") {
                ".bak".to_string()
            } else {
                "其他".to_string()
            }
        } else if rel.starts_with(&format!("{TRASH}/")) {
            format!("{TRASH}")
        } else {
            "其他".to_string()
        };
        let e = counts.entry(label).or_insert((0, 0));
        e.0 += 1;
        e.1 += std::fs::metadata(abs).map(|m| m.len()).unwrap_or(0);
    }
    counts
        .into_iter()
        .map(|(k, (n, b))| json!({"name": k, "files": n, "bytes": b}))
        .collect()
}

fn archive_book_at(root: &Path, name: &str) -> (bool, String) {
    if let Err(e) = safe_book_name(name) {
        return (false, e);
    }
    let d = root.join(name);
    if !d.is_dir() {
        return (false, format!("没有《{name}》这本书"));
    }
    if is_archived_at(root, name) {
        return (
            false,
            format!("《{name}》已经归档了；先在归档列表回档再操作"),
        );
    }
    let mut items: Vec<(String, PathBuf, bool)> = Vec::new();
    for dir in HISTORY_DIRS {
        let p = d.join(dir);
        if p.is_dir() {
            if let Err(e) = collect_tree(root, &p, &mut items) {
                return (false, e);
            }
        }
    }
    if let Err(e) = collect_bak(root, &d, &mut items, true) {
        return (false, e);
    }
    let root_trash = root.join(TRASH);
    if root_trash.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&root_trash) {
            let prefix = format!("{name}.");
            let mut kids: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .map(|s| s.to_string_lossy().starts_with(&prefix))
                        .unwrap_or(false)
                })
                .collect();
            kids.sort();
            for p in kids {
                if let Err(e) = collect_tree(root, &p, &mut items) {
                    return (false, e);
                }
            }
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    let files: usize = items.iter().filter(|x| !x.2).count();
    let original_bytes: u64 = items
        .iter()
        .filter(|x| !x.2)
        .map(|x| std::fs::metadata(&x.1).map(|m| m.len()).unwrap_or(0))
        .sum();
    let sources = source_summary(&items, name);
    let created = stamp();
    let ar = archive_root(root);
    if let Err(e) = std::fs::create_dir_all(&ar) {
        return (false, format!("建归档目录失败：{e}"));
    }
    let mut final_path = ar.join(format!("{name}.{created}{ARCHIVE_EXT}"));
    let mut k = 2usize;
    while final_path.exists() {
        final_path = ar.join(format!("{name}.{created}-{k}{ARCHIVE_EXT}"));
        k += 1;
    }
    let id = final_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = ar.join(format!(".{id}.tmp"));
    let manifest = json!({
        "book": name,
        "created": created,
        "id": id,
        "files": files,
        "original_bytes": original_bytes,
        "sources": sources,
    });
    let build = (|| -> Result<(), String> {
        let f = File::create(&tmp).map_err(|e| format!("建归档包失败：{e}"))?;
        let mut enc = GzEncoder::new(f, Compression::best());
        let man = serde_json::to_vec(&manifest).map_err(|e| format!("生成归档清单失败：{e}"))?;
        write_entry(&mut enc, MANIFEST_FILE, false, Some(&man), now_ts())?;
        for (rel, abs, is_dir) in &items {
            if *is_dir {
                write_entry(&mut enc, rel, true, None, now_ts())?;
            } else {
                let md =
                    std::fs::metadata(abs).map_err(|e| format!("读不了 {}：{e}", abs.display()))?;
                let data =
                    std::fs::read(abs).map_err(|e| format!("读不了 {}：{e}", abs.display()))?;
                let mt = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|t| t.as_secs())
                    .unwrap_or(0);
                write_entry(&mut enc, rel, false, Some(&data), mt)?;
            }
        }
        let end = [0u8; 1024];
        enc.write_all(&end)
            .map_err(|e| format!("写归档结尾失败：{e}"))?;
        let f = enc.finish().map_err(|e| format!("收尾归档失败：{e}"))?;
        f.sync_all().ok();
        Ok(())
    })();
    if let Err(e) = build {
        let _ = std::fs::remove_file(&tmp);
        return (false, e);
    }
    if let Err(e) = std::fs::rename(&tmp, &final_path) {
        let _ = std::fs::remove_file(&tmp);
        return (false, format!("归档包落盘失败：{e}"));
    }
    let compressed = std::fs::metadata(&final_path).map(|m| m.len()).unwrap_or(0);
    let mut removals: Vec<&(String, PathBuf, bool)> = items.iter().collect();
    removals.sort_by(|a, b| {
        let da = a.0.matches('/').count();
        let db = b.0.matches('/').count();
        db.cmp(&da).then_with(|| b.0.cmp(&a.0))
    });
    for (rel, abs, is_dir) in removals {
        let res = if *is_dir {
            std::fs::remove_dir_all(abs)
        } else {
            std::fs::remove_file(abs)
        };
        if let Err(e) = res {
            if e.kind() == std::io::ErrorKind::NotFound {
                continue;
            }
            return (
                false,
                format!("归档包已生成，但清理旧文件失败（{rel}）：{e}"),
            );
        }
    }
    let marker = marker_path(root, name);
    let mv = json!({
        "archived": true,
        "book": name,
        "archive_id": id,
        "files": files,
        "original_bytes": original_bytes,
        "compressed_bytes": compressed,
        "sources": sources,
        "at": stamp(),
    });
    if let Err(e) = store::write_json(&marker, &mv) {
        return (false, format!("归档包已生成，但写入归档标记失败：{e}"));
    }
    act_log(
        "小说工坊",
        &format!(
            "《{name}》归档收官 → {id}（清理 {} 个历史文件，{} → {} 字节）",
            files, original_bytes, compressed
        ),
    );
    (
        true,
        format!(
            "《{name}》已归档收官：历史文件 {} 个，{} KB → {} KB（最大压缩），归档包 {}",
            files,
            original_bytes / 1024,
            compressed / 1024,
            final_path.display()
        ),
    )
}

pub fn novel_archive_book(name: &str) -> (bool, String) {
    archive_book_at(&novel_root(), name)
}

pub fn novel_archive_list_at(root: &Path) -> Vec<Value> {
    let ar = archive_root(root);
    let Ok(rd) = std::fs::read_dir(&ar) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let id = e.file_name().to_string_lossy().into_owned();
        if !id.ends_with(ARCHIVE_EXT) || id.starts_with('.') {
            continue;
        }
        let man = read_manifest_from_archive(&p).unwrap_or_else(|_| json!({}));
        let book = man["book"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                id.trim_end_matches(ARCHIVE_EXT)
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .to_string()
            });
        let bytes = e.metadata().map(|m| m.len()).unwrap_or(0);
        let mt = e
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|t| t.as_secs())
            .unwrap_or(0);
        rows.push(json!({
            "id": id,
            "name": book,
            "created": man["created"].as_str().unwrap_or(""),
            "files": man["files"].as_u64().unwrap_or(0),
            "original_bytes": man["original_bytes"].as_u64().unwrap_or(0),
            "compressed_bytes": bytes,
            "sources": man["sources"].clone(),
            "archived": is_archived_at(root, &book),
            "mtime": mt,
            "dir": p.to_string_lossy().to_string(),
        }));
    }
    rows.sort_by(|a, b| {
        let ka = a["id"].as_str().unwrap_or("");
        let kb = b["id"].as_str().unwrap_or("");
        kb.cmp(ka)
    });
    rows
}

pub fn novel_archive_list() -> Vec<Value> {
    novel_archive_list_at(&novel_root())
}

fn restore_archive_at(root: &Path, id: &str) -> (bool, String) {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id == "." || id == ".." {
        return (false, format!("归档编号不合法：{id}"));
    }
    let p = archive_root(root).join(id);
    if !p.is_file() {
        return (false, format!("没有这个归档：{id}"));
    }
    let man = match read_manifest_from_archive(&p) {
        Ok(v) => v,
        Err(e) => return (false, e),
    };
    let book = man["book"].as_str().unwrap_or("").to_string();
    if book.is_empty() || safe_book_name(&book).is_err() {
        return (false, "归档清单里没有合法书名".into());
    }
    let f = match File::open(&p) {
        Ok(f) => f,
        Err(e) => return (false, format!("打不开归档：{e}")),
    };
    let mut dec = GzDecoder::new(BufReader::new(f));
    let mut pending = None;
    let mut files = 0usize;
    let mut dirs = 0usize;
    loop {
        let (name, size, typ) = match next_entry(&mut dec, &mut pending) {
            Ok(Some(x)) => x,
            Ok(None) => break,
            Err(e) => return (false, e),
        };
        if typ != b'0' && typ != b'5' {
            if let Err(e) = skip_bytes(&mut dec, size) {
                return (false, e);
            }
            continue;
        }
        if typ == b'0' && name == MANIFEST_FILE {
            if let Err(e) = skip_bytes(&mut dec, size) {
                return (false, e);
            }
            continue;
        }
        let clean_name = name.trim_end_matches('/');
        let rel = match safe_rel_path(clean_name, &book) {
            Ok(x) => x,
            Err(e) => return (false, e),
        };
        let dst = root.join(&rel);
        if typ == b'5' {
            if let Err(e) = std::fs::create_dir_all(&dst) {
                return (false, format!("建目录 {} 失败：{e}", dst.display()));
            }
            dirs += 1;
            continue;
        }
        if size > usize::MAX as u64 {
            return (false, "归档条目过大".into());
        }
        let mut data = vec![0u8; size as usize];
        if let Err(e) = read_exact_or_err(&mut dec, &mut data) {
            return (false, e);
        }
        let pad = (512 - (data.len() % 512)) % 512;
        if pad > 0 {
            let mut junk = vec![0u8; pad];
            if let Err(e) = read_exact_or_err(&mut dec, &mut junk) {
                return (false, e);
            }
        }
        if let Some(parent) = dst.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return (false, format!("建目录 {} 失败：{e}", parent.display()));
            }
        }
        if let Err(e) = std::fs::write(&dst, &data) {
            return (false, format!("解压写入 {} 失败：{e}", dst.display()));
        }
        files += 1;
    }
    let _ = std::fs::remove_file(marker_path(root, &book));
    let _ = std::fs::remove_file(&p);
    act_log(
        "小说工坊",
        &format!(
            "《{book}》回档解压 {id}（{} 个文件、{} 个目录）",
            files, dirs
        ),
    );
    (
        true,
        format!(
            "《{book}》已回档解压：{} 个文件、{} 个目录放回原位，归档锁定已解除",
            files, dirs
        ),
    )
}

pub fn novel_archive_restore(id: &str) -> (bool, String) {
    restore_archive_at(&novel_root(), id)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(tag: &str) -> Self {
            let d = std::env::temp_dir().join(format!("sb-archive-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Tmp(d)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn 归档只收历史产物并可回档解压() {
        let t = Tmp::new("roundtrip");
        let root = &t.0;
        let book = root.join("书甲");
        std::fs::create_dir_all(book.join("章节")).unwrap();
        std::fs::create_dir_all(book.join("保存点").join("t1").join("章节")).unwrap();
        std::fs::create_dir_all(book.join("回收站").join("修改前")).unwrap();
        std::fs::create_dir_all(book.join(".写前").join("第001章")).unwrap();
        std::fs::create_dir_all(
            root.join("回收站")
                .join("书甲.20260101-000000")
                .join("章节"),
        )
        .unwrap();
        std::fs::write(book.join("章节").join("第001章.md"), "当前版本正文").unwrap();
        std::fs::write(book.join("大纲.md"), "当前大纲").unwrap();
        std::fs::write(book.join("大纲.md.bak"), "旧大纲bak").unwrap();
        std::fs::write(
            book.join("保存点")
                .join("t1")
                .join("章节")
                .join("第001章.md"),
            "旧章",
        )
        .unwrap();
        std::fs::write(book.join("回收站").join("修改前").join("旧.md"), "回收旧").unwrap();
        std::fs::write(book.join(".写前").join("第001章").join("大纲.md"), "写前旧").unwrap();
        std::fs::write(
            root.join("回收站")
                .join("书甲.20260101-000000")
                .join("章节")
                .join("第001章.md"),
            "根回收旧书",
        )
        .unwrap();

        let (ok, msg) = archive_book_at(root, "书甲");
        assert!(ok, "{msg}");
        assert!(is_archived_at(root, "书甲"));
        assert!(!book.join("保存点").exists());
        assert!(!book.join("回收站").exists());
        assert!(!book.join(".写前").exists());
        assert!(!book.join("大纲.md.bak").exists());
        assert!(!root.join("回收站").join("书甲.20260101-000000").exists());
        assert!(book.join("大纲.md").is_file());
        assert!(book.join("章节").join("第001章.md").is_file());

        let rows = novel_archive_list_at(root);
        assert_eq!(rows.len(), 1);
        let id = rows[0]["id"].as_str().unwrap().to_string();
        assert_eq!(rows[0]["name"], "书甲");
        assert_eq!(rows[0]["files"], 5);
        assert!(rows[0]["compressed_bytes"].as_u64().unwrap() > 0);

        let (ok2, msg2) = restore_archive_at(root, &id);
        assert!(ok2, "{msg2}");
        assert!(!is_archived_at(root, "书甲"));
        assert!(!archive_root(root).join(&id).exists());
        assert_eq!(
            std::fs::read_to_string(
                book.join("保存点")
                    .join("t1")
                    .join("章节")
                    .join("第001章.md")
            )
            .unwrap(),
            "旧章"
        );
        assert_eq!(
            std::fs::read_to_string(book.join("大纲.md.bak")).unwrap(),
            "旧大纲bak"
        );
        assert_eq!(
            std::fs::read_to_string(
                root.join("回收站")
                    .join("书甲.20260101-000000")
                    .join("章节")
                    .join("第001章.md")
            )
            .unwrap(),
            "根回收旧书"
        );
    }

    #[test]
    fn 归档空历史也能锁定并回档() {
        let t = Tmp::new("empty");
        let root = &t.0;
        std::fs::create_dir_all(root.join("书乙").join("章节")).unwrap();
        std::fs::write(root.join("书乙").join("章节").join("第001章.md"), "正文").unwrap();
        let (ok, msg) = archive_book_at(root, "书乙");
        assert!(ok, "{msg}");
        assert!(is_archived_at(root, "书乙"));
        let (ok2, _) = archive_book_at(root, "书乙");
        assert!(!ok2);
        let rows = novel_archive_list_at(root);
        let id = rows[0]["id"].as_str().unwrap();
        let (ok3, msg3) = restore_archive_at(root, id);
        assert!(ok3, "{msg3}");
        assert!(!is_archived_at(root, "书乙"));
    }
}
