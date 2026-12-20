Change: QCK-274
Version: v0.1
Spec-Hash: 54dac255949c63260ff90e7d00c414e7dc458db1b9185b9510e1858365e72874

# QCK-274 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 1dfdb65＋未提交工作树）。
- 纯 `crates/saobing-core` Rust 改动，14 文件 +916/-24（diff /tmp/qck274-s2-diff.patch）；不改 Tauri RPC 契约、不改 app.js、不动正式人物表落盘、无外部写。
- 全脱敏：设计描述只用「人物甲／第 N 章／阶段 A」通用词。

## REQ-001 实现与验证
- `crates/saobing-core/src/novel/n06/novel_memory_prompt.rs:95`：「重要人物成长」拆段＋逐段（第N章）/（第A-B章）锚点硬规则，续写锚点与关键阶段区间一致，整条无锚点判不合格。
- `crates/saobing-core/src/novel/n06/novel_archive_path.rs:372`：`audit_blueprint_characters` 规则 4 补锚点；锚点归属由模型判断，程序不猜；禁改结局方向/阶段安排/标准姓名/一人一条结构。
- 验证：V-001（workspace 回归含 `成长条目章号锚点规则字面在生成与校对提示词`）、V-004（grep「带章号锚点」两文件命中）。

## REQ-002 实现与验证
- `crates/saobing-core/src/novel/n06/blueprint_stage.rs`：`growth_anchor_re`(:250) 切段；`blueprint_growth_block_window`(:328) 纯区间比较——窗口前只留最后一段并加「（已完成事实·状态参照，不得重演）」(:305)、相交段原样、窗口后段摘除、无锚点整条兜底、全段在窗口后整条丢弃；`GrowthWindowStats`(:238) 注入/裁剪/兜底/丢弃；`blueprint_growth_stats_log`(:379) 写 act_log；旧入口 `blueprint_growth_block`(:374) 转调 (i64::MIN, i64::MAX) 保持全区间兼容。
- 四切片入口接线：`n05/volume.rs:168`（首批）、`novel_archive_path.rs:919`（细化本卷）、`novel_extend_outline.rs:512`（续排）、`plan_volume.rs:334`（分卷重排）。
- 验证：V-001（`成长块按本批窗口裁剪已完成段只留状态参照` 等 5 测试）、V-005（标注字面 grep）、V-006（四入口 stats_log grep 各≥1）、V-011（窗口测试子集过滤跑）。

## REQ-003 实现与验证
- `crates/saobing-core/src/novel/rt.rs:675/:685`：`novel_cast_temp_copy` 载入正式人物表并按当前故事时钟机械推进一次年龄（纯内存）；`novel_cast_block_temp` 渲染。
- `crates/saobing-core/src/novel/n06/plan_state.rs`：`PlanTempCards.cast: Option<Value>`(:12)、初始化接线(:23)、`merge_temp_cast_age_updates`(:166) 姓名/别名合并＋数字只增不减驳回＋`age` 锚点不动＋不新增人、`update_plan_temp_cast`(:242) 受控补丁（首字符必须 `[`）。
- `crates/saobing-core/src/novel/n06/novel_extend_outline.rs:110/:265`：每批收口与断点续排重建调 `update_plan_temp_cast`，失败保留旧副本仅记日志不中断；`:490/:1164` 生成与两道校对事实块吃临时副本，标题「（临时副本·年龄已推进到第X章）」(:1159)。
- `crates/saobing-core/src/cast/prompt_graph.rs:1700`：拆出 `cast_block_from_value(advance: bool)`，正式路径 `novel_cast_block`(:1671) advance=true 行为不变。
- `crates/saobing-core/src/novel/n06/plan_audit.rs:334/348/459`：plausibility 两遍＋chronology 同句推进值单调规则；`novel_archive_path.rs:745` `plan_chronology_facts` 年龄块标题澄清。
- 验证：V-001（`年龄合并_*` 等 7 测试）、V-007（规则句 grep 计数≥3）、V-008（副本标题 grep）、V-010（年龄合并测试子集过滤跑）。

## REQ-004 实现与验证
- `crates/saobing-core/src/novel/n06/plan_chunk.rs:92`：`novel_import_temp_cleanup` 删 `_逐章素材.md`＋`_分段总览.md`＋计划临时件，保留正式件与 `_分段汇总进度.json`；失败/取消路径不调用。
- `crates/saobing-core/src/novel/n08/with_cast_in_import.rs:866/:926/:968`：三个导入成功收口替换原仅计划级清理。
- `crates/saobing-core/src/novel/n08/novel_model_reread_2.rs:173`：单独重读不清理，成功消息中性措辞「（中间临时件，导入收口会自动清理）」。
- 取舍注释：`crates/saobing-core/src/novel/n05/plan_clean.rs`（章名溯源词组池退化为仅正文词组）。
- 验证：V-001（`导入收口清理临时素材与总览但保留正式件与续跑档`、`导入成功收口全部换成导入级清理`）、V-009（三收口 grep 计数=3）、V-012（中性措辞 grep）。

## REQ-005 实现与验证
- `cargo fmt --all` 按仓库 edition 2024 归一（消除第一单误用 edition-2021 rustfmt 的无关重排）；workspace 回归 359/0＋app 7/0；`cargo build -p saobing-app` 通过。
- 验证：V-001、V-002、V-003。

## 影响与回滚
- 涉及仓库：controller 仅 14 个 saobing-core Rust 文件。无盘上 schema 变化；临时副本纯内存无残留；清理只删程序自产临时件。
- 回滚：`git checkout -- <14 files>` 回基线 1dfdb65 工作树。

## 验证层次
- 本地：`cargo test --workspace`（V-001）、`cargo fmt --all -- --check`（V-002）、`cargo build -p saobing-app`（V-003）、grep 结构守卫（V-004..V-009、V-012）、过滤测试子集（V-010、V-011）。
- 运行态：真机重新导入观察（年龄单调、裁剪统计与副本更新日志、临时件消失）——待用户业务验收，本单停在 VERIFIED 不 accept。
- 记录：check 输出落 `quick/QCK-274/evidence/`；既有日志 /tmp/qck274-s2-test.log、/tmp/qck274-s2-build.log、/tmp/qck274-s2-fmt.log、diff /tmp/qck274-s2-diff.patch。
