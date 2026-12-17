# QCK-094 · 删除确认框补回彻底删除勾选

## 原始意图与来源
- 2026-12-18 用户：删除时「彻底删除」的勾选丢失了，要求补回。

## 目标与非目标
- 目标：删书、删章、删小说保存点、删人物表、删人物表保存点、文笔库删除选中的确认框补回「彻底删除（不进回收站，删除后无法还原）」勾选；默认不勾选，保持原有挪进回收站的可还原行为；勾选后传 `hard=true`，彻底删除且不进回收站。
- 目标：文笔库条目后端 `style_delete` 支持 `hard`，彻底删除条目文件与向量文件并从索引移除；不勾选仍是原回收站流程。
- 非目标：不改删除确认的其他文案/按钮流程；不改回收站还原机制；不改与文件删除无关的计划行/配置删除。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 新增 `confirmDeleteBox`，在确认框内渲染 `#dlg_hard` 勾选并由 `dialog.js` `collect('delete_confirm')` 返回 `{hard}`；删书/删章/小说保存点/人物表/人物表保存点/文笔库删除选中均改用该框并传递 `hard`。 | app.js、dialog.js、style.css，2026-12-18 |
| VERIFIED_CODE | `style.rs` 新增 `delete_hard`（与 `delete` 共用 `delete_mode`），`delete_hard` 删除条目/向量文件并更新索引、不写回收站；`lib.rs` `style_delete` 读取 `hard`；新增单测 `彻底删除文笔库条目不进回收站`。`cargo test --offline --workspace` 137 passed；无头校验 `delete_confirm` 默认/勾选返回正确；OCR 5 个改动文件已审。重新构建并重启服务/界面，模型 PID 1036589 未重启。 | style.rs、lib.rs、Node 测试，2026-12-18 |

## 行为与验收
### REQ-001: 删除确认框补回彻底删除勾选
WHEN 打开删书/删章/删保存点/删人物表/删人物表保存点/文笔库删除选中确认框 THEN SHALL 显示未勾选的「彻底删除（不进回收站，删除后无法还原）」；不勾选点确定 SHALL 走原回收站流程。
### REQ-002: 勾选后彻底删除
WHEN 勾选「彻底删除」并确认 THEN SHALL 传 `hard=true` 彻底删除且不进回收站；WHEN 文笔库彻底删除 THEN SHALL 删除条目与向量文件并更新索引。
### REQ-003: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace`、删除确认无头测试 SHALL 通过，并重新构建重启服务/界面且保留模型进程。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、验证、构建重启并推送；不调用模型。
## 时间估算
- 约 15 分钟。
