Change: QCK-230
Version: v0.1
Spec-Hash: d7b3171b308224881f8959db02990d5e1c537186dd6eefe071ece82ec153eaf6

# QCK-230 · Design

## REQ-001 实现与验证
- `n14.rs`：验收前 `plan_line = novel_outline_line(&plan_plan, n as u64)`，只将 `&plan_line` 交给 `novel_req_set`；不再把 `必须遵守.md` 或 `author_blk` 拼入验收 note。
- `n16/novel_req_hard.rs`：恢复 `novel_card_items` 通用人物/关系约束（不含旧章时间线/物品具体片段），保持约束标记。
- 验证：诊断当前章清单为 4 条本章计划 + 5 条通用约束，均无后续章节引用；`cargo test --offline --workspace` 185 通过。
