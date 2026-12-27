Change: QCK-324
Version: v0.1
Spec-Hash: 56673ccf550aa78c32814225dbea30313a9f273b40f984b56f41209acf5d1a59

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A1 十组死函数/常量/静态删除（逐条 re-grep 零引用后落盘；REL_CLOSURE_Q/REL_VERIFY_Q/last_engine 不动） | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relations.rs, crates/saobing-core/src/novel/n05.rs, crates/saobing-core/src/novel/n06.rs, crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n20.rs, crates/saobing-core/src/style/entries.rs, crates/saobing-core/src/style/harvest.rs, crates/saobing-core/src/cast/merge.rs
- [x] T-002 A2 cargo check unused imports 逐行删除 | controller | REQ-002
  Code/Test: crates/saobing-core/src/comfy.rs, crates/saobing-core/src/opencode.rs, crates/saobing-core/src/novel/n03.rs, crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n05.rs, crates/saobing-core/src/novel/n06.rs, crates/saobing-core/src/novel/n07.rs, crates/saobing-core/src/novel/n10.rs, crates/saobing-core/src/novel/n11.rs, crates/saobing-core/src/novel/n12.rs, crates/saobing-core/src/novel/n13.rs, crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n18.rs
- [x] T-003 A3 unused 变量/累加器删除（解构改 _okt；last_engine 保留） | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs, crates/saobing-core/src/cast/reconcile.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/workshop.rs, crates/saobing-app/src/novel_ui.rs
- [x] T-004 A4 九处 unnecessary mut 去除 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs, crates/saobing-core/src/novel/n14.rs, crates/saobing-core/src/novel/n17/novel_clean_then_append.rs, crates/saobing-core/src/novel/n23.rs, crates/saobing-app/src/lib.rs
- [x] T-005 C1/C2/C3/C4/C6 死分支与过期标记清理 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/relations.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/novel/n14/draft.rs, crates/saobing-app/app/app.js
