Change: QCK-184
Version: v0.1
Spec-Hash: a0a5212da1ea2a2fb5c686faa40f02fc91ffddc7c604be26699ef4bcb3d68a3b

Change: QCK-184
Version: v0.1

# QCK-184 Design

## 实现与验证
- `cast/reconcile.rs`：`novel_cast_reconcile_card` 调整为 `card_sync → 补性别/年龄/身份 → 身份性别修正 → fill_card_relations → 称呼方向 → 关系兜底`；`novel_cast_update` 在 `fill_card_relations` 前先补人物性别/年龄/身份与身份词性别修正。
- `novel/n08/with_cast_in_import.rs`：导入两个分支均先执行 `novel_cast_fill_profiles`，再执行 `novel_cast_fill_relations`，随后多轮完善关系。
- `cast/update.rs`：`apply_cast_patch` 合并新人物后构建完整性别表，对新增关系执行 `relation_gender_ok`（含方向），冲突跳过并记录说明。
- 验证：`cargo test --offline --workspace` 180 通过、`cargo clippy` 无阻断错误；构建重启服务。
