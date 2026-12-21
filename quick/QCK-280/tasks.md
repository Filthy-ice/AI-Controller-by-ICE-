Change: QCK-280
Version: v0.1
Spec-Hash: a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 主行只渲染 ▶/▼ 展开按钮、删除主行 addBtn、人名格 has-lead 恢复单前置不被挤 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 展开区先子行后沉底提示行（cast-addrow/colspan=6/＋/cast-addhint）、表头保持 6 列无操作列、CSS 选择器泛化＋新增 addrow/addhint | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css, crates/saobing-app/app/index.html
- [x] T-003 提示行＋handler 保留 QCK-279 行为契约（规范方向建更高层边 min(maxLayer+1,3)、展开、置脏、聚焦 rel），提示行无 data-ei 不被数据操作命中 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 回归全绿：node --check app.js/dialog.js、cargo test --workspace（core 374/0、app 8/0）、build Finished、fmt 无输出、改动恰两文件 | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
