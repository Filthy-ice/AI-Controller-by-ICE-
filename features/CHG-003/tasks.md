Change: CHG-003
Version: v0.1
Spec-Hash: 6e8fe236f5839dbfbe18d024fb839da91117e7b9ca2ee6851e6f8dcb85709e8e

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 人物表子标签去书单、按当前书定位、清空提示与删表不跳页 | controller | REQ-001
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-002 两表全宽完整显示 + 主窗口最小尺寸 1100×700 | controller | REQ-002
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/tauri.conf.json
- [x] T-003 novel_view 补 has_cards/has_cast + 作品列表两列 | controller | REQ-003
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/app/app.js, crates/saobing-app/app/index.html
- [x] T-004 语法检查、回归测试与实机目检 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/lib.rs
