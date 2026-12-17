# QCK-106 · 写章进度改为阶段表与实测耗时自动校准

## 原始意图与来源
- 2026-12-18 用户同意采用阶段表 + 按上次实测耗时自动校准的方案：新增流程时不再手改写死的百分比区间；本地/远程分开记，首次无数据均分。

## 目标与非目标
- 目标：新增通用 `StageMeter`：固定阶段顺序 `prepare → draft → prose → check → memory → cast`；阶段内由核心层上报局部 0～1 进度，自动归一化到当前章节/整体进度；首轮无历史权重时各阶段均分，任务结束后按本次各阶段实测耗时写回权重（按 `write|local` / `write|remote` 分开记，存于数据目录 `progress_weights.json`）；进度合法范围 0～0.995，任务真正结束才由 job_finish 置 1.0。
- 目标：写章管道按阶段打标：准备（计划补任务/写前问答）、分场草稿与改稿、正文按稿写/润色/补收尾/定点重写、事实与验收复核、记忆更新、人物表更新分别报阶段；写章任务用 StageMeter 取代硬编码 map_remote 与 cast_base/cast_span 区间；多章任务按章分摊窗口；两本一起写回调剥离阶段标记避免控制字符外泄。
- 非目标：不改写章内容逻辑、验收规则、草稿生成/改稿逻辑；暂不改导入、文笔库任务的既有进度映射（后续可直接复用 StageMeter）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 新增 `crates/saobing-app/src/progress.rs`：`StageMeter::load/enter/enter_current/set_window/finish` 与 `split_phase`，权重按阶段实测耗时保存/读取；单元测试 `阶段权重可保存并读回` 覆盖权重区间与读写。 | progress.rs，2026-12-18 |
| VERIFIED_CODE | `lib.rs` 写章任务改用 `StageMeter`（`WRITE_PROGRESS_PLAN`、`write|local/remote` 键），移除 `map_remote` 与 `cast_base/cast_span` 固定区间；多章按章窗口；`write_two` 剥离阶段标记；`n14.rs` 所有写章进度调用带阶段标记与本阶段局部进度，子流程（任务单扩写/整章润色/记忆更新）也按阶段转发。 | lib.rs、n14.rs、progress.rs，2026-12-18 |
| VERIFIED_CODE | `cargo test --offline --workspace` 143 passed；OCR 3 个改动文件已审；重新构建并重启服务/界面（service 3880091、UI 3880175），模型 PID 1036589 未重启。 | 本地验证，2026-12-18 |

## 行为与验收
### REQ-001: 阶段表驱动进度
WHEN 写章任务运行 THEN SHALL 按 prepare/draft/prose/check/memory/cast 阶段归一化进度，核心层只报阶段内局部进度，不再依赖写死的全局百分比区间。
### REQ-002: 自动校准与本地/远程分记
WHEN 写章任务结束 THEN SHALL 把各阶段本次实测耗时写回权重；同一模型类别下次运行 SHALL 按上次实测权重分配；首次无历史数据 SHALL 均分；本地与远程权重分开保存。
### REQ-003: 单调与收尾
WHEN 任一阶段进度回退或重试 THEN SHALL 保持单调且不超过 99.5%；只有 `job_finish` SHALL 置 100%。
### REQ-004: 回归与重启
WHEN 验证 THEN `cargo test --offline --workspace`、OCR SHALL 通过；重启服务/界面并保留模型进程。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改、验证、构建重启并推送；不调用模型、不读取书稿。
## 时间估算
- 约 20 分钟。
