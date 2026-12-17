Change: CHG-007
Version: v0.1
Spec-Hash: dfee0242eae8fec42508181fca3c7363b9b1537cc0140765632ff9de12228b40

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 cast_update 补丁式更新（提示词+apply_cast_patch+替换逐章扫描） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-002 人物表性别字段：核心/提示词/并组/状态卡补齐 + UI 性别列 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-app/app/index.html, crates/saobing-app/app/app.js
- [x] T-003 单测（补丁合并/去重/别名归并/性别/并组标准名）+ 回归 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/cast.rs
