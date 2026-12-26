Change: CHG-020
Version: v0.1
Spec-Hash: 9b6efd75c135c769e53b3936ab939d920a0a10409b6d4399907c38d508afb470

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A novel_detail written_rows 过滤＋返回字段 | controller | REQ-001
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-002 B core 分镜摘要函数 novel_storyboard_summaries＋只读 RPC storyboard_summaries | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 C 前端 7 列渲染＋两级数据＋按书缓存与三处失效＋表头 | controller | REQ-004
  Code/Test: crates/saobing-app/app/index.html
- [x] T-004 D 测试：core 行为/node 单测/源码守卫/既有断言同步 | controller | REQ-002, REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/tests/chg020-chapter-break.test.mjs
