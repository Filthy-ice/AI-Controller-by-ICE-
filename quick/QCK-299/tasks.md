Change: QCK-299
Version: v0.1
Spec-Hash: 62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 势力面板搬为同级页签：index.html 子页签＋pane 剪切搬家，app.js showSub 挂钩/脏守卫/双击跳转拆分 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-002 回归收口与证据：node --check、全量 cargo test、sdd 证据入账、提交推送（trailer 带 QCK-299@v0.1 与 Spec-SHA256） | controller | REQ-004
  Code/Test: quick/QCK-299/evidence/0001-V-001.txt, quick/QCK-299/evidence/0002-V-002.txt
