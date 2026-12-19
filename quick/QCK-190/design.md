Change: QCK-190
Version: v0.1
Spec-Hash: 92ad062adce90866fa2f0b22368ef3223e6823d52d08fd78df13f1b20235407f

Change: QCK-190
Version: v0.1

# QCK-190 Design

## 实现与验证
- `cast/merge.rs`：`sanitize_relation_gender` 增加关系层类别（spouse/parent_child/sibling/grand/kin/other）相容性判断，按证据强度保留并摘掉互相排斥的冲突边；新增单测。
- `novel/n08/with_cast_in_import.rs`：`ensure_import_cast_for_blueprint` 对已有 people 先跑 `novel_cast_audit_relations` 再返回；新扫完书后也跑一次证据复核。
- `cast/relation_audit.rs`：证据规则补充“对白/称谓/昵称/情趣角色扮演/比喻/代词只能作线索、称谓需按上下文确定指向”，原文上下文上限扩大到 60000 字符。
- 验证：`cargo test --offline --workspace` 182 通过、clippy 无阻断错误；构建重启服务与界面。
