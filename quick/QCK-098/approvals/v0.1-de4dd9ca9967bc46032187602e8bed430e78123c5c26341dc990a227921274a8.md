# QCK-098 · 设置目录栏补充浅灰色用途说明

## 原始意图与来源
- 2026-12-18 用户：用浅灰色写明设置里三个目录是干嘛的。

## 目标与非目标
- 目标：设置弹框「目录」区三个路径下方各补一行浅灰提示：配置目录说明、运行数据说明、下载目录说明；新增 `.dir-note` 使用主题 `--faint` 颜色自动适配浅/深主题。
- 非目标：不改目录路径、打开文件夹按钮和其他设置项。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 设置弹框目录区三项各加 `.dir-note` 说明（配置目录/运行数据/下载目录）；`style.css` 新增 `.dir-note` 浅灰小字样式。 | app.js、style.css，2026-12-18 |
| VERIFIED_CODE | `node --check`、`cargo build --offline --workspace`、`cargo test --offline --workspace` 139 passed；OCR 2 个改动文件已审；重新构建并重启界面，模型 PID 1036589 未重启。 | 本地验证，2026-12-18 |

## 行为与验收
### REQ-001: 目录用途说明
WHEN 打开设置弹框 THEN 「目录」区每个路径 SHALL 在下方显示浅灰色用途说明，并在浅/深主题下保持可读。
### REQ-002: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace` SHALL 通过并重新构建重启界面且保留模型进程。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改、验证、构建重启并推送；不调用模型。
## 时间估算
- 约 5 分钟。
