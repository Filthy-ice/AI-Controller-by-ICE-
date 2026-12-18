# QCK-121 · 草稿弹窗显式写入草稿文本并固定左栏宽度

## 原始意图与来源
- 2026-12-19 用户：现在左边的草稿又没了。

## 目标与非目标
- 目标：弹框 HTML 里用隐藏容器传草稿文本，`dialog.js` 在设置 innerHTML 后用 `#draft_edit.value = textContent` 显式填充草稿，避免 WebKitGTK 经 innerHTML 插 textarea 内容丢失；左右分栏左栏固定 55% 宽度并保留 min-width，保证草稿区始终可见。
- 非目标：不改草稿生成、问题选项、改稿两轮上限和写正文逻辑。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 输出空 textarea + 隐藏 `#draft_seed`；`dialog.js` 渲染后显式写入 value；`style.css` 固定左栏宽度；148 项测试通过，构建/OCR/JS 检查通过并重启服务与界面。 | 本地验证，2026-12-19 |

## 行为与验收
### REQ-001: 草稿始终显示在左栏
WHEN 草稿审阅弹窗打开 THEN 左侧 SHALL 显示本次草稿全文并可直接编辑，不因 innerHTML 解析 textarea 或 flex 宽度计算而缺失。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改、验证、构建重启服务/界面并推送。
## 时间估算
- 约 5 分钟。
