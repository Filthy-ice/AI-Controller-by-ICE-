Change: QCK-194
Version: v0.1
Spec-Hash: c385d3d30ad421d693c2f832e464c39b683521da1c335bc9b84c0f0af2100fe6

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 作者明确分卷解析与直接采用 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/plan_volume.rs
- [x] T-002 按全卷划分逐卷校验事件归属 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs
