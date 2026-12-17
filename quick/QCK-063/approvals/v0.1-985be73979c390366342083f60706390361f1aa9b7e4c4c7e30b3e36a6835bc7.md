# QCK-063 · 移除可用服务页空白实测CTX区块

## 原始意图与来源
- 2026-12-17 用户：可用服务页底部「实测 CTX」空区块没有意义（截图显示标题与空白横条），为什么还留着。

## 目标与非目标
- 目标：从「可用服务」页删除空白 `实测 ctx` 区块（标题 + 日志框）；实测入口保留在本地模型行按钮，进度显示在本地模型页工具栏 `#bench-mini`，完成提示仍用 toast；`pollBench` 对已删除节点做空值保护；点击行内实测后不再切到可用服务页。
- 非目标：不删除或改变实测算法/后端 `bench_*` 与设置里的停止实测入口；不改可用服务列表本身。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `index.html` 移除 `.svc-bench` 区块；`style.css` 清理 `.svc-bench` 样式；`app.js pollBench` 对 `#bench-note/#bench-rows` 做存在性判断，行内实测不再 `showSub('m','run')` | index.html、style.css、app.js，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 删除空区块
WHEN 打开可用服务页 THEN SHALL NOT 再显示空的「实测 CTX」面板；实测进度仍在本地模型页工具栏显示，完成时 toast 汇总。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.1 小时。
