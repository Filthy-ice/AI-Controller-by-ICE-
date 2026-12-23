Change: QCK-297
Version: v0.1
Spec-Hash: 7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 app：checkNovelJob busy 清空 nv-job-last＋import_paused 落定去重（缺陷A） | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/novel_ui.rs
- [x] T-002 core：_novel_import_memory 加 cards_only＋抽 novel_memory_plan_tail（人物状态盘上现读），reread 链透传（缺陷B 拆分） | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs, crates/saobing-core/src/novel/n08/novel_model_reread.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs, crates/saobing-app/src/novel_ui.rs
- [x] T-003 core：ImportGateCtx/断点增 mem_phase/bp_raw/plan_raw＋resume 分流（cards 停闸/续跑补 tail/旧断点直收口） | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 测试：更新记忆路闸位断言＋新增 cards 续跑 tail 用例＋app.js 清行守卫＋全量回归/fmt/build/validate | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs, crates/saobing-app/src/novel_ui.rs
