Change: QCK-183
Version: v0.1
Spec-Hash: eee48dbe95e37e7dc292424e64071920e0ede30fe19f3eaafb59b5eed9966909

Change: QCK-183
Version: v0.1

# QCK-183 Design

## 实现与验证
- `cast.rs`：新增 `rel_expected_sexes`（关系词方向→甲乙性别）、`role_parent_child`、`rel_from_parent_child`。
- `card_relations.rs`：`relation_gender_ok` 增加关系词方向性别校验；`prompt_graph.rs` 对账过滤同步使用方向校验。
- `merge.rs`：新增 `sanitize_relation_gender`，按角色/性别自动翻转并改对关系词，修不好则摘掉；`union` 返回前执行。
- 写盘/导入链路：`store::save`/`save_file` 统一兜底；`scan_core`（扫描完成与并组）、`reconcile`（对账、清理）、`refine`（多轮完善）显式执行并输出摘要。
- 提示词：`scan_core`、`update`、`card_relations`、`refine`、`relations`、`prompt_graph` 全部补上甲左乙右方向与性别一致规则。
- 验证：`cargo test --offline --workspace` 179 通过、`cargo clippy` 无阻断错误；构建重启服务；对当前书运行软件人物表清理并核验无女-女父女/反向父女边。
