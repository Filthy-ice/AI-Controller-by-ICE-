Change: QCK-296
Version: v0.1
Spec-Hash: 082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core：relations.rs 新增 NARRATION_CALL_WORDS 词表常量＋guard_edge_role_calls/guard_cast_role_calls 共用守卫 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/relations.rs, crates/saobing-core/src/cast.rs
- [x] T-002 core：守卫挂满八处 aa/ba 写盘/合并入口（union/apply_cast_patch/cast_scan/card_reconcile/backfill/fill保留环/infer落盘前/audit） | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/style/incremental.rs
- [x] T-003 core：NARRATION_CALL_PROMPT_RULE 通用口径句注入六个产出称呼的提示词（infer/fill/reconcile/update/scan/backfill） | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-004 测试：守卫单测＋存量自清用例＋include_str! 入口覆盖守卫测试 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-005 验收：cargo test --offline 全绿、fmt 零漂移、debug 构建、validate 离线+全量；不重启服务 | controller | REQ-005
  Code/Test: quick/QCK-296/spec.md
