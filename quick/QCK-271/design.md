Change: QCK-271
Version: v0.1
Spec-Hash: afa486e241972ee1b0ce4c23fee91dd98928d25a721e855dab298e42758d30f6

# QCK-271 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit e5d71c2＋未提交工作树）。
- 性质：纯提示词文案调整＋核查改写日志埋点，不改任何核查函数签名、控制流或解析逻辑；无新 RPC、无磁盘 schema、无业务状态机变更、无外部写。
- 两个共享常量：
  - `PLAN_TIME_PRESERVE`（`crates/saobing-core/src/novel/n06/plan_audit.rs:6`）：改写保留原行时间定位、缺则按时间线补、跨度由模型判。以 `format!("{}\n{}", base, PLAN_TIME_PRESERVE)` 追加到各核查改写 base（`plan_audit.rs:36/342/355/384/469/533`）。
  - `BLUEPRINT_WINDOW_DONE_RULE`（`crates/saobing-core/src/novel/n06/blueprint_stage.rs:281`）：窗口外已标注章号/阶段事件视为已完成、不得重演。接线到 `plan_audit.rs:385/470`、`novel_archive_path.rs:602`、`novel_extend_outline.rs:655` 及蓝图切片注入。
- 涉及 9 文件：`n01.rs`、`n03.rs`、`n05/volume.rs`、`n06/blueprint_stage.rs`、`n06/plan_state.rs`、`n06/plan_audit.rs`、`n06/novel_archive_path.rs`、`n06/novel_extend_outline.rs`、`n14/draft.rs`。
- act_log：各核查改写执行完写入小说工坊动作日志，改写行数 n（含 0）随动作记录；`plan_audit.rs`／`novel_archive_path.rs`／`novel_extend_outline.rs`／`n14/draft.rs`／`n03.rs`／`n05/volume.rs` 内调用点合计 51 处（含定义）。

## REQ-001 实现与验证
- 位置：计划生成入口提示词（`n01.rs` 首批约 :1258、`novel_extend_outline.rs`、`n05/volume.rs`、`n03.rs`）在每章事件行要求前追加"时间定位"文案：跨天/周/年写清过了多久，紧接同一时段写清承接；跨度交给模型判定。
- 边界：代码只做规则注入，不做关键词级时间硬闸（无 `.contains(时间词)` 阻断）。
- 验证：由 V-001 全量回归（含既有生成用例）＋ V-002 构建佐证。

## REQ-002 实现与验证
- 位置：`plan_audit.rs` 各核查改写 base 以 `format!` 追加 `PLAN_TIME_PRESERVE`（:36/342/355/384/469/533）；模板要求"保留原行时间定位不得改丢，缺则按时间线补，跨度由模型判"。
- 边界：不改核查函数签名/解析；`PLAN_TIME_PRESERVE` 文案含"不得把原有时间信息改丢""同日下午"（测试 :769/770 断言）。
- 验证：V-001 回归（含 `核查没接时间保留规则` 断言 :764）。

## REQ-003 实现与验证
- 位置：`blueprint_stage.rs` 成长块抬头"全书事实·只作状态参照，不是本批任务清单"（:455）；全局约束块"时间跨度照抄执行；结局走向是全书结局参照…窗口外不得重演"（:448）；`BLUEPRINT_WINDOW_DONE_RULE` 定义（:281）并在 :456 随成长块注入；成长块为空时机械兜底注入一次（测试 `窗口外已完成事件规则随成长块注入一次` :964）。
- 边界：不新增持久标志位；空块兜底为幂等注入一次。
- 验证：V-001 回归（含 `全书事实·只作状态参照` 断言 :972）＋ V-002 构建。

## REQ-004 实现与验证
- 位置：`blueprint_stage.rs` 对照蓝图核查新增跨阶段复述判定条（:951）；`plan_audit.rs`/`novel_archive_path.rs` 的分卷范围与时间线年龄核查接 `BLUEPRINT_WINDOW_DONE_RULE`（`plan_audit.rs:385/470`、`novel_archive_path.rs:602`），把窗口外已完成事件的重演判为错置。
- 边界：判定条覆盖成长/全局/结局/必须遵守/大纲结局来源；不改既有解析函数。
- 验证：V-001 回归＋ V-002 构建。

## REQ-005 实现与验证
- 位置：`plan_state.rs` 临时记忆卡维护规则文案——已终结临时状态必须前进到终结后状态，不得继续当作当前状态。
- 边界：仅提示词层，不手改用户书数据。
- 验证：V-001 回归。

## REQ-006 实现与验证
- 位置：`blueprint_stage.rs:954` 既定事实块抬头"【已排计划（既定事实，窗口外事件若已在此落实则不算漏）】"；`novel_archive_path.rs` 对应解析不变，仅块头标注已完成不得重演。
- 边界：不改既定事实解析函数签名/逻辑。
- 验证：V-001 回归（含 `核查缺窗口外既定事实块头` 断言 :955）。

## REQ-007 实现与验证
- 位置：`plan_audit.rs`/`novel_archive_path.rs`/`novel_extend_outline.rs`/`n14/draft.rs`/`n03.rs`/`n05/volume.rs` 各核查改写完成后调 `act_log` 写小说工坊动作日志，携带该道改写行数 n；n=0 亦记一条。
- 边界：日志内容脱敏；不因 n=0 跳过；不改核查返回结构。
- 验证：V-001 回归＋ V-002 构建；V-003 空闲重启冒烟确认服务与 RPC 往返正常（`__ping__` ok／job busy:false）。

## 影响与回滚
- 涉及仓库：controller 9 文件（见上）。无兼容性破坏：仅提示词文本与日志行变化，无 RPC/schema/状态机变更。
- 回滚：`git checkout -- <9 files>` 回基线 e5d71c2，时间保留/窗口外规则/act_log 埋点一并撤销。

## 验证层次
- 本地静态：`cargo test --workspace`（V-001，348 passed／0 failed，业务用例数不变）、`cargo build -p saobing-app`（V-002，Finished）。
- 运行态：只读冒烟 `__ping__`／`novel_job_status`／`style_job_status`（V-003，服务空闲、RPC 往返 ok），日志 `/tmp/qck271-smoke.json`。
- 业务验收：真机连续生成/核查观察时间定位保留与窗口外重演是否消除——本单未做，停在 VERIFIED，不 accept。
- 记录：`/tmp/qck271-s3-test.log`、`/tmp/qck271-s3-build.log`、`/tmp/qck271-s4-*.log`。测试与记录无真实书名/人物/剧情。
