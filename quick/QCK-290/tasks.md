Change: QCK-290
Version: v0.1
Spec-Hash: 3052607c7b06e3423dffa52e6cf4fac0c1b70471af79072f9744a0af28dc4b49

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 cast.rs REL_PRIMARY_RULES 追加 S2（种类句末）与 S1（常理互斥句前），其余逐字不动 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-002 四内联口同步：REL_CLOSURE_Q 插 S2＋S1，REL_VERIFY_Q/CARD_REL_Q/REL_FILL_Q 各插 S1 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/card_relations.rs
- [x] T-003 merge.rs QCK-289 守卫扩展 S1/S2 在位断言；QCK-279 守卫不动 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-004 回归：cargo fmt --all、cargo test --workspace 0 失败、cargo build，日志落 /tmp | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
