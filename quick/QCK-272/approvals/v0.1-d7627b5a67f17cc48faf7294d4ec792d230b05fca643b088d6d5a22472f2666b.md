# QCK-272 · 蓝图生理相容规则与两道校对顺序调整＋校对动作日志

## 原始意图与来源
- 2026-12-21 用户会话：确认蓝图生理相容问题（把只应由某性别承担的生理事件写到不相容角色身上）要修，并批准「都开始改」。
- ①两道蓝图校对顺序对调：先对照作者规划修事件归属与漏写错配，人物事实校对作最后一道兜底性别/年龄/身份/生理相容性；导入与开书两处入口同改。
- ②重导入时「保留旧蓝图」分支（无确认回调且已有蓝图非空）也要过人物事实校对，不再完全不校对。
- ③生成端与两道校对的规则文本明示生理相容短句：怀孕/生产/月事等生理过程只能写给女性角色，射精等只能写给男性角色，除非设定卡明确写了例外设定；不相容的事件必须改挂到相容角色或删掉。纯规则文本注入，判定归模型，代码不做关键词硬闸。
- ④两道校对加 act_log（小说工坊动作日志）：改写/未改（机械比对字数 N→M）各记一条，重试耗尽失败回落原稿也记一条。
- 本规格全脱敏：只用「人物甲／人物乙／第 N 章／阶段 A」等通用词，不含任何真实书名、人物、剧情正文。

## 目标与非目标
- 目标：调整 `audit_blueprint_against_plan` → `audit_blueprint_characters` 的调用顺序（导入正常分支＋开书流程），保留旧蓝图分支接人物事实校对；在 `novel_memory_prompt.rs` 生成端硬规则、`audit_blueprint_characters` 规则2、`audit_blueprint_against_plan` 新增规则5三处注入生理相容明示短句；两道校对成功/失败路径落 act_log；补两条源码守卫测试。
- 非目标：不改校对函数签名与解析逻辑；不做代码级关键词/性别硬闸（判定归模型）；不改用户书数据；不新增持久标志位；不 accept。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 导入正常分支已改为先 `audit_blueprint_against_plan(name, &blueprint_raw, author_idea)`（`import_plan_judged_finished.rs:119`）产出 bp0，再 `audit_blueprint_characters(name, &bp0, &roster)`（:126）兜底；旧顺序调用点无残留。 | 本单工作树，2026-12-21 |
| VERIFIED_CODE | 保留旧蓝图分支（`blueprint_cb.is_none() && !existing.is_empty()`）现走 `audit_blueprint_characters(name, &existing, &roster)`（`import_plan_judged_finished.rs:115`），roster 由 `novel_cast_block`＋【人物状态】拼装，仅人物事实校对、不对照作者规划。 | 同上 |
| VERIFIED_CODE | 开书流程同样先 `audit_blueprint_against_plan(&name, &bp_draft, idea)`（`novel_create.rs:199`）后 `audit_blueprint_characters(&name, &bp_draft, &roster)`（:205），progress 0.42/0.435 随顺序调换。 | 同上 |
| VERIFIED_CODE | 生理相容短句注入三处：生成端人物事实硬规则（`novel_memory_prompt.rs:56`）、人物事实校对规则2（`novel_archive_path.rs:370`）、对照规划校对新增规则5（:479，含「作者写明谁的事就归谁」「不得把怀孕/生产等生理过程安到生理不相容的角色身上」）。 | 同上 |
| VERIFIED_CODE | 两道校对各加 act_log：成功路径记「改写/未改（N字→M字）」（`novel_archive_path.rs:410/513`），重试耗尽失败路径记「校对失败保留原稿：first_n(last_err,120)」后回落原稿（:422/525）。 | 同上 |
| VERIFIED_CODE | 守卫测试两条：`蓝图校对规则明示生理相容短句与取证日志`（`novel_archive_path.rs:1653`，断言短句命中次数与 act_log 文案）、`导入与开书蓝图先对照规划后人物事实兜底`（:1688，断言调用顺序、保留分支仍校对、旧顺序不残留、开书 ap<ac）。 | 同上 |
| VERIFIED_CODE | `cargo test --workspace` 350 passed／0 failed（较 QCK-271 刷新基线 348 新增本单 2 条守卫），`cargo build` Finished，`cargo fmt --all -- --check` exit 0。 | /tmp/qck272-test.log、/tmp/qck272-build.log、/tmp/qck272-fmt.log，2026-12-21 |
| ASSUMPTION | 生理相容判定、事件归属改写均由模型按注入规则执行；真机导入/开书时是否稳定不再出现不相容事件，需重启后人工复核；本单只到 VERIFIED。 | 假设，2026-12-21 |

## 行为与验收
### REQ-001: 两道蓝图校对顺序对调且人物事实校对为最后一道
WHEN 导入续写蓝图（正常分支）或开书生成蓝图 THEN 软件 SHALL 先执行对照作者规划校对（`audit_blueprint_against_plan`），再以其输出执行人物事实校对（`audit_blueprint_characters`）作为最后一道；SHALL NOT 残留旧顺序（先人物事实后对照规划）调用点；SHALL NOT 改变两函数签名与输出解析。

### REQ-002: 重导入保留旧蓝图分支仍过人物事实校对
WHEN 重导入无确认回调且已有蓝图非空 THEN 软件 SHALL 保留已有蓝图但 SHALL 仍按人物事实表＋人物状态卡执行 `audit_blueprint_characters` 兜底校对；SHALL NOT 对该分支执行对照作者规划改写；SHALL NOT 修改用户书数据（校对输出即新蓝图文本，与既有写盘路径一致）。

### REQ-003: 生成端与两道校对规则明示生理相容短句
WHEN 组装蓝图生成提示词、人物事实校对提示词、对照作者规划校对提示词 THEN 规则文本 SHALL 含明示短句：怀孕/生产/月事等生理过程只能写给女性角色，射精等只能写给男性角色，除非设定卡明确写了例外设定；不相容的事件必须改挂到相容角色或删掉；对照规划校对 SHALL 新增「作者写明谁的事就归谁；未写明主语的按人物事实归到相容角色」归属条；SHALL NOT 在代码里做关键词级生理硬闸（判定归模型）。

### REQ-004: 两道校对成功与失败均落 act_log
WHEN 任一蓝图校对执行完 THEN 软件 SHALL 写一条小说工坊 act_log：成功时记「改写/未改」与草稿→输出的机械字数比对（N字→M字）；重试耗尽失败时 SHALL 记「校对失败保留原稿」并携带截断错误摘要（first_n 120），随后回落原稿；SHALL NOT 因未改写而跳过日志。

### REQ-005: 源码守卫测试锁定顺序与规则文本
WHEN 运行 `cargo test --workspace` THEN 守卫 SHALL 断言：生理相容短句在提示词与断言字面各≥2/≥1 次、act_log 文案存在于代码与断言、失败回落取证≥3 处；断言导入正常分支先规划后人物事实、保留分支仍人物事实校对、旧顺序字符串不残留、开书流程规划校对调用先于人物事实校对。

## 未决问题
- 真机导入/开书时模型是否稳定不再产出生理不相容事件，需重启服务后人工复核；本单只到 VERIFIED，不 accept。

## 允许动作与停止条件
- 本地修改（4 个源码文件已在工作树）、格式化、离线测试、构建、写本 SDD 记录；按用户 standing 授权提交推送。
- 不 kill 8083/8089；不手改用户书数据；不触发真机导入/开书写盘；不伪造 accept。

## 时间估算
- 开发 0.4 人时（顺序调换＋规则文本＋act_log＋2 守卫测试，4 文件）；验证 0.3 人时（test 350／build／fmt）；SDD 记录 0.2 人时；真机复核不计入本单。
