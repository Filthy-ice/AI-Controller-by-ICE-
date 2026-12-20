Change: QCK-272
Version: v0.1
Spec-Hash: d7627b5a67f17cc48faf7294d4ec792d230b05fca643b088d6d5a22472f2666b

# QCK-272 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 211fd87＋未提交工作树）。
- 性质：纯提示词规则文本＋校对调用顺序调整＋act_log 埋点＋源码守卫测试；不改校对函数签名、控制流重试结构或解析逻辑；无新 RPC、无磁盘 schema、无业务状态机变更、无外部写。
- 涉及 4 文件：`crates/saobing-core/src/novel/n06/novel_archive_path.rs`（两道校对规则＋act_log＋测试模块）、`novel_memory_prompt.rs`（生成端硬规则）、`import_plan_judged_finished.rs`（导入顺序＋保留分支）、`novel_create.rs`（开书顺序）。

## REQ-001 实现与验证
- 位置：`import_plan_judged_finished.rs:119/126` 正常分支改为 `audit_blueprint_against_plan(name, &blueprint_raw, author_idea)` → `audit_blueprint_characters(name, &bp0, &roster)`；`novel_create.rs:199/205` 开书同序，progress 0.42（对照规划）→0.435（人物事实）。
- 边界：函数签名与返回处理不变；旧顺序调用点删除。
- 验证：V-001 回归（守卫测试 `导入与开书蓝图先对照规划后人物事实兜底` 断言顺序与旧顺序不残留）。

## REQ-002 实现与验证
- 位置：`import_plan_judged_finished.rs:115` 保留分支 `blueprint_cb.is_none() && !existing.is_empty()` 时以 `existing` 为草稿、`novel_cast_block`＋【人物状态】拼 roster，执行 `audit_blueprint_characters(name, &existing, &roster)`；不再走对照作者规划。
- 边界：roster 组装从原 else 分支上提到 if 之前复用 `state_txt`；写盘路径不变。
- 验证：V-001 回归（守卫断言 `audit_blueprint_characters(name, &existing, &roster)` 存在）。

## REQ-003 实现与验证
- 位置：生理相容明示短句注入三处——`novel_memory_prompt.rs:56` 人物事实硬规则；`novel_archive_path.rs:370` 人物事实校对规则2（含「除非设定卡明确写了例外设定」豁免）；`novel_archive_path.rs:479` 对照规划校对新增规则5（作者写明谁的事就归谁；未写明主语按人物事实归相容角色；不得把怀孕/生产等安到生理不相容角色）。
- 边界：纯规则文本，模型判定；无 `.contains(生理词)` 类代码闸。
- 验证：V-001 回归（守卫断言短句出现次数）＋ V-003 构建。

## REQ-004 实现与验证
- 位置：`novel_archive_path.rs:410/513` 成功路径 act_log「《{}》蓝图人物事实校对：改写/未改（N字→M字）」（`out != draft` 判定改写，`chars().count()` 机械字数比对）；:422/525 重试耗尽 act_log「校对失败保留原稿：first_n(&last_err,120)」后 `return draft.to_string()`。
- 边界：未改写亦记；日志只含书名占位与机械计数，脱敏。
- 验证：V-001 回归（守卫断言 act_log 文案在代码≥2 处、失败取证字面≥3）＋ V-003 构建。

## REQ-005 实现与验证
- 位置：`novel_archive_path.rs:1653/1688` 两条 `#[test]` 源码守卫（`include_str!` 读本文件与 `import_plan_judged_finished.rs`、`novel_create.rs`、`novel_memory_prompt.rs`）。
- 边界：静态断言，不发模型请求、不写盘。
- 验证：V-001 全量回归 350 passed 即本 REQ 验收；V-002 fmt。

## 影响与回滚
- 涉及仓库：controller 4 文件。无兼容性破坏：提示词文本、调用顺序与日志行变化，无 RPC/schema/状态机变更。
- 回滚：`git checkout -- <4 files>` 回基线，顺序/规则/日志/守卫一并撤销。

## 验证层次
- 本地静态：`cargo test --workspace`（V-001，350 passed／0 failed）、`cargo fmt --all -- --check`（V-002 exit 0）、`cargo build --workspace`（V-003 Finished）。
- 业务验收：真机导入/开书观察生理相容事件是否消失、保留分支校对是否生效——本单未做，停在 VERIFIED，不 accept。
- 记录：重跑输出由 check 落 `quick/QCK-272/evidence/`；先前日志 /tmp/qck272-test.log、/tmp/qck272-build.log、/tmp/qck272-fmt.log、diff /tmp/qck272-s1-diff.patch。测试与记录无真实书名/人物/剧情。
