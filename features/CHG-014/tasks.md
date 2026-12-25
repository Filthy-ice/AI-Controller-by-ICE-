Change: CHG-014
Version: v0.1
Spec-Hash: 1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 自动保存调度器＋全部置脏入口接入（setter/note 脏旗/守卫自查 grep） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 保存反馈状态文案（syncCastSaveStatus＋data-caststatus span＋失败路径） | controller | REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-003 移除四处 [data-castsave] 按钮，保存点/还原语义保持 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 回归（node --check＋脱敏单测＋cargo test --offline --workspace）＋提交推送（trailer：CHANGE-ID CHG-014@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/tests/chg014-logic.test.mjs
