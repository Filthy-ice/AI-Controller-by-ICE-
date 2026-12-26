Change: QCK-309
Version: v0.1
Spec-Hash: 04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 index.html 删除内联 style 块（原 7-38 行），块内 30 行逐字节外移至 style.css 末尾（追加前空一行） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/style.css
- [x] T-002 新增 app/tests/csp-inline-style.test.mjs 三支源码守卫＋chg023 内联样式守卫最小同步至 style.css | controller | REQ-003
  Code/Test: crates/saobing-app/app/tests/csp-inline-style.test.mjs, crates/saobing-app/app/tests/chg023-emotion-map.test.mjs
- [x] T-003 零 CSP/JS/Rust 改动核验＋node --test 回归全绿（94 基线＋3 新增） | controller | REQ-004
  Code/Test: crates/saobing-app/app/tests/csp-inline-style.test.mjs
