Change: QCK-171
Version: v0.1
Spec-Hash: 9ba9bd0820d18a70a46e5cd8157fdfd3800adcb4ca5cc6a6e52606bfbaec23dd

# QCK-171 Design

## 实现与验证
- 新增 `novel/n06/plan_audit.rs`：`audit_plan_continuity` 用模型对照前文计划/已发生事实审查本批计划，只改写有问题的章节行；无问题输出「无」；输出不合格重试一次；失败保留原批。
- `novel_extend_outline.rs`：前文计划从最近 30 行改为 1.8 万字预算内全量前文；提示词加入通用连续性规则；每批校验后、落盘前调用连续性审查，改写后校验章号连续性再采用。
- `novel_archive_path.rs`：首批生成及按蓝图校准计划也接入模型连续性审查。
- 验证：`cargo test --offline --workspace` 173 通过；`cargo clippy` 无阻断错误；服务重启后 8083/8089 保持运行。
