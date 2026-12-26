Change: CHG-024
Version: v0.1
Spec-Hash: 634e795260feda5439da37ccb73982b27f6d2dafe80e984628edd1989ee1a3a9

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A core n23 数据模型＋纯函数（path/empty/normalize/load/save/have/view/meta_sha/plan 指纹与材料）＋novel.rs 挂载 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n23.rs, crates/saobing-core/src/novel.rs
- [x] T-002 B 提取作业 power_extract 幂等门＋受控合并落盘＋power_dimensions 提议与确认机制 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n23.rs
- [x] T-003 提示词外置 power_extract/power_dimensions 注册＋脱敏默认模板＋power_arc_block | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/prompts.rs, crates/saobing-core/src/prompt_defaults/power_extract.md, crates/saobing-core/src/prompt_defaults/power_dimensions.md, crates/saobing-core/src/novel/n23.rs
- [x] T-004 C n14 write_chapter 注入 power_arc＋模板占位＋baseline 黄金守卫同步＋计划提示词 power_plan 产出要求 | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/n14.rs, crates/saobing-core/src/prompt_defaults/write_chapter.md, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n22.rs
- [x] T-005 D RPC novel_ui power 三处＋job 两分支＋确认回调；lib.rs 零改动 | controller | REQ-006
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-006 E Rust n23 内测试（normalize/load-save 备份/view 派生/have/幂等门/arc_block/plan 指纹） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n23.rs
- [x] T-007 F 前端实力子页签（index.html＋app.js 纯函数/渲染/编辑/自动提取＋图标化） | controller | REQ-006
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js, crates/saobing-app/app/style.css, crates/saobing-app/app/dialog.js
- [x] T-008 G node chg024-power-system.test.mjs 守卫＋三套回归 | controller | REQ-006
  Code/Test: crates/saobing-app/app/tests/chg024-power-system.test.mjs, crates/saobing-app/app/tests/chg023-emotion-map.test.mjs
