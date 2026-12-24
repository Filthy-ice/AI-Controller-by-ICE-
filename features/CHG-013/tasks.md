Change: CHG-013
Version: v0.1
Spec-Hash: 825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 势力关系图入口与渲染（节点/关系边/上级链边型＋空表暗态） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/dialog.js
- [x] T-002 双击钻取：归属过滤＋过滤条清除＋过滤态行操作禁用＋脱敏单测 | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/dialog.js, crates/saobing-app/app/tests/chg013-logic.test.mjs
- [x] T-003 身份排序主角前置（词表块＋n 降序稳定排序＋置脏不自动落盘）＋脱敏单测 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/tests/chg013-logic.test.mjs
- [x] T-004 回归（node --check＋cargo test）＋提交推送（trailer：CHANGE-ID CHG-013@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js
