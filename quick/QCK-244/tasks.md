Change: QCK-244
Version: v0.1
Spec-Hash: ae5532b55607125884ccbdc59856bf6625e28c3beff3a69cae75ff5a789383c6

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端：字面年龄形式补全（周岁/年方/年满/年仅/年已）＋定位候选同步＋单元测试 | controller | REQ-001, REQ-004
  Code/Test: crates/saobing-core/src/cast/age.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast.rs
- [x] T-002 前端：人物子页两颗图标按钮挂 cast_age_recheck/cast_reextract，蓝图保存后自动复核并延后校准确认框 | controller | REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html
