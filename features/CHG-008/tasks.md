Change: CHG-008
Version: v0.2
Spec-Hash: b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 势力表存储与归属推导核心（cast/faction.rs：schema/存取/折叠/环检测/归一/去重/cue校验）＋脱敏单测 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/cast/faction.rs, crates/saobing-core/src/cast.rs
- [x] T-002 导入段1 势力提取：extract_factions 挂满全部 gate_cast 落闸入口＋续跑跳过＋收口补锚＋三路单测 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/faction.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-003 写章后受控补丁：CAST_UPDATE_PROMPT 扩三类＋apply_faction_patch＋reconcile/rt 链接势力表落盘＋单测 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/faction.rs, crates/saobing-core/src/cast/reconcile.rs
- [x] T-004 写章注入：cast_block_from_value 加 facs 参数＋出场人物归属行＋涉事势力关系段＋调用点全链同步＋三路单测 | controller | REQ-007
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/faction.rs, crates/saobing-core/src/novel/rt.rs
- [x] T-005 UI 势力面板＋人表归属列＋cast_view/cast_save 扩展＋全部连带守卫（删势力/重提取/删书/并组/保存点）＋node --check | controller | REQ-006, REQ-008
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-app/app/index.html, crates/saobing-app/app/style.css, crates/saobing-app/src/cast_ui.rs
- [x] T-006 全量回归收口：cargo test --offline --workspace＋fmt＋硬编码 grep 守卫测试＋证据记录 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007, REQ-008
  Code/Test: crates/saobing-core/src/cast/faction.rs, crates/saobing-app/app/app.js
