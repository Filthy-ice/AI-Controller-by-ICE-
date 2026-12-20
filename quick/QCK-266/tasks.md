Change: QCK-266
Version: v0.1
Spec-Hash: 4003673d1aa427985ce45f1b394256b5bfb7c43eb2d70c5b5da47481f00477ec

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 main.rs DialogState 增 footer_check 字段＋dialog_open 解析＋dialog_get 回传（第 1 步断点修正） | controller | REQ-004
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-002 app.js confirmDeleteBox 正文去内联框改 opts.footerCheck＋modal 透传 footerCheck | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 dialog.js boot 在 #dlg-btns 最左插入复选框＋collect 改 document 查询 | controller | REQ-001, REQ-003
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-004 style.css .modal-btns align-items:center＋底栏复选框 margin 顶最左（沿用现有色） | controller | REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-005 逐点守卫 grep＋干净全量回归 341 passed／fmt check／build Finished | controller | REQ-005
  Code/Test: crates/saobing-app/src/main.rs
