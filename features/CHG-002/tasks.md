Change: CHG-002
Version: v0.2
Spec-Hash: fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 移除顶部重复的「进入这本书」按钮（其他按键不动） | controller | REQ-001
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-002 file_pick 命令与导入小说文件选择 | controller | REQ-002
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/src/main.rs, crates/saobing-app/app/app.js
- [x] T-003 人物表/关系表迁入小说工坊详情页子标签 | controller | REQ-003
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-004 语法检查、回归测试、实机目检 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/lib.rs, crates/saobing-core/src/novel/n14.rs
