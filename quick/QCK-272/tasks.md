Change: QCK-272
Version: v0.1
Spec-Hash: d7627b5a67f17cc48faf7294d4ec792d230b05fca643b088d6d5a22472f2666b

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 生理相容规则文本三处注入＋两道校对 act_log 取证（novel_archive_path.rs／novel_memory_prompt.rs） | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_memory_prompt.rs
- [x] T-002 导入与开书两道校对顺序对调＋重导入保留分支接人物事实校对（import_plan_judged_finished.rs／novel_create.rs） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs, crates/saobing-core/src/novel/n06/novel_create.rs
- [x] T-003 源码守卫测试（顺序/保留分支/规则短句/取证文案）＋全量回归构建格式化 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs
