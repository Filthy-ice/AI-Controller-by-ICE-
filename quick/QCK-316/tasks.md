Change: QCK-316
Version: v0.1
Spec-Hash: 9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js pw/em 两处 stage 模板 rail 内人名之前插 rail-mask 遮罩子层（inline height:${L.H}px），rail 零高度 sticky 口径不动 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 style.css 新增 pw/em 遮罩规则：position:absolute; left:0; top:0; width:100%; background:var(--panel) | controller | REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-003 applyPwZoom/applyEmZoom 在 rail.style.width 处同步遮罩 height=Math.round(h*z)+'px'（svg.dataset.h×z 同 stage 口径）；核验无别处重设 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 node 守卫 qck316-rail-mask.test.mjs 四组机械断言＋回归 node --test/cargo test workspace/fmt/build 全绿落 /tmp/qck316-*.log | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/qck316-rail-mask.test.mjs
