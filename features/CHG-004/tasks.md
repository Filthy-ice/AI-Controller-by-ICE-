Change: CHG-004
Version: v0.3
Spec-Hash: 1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端导出多格式与按章拆分（n08.rs + lib.rs） | controller | REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08.rs, crates/saobing-app/src/lib.rs
- [x] T-002 导出弹框格式/拆分选择 + 文件夹选择（app.js + file_pick dir） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/lib.rs
- [x] T-003 验证：语法/回归/真实书导出各格式与 ZIP 校验 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08.rs, crates/saobing-app/app/app.js
