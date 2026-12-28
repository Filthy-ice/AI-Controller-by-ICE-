Change: QCK-334
Version: v0.1
Spec-Hash: dcf9fc7bb4d7148726e52a56aa33251483c0aa7c202d8f51f324a0aa02b6cc62

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 slots.rs 数据层全套：slots_file/empty/load/save/validate/view_block/cast_save_slot_payload/occ_sync＋cast.rs mod 挂载 re-export（照 faction.rs 样板，occ_sync 纯机械三态重算 man 行保护） | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-002 物品 slot 注记＋提取链：items.rs 行构造补 slot 默认空＋item_validate 接受；novel_cast_extract_slots 三件套（SLOTS_EXTRACT_Q/parse_slot_rows/apply_slot_rows）；pre_gate_cast_repair 第七步挂点（0.64+0.06×pc guarded 提取装备槽位）；item_scan_prompt 注入词表＋槽位键＋解析映射；extract_items 收尾与 items_guard:274/:339、reconcile:444 三处写后跟调 occ_sync | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/cast/reconcile.rs
- [x] T-003 注入＋RPC：prompt_graph.rs novel_cast_block 集成 slots_load＋inject_slots_context（小表＋占用清单空表跳过）；cast_ui.rs cast_view 加槽位段；lib.rs cast_save 加 slots 载荷分支（键缺省跳过）＋路由注册；novel_ui.rs cast_slots_reextract 手动重提（备份＋diff 返回不自动合并 man 行不动） | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-004 测试与回归：单测七组＋源码守卫四条（提取装备槽位恰1/三处写后跟调/extract_items 含 occ_sync/既有守卫不破）＋回归四件套 cargo 687/0/1 只增、node 276 持平、fmt 零、build exit0，日志 /tmp/qck334-*.log，diff 落 /tmp/qck334-impl.diff | controller | REQ-006, REQ-007
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
