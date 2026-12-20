Change: QCK-245
Version: v0.1
Spec-Hash: 424bc0376b16831e39cfc79a47aa6f27b74a77996cd6ce845802727255247e27

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端：缓存归属索引＋删书清缓存清账＋import_cache_info/import_cache_clear/delete_residue 三个 op＋单元测试 | controller | REQ-001, REQ-002, REQ-003, REQ-005
  Code/Test: crates/saobing-core/src/novel/n08/novel_import_cache.rs, crates/saobing-core/src/novel/n01.rs, crates/saobing-app/src/novel_ui.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n08/novel_extract_material.rs, crates/saobing-core/src/novel/n10.rs
- [x] T-002 前端：删书确认框清账＋连人物表一起删勾选、导入忽略缓存勾选、设置页导入缓存管理 | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-app/src/novel_ui.rs
