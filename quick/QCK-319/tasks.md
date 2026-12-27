Change: QCK-319
Version: v0.1
Spec-Hash: 5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 style.css #em-graph/#pw-graph 容器 background var(--panel)→var(--map-rail)（A） | controller | REQ-001
  Code/Test: crates/saobing-app/app/style.css
- [x] T-002 两图 rail markup 加 pw/em-rail-head「人物」表头格＋CSS 新规则（B） | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-003 人名格改整泳道单元格：data-top/data-rowh＋inline top/height/width＋CSS 行框与 flex 口径（C） | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-004 applyEmZoom/applyPwZoom 同步扩展 head 与人名格几何，mask.style.height 计数仍恰 2（D） | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js
- [x] T-005 renderPowerDimsTable 末尾 5 行机械测量 maxHeight＋CSS thead sticky 实底规则（E） | controller | REQ-005
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-006 新增 qck319-frozen-col 守卫＋四处老守卫口径演进；回归 node/cargo/fmt/build 全绿落 /tmp/qck319-*.log（F） | controller | REQ-006
  Code/Test: crates/saobing-app/app/tests/qck319-frozen-col.test.mjs, crates/saobing-app/app/tests/qck316-rail-mask.test.mjs, crates/saobing-app/app/tests/chg023-emotion-map.test.mjs, crates/saobing-app/app/tests/chg024-power-system.test.mjs, crates/saobing-app/app/tests/csp-inline-style.test.mjs
