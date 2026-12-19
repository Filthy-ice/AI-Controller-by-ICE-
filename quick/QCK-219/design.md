Change: QCK-219
Version: v0.1
Spec-Hash: 58906f8ffc00c86fc4ad20b016d18f8ff429799923838ce4408125842e82059f

# QCK-219 · Design

## REQ-001 实现与验证
- `n16/novel_req_hard.rs`：移除 `novel_card_items` 从 `其他.md` 读取「物品与资源」「时间线」并拼成检查点的逻辑，改为一条通用连续性约束（不要求重写/照搬/核对其他章节）。
- 验证：`cargo test --offline --workspace` 通过。
