Change: CHG-032
Version: v0.1
Spec-Hash: 318687a034f233055810e07311d1b67d488a82d39ca49bffa2f0807f0a68f6d9

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A1-A4 共享地图渲染增强（fitSvgText/固定名栏/行隔离/滚轮双向/表高限幅）＋node 守卫 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css, crates/saobing-app/app/index.html, crates/saobing-app/app/tests/chg032-map-enhance.test.mjs
- [x] T-002 A5 两图机械排序（rankPerson/factionRank/pwSortEntities/emSortLines＋cast 缓存）＋node 守卫 | controller | REQ-005
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/tests/chg032-map-enhance.test.mjs
- [x] T-003 B1-B3 ID 独立列＋确认弹窗加行＋针对选择器（前端）＋node 守卫 | controller | REQ-006, REQ-007, REQ-008
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-app/app/index.html, crates/saobing-app/app/style.css, crates/saobing-app/app/tests/chg032-power-dims.test.mjs
- [x] T-004 B4-B7 targets 数据结构＋材料/规则注入＋归一限定闸＋指纹＋保存预检（后端＋prompts）＋Rust 守卫 | controller | REQ-009, REQ-010
  Code/Test: crates/saobing-core/src/novel/n23.rs, crates/saobing-core/src/prompt_defaults/power_extract.md, crates/saobing-app/app/app.js
- [x] T-005 全量回归（build/test/fmt/node）＋证据汇总 | controller | REQ-011
  Code/Test: crates/saobing-core/src/novel/n23.rs, crates/saobing-app/app/app.js
