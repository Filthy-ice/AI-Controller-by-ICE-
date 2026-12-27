Change: QCK-320
Version: v0.1
Spec-Hash: 0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 style.css 两图 .lit rect stroke var(--warn)＋stroke-width:1.6、.lit head fill var(--warn)，current/locked/seq 不动（A） | controller | REQ-001
  Code/Test: crates/saobing-app/app/style.css
- [x] T-002 app.js 两 render 泳道连线改按 x 排序相邻卡逐段，双端 lit||current→litline；style.css 新增 litline 规则（B） | controller | REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-003 index.html em:319/pw:337 hint 改金黄措辞，各留原句尾词（C） | controller | REQ-003
  Code/Test: crates/saobing-app/app/index.html
- [x] T-004 新守卫 tests/qck320-lit-gold.test.mjs＋全量回归（node/cargo/fmt/build）（D） | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/qck320-lit-gold.test.mjs
