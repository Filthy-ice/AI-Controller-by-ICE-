//! 日志尾读与追加（第 7 页用）：按字节取尾、回退到 UTF-8 字符边界。

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

/// 读文件末尾 max_bytes 字节；文件不存在或为空如实说。
pub fn tail(path: &Path, max_bytes: usize) -> Result<String, String> {
    let md = std::fs::metadata(path).map_err(|e| format!("读不到 {}：{e}", path.display()))?;
    let len = md.len() as usize;
    if len == 0 {
        return Ok(String::new());
    }
    let start = len.saturating_sub(max_bytes);
    let mut f =
        std::fs::File::open(path).map_err(|e| format!("打开 {} 失败：{e}", path.display()))?;
    if start > 0 {
        f.seek(SeekFrom::Start(start as u64))
            .map_err(|e| format!("定位失败：{e}"))?;
    }
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)
        .map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    if start > 0 {
        // 起点落在多字节字符中间时跳到下一个字符起点
        let mut k = 0usize;
        while k < buf.len() && (buf[k] & 0xC0) == 0x80 {
            k += 1;
        }
        buf.drain(..k);
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// 追加一行到日志；父目录顺手建；超过 1 MiB 先改名成 app-<epoch>.log 再写。
pub fn append_line(path: &Path, line: &str) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(md) = std::fs::metadata(path) {
        if md.len() > 1024 * 1024 {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "app".into());
            let ext = path
                .extension()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "log".into());
            let old = path.with_file_name(format!("{stem}-{ts}.{ext}"));
            let _ = std::fs::rename(path, old);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{line}");
    }
}
