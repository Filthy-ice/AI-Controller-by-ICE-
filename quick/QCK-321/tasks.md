Change: QCK-321
Version: v0.1
Spec-Hash: e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 删展示层入口与状态：index.html:370 按钮＋app.js:225 BTN_META 'nvplan:written' 键＋:546/:2729 nvPlanShowWritten（A/B/C） | controller | REQ-001
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-002 renderNvPlanRows 恒未写视图：删 wbtn 块/视图三元/空态三元/view 变量，filter 恒 !r.written，note 改定稿措辞（D） | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 删 onNvPlanAct op==='written' 分支＋归档白名单改 ['health','view']（E/F） | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 新守卫 tests/qck321-plan-written-hidden.test.mjs 六组＋chg026:92 口径演进＋全量回归（node/cargo/fmt/build）（G/H） | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/qck321-plan-written-hidden.test.mjs, crates/saobing-app/app/tests/chg026-written-plan.test.mjs
