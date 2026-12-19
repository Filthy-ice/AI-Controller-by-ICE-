Change: QCK-186
Version: v0.1
Spec-Hash: d892a986d65819b204af2a7fcc86f151cda3626e6b1b65e86ed3058b832c8086

Change: QCK-186
Version: v0.1

# QCK-186 Design

## 实现与验证
- 新增 `cast/relation_audit.rs`：构建完整人物表 + 状态卡 + 每条关系原文线索/上下文 + 原文片段，模型逐条输出 保留/修正/删除 JSON；代码按编号应用，修正后做称呼清理和性别方向兜底、去重，保存并返回摘要。
- 接入：`novel/n08/with_cast_in_import.rs` 导入两分支（补齐人物档案后、补缺失关系前）；`cast/reconcile.rs` 的清理与写章更新（保存后、补关系前）。
- 单测覆盖：同一对夫妻多出的父女边按证据删除。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；已构建新二进制。
