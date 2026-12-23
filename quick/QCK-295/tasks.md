Change: QCK-295
Version: v0.1
Spec-Hash: 45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core：暂停点一/二改位、补称呼前置、resume 重构、gate_relations 退场、断点字段扩展与旧断点兼容 | controller | REQ-001, REQ-002, REQ-003, REQ-005
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-002 core：分镜文本指纹并入人物表/人物状态哈希（存盘与 only_stale 共用同一指纹函数） | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs
- [x] T-003 app：resume 传蓝图回调、暂停态取消键原位变播放键、闸名文案 | controller | REQ-003, REQ-006
  Code/Test: crates/saobing-app/app/index.html
- [x] T-004 测试：QCK-293 旧闸位用例改新语义＋补称呼先于停闸/旧断点兼容/指纹含表哈希/GUI 字段回归 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-005 验收：cargo test 全绿、fmt 零漂移、debug 构建、服务重启冒烟、validate 离线+全量 | controller | REQ-007
  Code/Test: quick/QCK-295/spec.md
