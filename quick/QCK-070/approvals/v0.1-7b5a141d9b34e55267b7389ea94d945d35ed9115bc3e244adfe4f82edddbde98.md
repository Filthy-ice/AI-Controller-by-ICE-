# QCK-070 · 移除远程模型表测试连接按钮

## 原始意图与来源
- 2026-12-17 用户：启动时会自动测所有远程模型、添加/改 Key 弹框已经会测新 API；列表里的测试连接按钮没用还占位置，要求去掉。

## 目标与非目标
- 目标：删除远程模型操作列的测试连接按钮及前端监听；操作列仅保留删除；列宽缩小；删除后端已无用的 remote_connection_test 调度/函数；保留 remote_test_draft（添加/改 Key 弹框测试门禁）、remote_test_all（启动测试）、test_connection。
- 非目标：不改添加/改 Key 弹框测试逻辑、启动可达状态、其他列。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 删除 data-remote-test 按钮和处理；`index.html` 操作列宽 84；`lib.rs` 删除 remote_connection_test dispatch 与函数 | app.js、index.html、lib.rs，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js`；`cargo test --offline --workspace` 132 项通过；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 移除多余按钮
WHEN 显示远程模型表 THEN 操作列 SHALL 只显示删除按钮，不再显示测试连接按钮。
### REQ-002: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.1 小时。
