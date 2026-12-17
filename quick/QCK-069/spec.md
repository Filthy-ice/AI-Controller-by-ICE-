# QCK-069 · API Key查看与修改合并为一个弹框一个按钮

## 原始意图与来源
- 2026-12-17 用户：API Key 列的查看和修改两个图标功能合二为一，点开一个弹框既能查看也能修改。

## 目标与非目标
- 目标：API Key 列掩码后只保留一个「查看/修改」图标按钮；点击先读取当前 Key 打开合并弹框，textarea 显示当前 Key 可直接查看/复制/修改；修改后测试连接通过才启用确定；只查看直接关闭；若内容未变或为空不保存。
- 非目标：不改加密存储、后端接口或其他列。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 删除查看图标与单独查看弹框处理，合并为单个 data-remote-key-edit 按钮；点击 remote_key_get 后弹出带当前 Key textarea 的查看/修改弹框，沿用 remote_key_edit 测试门禁脚本；`dialog.js` 提示文案同步 | app.js、dialog.js，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js/dialog.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 单按钮合并弹框
WHEN 点击 API Key 列的按钮 THEN SHALL 打开合并弹框，textarea 预填当前 API Key 可直接查看/修改；修改后需测试连接通过才可确定；未修改/为空不保存。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.1 小时。
