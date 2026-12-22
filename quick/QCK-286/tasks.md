Change: QCK-286
Version: v0.1
Spec-Hash: df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js formBox 扩展（type:'switch'/tip/dep/第三参 boxOpts/初始高度按可见字段）＋导入表单字段重排与短标签+tip 改造 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-006
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 dialog.js runBuiltin 新增 mf_deps（data-dep 同步 hidden＋调 dialog_fit）；main.rs 新增 dialog_fit op（保持宽度、h clamp 300..1000）；collect 与提交映射不动 | controller | REQ-002, REQ-003, REQ-005, REQ-006
  Code/Test: crates/saobing-app/app/dialog.js, crates/saobing-app/src/main.rs
- [x] T-003 style.css 新增 .mf.switch 三条规则与 .mf[hidden] 最小守卫＋light 主题对应色；.sw 本体不改 | controller | REQ-001, REQ-005
  Code/Test: crates/saobing-app/app/style.css
- [x] T-004 验证：node --check、cargo build、静态 grep 证据、collect/映射未改守卫、单据门禁记录 | controller | REQ-003, REQ-005, REQ-006, REQ-007
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-app/app/style.css, crates/saobing-app/src/main.rs
