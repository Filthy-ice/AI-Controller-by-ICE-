Change: QCK-260
Version: v0.1
Spec-Hash: 8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 扫描认人改按 name∪别称（person_idx_by_name_or_alias）＋归属调用点与用例 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-002 收尾按别称机械预并组＋并组日志 kind 按 style_root 路径组件区分（本单修正） | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-003 cast_merge 组内年龄单独选优 pick_group_age | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-004 复合名剥括号尾注归一 strip_name_paren＋cast_merge 三处接线 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-005 首写年龄同规则存字面依据 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/age.rs
- [x] T-006 年龄复核 ≤3 轮重试：带上轮原因与上轮输出片段，末轮汇报原因 | controller | REQ-006
  Code/Test: crates/saobing-core/src/cast/update.rs
- [x] T-007 复核资料源加原书机械定位年龄句 locate_age_sentences＋__SRC__ 注入与逐字校验三源 | controller | REQ-007
  Code/Test: crates/saobing-core/src/cast/update.rs
- [x] T-008 写章后 reconcile 年龄推进后补 novel_cast_recheck_ages 复核 | controller | REQ-008
  Code/Test: crates/saobing-core/src/cast/update.rs
- [x] T-009 明写无字面依据自愈 cast_age_demote_unsupported＋扫描收尾回存 | controller | REQ-009
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-010 计划事实块按窗末章故事日 win_end_no＋写章图谱末章＋1 故事日＋导入收口 cast_age_sync_book 打锚 | controller | REQ-010
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-011 干净全量回归确认合并态 332 passed＋脱敏守卫用例与 fmt/build | controller | REQ-011
  Code/Test: crates/saobing-core/src/cast/update.rs
