Change: QCK-181
Version: v0.1
Spec-Hash: ef065c5136345213ea8919e75cfe6ec20752c9d5810283b3fd6fb110b92fad2c

# QCK-181 Design

## 实现与验证
- `plan_audit.rs`：新增 `audit_plan_plausibility`，按人物/关系事实与人物状态审查本批计划，改写与现实常识/人物年龄性别身份关系生命阶段不符的行；`novel_extend_outline.rs`、`novel_archive_path.rs`（首批与按蓝图校准）接入。
- `plan_volume.rs`：新增 `parse_volume_count_hint`（中文/阿拉伯数字“共N卷/分成N卷”等）与 `planning_hint_text`（蓝图+meta author_idea/idea）；移除把蓝图关键阶段强制当卷的规则和阶段边界拒答，改为显式卷数严格校验；分卷提示说明关键阶段可参考但不得机械一阶段一卷。
- `with_cast_in_import.rs`：导入 meta 保存 author_idea；`novel_memory_prompt.rs`/`novel_archive_path.rs`：要求保留作者明确分卷数量/范围。
- 验证：`cargo test --offline --workspace` 176 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
