# QCK-062 · 实测CTX默认自动实测并移除面板开关

## 原始意图与来源
- 2026-12-17 用户：实测 CTX 不需要有开关，默认就是实测（不是 10 次）；要有开关也放到设置里面。

## 目标与非目标
- 目标：移除「实测 CTX」标题旁的停止/开关按钮，面板只展示实测进度与结果；停止实测入口移到设置弹框的「实测 CTX」分区；实测逻辑和档位保持原样（默认自动实测，不改档位数量）。
- 非目标：不改 bench 实测算法、阶梯档位或自动实测触发逻辑（添加模型后仍自动实测）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `index.html` 移除 `#btn-bench-stop`；`app.js` 移除面板按钮监听并在设置弹框加入「实测 CTX」停止按钮；`dialog.js settings` 处理 `#set-bench-stop` 调 `bench_cancel` 并提示；`bench.rs LADDER` 恢复原 12 档 | index.html、app.js、dialog.js，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js/dialog.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 面板无开关/默认自动实测
WHEN 显示「实测 CTX」区域 THEN SHALL NOT 出现开关或停止按钮，只展示进度/结果；默认自动实测行为 SHALL 保持不变。
### REQ-002: 停止入口在设置
WHEN 打开设置 THEN「实测 CTX」分区 SHALL 提供停止正在进行的实测按钮，点击后调用 `bench_cancel` 并提示结果。
### REQ-003: 回归
WHEN 验证 THEN `node --check`（app.js/dialog.js）、`cargo test --offline --workspace` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.1 小时。
