Change: CHG-029
Version: v0.1
Spec-Hash: e32219d57263675f569d292f306251399a989cb179dfd2df26292a1998a32124

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 index.html 三顶层钮＋#nv-skill-view 承载面板（移出流程视图）＋style.css 语义变量块 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/style.css
- [x] T-002 app.js 三视图互斥显隐接线（setNvTopTab 三态/selectNvTopView/openBookDetail/loadNovel 守卫）＋renderSkillPanel 文案 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 功能对齐审计落盘＋dialog.js skill_pick 死分支删净（skill_edit 保留） | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-004 守卫测试更新（chg025 三钮/互斥/删净＋chg022 挂载位/对齐项）＋node 全套回归 | controller | REQ-005
  Code/Test: crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs, crates/saobing-app/app/tests/chg022-prompt-selfservice.test.mjs
