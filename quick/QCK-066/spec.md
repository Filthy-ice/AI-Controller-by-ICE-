# QCK-066 · 远程模型思考开关与添加/改Key自动连通测试

## 原始意图与来源
- 2026-12-17 用户：质疑之前本地模型是否没开思考模式；要求远程模型列表里有「是否思考」的开关；添加模型之后必须测试连通性（不能只粘 API Key）；修改 API Key 之后也要测试连通性。同时询问第 6 章是否还在耗 token。

## 事实与说明
- 后台任务空闲，测试书只有 5 章，没有第 6 章文件在写；之前远程 token 消耗来自两次导入（第一次失败 126 秒、修复后第二次成功 261 秒）。本地模型默认 `THINK_DEFAULT=false`，多数调用默认不思考，少数显式 `Some(true)`；远程 D老师配置 think=medium，所以默认调用会走思考。
- 新增远程列表「思考」列开关（滑动开关）：关闭写入 think=off，开启时若当前 off/auto 则设为 medium（保留已有 low/medium/high）；新增「测试连接」按钮、添加远程模型后自动测试、修改 API Key 后自动测试；测试发一条最小关闭思考的对话请求，成功/失败通过 toast 显示（失败不影响已保存配置）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 新增 `think_set`、`test_connection`、`test_by_id`；`lib.rs` 新增 `remote_think_set`、`remote_connection_test`，`remote_add`/`remote_key_set` 返回 `test_ok/test_msg` 并拼入消息；`app.js` 思考开关/测试连接按钮/失败 toast 判定；`index.html` 思考列与操作列宽；`style.css` 开关样式 | remote.rs、lib.rs、app.js、index.html、style.css，2026-12-17 |
| VERIFIED_RUNTIME | 本地 mock HTTP 冒烟（不消耗真实 token）：remote_add 自动连接成功、remote_connection_test 成功、think_set off/on 正常、remote_key_set 自动连接成功并返回掩码、删除测试模型；D老师配置未被改动且 Key 仍为加密字段；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 132 项通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 思考开关
WHEN 远程模型表显示某行 THEN 思考列 SHALL 提供开关并显示启用强度/关闭；切换关闭 SHALL 保存 think=off，重新开启 SHALL 恢复为 medium 或已有强度；切换后立即生效。
### REQ-002: 连通性测试
WHEN 添加远程模型、修改 API Key 或点击测试连接 THEN 系统 SHALL 发一条最小请求测试连通性并提示成功/失败；失败 SHALL 给出原因且已保存配置保留。
### REQ-003: 回归
WHEN 验证 THEN `cargo test --offline --workspace` 与本地 mock 冒烟 SHALL 通过。

## 未决问题
- 第 6 章尚未写；是否继续用远程模型写第 6 章需用户确认（避免继续消耗 token）。
## 允许动作与停止条件
- 本地修改与验证；不使用真实远程 Key 做测试（用本地 mock）。
## 时间估算
- 约 0.3 小时。
