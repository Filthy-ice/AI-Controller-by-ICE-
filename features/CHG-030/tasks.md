Change: CHG-030
Version: v0.1
Spec-Hash: d6f75abf7db13e11acaecb98d078d1258147c0922d37b68374d0187a1e1a9e1c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 finish_segmented_import 挂 guarded 实力提取块＋PowerDimsCb 穿参链（novel_import_resume→收口） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-002 novel_ui.rs import_resume job 接线 ask_power_dimensions 弹窗回调（镜像蓝图） | controller | REQ-001
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 faction_scan_prompt 家庭口径改「一律」确定性措辞 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 单测三支（panic 捕获/口径断言/无服务不阻断）＋续跑守卫同步＋cargo/fmt 回归 | controller | REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/src/novel_ui.rs
