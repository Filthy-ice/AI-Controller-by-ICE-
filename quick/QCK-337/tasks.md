Change: QCK-337
Version: v0.2
Spec-Hash: 3e8bd68ad552eccc42d315eefa7e11ece49f7344b1530072e287f2a9331bf341

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 派生视图 equipment_block_text：按人装备块（人物行摘要＋occ 装备行＋背包、罗列）＋势力持有块（owner.type=faction 分组、罗列）＋未归属物品节（owner=null、罗列），空表空串，单测组 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/slots.rs
- [x] T-002 写章注入替换：prompt_graph 物品表＋槽位表两段注入合并为装备块整块（视图自带势力持有与未归属节）；day/no 语义核查（冲突即停）；无调用点旧函数连测试删除；守卫随迁 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-003 排计划注入补缺：generate_plan_from_blueprint state_cards 新增装备块（同一视图整块注入），表空整段跳过，单测 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-004 回归四件套：cargo 703/0/1 只增、node 286 持平、fmt 零、build exit0，日志 /tmp/qck337-*.log，diff 落 /tmp/qck337-impl.diff | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast/slots.rs, crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs
