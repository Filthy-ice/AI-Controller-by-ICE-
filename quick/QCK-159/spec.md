# QCK-159 · Rust代码整理第三阶段：核心大模块按领域拆分并测试书回归

## 原始意图与来源
- 2026-12-19 用户继续要求优化整个项目代码，按职责拆开大文件、能复用复用；每步用测试专用书回归。

## 目标与非目标
- 目标：将 `srv.rs` 拆为 engines/process/feasibility/lifecycle；`cast.rs` 拆为 names/store/snapshots/history/model/book/merge/prompt_graph/scan_core/update/card_relations/relations/calls/refine/reconcile；`style.rs` 拆为 base/normalize/entries/queue/vector/tags/search/harvest/incremental/pick；`saobing-app/src/lib.rs` 拆出 models_ui.rs、novel_ui.rs；`novel/n14.rs` 草稿/小工具拆到 `novel/n14/draft.rs`；继续收敛 novel 重复工具；保持公开 API/dispatch 行为不变。
- 非目标：不改业务逻辑、提示词和前端行为；本轮之后再做全仓格式化/剩余警告整理。

## 事实与假设
| 标签 | 结论 | 来源 / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 上述模块拆分完成，`cargo test --offline --workspace` 158 通过；测试专用书服务级回归通过。 | 本地验证，2026-12-19 |

## 行为与验收
### REQ-001: 大模块按领域解耦且行为不变
WHEN 调用核心服务/人物表/文笔库/应用层 UI 命令与小说写章草稿工具 THEN 公开 API 和行为 SHALL 保持不变；各子模块 SHALL 只通过父模块重导出/共享工具协作；测试与测试书回归 SHALL 通过。

## 未决问题
- `novel/n17.rs`、`n06.rs`、`n05.rs` 等仍偏大，可在后续继续按业务域拆分。

## 允许动作与停止条件
- 本地修改、离线测试、OCR、脱敏扫描、构建重启、测试书回归、提交推送。

## 时间估算
- 约 30 分钟。
