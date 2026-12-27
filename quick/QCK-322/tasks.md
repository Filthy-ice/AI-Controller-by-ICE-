Change: QCK-322
Version: v0.1
Spec-Hash: 937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js:7800 saveCast 成功路径改块状＋args.fac 归属内存回填（castFacDerived/castFacEvents/castFacWarnings/castPeople[].affil＋renderCastEditors） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 新守卫 tests/qck-affil-residual.test.mjs 六组源级断言（夹具脱敏） | controller | REQ-002
  Code/Test: crates/saobing-app/app/tests/qck-affil-residual.test.mjs
- [x] T-003 全量回归：node --test／cargo test --workspace --offline／fmt --check／build --offline 重嵌 | controller | REQ-003
  Code/Test: crates/saobing-app/app/tests/qck-affil-residual.test.mjs
