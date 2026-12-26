Change: CHG-026
Version: v0.1
Spec-Hash: 0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core n25 written_plan_material/fingerprint/apply/extract 提取作业＋幂等门＋novel.rs 挂载 | controller | REQ-001, REQ-002, REQ-006
  Code/Test: crates/saobing-core/src/novel/n25.rs, crates/saobing-core/src/novel.rs
- [x] T-002 导入收口尾巴挂钩 finish_segmented_import（guarded 不阻断，进度并入 0.93-0.97） | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-003 novel_ui novel_job written_plan_extract 分支（force 透传，不加 novel_sync 写口） | controller | REQ-004
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-004 提示词登记 written_plan_extract＋脱敏默认模板＋Rust 守卫（含导入挂钩/job 源码守卫） | controller | REQ-001, REQ-005, REQ-007
  Code/Test: crates/saobing-core/src/prompts.rs, crates/saobing-core/src/prompt_defaults/written_plan_extract.md, crates/saobing-core/src/novel/n25.rs
- [x] T-005 前端：章节计划工具条 written_fill 按钮＋确认弹框＋归档锁＋进度 toast（前端派） | controller | REQ-004, REQ-006
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-006 node 守卫 chg026-written-plan.test.mjs＋三套回归＋账本收口 VERIFIED（前端派） | controller | REQ-007
  Code/Test: crates/saobing-app/app/tests/chg026-written-plan.test.mjs
