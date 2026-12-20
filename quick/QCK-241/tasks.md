Change: QCK-241
Version: v0.1
Spec-Hash: ac05c12f930455796c8c42b5632a613f8f02f5d63855d3e73862a1dcfeda8417

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 蓝图关键阶段按章号切片注入（首批/续排/细化）＋可选判定字段＋回退重试＋章级绑定规则与覆盖率守卫＋审计逐行回退 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/plan_volume.rs, crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n05/volume.rs, crates/saobing-core/src/novel/n06.rs, crates/saobing-core/src/prompt_defaults/plan_from_blueprint.md, crates/saobing-core/src/prompt_defaults/detail_volume.md, crates/saobing-core/src/prompt_defaults/detail_volume_confirmed.md
