Change: QCK-304
Version: v0.1
Spec-Hash: b06213aaea2d366be43b3b74fdae2940042739e050e61b74a708dde398afc769

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 五表 change 处理器 trim 回写＋无实质改动不置脏（app.js） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 落盘载荷 trim 兜底核查（buildCastOut/buildFacOut/buildItemsOut） | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 验证：node --check＋cargo test --offline，登记 V-001（含人工核验点） | controller | REQ-001, REQ-002
  Code/Test: quick/QCK-304/evidence/0001-V-001.txt
- [x] T-004 提交并推送（trailer：CHANGE-ID QCK-304@v0.1＋Spec-SHA256） | controller | REQ-001, REQ-002
  Code/Test: quick/QCK-304/evidence/0001-V-001.txt
