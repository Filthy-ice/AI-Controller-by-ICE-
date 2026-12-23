Change: QCK-292
Version: v0.1
Spec-Hash: 07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 calls.rs 两口额度：REL_CLOSURE_Q 8192→12288、REL_VERIFY_Q 4096→8192，fill_calls 16384 不动 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/calls.rs
- [x] T-002 relations.rs REL_FILL_Q max_tok 公式整体加 novel::THINK_TOKENS，1024 两口不动 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/relations.rs
- [x] T-003 refine.rs 两口额度 8192→12288（修正/完善），补空称呼 .min(8192) 不动 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/refine.rs
- [x] T-004 merge.rs 新增 qck292_think_budget_guard 守卫（生产段字面计数），QCK-279/290/291 守卫不动 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-005 回归：cargo fmt --all 零漂移、cargo test --workspace 0 失败、debug build、release build 日志落 /tmp | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/merge.rs
