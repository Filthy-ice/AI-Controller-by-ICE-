# QCK-068 · API Key查看修改按钮移入API列

## 原始意图与来源
- 2026-12-17 用户：查看 API Key 和修改 API Key 两个按钮放在一块，直接放在 API Key 那一列掩码后面，不要放操作列。

## 目标与非目标
- 目标：远程模型表 API Key 单元格改为「掩码 + 查看图标 + 修改图标」横排；操作列只保留测试连接和删除；API Key 列宽 196、操作列宽 120。
- 非目标：不改按钮功能、弹框测试门禁、其他列与后端。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` API Key 单元格加入 `.key-cell` 与查看/修改 `ibtn-xs` 按钮并从操作列移除；`index.html` 列宽调整；`style.css` 增加 key-cell/ibtn-xs 样式 | app.js、index.html、style.css，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 按钮位置
WHEN 显示远程模型表 THEN 查看/修改 API Key 按钮 SHALL 位于 API Key 列掩码后；操作列 SHALL 仅含测试连接与删除。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.1 小时。
