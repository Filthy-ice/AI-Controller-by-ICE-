Change: QCK-168
Version: v0.1
Spec-Hash: 99a7fd33abbfc79dc0553e0f4eb9904ad3f31e750e78d2854b72d9d5eba7afb5

# QCK-168 Design

## 实现与验证
- `novel/n21.rs`：新增时段顺序 `time_slot_index` 与跨夜判断 `time_crosses_next_day`；`effective_chapter_advance` 在时间推进≤0但时段倒退时按 +1 天校正；`timeline_apply_chapter` 使用校正后的推进天数；`repair_actual_time_rollovers` 修正已有 actual 节点，`timeline_normalize` 调用修正，`timeline_load` 发现修正后自动落盘；提示词加入跨夜硬规则。
- 单测新增“夜里到清晨自动跨到第二天”（含已有节点修复与 current 更新）。
- 验证：`cargo test --offline --workspace` 171 通过；`cargo clippy` 无阻断错误；重启服务后读取《爸爸给的性福》验证第 12 章第2天夜里、第 13-15 章第3天清晨，current 第3天清晨；界面已重启，8083/8089 未中断。
