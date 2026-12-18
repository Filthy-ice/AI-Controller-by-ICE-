Change: QCK-131
Version: v0.1
Spec-Hash: 44af725b9ac053c4018cc3ca7eab3f713bf5240bfba2f4ae02af561834052ba3

# QCK-131 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：`novel_timeline_plan_sync_scope` 增加 from 过滤与更早计划节点继承，新增 `novel_timeline_plan_sync_from`。
- `crates/saobing-app/src/lib.rs`：细化本卷根据 `novel_plan_volumes` 卷起始章调用 `with_plan_timeline_from`。
- `crates/saobing-app/app/app.js`：细化本卷下拉选项与回传卷号改为 0 基索引。
- 验证：`cargo test --offline --workspace` 154 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
