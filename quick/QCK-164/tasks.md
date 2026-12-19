Change: QCK-164
Version: v0.1
Spec-Hash: 71d413467a5cb58c28afac453594c6b25e169790324f1949b4cbe60f2d65d6d2

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 实现程序托管章节计划分段写入工具 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/plan_chunk.rs, crates/saobing-core/src/novel/n06.rs
- [x] T-002 章节计划自动分批续排到总章数并接入口 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-app/src/novel_ui.rs, crates/saobing-app/app/app.js
