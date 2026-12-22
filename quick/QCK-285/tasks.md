Change: QCK-285
Version: v0.3
Spec-Hash: 0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 REQ-001 UI 说法统一：app.js 右键菜单/弹框标题/读失败提示/字段说明/开书与导入表单标签改「本书写作要求」；novel_archive_path save/clear 回执与 doc 注释同步；数据文件名与 op 名不动 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-core/src/novel/n06/novel_archive_path.rs
- [x] T-002 REQ-002 改写正文类注入：改章/续写追加/整章扩写走 novel_requirements_block(name)，清理点名趟用只作识别参照的限称形态；写章流水线扩写经同函数覆盖 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n17/novel_revise_chapter.rs, crates/saobing-core/src/novel/n17/novel_append_chapter.rs, crates/saobing-core/src/novel/n17/novel_clean_junk.rs, crates/saobing-core/src/novel/n13.rs
- [x] T-003 REQ-003 写前判定类注入：plan_fact_check_prompt/novel_plan_fact_check/novel_plan_common_sense 加 req_text 形参（常识核对提示词提取为纯函数）；novel_open_questions 注入共享块；n14 调用点补传 novel_requirements_read | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n13.rs, crates/saobing-core/src/novel/n14.rs
- [x] T-004 REQ-004 验收全书要求以约束形态进清单：novel_req_set 拆条标 约束=true/src=全书要求/独立批号段追加；_audit_prompt 补与本章无关判没违反规则句；n14.rs 验收注释更新；三调用点经 novel_req_set 生效 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n16/novel_req_hard.rs, crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n14.rs
- [x] T-005 本片脱敏单测与定向验证：book_requirements_* 用例（块形态/预检提示词/验收条目预算与独立批/空文件回归/问答记录型假服务器/源文件注入守卫/n19 不注入守卫）；定向测试、build、node --check、fmt 只动本次文件 | controller | REQ-007, REQ-008
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n15.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs, crates/saobing-core/src/novel/n13.rs
- [x] T-006 REQ-005 计划/任务单/审查/修候选类入口硬块注入（第二片已实现）：补任务单/按原话拆/拆节拍/六道子审查/修复子趟/单章补排/卷交界/分卷规范化/蓝图锚点/修订候选三处/补钩子 | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/n03.rs, crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/plan_volume.rs, crates/saobing-core/src/novel/n06/blueprint_regex.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n05/volume.rs, crates/saobing-core/src/novel/n13.rs, crates/saobing-core/src/novel/n14.rs, crates/saobing-core/src/novel/n14/draft.rs, crates/saobing-core/src/novel/n16/novel_revise_problems.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs
- [x] T-007 REQ-006 分镜/章后/卡片/事实提取类「只作参照」注入（第三片）：逐入口 novel_requirements_ref_block，创作与规划锚点改判硬块，二值/机械趟记不适用，全入口覆盖表收口 | controller | REQ-006
  Code/Test: crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/n09.rs, crates/saobing-core/src/novel/n10.rs, crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs, crates/saobing-core/src/novel/n16/novel_revise_problems.rs, crates/saobing-core/src/novel/n18/memory_ckpt.rs, crates/saobing-core/src/novel/n21.rs
- [x] T-008 REQ-008 全量回归与收尾（第三片）：cargo test --offline --workspace、build、node --check 全绿后 task-done/check V/transition VERIFIED（提交与重启归下一片） | controller | REQ-008
  Code/Test: crates/saobing-core/src/novel/n06/plan_state.rs, crates/saobing-core/src/novel/n18/memory_ckpt.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs, crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js
- [x] T-009 v0.3 增列 7 处缺口注入：draft_check_prompt 硬块＋导入摘要/提料/台账卡/逐章台账/素材滚总/粘贴拆镜六处参照块，附脱敏测试与静态守卫，全量回归与证据重录 | controller | REQ-005, REQ-006, REQ-008
  Code/Test: crates/saobing-core/src/novel/n07.rs, crates/saobing-core/src/novel/n08/novel_extract_prompt.rs, crates/saobing-core/src/novel/n08/novel_ledger_cards.rs, crates/saobing-core/src/novel/n08/novel_ledger_rows.rs, crates/saobing-core/src/novel/n08/novel_material_text.rs, crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs, crates/saobing-core/src/novel/n14/draft.rs, crates/saobing-core/src/novel/n16/novel_req_hard.rs
