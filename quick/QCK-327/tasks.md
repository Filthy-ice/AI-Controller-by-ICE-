Change: QCK-327
Version: v0.1
Spec-Hash: c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js 弹窗表格加第 10 列「操作」：thead 加列＋行模板加 data-pdim-del × 删行按钮（ibtn-danger/pw-rowbtns 惯例，tip 文案按 design 成稿逐字），ICONS.del 复用 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 dialog.js power_dims 脚本块：body 级 [data-pdim-del] 事件委托（closest tr[data-pdim-row]，先移除其后紧邻 .pdim-tg-panel 再移除行，未命中无操作），openPanel cell.colSpan 9→10；pdim_add 克隆逻辑零改动 | controller | REQ-001
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-003 收集与弃用零改动＋测试同步：dialog.js:230-249 收集器 diff 为零（git diff 自查）；chg032-power-dims.test.mjs 结构断言同步；新增 tests/qck327-pdim-rowdel.test.mjs 脱敏源码文本级断言（按钮/表头列/委托/面板连带/colSpan=10/收集器三关键行/pdim_add 原样） | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/tests/qck327-pdim-rowdel.test.mjs
- [x] T-004 回归：node --test tests/*.test.mjs（基线 254＋新增全绿）、cargo test --workspace --offline 660/0/1、cargo fmt --check 零、cargo build --offline exit0（brotli 重嵌）；日志落 /tmp/qck327-*.log | controller | REQ-004
  Code/Test: crates/saobing-app/app/dialog.js
