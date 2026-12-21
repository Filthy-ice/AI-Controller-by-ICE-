Change: QCK-276
Version: v0.1
Spec-Hash: 7b019f48f2a22be262c4d6ca0b0e38ae87695c2cea1e5b3e6f86b87a6f384282

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 common.rs 三常量三层语义修正＋新增 PLAN/BLUEPRINT 口径版 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/common.rs
- [x] T-002 计划/蓝图链全链路注入＋临时状态卡第4条＋死规则口径限定 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n05/volume.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_memory_prompt.rs, crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/plan_state.rs
- [x] T-003 prompts.rs 注册 continuity_plan 占位符＋四模板占位符 | controller | REQ-004
  Code/Test: crates/saobing-core/src/prompts.rs, crates/saobing-core/src/prompt_defaults/plan_from_blueprint.md, crates/saobing-core/src/prompt_defaults/plan_calibrate.md, crates/saobing-core/src/prompt_defaults/detail_volume.md, crates/saobing-core/src/prompt_defaults/detail_volume_confirmed.md
- [x] T-004 豁免名单确认＋7 守卫测试与 n15/n16 旧断言更新＋回归收尾 | controller | REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/novel/common.rs, crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs
