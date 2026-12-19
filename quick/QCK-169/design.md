Change: QCK-169
Version: v0.1
Spec-Hash: 4f5653c33c56ef19582f41aa526da83576d85a6d8d9c4981f88f6f0dbfaef9b3

# QCK-169 Design

## 实现与验证
- `novel/n21.rs`：移除 `repair_actual_time_rollovers` 调用与 `timeline_load` 自动修复保存；`timeline_normalize` 不再改节点故事日；`timeline_apply_chapter` 命中 `needs_time_rollover_review` 时记录具体原因并让模型重试（0..3 轮），提示词保留跨夜规则；单测验证 normalize 不改数据、规则命中交给模型。
- 数据还原：关闭服务后用 `回收站/修改前/时间线/1797671372.json` 覆盖 `爸爸给的性福/时间线.json`，重启后读取验证第 12-15 章仍为第 2 天，文件哈希未变。
- 验证：`cargo test --offline --workspace` 171 通过；服务与界面已重启，8083/8089 保持运行。
