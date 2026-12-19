Change: QCK-182
Version: v0.1
Spec-Hash: 38b0da499b5b7f164b7fd0a2016e08b603b9e336d7f4eaddaa60aca71226118f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 人物年龄/阶段常识规则与审查上下文 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-002 作者卷数优先与计划模板分卷修正 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n01.rs, crates/saobing-core/src/novel/n06/plan_volume.rs
- [x] T-003 分批计划只注入当前卷蓝图分支与审查输出规范化 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/plan_volume.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/plan_audit.rs
