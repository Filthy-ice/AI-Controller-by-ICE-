Change: QCK-203
Version: v0.1
Spec-Hash: 49783d9a941d8066204b8137c0c27edb353d9e2718626d592ec3a4342b8f359c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 计划截断上限与缺章名补齐机 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n02.rs, crates/saobing-core/src/novel/n06/plan_audit.rs
- [x] T-002 导入计划生成失败自动回退分批续排 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs
