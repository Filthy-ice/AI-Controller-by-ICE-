Change: QCK-048
Version: v0.1
Spec-Hash: 16523fd3a68a75c87bc00611a369897a603592f476bb78b8d6eb190f89cf90c5

# QCK-048 Design

## REQ-001 实现与验证
- `n08.rs::novel_rebuild_memory`：创建 `回收站/修改前/重压记忆.<stamp>/`，复制四张可能被覆盖/改写的记忆卡后再写「正在从头重压」占位并逐章调用 `novel_update_memory`。

## REQ-002 实现与验证
- `cargo test --offline --workspace`。
