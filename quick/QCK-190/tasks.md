Change: QCK-190
Version: v0.1
Spec-Hash: 92ad062adce90866fa2f0b22368ef3223e6823d52d08fd78df13f1b20235407f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 通用关系层类别相容性兜底 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/merge.rs
- [x] T-002 导入前复核已有关系表与证据规则强化 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/cast/relation_audit.rs
