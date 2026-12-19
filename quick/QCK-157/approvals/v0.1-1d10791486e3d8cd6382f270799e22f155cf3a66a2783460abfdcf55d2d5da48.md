# QCK-157 · Rust代码整理第一阶段：公共工具去重与clippy阻断修复

## 原始意图与来源
- 2026-12-19 用户要求从整个项目范围整理 Rust 代码：遵循 Rust 开发规范/设计模式，能复用的复用，需要解耦的分开，不要堆在单个 .rs 文件里。

## 目标与非目标
- 目标（第一阶段安全整理）：修复 clippy 阻断错误（style.rs 无效 look-behind 正则且无用、n21.rs 恒真条件）；把各 novel/nXX.rs 中完全重复或语义等价的纯工具函数抽取到 `novel/common.rs` 并统一复用（ch_len/first_n/last_n/take_chars/tchars/tail_chars/vstr/nws/no_ws_len/squash_ws/file_name_of/basename/relpath/jstr/to_i64_val/ch_pos/py_disp/round_n/py_truthy）；保持 158 项测试与现有功能不变。
- 非目标（后续阶段）：本轮不搬动大模块业务逻辑（cast.rs/style.rs/saobing-app lib.rs/novel n14.rs 的领域拆分、全局 rustfmt 重排、剩余 clippy 警告清理留到下一阶段逐模块做）。

## 事实与假设
| 标签 | 结论 | 来源 / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 新增 `novel/common.rs`，从各 nXX 模块移除重复工具并统一复用；clippy 阻断错误清零；`cargo test --offline --workspace` 158 通过。 | 本地验证，2026-12-19 |
| HYPOTHESIS | 全仓存在约 462 条 clippy 警告、2140 处 rustfmt diff，以及 cast.rs/style.rs/app lib.rs/n14.rs 超大文件，需后续分批处理。 | 基线扫描，2026-12-19 |

## 行为与验收
### REQ-001: 公共纯函数复用且行为不变
WHEN 各 novel 子模块调用公共工具 THEN 系统 SHALL 使用 `novel/common.rs` 的统一实现，不再各自复制；全部现有测试 SHALL 通过。
### REQ-002: clippy 阻断清零
WHEN 运行 `cargo clippy --offline --workspace --all-targets` THEN 不得再出现阻断编译的 clippy error；本轮只修阻断项，不静默引入新行为。

## 未决问题
- 大文件拆分与全局格式化方案需下一阶段按领域模块推进。

## 允许动作与停止条件
- 本地修改、离线测试、OCR、脱敏扫描、提交推送；不改变运行中服务数据。

## 时间估算
- 第一阶段约 20 分钟；完整拆分为多阶段任务。
