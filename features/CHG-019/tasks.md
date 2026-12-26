Change: CHG-019
Version: v0.1
Spec-Hash: 39ac32094aa84c9ba87e204c08f64866bb3f58a1681607ac43d742db96083156

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 A 口径收紧四入口＋回收放开（提示词字面替换） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/novel_extract_prompt.rs, crates/saobing-core/src/novel/n08/novel_ledger_cards.rs, crates/saobing-core/src/novel/n09.rs
- [x] T-002 B 拆第二本账全链路（n01/memory_ckpt/plot_fact_merge/novel_create/plan_state/n07/novel_revise_problems/novel_req_hard） | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n01.rs, crates/saobing-core/src/novel/n18/memory_ckpt.rs, crates/saobing-core/src/novel/n18/plot_fact_merge.rs, crates/saobing-core/src/novel/n06/novel_create.rs, crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/n07.rs, crates/saobing-core/src/novel/n16/novel_revise_problems.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs
- [x] T-003 C 前情摘要三处不再要求罗列伏笔 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/novel_memory_prompt.rs, crates/saobing-core/src/novel/n18/memory_ckpt.rs, crates/saobing-core/src/novel/n06/plan_state.rs
- [x] T-004 D 死代码清理（线索合并/标签函数零残留删除） | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/n18.rs, crates/saobing-core/src/novel/n18/lead_items.rs
- [x] T-005 E 存量书一次性迁移函数＋novel_ui 挂钩 | controller | REQ-006
  Code/Test: crates/saobing-core/src/novel/n09.rs, crates/saobing-app/src/novel_ui.rs
- [x] T-006 F 源码守卫四支＋迁移行为测试＋既有断言最小同步 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007
  Code/Test: crates/saobing-core/src/novel/n09.rs
