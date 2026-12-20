# QCK-274 · 成长条章号锚点＋成长块窗口机械裁剪＋人物表临时副本＋导入收口全量临时件清理

## 原始意图与来源
- 2026-12-21 用户会话原话「对对对，可以。就这么改。」——批准 A＋B＋C' 合并设计（成长条章号锚点、成长块窗口机械裁剪、人物表临时副本）。
- 同会话用户要求：导入完成后把中间产生的临时性文件（含人物表临时件）全部删除；并更正「是人物表，不是人物卡。」——构成 D（导入收口全量临时件清理）与 C' 范围。
- 现状（改动前）：导入反推记忆的「重要人物成长」无章号锚点约束，成长事实整条喂给每个切片且年龄仍按出场锚点，导致续写跨批年龄倒退与窗口外生理事件重演；导入收口只删计划级临时件，`_逐章素材.md`／`_分段总览.md` 残留。
- 本规格全脱敏：只用「人物甲／人物乙／第 N 章／阶段 A」等通用词，不含任何真实书名、人物、剧情正文，也不含年龄＋生理组合示例。

## 目标与非目标
- 目标（A）：`novel_memory_prompt.rs` 强制「重要人物成长」每条按剧情时间拆成带（第N章）/（第A-B章）锚点的段落，续写锚点与关键阶段区间一致，无锚点视为不合格；`novel_archive_path.rs` 蓝图人物事实校对（`audit_blueprint_characters`）新增规则 4 补缺锚点（归属由模型判断，程序不猜），不得改作者结局方向／阶段安排／标准姓名／一人一条结构。
- 目标（B）：`blueprint_stage.rs` 新增 `blueprint_growth_block_window(bp, stage_text, from_ch, to_ch)`——按锚点正则切段做纯区间比较：窗口前已完成段只保留最后一段并加「（已完成事实·状态参照，不得重演）」标注；相交段原样；窗口后段摘除；无锚点整条兜底；全段在窗口后整条丢弃。`GrowthWindowStats`（注入/裁剪/兜底/丢弃）经 `blueprint_growth_stats_log` 记 act_log，接首批/续排/细化本卷/分卷重排四个生产切片入口；旧入口 `blueprint_growth_block` 保持全区间兼容。
- 目标（C'）：批量排章 `PlanTempCards` 新增 `cast: Option<Value>` 人物表临时副本：初始化 `novel_cast_temp_copy` 载入正式人物表并按当前故事时钟机械推进一次年龄（纯内存，绝不写盘）；每批收口与断点续排重建由 `update_plan_temp_cast` 让模型输出受控 JSON 数组补丁（只含年龄推进的人，`{"name","age_now"}`，第一个字符必须是 `[`），代码按姓名/别名机械合并，数字「只增不减」守卫驳回倒退，不覆盖 `age` 锚点、不新增人；失败保留旧副本只记日志不中断。临时副本喂每批生成提示词与两道批量校对的事实块（标题注明临时副本·年龄已推进到第X章）。`prompt_graph.rs` 拆出 `cast_block_from_value(advance: bool)`，正式路径行为不变。plausibility 两遍＋chronology 校对规则加同一句「事实表当前年龄是截至前文已排章节的推进值，不是出场年龄，本批及更晚只能等于或大于它，不得改回出场年龄或更早值」；`plan_chronology_facts` 年龄块标题措辞同步澄清。
- 目标（D）：`novel_import_temp_cleanup`（`plan_chunk.rs`）在三个导入成功收口（`with_cast_in_import.rs`）替换原仅计划级清理，删 `_逐章素材.md`＋`_分段总览.md`＋计划临时件；失败/取消路径不清理（素材留待续跑）；`_分段汇总进度.json` 续跑档不动。单独「重读全书」按钮路径不执行清理，其成功消息改为中性措辞「中间临时件，导入收口会自动清理」。
- 非目标：不改正式人物表落盘内容与 `age` 锚点语义；不改模型服务/RPC 契约；不动导入失败与取消路径的保留行为；不 accept；不清理 `_分段汇总进度.json`。
- 已知取舍：`novel_plan_audit` 章名溯源的词组池失去素材部分、退化为仅正文词组（略严，功能仍在，`plan_clean.rs` 有注释）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | A 生成端：`novel_memory_prompt.rs:95`「『重要人物成长』每一条必须按剧情时间顺序拆成带章号锚点的段落：每段必须写明『（第N章）』或『（第A-B章）』……整条没有任何章号锚点视为不合格」；续写锚点须与关键阶段区间一致。 | 本单工作树（基线 1dfdb65＋未提交），2026-12-21 |
| VERIFIED_CODE | A 校对端：`novel_archive_path.rs:372` `audit_blueprint_characters` 规则 4：缺锚点按蓝图关键阶段章号区间与人物事实补上（锚点归属由模型判断，程序不猜）；补锚点不得改作者结局方向、关键阶段安排、人物标准姓名与一人一条结构。 | 同上 |
| VERIFIED_CODE | B 裁剪：`blueprint_stage.rs:328` `blueprint_growth_block_window`；`:250` `growth_anchor_re` 切段；`:305` 窗口前保留段加「（已完成事实·状态参照，不得重演）」；`:238` `GrowthWindowStats`；`:379` `blueprint_growth_stats_log` 记 act_log；四个生产切片入口调用点 `n05/volume.rs:168`、`novel_archive_path.rs:919`、`novel_extend_outline.rs:512`、`plan_volume.rs:334`；`:374` 旧入口转调全区间。 | 同上 |
| VERIFIED_CODE | C' 副本：`plan_state.rs:12` `cast: Option<Value>`、`:23` 初始化 `novel_cast_temp_copy(name)`、`:166` `merge_temp_cast_age_updates`（只增不减守卫）、`:242` `update_plan_temp_cast`（补丁首字符 `[`、别名合并、锚点不动）；`rt.rs:675/:685` 副本载入与按当前故事时钟机械推进；`prompt_graph.rs:1700` `cast_block_from_value(advance)` 拆分，`:1671` 正式路径 advance=true 行为不变。 | 同上 |
| VERIFIED_CODE | C' 接线：`novel_extend_outline.rs:110/:265` 每批收口与断点续排重建调 `update_plan_temp_cast`（失败仅日志）；`:490/:1164` 生成与两道校对事实块吃临时副本，标题「【人物与关系事实（临时副本·年龄已推进到第{a}章）】」(:1159)；`plan_audit.rs:334/348/459` 三处校对规则同句「事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄……」；`novel_archive_path.rs:745` 年龄块标题澄清「更晚章节的年龄随故事时间继续向前，不许沿用出场年龄或改回更早值」。 | 同上 |
| VERIFIED_CODE | D 清理：`plan_chunk.rs:92` `novel_import_temp_cleanup` 删 `_逐章素材.md`＋`_分段总览.md`＋计划临时件、不动 `_分段汇总进度.json`；`with_cast_in_import.rs:866/:926/:968` 三个成功收口调用；失败/取消路径不清理；`novel_model_reread_2.rs:173` 重读成功消息中性措辞「（中间临时件，导入收口会自动清理）」，该路径不执行清理。 | 同上 |
| VERIFIED_CODE | 回归：`cargo test --workspace` saobing-core 359 passed／0 failed、saobing-app 7 passed／0 failed（含本单新增 16 个守卫测试）；`cargo build -p saobing-app` 成功；`cargo fmt --all -- --check` 通过（edition 2024 归一，第一单误用的 edition-2021 rustfmt 无关重排已消除）。 | /tmp/qck274-s2-test.log、/tmp/qck274-s2-build.log、/tmp/qck274-s2-fmt.log，2026-12-21 |
| ASSUMPTION | 临时副本年龄推进与补丁合并的语义正确性以模型输出为准，程序只做机械合并与单调守卫；重新导入后跨批年龄单调、无窗口外生理错配、act-novel.log 出现成长裁剪统计与副本更新日志、导入后临时件消失——需真机业务验收。 | 假设，2026-12-21 |

## 行为与验收
### REQ-001: 成长条章号锚点（A）
WHEN 导入反推生成记忆卡 THEN 「重要人物成长」每条软件 SHALL 按剧情时间拆段并逐段带（第N章）或（第A-B章）锚点，续写经历锚点 SHALL 与关键阶段对应章号区间一致，整条无锚点 SHALL 判为不合格必须补锚点再输出。WHEN 蓝图人物事实校对运行 THEN 软件 SHALL 以规则 4 让模型为缺锚点成长条目补锚点（归属由模型判断，SHALL NOT 由程序猜测）；SHALL NOT 借补锚点改动作者结局方向、关键阶段安排、人物标准姓名或一人一条结构。

### REQ-002: 成长块窗口机械裁剪（B）
WHEN 批量排章切片注入成长块 THEN 软件 SHALL 用 `blueprint_growth_block_window` 按锚点切段做纯区间比较：完全在窗口前的已完成段 SHALL 只保留最后一段并加「（已完成事实·状态参照，不得重演）」标注；与窗口相交段 SHALL 原样保留；完全在窗口后的段 SHALL 摘除；条目无任何锚点 SHALL 整条兜底注入；全段均在窗口后 SHALL 整条丢弃。软件 SHALL 以 `GrowthWindowStats`（注入/裁剪/兜底/丢弃）经 act_log 记录裁剪统计，并 SHALL 在首批/续排/细化本卷/分卷重排四个生产切片入口全部接线。旧入口 `blueprint_growth_block` SHALL 保持全区间行为兼容。

### REQ-003: 人物表临时副本与年龄单调（C'）
WHEN 批量排章初始化临时件 THEN 软件 SHALL 载入正式人物表为纯内存临时副本（`cast: Option<Value>`）并按当前故事时钟机械推进一次年龄；SHALL NOT 写盘。每批收口与断点续排重建 SHALL 调 `update_plan_temp_cast`：模型输出受控 JSON 数组补丁（每项 `{"name","age_now"}`，仅含年龄确实向前推进的人，响应第一个字符必须是 `[`），代码 SHALL 按姓名/别名机械合并，数字 SHALL 只增不减（倒退驳回），SHALL NOT 覆盖 `age` 锚点、SHALL NOT 新增人物；合并失败 SHALL 保留旧副本并只记日志、不中断排章。生成提示词与两道批量校对的事实块 SHALL 优先吃临时副本，标题 SHALL 注明「临时副本·年龄已推进到第X章」。plausibility 两遍与 chronology 校对规则 SHALL 各含同一句「事实表里的当前年龄是截至前文已排章节的推进值，不是出场年龄；本批及更晚章节的年龄只能等于或大于它，随故事时间向前，不得改回出场年龄或更早的值」。正式人物表路径（advance=false 分支以外的既有调用）行为 SHALL 不变。

### REQ-004: 导入收口全量临时件清理（D）
WHEN 带人物导入在三个成功收口完成 THEN 软件 SHALL 调 `novel_import_temp_cleanup` 删除 `_逐章素材.md`、`_分段总览.md` 与计划临时件；SHALL NOT 删除正式产物；失败与取消路径 SHALL NOT 清理（素材留待续跑）；`_分段汇总进度.json` 续跑档 SHALL 保留。单独「重读全书」按钮路径 SHALL NOT 执行清理，其成功消息 SHALL 采用中性措辞「中间临时件，导入收口会自动清理」。人物表临时副本为纯内存，无盘上残留。已知取舍：`novel_plan_audit` 章名溯源词组池退化为仅正文词组（略严，功能仍在）。

### REQ-005: 收尾与兼容回归
本单源码 SHALL 通过 `cargo fmt --all`（仓库 edition 2024）归一；`cargo test --workspace`、`cargo build -p saobing-app` SHALL 全绿；正式人物表、旧成长块入口、失败/取消路径与既有 Quick 守卫 SHALL 不受影响。

## 未决问题
- 真机业务验收待用户执行：重新导入后年龄跨批单调、无窗口外生理错配、act-novel.log 出现成长裁剪统计与副本更新日志、导入完成后临时件消失。本单只到 VERIFIED，不 accept。无阻塞 Q 项。

## 允许动作与停止条件
- 本地已完成的代码改动如实记录、SDD 校验命令（cargo test/fmt/build、grep 守卫）、按用户 standing 授权提交推送。
- 不重启服务/模型（8083/8089 不动）、不 kill 进程、不读写任何真实书目录内容、不读 API key/环境变量值；发现 grep/测试与源码不符即停并如实回报，不改业务代码冒充通过。

## 时间估算
- 开发约 2.5 人时（已完成：14 文件 +916/-24 行，含 16 个守卫测试）；验证约 0.5 人时（workspace 回归＋逐 Quick 证据刷新）；SDD 记录约 0.5 人时；真机业务验收不计入本单。
