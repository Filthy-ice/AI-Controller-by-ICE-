//! 日志尾读与追加（第 7 页用）：按字节取尾、回退到 UTF-8 字符边界。

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 本地时间 `YYYY-MM-DD HH:MM:SS`，日志行统一用它做时间戳。
pub fn now_human() -> String {
    #[cfg(unix)]
    unsafe {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as libc::time_t)
            .unwrap_or(0);
        let mut tm: libc::tm = std::mem::zeroed();
        if !libc::localtime_r(&secs, &mut tm).is_null() {
            return format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday,
                tm.tm_hour,
                tm.tm_min,
                tm.tm_sec
            );
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("epoch {secs}")
}

/// 给多行文本逐行加时间戳（空行保留，不写时间也没关系）。
pub fn prefix_lines(text: &str) -> String {
    let ts = now_human();
    text.split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("{ts} {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn write_stamped(f: &mut std::fs::File, raw: &[u8]) {
    let text = String::from_utf8_lossy(raw);
    let line = text.trim_end_matches(['\r', '\n']);
    let out = if line.is_empty() {
        "\n".to_string()
    } else {
        format!("{} {}\n", now_human(), line)
    };
    let _ = f.write_all(out.as_bytes());
}

/// 给长期子进程直接把 stdout/stderr 重定向到日志文件（不依赖控制器进程内的泵线程）。
/// 服务重启后模型/界面等子进程若继续存活，写日志不会撞到断掉的管道。
pub fn open_log_pair(
    path: &Path,
    truncate: bool,
) -> std::io::Result<(std::fs::File, std::fs::File)> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let f = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(!truncate)
        .truncate(truncate)
        .open(path)?;
    let e = f.try_clone()?;
    Ok((f, e))
}

/// 把子进程 stdout/stderr 逐行读取并加本地时间戳写入日志文件。
pub fn spawn_pump<R: Read + Send + 'static>(mut reader: R, path: PathBuf) {
    std::thread::spawn(move || {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .ok();
        let mut buf: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let n = match reader.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            buf.extend_from_slice(&chunk[..n]);
            while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
                let raw: Vec<u8> = buf.drain(..=pos).collect();
                if let Some(f) = file.as_mut() {
                    write_stamped(f, &raw);
                }
            }
        }
        if !buf.is_empty() {
            if let Some(f) = file.as_mut() {
                write_stamped(f, &buf);
            }
        }
    });
}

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
        let ts = now_human();
        let lines: Vec<&str> = line.split('\n').collect();
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                let _ = f.write_all(b"\n");
            }
            if !l.trim().is_empty() {
                let _ = f.write_all(format!("{ts} {l}").as_bytes());
            }
        }
        let _ = f.write_all(b"\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_human_is_datetime() {
        let s = now_human();
        assert_eq!(s.len(), 19, "{s}");
        assert_eq!(&s[4..5], "-");
        assert_eq!(&s[7..8], "-");
        assert_eq!(&s[10..11], " ");
        assert_eq!(&s[13..14], ":");
        assert_eq!(&s[16..17], ":");
    }

    #[test]
    fn pump_adds_timestamp_to_each_line() {
        let p = std::env::temp_dir().join(format!(
            "sb-log-pump-{}-{:?}.log",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_file(&p);
        spawn_pump(std::io::Cursor::new(b"first\nsecond\n".to_vec()), p.clone());
        let mut body = String::new();
        for _ in 0..60 {
            body = std::fs::read_to_string(&p).unwrap_or_default();
            if body.contains("second") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = std::fs::remove_file(&p);
        let lines: Vec<&str> = body.lines().collect();
        assert_eq!(lines.len(), 2, "{body:?}");
        assert!(
            lines
                .iter()
                .all(|l| l.len() > 20 && l.as_bytes()[4] == b'-'),
            "{body:?}"
        );
    }
}
