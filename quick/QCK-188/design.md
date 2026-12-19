Change: QCK-188
Version: v0.1
Spec-Hash: 0426be2818007ed2a3796bce595eefe4be8ad7599a57a7a541aac99350fb89cf

Change: QCK-188
Version: v0.1

# QCK-188 Design

## 实现与验证
- `cast/scan_core.rs`、`update.rs`、`prompt_graph.rs`、`card_relations.rs`、`refine.rs`、`relation_audit.rs`：删除“夫妻与父女/父母子女互斥”的具体例子规则，统一改为通用的关系层相容性/互斥全称规则和“原文后置新身份可更新替换”。
- `cast/merge.rs`：移除只针对夫妻+父母子女的硬编码冲突块及对应特例测试；保留通用性别/方向兜底、去重与模型证据复核。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务与界面。
