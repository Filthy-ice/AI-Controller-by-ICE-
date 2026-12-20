Change: QCK-263
Version: v0.1
Spec-Hash: 2dba27babce2fe98af443d1f3ca260784eb3bcb9730d5f1b9dfab514d29e5c10

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 阶段切片 hard 抬头注入「阶段→章号」映射表＋BLUEPRINT_STAGE_RANGE_RULE 区间硬规则 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs
- [x] T-002 首批计划／续排本批／细化本卷三入口 prompt 各带同一句阶段映射硬规则引用 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n05/volume.rs
- [x] T-003 prior_plan_facts 窗口外既定事实块纯函数＋核查接线与判定条 5（跨阶段复述错置／窗口外不算漏） | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-004 本单第 1 步修正：既定事实块只收行首「第N章」行（lead_num 不动）＋卷行两例脱敏测试 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-005 守卫用例接线断言＋干净全量回归 341 passed／fmt check／build Finished | controller | REQ-006
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs
