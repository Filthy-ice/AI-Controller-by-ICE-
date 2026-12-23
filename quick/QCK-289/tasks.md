Change: QCK-289
Version: v0.2
Spec-Hash: bdc0942f35ace058066e464343a9588b1ea1662a13b13705139bd028de43295b

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 git apply -R 反转 QCK-288 cast 提示词 hunks 与 merge.rs 守卫测试，逐字对照 cfa7336^ | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-002 cast.rs REL_PRIMARY_RULES 末尾追加第二层种类互斥新规则（QCK-279 字句全保留） | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-003 calls.rs REL_CLOSURE_Q/REL_VERIFY_Q 内联同步新语义；六口注入链逐口核对；全仓副本复查不漏口 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-004 merge.rs 删除 QCK-288 守卫测试并新增 QCK-289 脱敏静态守卫测试 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-005 回归：cargo fmt --all、cargo test --workspace 0 失败、cargo build，日志落 /tmp | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/merge.rs
