Change: CHG-022
Version: v0.1
Spec-Hash: 8d3d000154a713f560741e21e35d1a23b00ea2d5d5e23d00ce92d163d0b0c8a9

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A prompts.rs 机制扩展（三字段/两档校验/render 并入/list_files/释义/preview+reset_file） | controller | REQ-001
  Code/Test: crates/saobing-core/src/prompts.rs
- [x] T-002 A7/A8 foreshadow_ledger 注册＋默认模板＋B 试点改线＋E2 黄金回归＋E3 守卫 | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/prompts.rs, crates/saobing-core/src/prompt_defaults/foreshadow_ledger.md, crates/saobing-core/src/novel/n08/novel_ledger_cards.rs
- [x] T-003 C novel_prompt_preview/reset RPC（novel_ui.rs＋lib.rs dispatch） | controller | REQ-004
  Code/Test: crates/saobing-app/src/novel_ui.rs, crates/saobing-app/src/lib.rs
- [x] T-004 D 面板骨架（app.js 类别列＋编辑器入口＋只读预览面板／dialog.js 两段 wiring） | controller | REQ-005
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js
- [x] T-005 E4 node 守卫单测＋E5 全量回归与门禁 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
  Code/Test: crates/saobing-app/app/tests/chg022-prompt-selfservice.test.mjs, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/novel/n09.rs
