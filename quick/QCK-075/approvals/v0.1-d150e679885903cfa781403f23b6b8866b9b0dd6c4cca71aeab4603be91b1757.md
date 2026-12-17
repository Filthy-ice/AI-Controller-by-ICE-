# QCK-075 · 弹框多行编辑器统一撑满与自动滚动

## 原始意图与来源
- 2026-12-17 用户：写作技能 MD 编辑弹框里窗口和输入框大小不一致；要求输入框和窗口一样大并带滚动条，越往后写自动往上滚；并要求检查其他窗口/子窗口是否存在同样问题。

## 目标与非目标
- 目标：Skill/提示词编辑框撑满弹框内容区并内部滚动；单文本框 formBox（章节编辑、卡片编辑、续写蓝图、计划全文等）也撑满并按内容/rows 调整弹框高度；蓝图/确认弹框的 `.qa-body` 大文本框撑满剩余区域；所有弹框 textarea 输入到末尾时自动滚到底部；多字段小表单保持原有布局。
- 非目标：不改字段功能、保存逻辑、文本内容。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` formBox 单 textarea 使用 `.mf.fill-edit` 并按 rows 计算弹框高度，Skill 编辑框改用 `.fill-edit`；`style.css` `.mf.fill-edit` 与 `.dlg-content > .qa-body` 撑满/内部滚动；`dialog.js` 所有弹框 textarea 在光标位于末尾输入时 `scrollTop=scrollHeight` | app.js、style.css、dialog.js，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js/dialog.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 输入框与弹框一致
WHEN 打开 Skill/提示词编辑、章节编辑、卡片编辑、续写蓝图或确认等大文本框弹框 THEN textarea SHALL 撑满弹框内容区剩余高度并可内部滚动，弹框大小与内容匹配。
### REQ-002: 自动滚动
WHEN 在 textarea 末尾继续输入 THEN 光标保持可见时文本框 SHALL 自动滚到底部；在中间编辑时不强制跳底。
### REQ-003: 回归
WHEN 验证 THEN `node --check app.js/dialog.js`、`cargo test --offline --workspace` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.2 小时。
