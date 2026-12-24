Change: QCK-300
Version: v0.1
Spec-Hash: 20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 保存按钮按表名后置＋按脏亮灭＋建表按钮暗态（index.html/app.js/style.css） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-002 回归验证：node --check＋cargo test --offline --workspace，登记 V-001 证据 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 提交并推送（trailer：CHANGE-ID QCK-300@版本＋Spec-SHA256） | controller | REQ-001, REQ-002
  Code/Test: quick/QCK-300/evidence/0003-V-001.txt, quick/QCK-300/evidence/0004-V-002.txt
