Change: QCK-281
Version: v0.1
Spec-Hash: c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js graph 分支：hasSecond 上移、预渲染 svgAll、嵌入 g-src hidden 双源图 div，#g_stage 初始第一关系图，尺寸/工具条/modal 不变 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 dialog.js graph_view 分支：删 window._castGraph/castGraphSvg/centerName/viewer 死引用，切换只取 .g-src[data-gsrc] 源图 innerHTML，缺源回退 old.innerHTML 绝不清空，glayer_btn/mermaid_all/aria-pressed 字面保留 | controller | REQ-002
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-003 回归全绿：node --check 两文件、cargo test --workspace（core 374/0、app 8/0）、build Finished、fmt 无输出、改动恰 app.js＋dialog.js | controller | REQ-003
  Code/Test: crates/saobing-app/app/dialog.js
