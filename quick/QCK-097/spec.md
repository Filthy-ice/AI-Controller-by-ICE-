# QCK-097 · 跟随系统主题改为后端检测并自动同步

## 原始意图与来源
- 2026-12-18 用户：设置里的「跟随系统」颜色没有用，要求切换主题时自动跟随系统亮/暗。

## 目标与非目标
- 目标：后端新增 `system_theme_get`，读取 GNOME `org.gnome.desktop.interface color-scheme`（prefer-dark/prefer-light，缺省再参考 gtk-theme 是否 dark），不再依赖 WebKitGTK 的 `prefers-color-scheme` 检测。
- 目标：前端 `applyTheme('system')` 异步解析系统实际亮/暗并设置 `data-theme` 与原生窗口主题；主界面与设置弹框在跟随系统模式下每 2 秒检查一次系统主题变化并自动切换；`system_theme_get` 在界面进程本地执行避免受旧常驻服务影响。
- 非目标：不改手动浅色/深色主题逻辑；不改设置持久化格式；不调用模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `lib.rs` 新增 `system_theme_get` 与 `gsettings_text`，读取 color-scheme/gtk-theme 返回 `{ok,theme,color_scheme,gtk_theme}`；`main.rs` 将 `system_theme_get` 列入桌面本地命令。 | lib.rs、main.rs，2026-12-18 |
| VERIFIED_CODE | `app.js` `resolveSystemTheme/applyTheme` 改为异步解析，主界面与 `dialog.js` 设置弹框在 system 模式下 2 秒轮询并在变化时切换 `data-theme`/`colorScheme`；统一保存前 IPC 调用已验证 `system_theme_get` 返回当前系统 `light`（color_scheme=prefer-light）。 | app.js、dialog.js，2026-12-18 |
| VERIFIED_CODE | `node --check`、`cargo build --offline --workspace`、`cargo test --offline --workspace` 139 passed；OCR 4 个改动文件已审；重启服务与界面，模型 PID 1036589 未重启。 | 本地验证，2026-12-18 |

## 行为与验收
### REQ-001: 后端检测系统主题
WHEN 调用 `system_theme_get` THEN SHALL 返回当前系统实际亮/暗主题（优先 GNOME color-scheme，缺省参考 gtk-theme）。
### REQ-002: 跟随系统自动切换
WHEN 用户选择「跟随系统」或系统亮/暗发生变化 THEN 主界面与设置弹框 SHALL 在约 2 秒内自动切换 `data-theme` 与窗口主题；手动浅/深色不受影响。
### REQ-003: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace` SHALL 通过，构建重启服务/界面且保留模型进程。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、验证、构建重启并推送；不调用模型。
## 时间估算
- 约 15 分钟。
