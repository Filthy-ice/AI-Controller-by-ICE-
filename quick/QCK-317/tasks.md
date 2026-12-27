Change: QCK-317
Version: v0.1
Spec-Hash: cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 style.css :root 加 --map-rail: #0e1728；html[data-theme="light"] 加 --map-rail: #ffffff | controller | REQ-001
  Code/Test: crates/saobing-app/app/style.css
- [x] T-002 style.css 遮罩规则与人名条规则 background: var(--panel) → var(--map-rail)，其余声明不动 | controller | REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-003 style.css #em-graph/#pw-graph 规则 padding: 8px 10px → 8px 0，其余声明不动 | controller | REQ-003
  Code/Test: crates/saobing-app/app/style.css
- [x] T-004 更新 qck316-rail-mask 守卫遮罩底色断言口径＋新增 qck317-rail-solid 守卫；回归 node/cargo/fmt/build 全绿落 /tmp/qck317-*.log | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/qck316-rail-mask.test.mjs, crates/saobing-app/app/tests/qck317-rail-solid.test.mjs, crates/saobing-app/app/tests/chg032-map-enhance.test.mjs
