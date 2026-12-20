Change: QCK-271
Version: v0.1
Spec-Hash: afa486e241972ee1b0ce4c23fee91dd98928d25a721e855dab298e42758d30f6

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 共享常量与蓝图切片/临时状态卡/首批时间措辞（blueprint_stage.rs／plan_state.rs／n01.rs） | controller | REQ-001, REQ-003, REQ-005
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/n01.rs
- [x] T-002 生成与核查接线时间/窗口外规则＋C 核查改写行数落 act_log（plan_audit.rs／novel_archive_path.rs／novel_extend_outline.rs／n14/draft.rs／n03.rs／n05/volume.rs） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-006, REQ-007
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n14/draft.rs, crates/saobing-core/src/novel/n03.rs, crates/saobing-core/src/novel/n05/volume.rs
- [x] T-003 回归构建空闲重启（fmt/test 348/build Finished／__ping__ ok／job busy:false） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs
