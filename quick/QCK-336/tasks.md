Change: QCK-336
Version: v0.1
Spec-Hash: b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 tail 拆分：novel_memory_plan_tail 拆蓝图确认（两道校对＋blueprint_after_confirm，取消保断点）与排计划两入口，取消/失败语义保持 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs
- [x] T-002 闸序重排：记忆段前半整块前移至 resume gate_cast memory 路（停 gate_memory）、gate_memory-cards→蓝图确认→势力提取→停 gate_faction、gate_items→排计划＋收口、bp_done 相位记号、无记忆路与老断点四支兼容 | controller | REQ-001, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-003 槽位提取挂点迁移：段1 pre_gate_cast_repair 第七步删除、记忆段前半设定卡落盘后新增 guarded 挂点、QCK-334 计数守卫与 CHG-018 六步守卫随迁改造 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 测试与回归：新序闸位链/无记忆路/老断点四支/取消路径单测（port=1 脱敏夹具）＋既有守卫改造；cargo 701/0/1 只增、node 286 持平、fmt 零、build exit0，日志 /tmp/qck336-*.log，diff 落 /tmp/qck336-impl.diff | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/cast/items.rs
