Change: QCK-166
Version: v0.1
Spec-Hash: 0ae6c73b115b15ba4bd1f7f892ce77095f64f9fb08bdfb1d8a58d89f425869fb

# QCK-166 Design

## 实现与验证
- `logs.rs`：新增 `now_human()`（libc `localtime_r`，格式 `YYYY-MM-DD HH:MM:SS`）、`prefix_lines()`、`spawn_pump()`（逐行读取子进程 stdout/stderr 加时间戳写入文件）；`append_line` 改为逐行带时间戳。
- `novel/rt.rs`：`act_log` 写入 `act-novel.log`/`act-style.log` 时逐行加时间戳。
- `bench.rs`：`ctx-probe.log` 改用完整日期时间。
- `srv/lifecycle.rs`、`comfy.rs`、`st.rs`、`opencode.rs`：启动子进程改为 piped stdout/stderr，并挂时间戳泵写日志文件。
- 验证：`cargo test --offline --workspace` 169 通过；`cargo clippy` 无阻断错误；重启服务后实测 `novel_sync set_genre` 写入 `act-novel.log` 与 `app_log` 写入 `app.log` 均带 `2026-12-19 16:53:37` 时间戳；8083/8089 保持运行。
