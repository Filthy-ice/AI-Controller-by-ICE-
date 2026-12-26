Change: CHG-025
Version: v0.1
Spec-Hash: 6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core n24 PIPELINE 登记表＋pipeline_view 只读投影＋novel.rs 挂载 | controller | REQ-001, REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/novel/n24.rs, crates/saobing-core/src/novel.rs
- [x] T-002 novel_ui novel_detail 加 pipeline 只读字段（无 sync 写口无 job） | controller | REQ-001
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 前端流程子页签：渲染/拖拽记忆/重置/弹框双入口/图标化/样式外置 | controller | REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-004 Rust/node 守卫与三套回归 | controller | REQ-005
  Code/Test: crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs, crates/saobing-core/src/novel/n24.rs
