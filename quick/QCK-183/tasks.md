Change: QCK-183
Version: v0.1
Spec-Hash: eee48dbe95e37e7dc292424e64071920e0ede30fe19f3eaafb59b5eed9966909

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 关系方向性别校验与提示词规则 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relations.rs
- [x] T-002 关系边落盘兜底修正 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/store.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/reconcile.rs, crates/saobing-core/src/cast/refine.rs
