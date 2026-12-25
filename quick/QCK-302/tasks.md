Change: QCK-302
Version: v0.1
Spec-Hash: bddf216262abae309a7487d6bad6561398a42660b08d646b6ac95829802d71cb

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 castBook 归属标记＋子标签守卫＋开书重载守卫（app.js） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 needCastReload 纯逻辑标记块＋脱敏单测（app.js/tests） | controller | REQ-002, REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/tests/qck302-logic.test.mjs
- [x] T-003 回归验证：node --check＋node --test＋cargo test --offline，登记 V-001 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: quick/QCK-302/evidence/0001-V-001.txt
- [x] T-004 提交并推送（trailer：CHANGE-ID QCK-302@v0.1＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: quick/QCK-302/evidence/0001-V-001.txt
