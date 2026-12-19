//! n08::novel_export
use super::*;

// ---------------------------------------------------------------- 8705

/// 旧版 `novel_export`：把一本书的全部章节合成一个 txt，方便发到网盘／手机上读。
pub fn novel_export(name: &str, out_path: &str) -> (bool, String) {
    novel_export_as(name, out_path, "txt", false)
}

/// 收集导出章节：(章标题, 去掉标题行的正文)。
pub(super) fn _export_chapters(name: &str) -> Vec<(String, String)> {
    let head_re = Regex::new(r"^第\s*(\d+)\s*章[·、:：\s]*(.*)$").unwrap();
    let hash_re = Regex::new(r"^\s*#+\s*").unwrap();
    let ch_head_re = Regex::new(NOVEL_CH_HEAD).unwrap();
    let mut out = Vec::new();
    for p in &novel_chapters(name) {
        let base = file_stem_of(p);
        let head = match head_re.captures(&base) {
            Some(c) => {
                let no: i64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
                format!(
                    "第{}章 {}",
                    no,
                    c.get(2).map(|m| m.as_str().trim()).unwrap_or("")
                )
            }
            None => base.clone(),
        };
        let body = hash_re.replace(&_read(p), "").into_owned();
        let mut title = head.clone();
        let mut rest: Vec<&str> = Vec::new();
        let mut taken = false;
        for l in body.lines() {
            if !taken && l.trim().is_empty() {
                continue;
            }
            if !taken && ch_head_re.is_match(l.trim()) {
                title = l.trim().to_string();
                taken = true;
                continue;
            }
            taken = true;
            rest.push(l);
        }
        let content = rest.join("\n").trim_matches('\n').to_string();
        out.push((title, content));
    }
    out
}

pub(super) fn _export_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(super) fn _export_paragraphs(content: &str) -> String {
    content
        .split('\n')
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| format!("<p>{}</p>", _export_esc(l)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn _export_txt(name: &str, chs: &[(String, String)]) -> String {
    let blocks: Vec<String> = chs
        .iter()
        .map(|(t, c)| {
            if c.is_empty() {
                t.clone()
            } else {
                format!("{}\n\n{}", t, c)
            }
        })
        .collect();
    format!("《{}》\n\n{}\n", name, blocks.join("\n\n"))
}

pub(super) fn _export_md(name: &str, chs: &[(String, String)]) -> String {
    let mut s = format!("# 《{}》\n", name);
    for (t, c) in chs {
        s.push_str(&format!("\n## {}\n\n{}\n", t, c.trim_matches('\n')));
    }
    s
}

pub(super) fn _export_html(name: &str, chs: &[(String, String)]) -> String {
    let mut toc = String::new();
    let mut body = String::new();
    for (i, (t, c)) in chs.iter().enumerate() {
        toc.push_str(&format!(
            "<li><a href=\"#ch{}\">{}</a></li>\n",
            i + 1,
            _export_esc(t)
        ));
        body.push_str(&format!(
            "<section id=\"ch{}\"><h2>{}</h2>\n{}\n</section>\n",
            i + 1,
            _export_esc(t),
            _export_paragraphs(c)
        ));
    }
    format!(
        "<!doctype html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<style>body{{max-width:44rem;margin:2rem auto;padding:0 1rem;line-height:1.8;font-family:serif}}nav ol{{padding-left:1.2rem}}section{{margin-top:2.5rem}}section p{{text-indent:2em;margin:.4em 0}}@media(prefers-color-scheme:dark){{body{{background:#111;color:#ddd}}a{{color:#8ab4f8}}}}</style>\n</head>\n<body>\n<h1>{title}</h1>\n<nav><h2>目录</h2><ol>\n{toc}</ol></nav>\n{body}</body>\n</html>\n",
        title = _export_esc(name),
        toc = toc,
        body = body
    )
}

pub(super) fn _export_chapter_html(title: &str, content: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>{t}</title>\n<style>body{{max-width:44rem;margin:2rem auto;padding:0 1rem;line-height:1.8;font-family:serif}}p{{text-indent:2em;margin:.4em 0}}</style>\n</head>\n<body>\n<h1>{t}</h1>\n{body}\n</body>\n</html>\n",
        t = _export_esc(title),
        body = _export_paragraphs(content)
    )
}

pub(super) fn _export_xhtml_doc(title: &str, inner: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"zh-CN\" xml:lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\" />\n<title>{t}</title>\n</head>\n<body>\n{inner}\n</body>\n</html>\n",
        t = _export_esc(title),
        inner = inner
    )
}

pub(super) fn _crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB88320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        table[i as usize] = c;
    }
    let mut crc = 0xFFFFFFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

/// 最小 ZIP 打包（store 不压缩）：给 EPUB 用。
pub(super) fn _zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let dos_time: u16 = 0;
    let dos_date: u16 = ((2020 - 1980) << 9) | (1 << 5) | 1;
    for (name, data) in files {
        let off = out.len() as u32;
        let crc = _crc32(data);
        let n = name.as_bytes();
        let len = data.len() as u32;
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&dos_time.to_le_bytes());
        out.extend_from_slice(&dos_date.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(n);
        out.extend_from_slice(data);
        central.extend_from_slice(&0x02014b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&dos_time.to_le_bytes());
        central.extend_from_slice(&dos_date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&(n.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(n);
    }
    let c_off = out.len() as u32;
    let c_len = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&c_len.to_le_bytes());
    out.extend_from_slice(&c_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

pub(super) fn _export_epub(name: &str, chs: &[(String, String)]) -> Vec<u8> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files.push(("mimetype".to_string(), b"application/epub+zip".to_vec()));
    files.push((
        "META-INF/container.xml".to_string(),
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n  <rootfiles>\n    <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n  </rootfiles>\n</container>\n".to_vec(),
    ));
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut nav_items = String::new();
    for (i, (t, c)) in chs.iter().enumerate() {
        let id = format!("ch{}", i + 1);
        let inner = format!("<h2>{}</h2>\n{}", _export_esc(t), _export_paragraphs(c));
        files.push((
            format!("OEBPS/{}.xhtml", id),
            _export_xhtml_doc(t, &inner).into_bytes(),
        ));
        manifest.push_str(&format!(
            "    <item id=\"{id}\" href=\"{id}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("    <itemref idref=\"{id}\"/>\n"));
        nav_items.push_str(&format!(
            "      <li><a href=\"{id}.xhtml\">{}</a></li>\n",
            _export_esc(t)
        ));
    }
    manifest.push_str("    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n");
    let nav_inner = format!(
        "<nav epub:type=\"toc\" id=\"toc\">\n  <h1>目录</h1>\n  <ol>\n{}  </ol>\n</nav>",
        nav_items
    );
    let nav = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"zh-CN\" xml:lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\" />\n<title>目录</title>\n</head>\n<body>\n{}\n</body>\n</html>\n",
        nav_inner
    );
    files.push(("OEBPS/nav.xhtml".to_string(), nav.into_bytes()));
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"bookid\" xml:lang=\"zh-CN\">\n  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n    <dc:identifier id=\"bookid\">urn:uuid:saobing-{id}</dc:identifier>\n    <dc:title>{title}</dc:title>\n    <dc:language>zh-CN</dc:language>\n  </metadata>\n  <manifest>\n{manifest}  </manifest>\n  <spine>\n{spine}  </spine>\n</package>\n",
        id = _crc32(name.as_bytes()),
        title = _export_esc(name),
        manifest = manifest,
        spine = spine
    );
    files.push(("OEBPS/content.opf".to_string(), opf.into_bytes()));
    _zip_store(&files)
}

/// 带格式的导出：fmt = txt | md | html | epub；split = 按章拆分（txt/md/html）。
pub fn novel_export_as(name: &str, out_path: &str, format: &str, split: bool) -> (bool, String) {
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (false, format!("《{}》还没有章节，没什么可导出的", name));
    }
    let mut fmt = format.trim().to_lowercase();
    if fmt == "markdown" {
        fmt = "md".to_string();
    }
    if !matches!(fmt.as_str(), "txt" | "md" | "html" | "epub") {
        fmt = "txt".to_string();
    }
    let ext = fmt.clone();
    let mut out_path = expanduser(out_path);
    if out_path.is_empty() {
        return (false, "没给导出路径".to_string());
    }
    let items = _export_chapters(name);
    let chars: usize = items.iter().map(|(t, c)| ch_len(t) + ch_len(c)).sum();
    if split && fmt != "epub" {
        let dir_s = if Path::new(&out_path).is_file()
            || matches!(
                Path::new(&out_path).extension().and_then(|x| x.to_str()),
                Some("txt") | Some("md") | Some("html")
            ) {
            Path::new(&out_path)
                .with_extension("")
                .to_string_lossy()
                .into_owned()
        } else {
            out_path.clone()
        };
        let dir = Path::new(&dir_s);
        if let Err(e) = std::fs::create_dir_all(dir) {
            return (false, format!("建目录失败 {}：{}", dir.display(), e));
        }
        let bad = Regex::new(r#"[\\/:*?"<>|]"#).unwrap();
        let mut n = 0usize;
        for (i, (t, c)) in items.iter().enumerate() {
            let safe: String = bad.replace_all(t, "").chars().take(60).collect();
            let fp = dir.join(format!("{:03}-{}.{}", i + 1, safe.trim(), ext));
            let content = match fmt.as_str() {
                "md" => format!("# {}\n\n{}\n", t, c),
                "html" => _export_chapter_html(t, c),
                _ => format!("{}\n\n{}\n", t, c),
            };
            if let Err(e) = _write(&fp, &content) {
                return (false, format!("写不到 {}：{}", fp.display(), e));
            }
            n += 1;
        }
        act_log(
            "小说工坊",
            &format!(
                "导出《{}》：{} 章 {} 字 → {}（按章拆分 {} 个 .{} 文件）",
                name,
                items.len(),
                chars,
                dir.display(),
                n,
                ext
            ),
        );
        return (
            true,
            format!(
                "《{}》{} 章、正文约 {} 字已按章拆分导出 {} 个 .{} 文件到\n{}",
                name,
                items.len(),
                chars,
                n,
                ext,
                dir.display()
            ),
        );
    }
    if Path::new(&out_path).is_dir() {
        out_path = Path::new(&out_path)
            .join(format!("{}.{}", name, ext))
            .to_string_lossy()
            .into_owned();
    } else if Path::new(&out_path).extension().and_then(|x| x.to_str()) != Some(ext.as_str()) {
        out_path = Path::new(&out_path)
            .with_extension(&ext)
            .to_string_lossy()
            .into_owned();
    }
    if fmt == "epub" {
        let bytes = _export_epub(name, &items);
        if let Err(e) = std::fs::write(&out_path, &bytes) {
            return (false, format!("写不到 {}：{}", out_path, e));
        }
        act_log(
            "小说工坊",
            &format!(
                "导出《{}》：{} 章 {} 字 → {}（EPUB）",
                name,
                items.len(),
                chars,
                out_path
            ),
        );
        return (
            true,
            format!(
                "《{}》{} 章、正文约 {} 字（EPUB）已导出到\n{}",
                name,
                items.len(),
                chars,
                out_path
            ),
        );
    }
    let text = match fmt.as_str() {
        "md" => _export_md(name, &items),
        "html" => _export_html(name, &items),
        _ => _export_txt(name, &items),
    };
    if let Err(e) = _write(Path::new(&out_path), &text) {
        return (false, format!("写不到 {}：{}", out_path, e));
    }
    act_log(
        "小说工坊",
        &format!(
            "导出《{}》：{} 章 {} 字 → {}（{}）",
            name,
            items.len(),
            chars,
            out_path,
            fmt
        ),
    );
    (
        true,
        format!(
            "《{}》{} 章、正文约 {} 字（{}，连书名行合计 {} 字）已导出到\n{}",
            name,
            items.len(),
            chars,
            fmt,
            ch_len(&text),
            out_path
        ),
    )
}
