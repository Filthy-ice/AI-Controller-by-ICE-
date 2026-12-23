Change: QCK-291
Version: v0.1
Spec-Hash: fcaf2531231b80c04e29ab9618ac2d80d7e4b04c410773b515dc86ede0baeec7

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 prompt_graph.rs 新增 semantic_opts_think 与 chat_plain_think 辅助，semantic_opts/chat_plain 本体不动 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-002 白名单 8 落点开本地思考：update 写章更新、RECONCILE_Q、refine 两口、relation_audit 逐边、calls 闭口/核对、relations 补关系；其余口不动，无 budget 替换点 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/relations.rs
- [x] T-003 merge.rs 新增 qck291_think_opts_guard 守卫（辅助函数取值＋生产段开/关字面计数），QCK-279/290 守卫不动 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-004 回归：cargo fmt --all 零漂移、cargo test --workspace 0 失败、debug build、release build 日志落 /tmp | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
