Change: CHG-023
Version: v0.1
Spec-Hash: cb2fd29bbae4dc648e0dbd4893bac2ea69b1c15ffa30fc62adc23e898aafb977

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A core n22 情感线模块（path/empty/normalize/load/save/view/meta_sha/extract/arc_block）＋novel.rs 挂载 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel.rs
- [x] T-002 B 提示词外置：emotion_extract 注册＋默认模板；write_chapter optional emotion_arc＋模板占位 | controller | REQ-002, REQ-004
  Code/Test: crates/saobing-core/src/prompt_defaults/write_chapter.md
- [x] T-003 C RPC：novel_detail emotion＋novel_sync emotion_get/save＋emotion_get 白名单＋novel_job emotion_extract | controller | REQ-003
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-004 D 写章注入：n14 emotion_blk＋render vars emotion_arc | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n14.rs
- [x] T-005 E-Rust 测试：normalize/点亮派生/备份/幂等门/arc_block/golden 字节等价/提示词守卫 | controller | REQ-005
  Code/Test: crates/saobing-core/src/prompt_defaults/write_chapter.baseline.txt
- [x] T-006 F 前端情感线子页签（图×表双视图/序号对齐/可编辑表格/提取按钮） | controller | REQ-003
  Code/Test: crates/saobing-app/app/index.html
- [x] T-007 E-node 前端守卫单测 chg023-emotion-map.test.mjs | controller | REQ-005
  Code/Test: crates/saobing-app/app/tests/chg023-emotion-map.test.mjs
