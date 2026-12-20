Change: QCK-274
Version: v0.1
Spec-Hash: 54dac255949c63260ff90e7d00c414e7dc458db1b9185b9510e1858365e72874

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 成长条章号锚点：记忆提示词拆段硬规则＋蓝图人物事实校对规则4补锚点 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/novel_memory_prompt.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-002 成长块窗口机械裁剪＋GrowthWindowStats 统计记 act_log＋接四个生产切片入口 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/plan_volume.rs, crates/saobing-core/src/novel/n05/volume.rs
- [x] T-003 人物表临时副本：纯内存初始化＋年龄补丁机械合并单调守卫＋喂生成与两道校对 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/novel/rt.rs
- [x] T-004 导入收口全量临时件清理：三成功收口＋失败取消保留＋重读中性措辞 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/plan_chunk.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs, crates/saobing-core/src/novel/n05/plan_clean.rs
- [x] T-005 收尾：cargo fmt edition 2024 归一＋workspace 回归与构建全绿 | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/rt.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/novel/n06/blueprint_stage.rs
