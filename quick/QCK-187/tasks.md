Change: QCK-187
Version: v0.1
Spec-Hash: 7244dcc50eb95ccb38f01646c20c8d04c9f8c0fe8d61085358a6930cd2878387

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 夫妻与父母子女关系互斥兜底与提示词 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relation_audit.rs
- [x] T-002 未完成导入与空壳直接彻底删除 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/novel_cleanup_partial.rs, crates/saobing-core/src/novel/n06/novel_drop_empty_book.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
