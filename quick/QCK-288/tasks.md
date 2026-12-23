Change: QCK-288
Version: v0.1
Spec-Hash: 10b1be32c5949ebc6a767e7a22cc4f4a61f8f33906a26da7ef386e7ac48a3833

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 cast.rs REL_PRIMARY_RULES 末尾追加亲属边证据规则（原字句全保留） | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-002 建边提示词入口同步：scan_core 7.1／update 规则7／refine 规则段／card_relations 补边规则与 REL_FILL_Q 规则6 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/card_relations.rs
- [x] T-003 补全与复核入口同步：REL_CLOSURE_Q／REL_VERIFY_Q／relation_audit 判据／prompt_graph RECONCILE_Q；全仓副本复查不漏口 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-004 merge.rs 新增静态守卫测试：逐入口生产段关键短语在位＋QCK-279 旧短语保留 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-005 回归：cargo test -p saobing-core 全绿、cargo fmt -p saobing-core --check、不动运行时逻辑与 merge 守卫 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/merge.rs
