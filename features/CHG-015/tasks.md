Change: CHG-015
Version: v0.1
Spec-Hash: e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 势力面板拆两区块＋人物/势力/物品三面板头部按钮全图标化（暗态/禁用逻辑保留） | controller | REQ-001
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-002 fedges 行结构对齐：展开箭头＋依据展开区＋行尾删除图标（选中/双击钻取保留） | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-003 归属格图标前置不换行＋条件收紧、物品账本图标、人物包图标（弹框行为零改动） | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-004 回归（node --check＋脱敏单测＋cargo test --offline --workspace＋文字按钮残留 grep）＋提交推送（trailer：CHANGE-ID CHG-015@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/tests/chg015-logic.test.mjs
