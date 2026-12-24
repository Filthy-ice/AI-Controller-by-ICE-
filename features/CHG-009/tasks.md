Change: CHG-009
Version: v0.1
Spec-Hash: 87718b2628cc67da7e9fc6db23a29a2df3615755c73f86609ed2288ce5863950

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 技法卡存储层：SUB_TECH/load_tech/save_tech/回收站留底＋隔离单测 | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/style/base.rs, crates/saobing-core/src/style/entries.rs
- [x] T-002 tech_pass：章级完成自动触发＋提示词/解析/分批合并＋失败不落盘 | controller | REQ-002, REQ-003, REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/style/harvest.rs
- [x] T-003 RPC 白名单＋文笔库页两标签 UI（列表/搜索/删除/重提按钮按标签切源） | controller | REQ-001
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/src/style_ui.rs, crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-004 全量回归（cargo test＋node --check）＋提交推送（trailer：CHANGE-ID CHG-009@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/src/style_ui.rs, crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [ ] T-005 实机：测试专用书跑整书 pass＋页面目检，另按会话授权 | controller | REQ-002, REQ-001
