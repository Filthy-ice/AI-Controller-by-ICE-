Change: QCK-318
Version: v0.1
Spec-Hash: db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 main.rs：DialogState 增 loaded/prev_label/width/height；dialog_open 删关旧窗块与 show/place/present/focus，仅建窗＋set_icon | controller | REQ-001
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-002 main.rs：新命令 dialog_loaded（握手显示＋关 prev＋幂等） | controller | REQ-002
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-003 main.rs：新命令 dialog_rekick（!loaded 补救＋reload） | controller | REQ-003
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-004 main.rs：dialog_result 返回体增 loaded（含 !ready 分支） | controller | REQ-004
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-005 dialog.js：boot 第一条语句报 dialog_loaded（先于 dialog_get） | controller | REQ-005
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-006 app.js：modal 看门狗（2500ms rekick 一次＋6000ms 关窗 toast finish(null)） | controller | REQ-006
  Code/Test: crates/saobing-app/app/app.js
- [x] T-007 style.css：针对列 text-align: center＋.ibtn vertical-align: middle 新规则 | controller | REQ-007
  Code/Test: crates/saobing-app/app/style.css
- [x] T-008 新守卫 tests/qck318-dialog-load.test.mjs＋node/cargo/fmt/build 全量回归落 /tmp/qck318-*.log | controller | REQ-008
  Code/Test: crates/saobing-app/app/tests/qck318-dialog-load.test.mjs
