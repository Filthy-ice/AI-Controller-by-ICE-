Change: QCK-257
Version: v0.1
Spec-Hash: bb3737adb0ebc216f56efafcfac60b47c1cd5449257bf97c80f13c1c483e1462

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 章号区间字符类补全角分隔符（11 处）＋脱敏分隔符用例 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n05/plan_clean.rs, crates/saobing-core/src/novel/n05/plan_rows.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/plan_volume.rs, crates/saobing-core/src/novel/n06/blueprint_stage.rs
- [x] T-002 模型章号正则六条机械硬门＋sha256 缓存＋切片带名入口接四处调用点 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_regex.rs, crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06.rs
- [x] T-003 蓝图对照核查改喂整篇蓝图＋本批章号窗口提示，四个调用点解耦切片 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n05/volume.rs
- [x] T-004 阶段全无章号锚点时生成侧回退整篇蓝图并记固定措辞日志（has_hard 兜底） | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n05/volume.rs, crates/saobing-core/src/novel/n06/plan_volume.rs
- [x] T-005 脱敏守卫单测：无锚点判定、核查解耦源码断言、四处生成侧接 has_hard | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/n06/blueprint_stage.rs
