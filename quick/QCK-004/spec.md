# QCK-004 · 弹框窗口始终置顶并在打开时获得焦点

## 原始意图与来源
- 2026-12-17 用户反馈：“我把要导入框放在 qoder 上面，我点击类型输入框，结果聚焦成了 qoder”。

## 目标与非目标
- 目标：所有独立弹框窗口（dialog_open 创建的 `dialog-*`）始终置顶（在其它应用窗口之上）并在创建后主动获得焦点；点击框内输入框时焦点留在弹框。
- 非目标：不改主窗口行为、不改弹框内容/逻辑。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 弹框窗口由 `dialog_open` 用 `WebviewWindowBuilder` 创建（`decorations(false)`），未设置 always_on_top，创建后未调用 `set_focus()` | `crates/saobing-app/src/main.rs:72-90`，2026-12-17 |
| VERIFIED_RUNTIME | 本机 X11/XWayland：弹框与 Qoder 窗口重叠且 Qoder 处于活动态时，点击弹框输入框位置（1646,615）后活动窗口仍是 Qoder | xdotool 探测，2026-12-17 |

## 行为与验收
### REQ-001: 弹框置顶并获得焦点
WHEN 后台任务/界面打开任何弹框窗口 THEN 该弹框窗口 SHALL 始终显示在其它窗口之上（always on top），并在创建后请求焦点；当弹框覆盖在其它应用窗口上时，点击弹框内输入框 SHALL 焦点留在弹框、不再跳到下面的窗口。
### REQ-002: 其它不变
WHEN 使用弹框 THEN 弹框尺寸/标题/按钮/关闭语义 SHALL 不变；`cargo test --offline --workspace` 全绿。

## 未决问题
- 无。

## 允许动作与停止条件
- 批准仅允许本地修改与验证（`cargo build/test --offline --workspace`、重启界面目检）。

## 时间估算
- 约 0.5 小时。
