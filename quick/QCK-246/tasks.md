Change: QCK-246
Version: v0.1
Spec-Hash: a3314a900e4a2de50a5582445e9b01e46c6285306434b029432849f92ddf4f37

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 实现：读盘口拆 root＋运行期读开关与 RAII 守卫；三处命中登记归属；novel_import 第 15 参 no_cache 与 novel_ui 透传；前端 nocache args 与文案；四条单测 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/novel_import_cache.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n08/novel_extract_material.rs, crates/saobing-core/src/novel/n10.rs, crates/saobing-app/src/novel_ui.rs, crates/saobing-app/app/app.js
- [x] T-002 离线回归与门禁：cargo test/build --offline、cargo fmt --check、node --check、静态自检（只打临时目录） | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/novel_import_cache.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n08/novel_extract_material.rs, crates/saobing-core/src/novel/n10.rs, crates/saobing-app/src/novel_ui.rs, crates/saobing-app/app/app.js
