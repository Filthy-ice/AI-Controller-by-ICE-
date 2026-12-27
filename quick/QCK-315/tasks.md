Change: QCK-315
Version: v0.1
Spec-Hash: e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app.js pw/em 两处 rail 模板 height:${L.H}px 改 height:0（width 保留）；style.css 名栏 sticky 规则去 top:0；核验 zoom 函数不重设 rail height | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-002 pw/em 轴线 x1=L.left-10 改 x1=L.left，全文件无 L.left - 10 残留 | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 style.css 表容器规则改 flex:0 0 auto; min-height:0; max-height:40vh; overflow:auto，压缩量让给地图区（既有 flex 链不动） | controller | REQ-003
  Code/Test: crates/saobing-app/app/style.css
- [x] T-004 node 守卫 qck315-rail-zero-height.test.mjs 四组机械断言＋回归 node --test/cargo test workspace/fmt/build 全绿落 /tmp/qck315-*.log | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/qck315-rail-zero-height.test.mjs
