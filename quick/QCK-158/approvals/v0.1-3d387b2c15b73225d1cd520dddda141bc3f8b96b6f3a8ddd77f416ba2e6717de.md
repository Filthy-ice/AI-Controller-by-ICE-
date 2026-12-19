# QCK-158 · Rust代码整理第二阶段：应用层按子系统分模块并补齐公共工具

## 原始意图与来源
- 2026-12-19 用户要求继续优化整个项目代码：能复用复用、需要解耦拆开，不要都堆在一个 .rs 里；迁移后每步用测试书跑回归。

## 目标与非目标
- 目标：继续把 novel 公共纯工具去重（copy_tree/fs_move/move_path/split_after_chars/tail_n/ws_re/vi/vstrs 等收敛到 `novel/common.rs`）；把 `saobing-app/src/lib.rs` 中的远程模型/文笔库/人物表/日志命令分别拆到 `remote_ui.rs`、`style_ui.rs`、`cast_ui.rs`、`logs_ui.rs`，dispatch 保持行为不变；用测试专用书做真实回归。
- 非目标：本轮不改业务逻辑/提示词/UI 行为；不拆 `cast.rs`/`style.rs` 内部大函数（下一阶段）。

## 事实与假设
| 标签 | 结论 | 来源 / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 新增 4 个 app 子模块和 common 公共工具；158 项单测通过；服务快照/作品详情/文笔库/人物表/日志/时间线/必须遵守读写/模型 styleprofile 任务在测试书回归通过。 | 本地验证，2026-12-19 |

## 行为与验收
### REQ-001: 应用层模块解耦与公共工具复用
WHEN 调用远程模型/文笔库/人物表/日志命令或 novel 公共纯函数 THEN dispatch 行为 SHALL 保持不变，重复工具 SHALL 统一走 common；现有测试和测试书回归 SHALL 通过。

## 未决问题
- `cast.rs`、`style.rs`、`novel/n14.rs` 等超大文件内部领域拆分留到下一阶段。

## 允许动作与停止条件
- 本地修改、离线测试、OCR、脱敏扫描、构建重启、测试书回归、提交推送。

## 时间估算
- 约 20 分钟。
