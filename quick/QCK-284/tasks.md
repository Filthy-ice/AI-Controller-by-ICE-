Change: QCK-284
Version: v0.1
Spec-Hash: 22a574bc1411803a935bb5e959a9d17b6b3a8e3dc22fd6a3f48104e3c2931446

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 reread 链打通 cont：novel_model_reread／_novel_model_reread 签名加 cont: bool（titles 后 author_idea 前），硬编码 true 改 cont，with_cast_in_import reread 分支传 cont | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n08/novel_model_reread.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-002 手动「重读全书」按钮调用点显式补 cont=true（novel_ui.rs），行为与本单改动前一致 | controller | REQ-005
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 跳过清单与保留清单门控点复查：cont && 蓝图分支／cont && legacy 计划分支／提示词 if cont 段在位，四张卡与伏笔清单/台账/章名/分镜不受 cont 门控 | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs, crates/saobing-core/src/novel/n06/novel_memory_prompt.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs
- [x] T-004 不续写时的大纲待补模板补引导：保留总章数/结局/分卷三行结构，新增指向「续写蓝图…」「全书计划…」「细化章节计划…」的按钮引导；不落任何书级标志位 | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs
- [x] T-005 导入表单文案：cont 标签以「续写开关」开头重写，续写想法与必须遵守的要求各补一句不勾时仍会保存；key 与默认值不变 | controller | REQ-006, REQ-008
  Code/Test: crates/saobing-app/app/app.js
- [x] T-006 新增脱敏单测 T1..T3（临时目录＋假 llama-server）：提示词段数、cont=false 落盘面、reread 链传到位；定向与全量回归全绿 | controller | REQ-001, REQ-004, REQ-007
  Code/Test: crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs
