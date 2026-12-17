Change: QCK-097
Version: v0.1
Spec-Hash: 530c0c8af8dab0e8ec2b0cbce7cc39992149c0dafb53c915fd4e91016fff6db7

# QCK-097 Design

## 实现与验证
- `crates/saobing-app/src/lib.rs`：新增 `gsettings_text` 与 `system_theme_get`（分配 `system_theme_get` 命令），优先读 GNOME `color-scheme`，缺省按 `gtk-theme` 是否 dark 判定。
- `crates/saobing-app/src/main.rs`：`is_desktop_local` 纳入 `system_theme_get`，由界面进程直接读取本机设置。
- `crates/saobing-app/app/app.js` 与 `dialog.js`：`resolveSystemTheme` 调后端；`applyTheme('system')` 异步解析并同步 `data-theme`/原生窗口主题；主界面和设置弹框每 2 秒轮询，系统切换后自动跟随。
- 验证：`node --check`、`cargo build --offline --workspace`、`cargo test --offline --workspace` 139 passed；IPC 调用 `system_theme_get` 实测返回当前系统 `light`；OCR 4 个改动文件已审；重启服务/界面，模型 PID 1036589 保留。
