Change: QCK-308
Version: v0.1
Spec-Hash: c2c8179d0b2a075d61ffe12a6f49cd5bc60c335192d655f2ffb5d7a2164c5436

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js：applyIconButtons 选择器/key 数组扩 nvtl/nvem＋BTN_META 新增八条（nvtl:add/save/rebuild/plan/refresh、nvem:extract/save/refresh） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 app.js 时间线/情感线行模板 全/删→ibtn＋ICONS.view/del（data-* 保留）＋style.css 删 .tl-rowview 规则、增 #em-table .em-rowbtns | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-003 app.js 弹窗按钮图标化：归档回档 snapback、cfnew/cinew snap、of-add plus（data-*/id 保留） | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 app.js 图工具条 fit/reset/focus/layer 图标化＋dialog.js updateFocusBtn/glayerBtn 状态改写去 textContent（图标恒定，只换 title/aria-label/data-tip/.on） | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js
- [x] T-005 新增 tests/qck308-nv-icon-buttons.test.mjs 守卫＋node/cargo/fmt 回归全绿 | controller | REQ-005
  Code/Test: crates/saobing-app/app/tests/qck308-nv-icon-buttons.test.mjs
