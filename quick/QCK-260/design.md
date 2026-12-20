Change: QCK-260
Version: v0.1
Spec-Hash: 8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

# QCK-260 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit b5206c8＋未提交工作树）。
- 链路：扫描认人/并组（`cast/scan_core.rs`）→ 年龄写入与自愈（`cast/age.rs`）→ 复核（`cast/update.rs`）→ 写章补口（`cast/reconcile.rs`）→ 计划事实块与写章图谱（`novel/n06/novel_archive_path.rs`、`cast/prompt_graph.rs`）→ 导入收口打锚（`novel/n08/with_cast_in_import.rs`）。
- A–I 前两批已落工作树；本单源码改动仅一处：并组活动日志 kind 按 `style_root` 路径组件机械区分。其余为干净全量回归确认合并态＋本记录。

## REQ-001 实现与验证（A 认人 name∪别称）
- 位置：`cast/scan_core.rs:168`（`person_idx_by_name_or_alias`），调用点 `:700`。
- 验证：用例 `:1234`（正名/别称同行、未命中、空串）；V-002。

## REQ-002 实现与验证（A2 机械预并组＋kind 修正）
- 位置：`cast/scan_core.rs:290`（`merge_rows_by_alias`），累计 `:796`；kind 修正 `:823-830`：`style_root.components().any(|c| c.as_os_str() == "文笔库")` → 「文笔库」否则「小说工坊」（两库 kind 串均为既有 `act_log` 口径，见 `n06/novel_archive_path.rs:702` 等）。
- 验证：用例 `:1247`；V-004 grep 路径组件判断串；V-002。

## REQ-003 实现与验证（B 年龄单独选优）
- 位置：`cast/scan_core.rs:232`（`pick_group_age`），`cast_merge`（`:942`）内 `:1088` 调用；用例 `:1265` 另直接调 `pick_group_age`（`:1271/:1281/:1284`）。
- 验证：V-002。

## REQ-004 实现与验证（C 剥括号归一）
- 位置：`cast/scan_core.rs:185`（`strip_name_paren`），cast_merge 调用 `:1029/:1044/:1059`；用例 `:1288`（全/半角、嵌套、未闭合、纯括注）。
- 验证：V-002。

## REQ-005 实现与验证（D 首写存依据）
- 位置：`cast/age.rs:330` 起首写分支与覆盖分支同规则存依据；用例 `age.rs:1161`。
- 验证：V-002。

## REQ-006 实现与验证（E ≤3 轮重试带原因）
- 位置：`cast/update.rs:688-703`：`for turn in 0..3`，turn>0 追加「上次输出不合格：{last_reason}。上次输出前200字：…」（`tchar_take(&last_snip,200)`）并重申 JSON 首字符；3 轮败放弃并带原因汇报。
- 验证：用例 `update.rs:1156`（解析 ok/err 口径）；V-002。

## REQ-007 实现与验证（F 原书年龄句＋__SRC__）
- 位置：`cast/update.rs:828`（`locate_age_sentences`，人名∩年龄字面抠句、cap_chars 封顶），`:657` 生成 `src_ctx`，`:547` `PROFILE_RECHECK_Q` 尾 `__SRC__`，`:814` 注入；依据逐字校验 `:760-763`（卡/蓝图/原句归一三源）；用例 `:1167/:1179/:1189`。
- 验证：V-005 grep 接线；V-002。

## REQ-008 实现与验证（G 写章后补复核）
- 位置：`cast/reconcile.rs:410-414` 年龄推进后调用 `novel_cast_recheck_ages`（定义 `cast/update.rs:797`），备注「年龄复核：N 人」；失败仅计数。
- 验证：V-005 grep 调用点；V-002。

## REQ-009 实现与验证（H 错标自愈）
- 位置：`cast/age.rs:383`（`cast_age_demote_unsupported`），扫描收尾 `cast/scan_core.rs:831` 调用并回存；用例 `age.rs:1175`。
- 验证：V-002。

## REQ-010 实现与验证（I 窗末章故事日＋打锚）
- 位置：`novel/n06/novel_archive_path.rs:603`（`plan_chronology_facts(name,lines,win_end_no)`）、`:629-635`（`cast_chapter_story_day(&tl, win_end_no, cur_day)`）、调用 `:670-675`（首批）与 `:1279-1284`（续排）；`cast/prompt_graph.rs:1696-1702`（本章＝时间线末章＋1 故事日，无节点退回当前故事日）；`cast/age.rs:720`（`cast_age_sync_book`）在 `novel/n08/with_cast_in_import.rs:420` 收口打锚（时间线空不推）。
- 验证：V-005 grep 接线；V-002。

## REQ-011 实现与验证（回归与脱敏）
- 新增 10 用例（`age.rs:1161/:1175`、`scan_core.rs:1234/:1247/:1265/:1288`、`update.rs:1156/:1167/:1179/:1189`）；合并态干净回归 332 passed／0 failed（基线 322＋10）。
- 脱敏：测试数据仅 人物甲／12岁／测试书甲／第N章；`./sdd scan` 无命中。
- 验证：V-001 fmt、V-002 全量测试、V-003 build。

## 影响与回滚
- 涉及：`cast/{scan_core,age,update,reconcile,prompt_graph}.rs`、`novel/n06/novel_archive_path.rs`、`novel/n08/with_cast_in_import.rs`（本单增量仅 scan_core kind 段 7 行）。
- 兼容性：不改人物表 schema；复核多 2 轮上限的模型调用（仅失败时发生）；计划/写章注入 token 基本不变。
- 回滚：`git checkout -- <7 文件>` 回 b5206c8；kind 单独回滚即恢复硬编码串。

## 验证层次
- 本地静态：fmt check、脱敏单测 332、build、grep 守卫（V-001..V-005）。
- 记录：`/tmp/qck261-diff.patch`、`/tmp/qck261-test.log`、`/tmp/qck261-build.log`、`/tmp/qck261-report.txt`。
- 业务验收：真机导入/写章观察 H 降级、F 召回、G 补口——本单未做，停在 VERIFIED，不 accept。
