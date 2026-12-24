Change: CHG-012
Version: v0.1
Spec-Hash: a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core 存储与折叠：items.rs（词表/落回/owner 校验/fold_item_current/build_items_table）＋cast_view/cast_save/snapshots 接入＋脱敏单测 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast/items.rs, crates/saobing-core/src/cast/snapshots.rs, crates/saobing-core/src/cast.rs
- [x] T-002 导入逐批累积 item_scan_run＋写章后物品受控补丁＋导入临时副本 | controller | REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/cast/reconcile.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/rt.rs
- [x] T-003 写章注入物品段按定位加权＋状态卡再生瘦身 | controller | REQ-007, REQ-008
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/novel/n06/novel_memory_prompt.rs
- [x] T-004 UI 物品子标签双表＋明弹框＋背包按钮过滤＋itemsDirty 保存按钮 | controller | REQ-009
  Code/Test: crates/saobing-app/app/index.html, crates/saobing-app/app/app.js, crates/saobing-app/app/style.css, crates/saobing-app/app/dialog.js, crates/saobing-app/src/cast_ui.rs, crates/saobing-app/src/lib.rs
- [x] T-005 守卫级联（删人/删势力/删物/重提/归名/保存点）＋grep 脱敏守卫＋全量回归 | controller | REQ-010
  Code/Test: crates/saobing-core/src/cast/items_guard.rs, crates/saobing-core/src/cast/store.rs, crates/saobing-core/src/cast/workshop.rs, crates/saobing-core/src/cast.rs
- [x] T-006 提交并推送（trailer：CHANGE-ID CHG-012@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007, REQ-008, REQ-009, REQ-010
  Code/Test: features/CHG-012/tasks.json
- [ ] T-007 真机冒烟（有物品/无物品/无服务三路＋背包过滤目检），另按会话授权 | controller | REQ-005, REQ-009
