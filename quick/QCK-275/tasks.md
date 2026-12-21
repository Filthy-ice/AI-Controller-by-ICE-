Change: QCK-275
Version: v0.2
Spec-Hash: 80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 merge.rs 删关系层互斥机械摘边整段，保留性别/方向/去重/aa 机械守卫 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-002 八处提示词统一多层并存口径与同层去重 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/calls.rs
- [x] T-003 互斥摘边测试改并存断言＋措辞守卫测试 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-004 豁免字面确认不改＋fmt/build/test 回归收尾 | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n13.rs, crates/saobing-core/src/novel/n14/draft.rs, crates/saobing-core/src/cast/merge.rs
