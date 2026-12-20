Change: QCK-241
Version: v0.1
Spec-Hash: ac05c12f930455796c8c42b5632a613f8f02f5d63855d3e73862a1dcfeda8417

# QCK-241 · Design

- Spec 版本：v0.1 / SHA-256 `ac05c12f930455796c8c42b5632a613f8f02f5d63855d3e73862a1dcfeda8417`
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit e679c0e（QCK-240）。
- 总原则：程序只做「编号行切块 / 章号区间相交 / 覆盖率计算 / 原样拼接」，谁属于哪个阶段、时间与事件锚点落在哪几章一律交本地模型；守卫只警告不改数据；不动计划行结构（不加「人物：」字段）。

## REQ-001 实现与验证
- 新增 `crates/saobing-core/src/novel/n06/blueprint_stage.rs`（在 `n06.rs` 注册并 `pub use`）：`StageAnchor{Chapter,Time,Event}`、`BlueprintStage`、`BlueprintSlice`；`blueprint_stages` 定位「关键阶段」段并按编号行切块（续行归入同一条，遇下一个顶层字段结束）；`stage_ranges` 先抠 `第A-B章` 再在不重叠位置抠单章 `第N章`；`stage_anchor` 读可选 `判定|匹配方式|锚点|定位：章号|时间|事件`，缺省按章号；`blueprint_stage_slice_detail(bp, from, to)` 做区间相交：命中→hard，标了区间却不相交→排除，时间/事件锚点或没写区间→soft（原样输出交模型判归属）；`blueprint_stage_slice` 返回注入文本；`blueprint_global_block` 抽时间跨度/结局走向；`blueprint_growth_block` 只抽阶段原文里字面出现的人物成长条目。多阶段拼接不压缩，`covered=false` 时附「按内容顺序合理分配」口径。
- 接线：`novel/n06/novel_extend_outline.rs:460` 去掉 `cur_vol=Some ⇒ bp_blk=""`，改按本批 `n..want_end` 切片（切不出且有卷→回退现状并 act_log）；`novel/n06/novel_archive_path.rs:769` 首批按 `start_no..min(start_no+BATCH-1, 总章数)` 切片，切不出回退整篇蓝图并 act_log，蓝图对照审计同用切片；`novel/n05/volume.rs:164` 细化按本卷 `a..b` 切片，切不出回退整篇并 act_log。
- 验证：`阶段切片按章号区间命中并原样输出`、`一批跨多阶段时多块拼接不压缩`、`阶段续行归入同一条`、`时间事件锚点只输出原文交模型判定`、`三个入口都改用阶段切片注入`（源码断言）。

## REQ-002 实现与验证
- 顺序分配口子：soft 阶段带 `〔没写章号区间/按时间锚点/按事件锚点〕` 标注注入，`BlueprintSlice.missing/covered/reason` 描述缺口；`blueprint_stage_slice_detail` 在覆盖不全时追加「按蓝图阶段的内容顺序把这几章合理分配（不要求每条阶段都标第A-B章）」。
- 重试：`novel/n06/plan_volume.rs` 的 `ask_volumes` 内先算 `blueprint_stage_slice_detail(blueprint, start, end)`，把 `stage_note` 注入规则6与重试提示，重生成次数 `0..2 → 0..3`；`novel_extend_outline.rs:145` 本批重试放宽到 `0..3`，重试进度语带上"每章都要对应到一条可定位的蓝图阶段（第A-B章/时间/事件锚点，都没有就按内容顺序分配）"，并在 `total_rule` 尾部注入 `【阶段定位提示】`（切片为空或未连续覆盖时带上 `reason`）。
- 回退与警告：切不出→有卷时回退卷说明、无卷/细化/首批回退整篇蓝图块，均 `act_log` 记原因；`novel_plan_checkpoint` 与收口警告沿用原路径，不改状态机。
- 验证：`无章号的阶段保留顺序分配口子`、`切不出阶段时返回空串并说明原因`、`绑定守卫不要求每条阶段带章号`、`重试三次与逐行回退已接线`（源码断言）。

## REQ-003 实现与验证
- 绑定规则文案：`prompt_defaults/plan_from_blueprint.md`（硬规则后新增「章级人物与事件绑定」段）、`prompt_defaults/detail_volume.md`、`prompt_defaults/detail_volume_confirmed.md`（新增【蓝图阶段绑定】段）、`novel_extend_outline.rs` 的 `total_rule`（「按卷摊开」后新增同一口径）——全部为通用表述，不举具体人物/事件例子。
- 覆盖率守卫（纯函数）：`blueprint_binding_warnings(stage_text, plan_txt, people, threshold)` 用人物表姓名＋别名做字面比对，亲属称谓与通用称呼经 `cast::names::is_kin/is_generic` 过滤后不计为独立人物，低于 `BLUEPRINT_BIND_WARN=0.35` 只产出一句"请复核"警告；磁盘入口 `blueprint_binding_guard(name, stage_text, lines)` 经 `novel_cast_load`＋`cast::model::aliases` 取名单。调用点在全部审计之后：`novel_archive_path.rs` 首批（现实常识审计后）、`novel_extend_outline.rs` 批次（时间线/年龄审计后、落盘前，警告进 act_log 并追加到返回消息）、`n05/volume.rs` 细化尾部。
- 细化补蓝图审计：`audit_plan_against_blueprint` 由 `pub(super)` 提升为 `pub`（函数体未改），`volume.rs` 收口新增一次对照审计（优先用切片文本，切不出退整篇），只回写章号一致且 `novel_task_parse` 可解析的行，其余回退并记 `diag`＋act_log。
- 逐行回退：`plan_audit.rs` 新增 `apply_audit_lines_checked(old, &mut cand, start, end, floor, total)`——整批 `validate_plan_chunk` 不过时从后往前逐行回退，保住其余合格修正并返回丢弃原因；`audit_drop_note` 把原因拼成可见警告。替换 `novel_extend_outline.rs` 中四处"整批静默保留原行"（连续性、对照蓝图、分卷范围、现实常识、时间线/年龄）。
- 验证：`绑定守卫只警告且不误杀亲属称谓`、`绑定守卫别名命中不算漏人`、`审计修正逐行回退不整批丢弃`、`事实优先级与绑定规则统一到提示词`。

## REQ-004 实现与验证
- 事实优先级链：`novel_extend_outline.rs` 的 `total_rule` 改为 `上一章正文结尾 ＞ 已写章的计划行/人物状态 ＞ 故事线 ＞ 续写蓝图命中阶段原文 ＞ 分卷说明`，并补两句冲突裁决（阶段原文 vs 卷说明按阶段原文；阶段原文 vs 已发生事实按事实）。
- 蓝图模板：`novel_archive_path.rs` 三处关键阶段行（`NOVEL_BLUEPRINT_IMPORT_FMT`、`NOVEL_BLUEPRINT_TEMPLATE`、`NOVEL_BLUEPRINT_NEW_FMT`）追加 `｜判定：章号|时间|事件（可选）`，并在格式说明里写明"不强制每条阶段都写第A-B章，没写章号时按内容顺序合理分配"。
- QCK-240 保持：`detail_volume*.md:20` 的"沿用续写蓝图的时间跨度，并按故事时间推进人物年龄"未改；续排与细化收口的 `audit_plan_chronology(name, &facts` 仍在，既有断言 `续排与细化收口都挂时间线年龄审计` 继续通过。
- 验证：`事实优先级与绑定规则统一到提示词`、`蓝图模板补可选判定字段且不强制章号`。

## REQ-005 实现与验证
- 新增 14 条脱敏用例（人物甲/乙用 小甲/小乙/小丙、剧情要点用 事件A/事件B、章号用第N章占位），全部走合成字符串，不读任何真实书；`cargo fmt --all` → `cargo test --offline --workspace`（`/tmp/qck241-test.txt`）→ `cargo build --offline --workspace`（`/tmp/qck241-build.txt`）→ `git diff`（`/tmp/qck241-diff.txt`）。
- 既有用例未删、未放宽断言；只更新了随文案变化的自身断言（本次未改动任何既有断言）。

## 影响与回滚
- 涉及仓库：仅 controller。改动文件：`novel/n06.rs`、`novel/n06/blueprint_stage.rs`（新增）、`novel/n06/novel_archive_path.rs`、`novel/n06/novel_extend_outline.rs`、`novel/n06/plan_audit.rs`、`novel/n06/plan_volume.rs`、`novel/n05/volume.rs`、`prompt_defaults/plan_from_blueprint.md`、`prompt_defaults/detail_volume.md`、`prompt_defaults/detail_volume_confirmed.md`。
- 兼容性：蓝图格式不变（老蓝图无判定字段 → 默认章号；无章号 → 顺序分配并回退整篇注入）；不改任何落盘数据结构、不改计划行格式；`audit_plan_against_blueprint` 可见性放宽不影响原调用。
- 已知边界：`render` 优先读本地 `提示词/*.md` 副本，作者手改过的那几份模板不会自动带上新增绑定段（程序侧注入的阶段切片与 `total_rule` 不受影响）。
- 代价：`ask_volumes` 与本批续排的重试上限各加一次模型调用（仅在失败路径触发）；细化本卷多一次蓝图对照审计调用。
- 回滚：`git revert` 本次提交即可；无数据破坏性变更。

## 验证层次
- 本地静态：`cargo test --offline --workspace` 覆盖切片、回退、守卫、接线与文案口径。
- 本地构建：`cargo build --offline --workspace`。
- 业务验收：由用户下次自然导入/续排/细化时观察人物与事件是否贴合蓝图（本次按简报不做真机测试）。
- 外部授权：无（不部署、不写外部系统；重启属本机空闲操作，按会话授权执行）。
