# QCK-235 · 事实矛盾逐条进问答并保证候选口径

## 原始意图与来源
- 2026-12-20 用户报告：写后校验的问答弹窗里，「事实矛盾」永远只有一条通用标题「事实一致性复核」，模型报出的所有具体问题（称呼写错、数量对不上、已终结人物又出场……）全挤在那行小字判词里；而且这条常常没有候选口径，界面只剩「其他（自己写）」，作者没有可点的选项。

## 目标与非目标
- 目标：非重复的事实矛盾按模型报出的条目逐条成为独立问题（标题＝那条具体问题句，判词＝正文引用），弹窗有几处矛盾就摆几条；候选口径生成加两轮重试与清洗，两轮仍不足时填兜底口径，保证每条问题至少 2 个可点选项。
- 非目标：不改弹窗 UI（前端已按 `src/text/why/opts` 渲染）；不改事实复核 prompt 的核对项与输出协议；不改重复类问题「不进弹窗、自动按最优解整章重写」的既有行为（QCK-232）；不改草稿问答流程；不用关键词正则判断"重复/矛盾"语义，分类仍由模型给出。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `novel_fact_audit` 返回 `(bool, String, String)`：`fact_audit_split` 把每条矛盾格式化成 `why（正文：quote≤40字）` 后用「；」拼成一个大字符串，条目结构在出口处丢失。 | `crates/saobing-core/src/novel/n15.rs:1357-1486`，commit 5192a6c，2026-12-20 |
| VERIFIED_CODE | `novel_revise_problems` 在 `fact_bad` 为真时只 push 一条 `{src:"事实矛盾", text:"事实一致性复核", why:拼接串}`，故多处矛盾在弹窗里合并成一条通用标题。 | `crates/saobing-core/src/novel/n16/novel_revise_problems.rs:8-27`，commit 5192a6c，2026-12-20 |
| VERIFIED_CODE | `novel_revise_options` 只调用一次模型，解析失败或条数不齐时该条 `opts` 留空，既无重试也无兜底；界面 opts 为空时就只剩「其他（自己写）」。 | `crates/saobing-core/src/novel/n16/novel_revise_problems.rs:31-88`，commit 5192a6c，2026-12-20 |
| VERIFIED_CODE | 调用点唯一：`write_chapter_impl` 用 `_fact_bad/_fact_why/_repeat_why` 拼静默重写 hint 与进度文案，并用 `novel_revise_problems(&hard, _fact_bad, &_fact_why)` 组问答清单。 | `crates/saobing-core/src/novel/n14.rs:2122-2195`，commit 5192a6c，2026-12-20 |
| VERIFIED_CODE | 同类两轮做法已在草稿问答里验证：`draft_issue_objects` 最多 2 轮，第二轮附上次输出与格式不合格反馈，仍不足 2 条时注入兜底口径。 | `crates/saobing-core/src/novel/n14/draft.rs:500-534`，commit 5192a6c，2026-12-20 |
| ASSUMPTION | 结构化后弹窗每条事实矛盾都能拿到与本条对应的候选口径（口径模型按条数与顺序输出组）；兜底只在模型两轮都不合格时出现。 | `crates/saobing-core/src/novel/n16/novel_revise_problems.rs`，2026-12-20 |

## 行为与验收
### REQ-001: 事实矛盾逐条进问答且每条有可点候选口径
WHEN 写后校验存在非重复的事实矛盾 THEN 软件 SHALL 把模型报出的每一处矛盾作为一条独立问题列入修订问答清单（标题为该条具体问题句，判词为该条正文引用），并为每条问题生成至少 2 个候选修改口径——候选口径生成最多两轮（第二轮带上一次输出与格式不合格反馈），清洗后仍不足 2 个的问题 SHALL 填入兜底口径；软件 SHALL NOT 把多处矛盾合并成一条无选项的通用问题「事实一致性复核」。

正常路径：模型报 N 处矛盾 → 清单里出现 N 条 `src:"事实矛盾"` 的问题，各自标题不同；每条 `opts` ≥2 且不含空串或纯标点项，最多 3 项。
异常路径：复核模型调用失败/输出非 JSON/对象为空 → 无矛盾条目、不进问答（与改前一致）；口径模型两轮都失败或整体不可用（离线/未起服务）→ 每条问题填通用兜底口径「按最优解修复这一条（不引入新矛盾）」「只改有问题的那几句，保留其余内容」，不替作者做语义选择。
边界：某条矛盾的 `why` 为空时用兜底文案「本章与人物状态卡有矛盾」，`quote` 为空时判词回落为「事实一致性复核」；`quote` 仍截 40 字；`type=="duplicate"` 的旧输出项仍移入重复列表；「重复」数组条目仍不进弹窗，`novel_repeat_fix_hint` 的自动整章重写分支与静默重写（未给 revise 的调用方）文案保持逐条拼接后的一致口径（多条以「；」连接）。
回归：既有 `fact_audit_split_tests`、`revise_tests` 中硬缺口优先、hint/qa_records/repeat_fix_hint 用例语义不得回归；`cargo test --offline --workspace` 全绿；`cargo build --offline --workspace` 通过。本改动为结构拆分与选项补齐，不做矛盾/重复的语义判断。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、格式化、离线测试、构建、空闲重启控制器与界面、提交推送。
- 重启仅在 `novel_job_status` 报 busy:false 时执行，绝不 kill 8083/8089 模型进程；busy:true 时跳过并回报，交回主会话等待空闲。
- 若离线测试出现既有 204 条用例回归，停止提交并回报，不放宽断言。

## 时间估算
- 开发约 25 分钟；离线测试与构建约 5 分钟；空闲重启与 SDD 记录约 10 分钟。
