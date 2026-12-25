Change: QCK-305
Version: v0.1
Spec-Hash: 26982f5fe3a9b673b470a20b8cb3c876147b3a5c64631d4e57d24eada236b089

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js 闸名映射抽纯函数常量表（BEGIN-QCK305-LOGIC）＋checkImportGate 兜底 msg/announce 闸名改四闸 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 index.html nv-resume data-tip 覆盖四闸 | controller | REQ-002
  Code/Test: crates/saobing-app/app/index.html
- [x] T-003 前端其余闸名硬编码清查对齐（:3288 gates 说明＋注释），清单落 /tmp/qck305-guard.txt | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 新增 tests/qck305-labels.test.mjs（四 stage 闸名＋兜底文案与 core 逐字比对）＋node --check/node --test/cargo --offline 回归，登记 V-001 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/tests/qck305-labels.test.mjs
- [x] T-005 提交并推送（trailer：CHANGE-ID QCK-305@v0.1＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/app.js
