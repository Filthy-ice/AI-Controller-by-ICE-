Change: QCK-126
Version: v0.1
Spec-Hash: 2efefcbc72e44c6e26c72d420f300cb8fc62123535a4746c39a521f60f211c1c

# QCK-126 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：新增固定格式计划行解析与 `sync_plan_with_answers`；写前问答收集有效回答后回写当前章计划并重载 plan/outline_hint/人物状态；草稿审阅 revise 时把问题+所选口径回写计划，并把最新计划注入 `draft_hint`；`one_scene`/`one_draft` 传入 extra 使按场与整章正文都带有最新计划。
- 验证：`cargo test --offline --workspace` 153 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
