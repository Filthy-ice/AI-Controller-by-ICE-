Change: QCK-293
Version: v0.1
Spec-Hash: 0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 核心分段：CastPhase/暂停语义/断点文件助手/novel_import(gates) 三出口闸/_with_cast_in_import 三阶段/novel_import_resume | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-002 app 接线：import 臂透传 gates、import_resume 臂、PAUSED→job_finish(novel:import_paused)、novel_import_gate 命令＋dispatch | controller | REQ-002
  Code/Test: crates/saobing-app/src/lib.rs
- [x] T-003 GUI：#nv-resume 按钮＋样式挂点、checkNovelJob 显隐与文案、onNvButton resume 分支、导入表单 gates 复选框、openBookDetail 闸查询 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js
- [x] T-004 测试：guard_tests 新增 5 条分段用例（port=0 沙箱）＋既有调用点补参 | controller | REQ-001, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-005 回归与交付：fmt 零漂移、workspace 测试、node --check、debug/release build、SDD 证据与 finalize | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
