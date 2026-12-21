Change: QCK-277
Version: v0.1
Spec-Hash: 2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 cast.rs 新增 REL_PRIMARY_RULES＋六入口注入＋calls.rs 闭包同步＋旧并存字面删除 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/calls.rs
- [x] T-002 merge.rs 守护测试改向：sanitize 仅机械校验不判关系层 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-003 app.js 关系行保存校验（全空跳过/缺项指明阻断/同名拦截）＋relFromParentRoles 机械补关系词 | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 lib.rs cast_save 机械修正透出＋relation_audit.rs 保存前修正前缀＋app 守卫测试＋回归收尾 | controller | REQ-005, REQ-006
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/merge.rs
