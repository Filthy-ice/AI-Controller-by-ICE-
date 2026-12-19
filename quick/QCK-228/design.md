Change: QCK-228
Version: v0.1
Spec-Hash: 1f3f508433924b6b2352b4ff2511c0ff6ca12fdb4affd25c61679dc45f39cbf1

# QCK-228 · Design

## REQ-001 实现与验证
- `n16/novel_req_hard.rs`：`novel_req_set` 不再调用 `novel_card_items` 拼入验收清单，`cards` 置空；清单只保留本章要求、本书要求和本章章节计划。
- 验证：`cargo test --offline --workspace` 185 通过；重启服务与界面。
