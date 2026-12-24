Change: QCK-297
Version: v0.1
Spec-Hash: 7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

# QCK-297 · Design

## 实现方案
仓库 controller，main 分支，基线 d6510cd。改动集中在 crates/saobing-app/app/app.js（缺陷A）、crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs（尾巴拆分）、crates/saobing-core/src/novel/n08/{with_cast_in_import.rs,novel_model_reread.rs,novel_model_reread_2.rs}（断点与分流）、crates/saobing-app/src/novel_ui.rs（reread 调用点＋守卫断言）。不碰服务运行态、不碰书目录。

1. 缺陷A（app.js checkNovelJob）：
   - :2908 改 if/else：`js.busy` → `$('nv-job-last').textContent = ''`；空闲且 `js.last.kind !== 'novel:import_paused'` 且 last.ok 非空才写 last.msg。
   - busy→idle 块（:2917-2920）：`last.kind === 'novel:import_paused'` 时不写 nv-job-last（stage 行已显示），toast 保留。
2. 尾巴拆分（import_plan_judged_finished.rs）：
   - `_novel_import_memory(name, parts, progress, material, cont, author_idea, blueprint_cb, cards_only) -> (bool, String, String, String)`：写卡段（prompt→chat→sections→四卡落盘→got 空判定）不变；随后提取 blueprint_raw/plan_txt；cards_only=true 直接返回 (true, got.join, bp, plan)；false 调 novel_memory_plan_tail 并把其消息并入 got。所有 Err/早退返回补两个空串。
   - 新 `pub fn novel_memory_plan_tail(name, parts_len, bp_raw, plan_raw, cont, author_idea, blueprint_cb, progress) -> (bool, Vec<String>)`：整段迁移原 :86-239（已完结判定、保留/确认分支、蓝图落盘、章节计划与分批续排兜底、旧【续写计划】兼容、不续写模板）。局部 `let blueprint_raw = bp_raw.trim().to_string()` 保持守卫字面 `audit_blueprint_against_plan(name, &blueprint_raw` 与 `audit_blueprint_characters(name, &bp0/&existing, &roster)` 不变；「人物状态」段改从 `_novel_dir(name).join("人物状态.md")` 现读并去掉 `# 人物状态` 头（暂停期用户改卡即以盘上为准）。
3. 透传（n08 reread 链）：`novel_model_reread`/`_novel_model_reread` 加 `cards_only: bool` 尾参并返回四元组；内部 `_novel_import_memory(..., cards_only)`，最终返回携带 (bp_raw, plan_raw)；其余早退补空串。调用点：novel_ui.rs :1078 传 false 弃后两位；with_cast_in_import.rs :1216 传 false 弃后两位；:1150 传 false 弃后两位。
4. 断点与分流（with_cast_in_import.rs）：
   - ImportGateCtx 增 `mem_phase/bp_raw/plan_raw: String`（Default 空串），两处段1 字面量加 `..Default::default()`；write_import_gate JSON 增三键；resume :1315 ctx 读取三键（缺省空串）。
   - gate_cast+memory 续跑：reread 分流两分支 cards_only=true 并捕获 (bp,plan)；停闸改 `pause_at_gate(name,"gate_memory",..., &ctx2)`，ctx2 = ImportGateCtx{ mem_phase:"cards", bp_raw, plan_raw, ..ctx }；summaries 照旧在停闸前跑完。
   - `gate_cast|gate_memory|gate_relations` 收口臂：`stage=="gate_memory" && ctx.mem_phase=="cards"` → novel_chapters 重建 parts_len → novel_memory_plan_tail → !ok 保留断点返回；ok 则消息并入 msg0 再 finish_segmented_import；mem_phase 空（旧断点）直接 finish，行为不变。
5. 测试：
   - 更新 记忆路断点续跑停记忆闸再收口：停闸后断言 gate_json mem_phase=="cards" 且 续写蓝图.md 不存在。
   - 新增 记忆闸卡停续跑补完蓝图确认再收口：patch_gate 注 mem_phase=cards＋bp_raw（已完结：否…）＋plan_raw=""，port=1，bp_cb 捕获确认；断言 cb 一次、续写蓝图.md 含 bp_raw 关键行、断点删除、非暂停语义。
   - novel_ui.rs 分段导入暂停态界面字段回归内新增断言：app.js busy 分支含 `$('nv-job-last').textContent = ''` 且 import_paused 去重字面在位。
   - 票内既有 _novel_import_memory/novel_model_reread 测试调用点补 false/四元组解构。

## REQ-001 实现与验证
第 1 点；验证＝novel_ui.rs 守卫断言（读 app.js）＋cargo test 全绿。

## REQ-002 实现与验证
第 2、3 点；验证＝cards_only=false 路径行为逐字不变（既有 import/reread 链测试保持绿）＋新 tail 测试。

## REQ-003 实现与验证
第 4 点；验证＝更新/新增闸位测试＋旧断点兼容测试保持绿。

## REQ-004 实现与验证
cargo test --offline 全绿（基线 core 436/app 9，报新数字，全量落 /tmp/qck297-test.log）；cargo fmt --check 零漂移；cargo build --offline debug 成功；./sdd validate --offline 与全量 green；commit＋push 后 HEAD==origin/main。不重启服务、不冒烟——票收 VERIFIED，ACCEPTED 留用户下次开机实测。

## 影响与回滚
涉及文件：app.js、import_plan_judged_finished.rs、with_cast_in_import.rs、novel_model_reread.rs、novel_model_reread_2.rs、novel_ui.rs、quick/QCK-297/。断点 JSON 新增三键（旧文件读缺省空串，向后兼容；新文件对旧程序多键容忍忽略）。段1 内联与手动重读行为不变。回滚：git revert 本票提交。

## 验证层次
V-001 cargo test --offline（全量单测＋新闸位用例）、V-002 cargo fmt --check＋build、V-003 ./sdd validate。不做运行时冒烟/重启/真书目录。

## 账目回刷（2026-12-30，无行为变更）
QCK-298（26cfc55）改动了本票引用的 with_cast_in_import.rs / novel_model_reread_2.rs / novel_ui.rs，按 QCK-294 逐文件哈希语义本票 VERIFIED 证据过期。本次仅 replan→seal-plan→transition IMPLEMENTING，再按原验证定义在当前树重录 V-001/V-002/V-003 与 V-004（V-004 为 build＋test 回归记录，非运行时冒烟）；实现范围与验收口径不改。运行时生效仍留用户下次开机实测（本票未 ACCEPTED）。
