Change: CHG-006
Version: v0.1
Spec-Hash: f352c4880ba60f1d885c313769900e93318f6079423b8d75a3c0979a133312c4

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 导入是否续写：UI 复选 + 后端 cont 参数 + prompt/不续写模板 | controller | REQ-001, REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/lib.rs, crates/saobing-core/src/novel/n08.rs, crates/saobing-core/src/novel/n06.rs
- [x] T-002 章节计划写计划全文：core plan_set_text + sync op + UI 按钮 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n05.rs, crates/saobing-app/src/lib.rs, crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-003 单测与回归验证 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n05.rs, crates/saobing-core/src/novel/n06.rs
