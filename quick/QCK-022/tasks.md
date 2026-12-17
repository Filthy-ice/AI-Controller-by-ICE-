Change: QCK-022
Version: v0.1
Spec-Hash: ca1e48f6364f364d9e3a0d5c55c36a0555d88ce3b4594f8c7d664958265d32ae

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端：plan_volumes 解析 + plan_full_save 替换全书计划段 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n05.rs, crates/saobing-app/src/lib.rs
- [x] T-002 前端：全书计划表单弹框（自动区间/默认值/增删卷）与保存 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/dialog.js, crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/style.css
- [x] T-003 单测/语法检查/回归 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n05.rs, crates/saobing-app/app/dialog.js
