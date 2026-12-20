Change: QCK-239
Version: v0.1
Spec-Hash: a65b05fbcb619b40911fea72cca70a4872312f33054e6fae7b2b1c09dd3778b3

Change: QCK-239 · Version: v0.1 · Spec-Hash: a65b05fbcb619b40911fea72cca70a4872312f33054e6fae7b2b1c09dd3778b3

# QCK-239 · Design

Change: QCK-239 · Version: v0.1 · Spec-Hash: a65b05fbcb619b40911fea72cca70a4872312f33054e6fae7b2b1c09dd3778b3

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，分支 main，提交基线 60205df）。
- `crates/saobing-core/src/novel/common.rs`：新增三个共用常量（各模块经 `pub use common::*` 可见）——`CONTINUITY_RULES`（四处共用的完整四条口径，通用表述无例子）、`CONTINUITY_RULES_SHORT`（≤`NOVEL_REQ_ITEM_CHARS` 的单句版，供验收条目自成一条不被切）、`CONTINUITY_OLD_HISTORY_EXEMPT`（旧章历史条目的可变属性豁免句）。纯文本常量，不做关键词匹配。
- `crates/saobing-core/src/novel/n15.rs`：
  1. 拆出纯函数 `pub fn fact_audit_prompt(body, state_text, author_answers, prev_text, tl_text) -> String`，`novel_fact_audit` 加第 5 个参数 `tl_text` 后调用它（调用方只有 `n14.rs:2127`）。规则3 改为"数量/件数写错才算错，佩戴/携带/持有状态按统一口径判"；规则9 改为"数量/处境写错才算矛盾，外观/佩戴/持有/身体状态按统一口径判"；规则9 后整段插入 `CONTINUITY_RULES`；两处豁免句追加"可变属性跨章/跨天自然变化、持续状态无改变交代默认延续也不能报冲突"；"不是矛盾的不要列"段同步补；prev_text 注入头改成按统一口径判的措辞；`tl_text` 非空才拼时间线节（空则整节不出现）。
  2. 拆出 `pub fn plan_fact_check_prompt(plan_text, state_text)`，在既有场景/位置/姿势豁免后插入 `CONTINUITY_RULES` ＋一句"计划里让可变属性换状态或沿用持续状态都不算冲突"，保留"只有不可逆/写定数量/身份称呼被打破才报"。
  3. `_audit_prompt` 的【约束·旧章历史】句尾插入 `CONTINUITY_OLD_HISTORY_EXEMPT`（原句保留，只补豁免）。
- `crates/saobing-core/src/novel/n14/draft.rs`：拆出 `pub(super) fn draft_check_prompt(name,n,ctx,note,hint,draft,rows_txt,k,tl_text)`，判定句"只按本章核对"后注入 `CONTINUITY_RULES`；`check_chapter_draft` 加参数 `tl_text`，时间线块在 `format!` 之后追加（排在【上下文】之后，不参与 10000 字截断）。调用方 `n14.rs:1197/1403` 传 `timeline_audit_block(name, n)`。
- `crates/saobing-core/src/novel/n16/novel_req_hard.rs`：在既定事实条目之后 `out.push(CONTINUITY_RULES_SHORT.to_string())`——该函数每条按 60 字截断，接在长条目末尾会被切掉，故自成一条；`约束:true` 标记与旧章历史判定不受影响。
- `crates/saobing-core/src/novel/n21.rs`：新增 `pub fn timeline_audit_block(name,&n)` → 纯函数 `pub fn timeline_audit_block_of(tl:&Value)`；常量 `TIMELINE_AUDIT_DAYS=3`、`TIMELINE_AUDIT_NODES=12`、`pub const TIMELINE_AUDIT_CHARS=800`。窗口取"当前故事日及最近 3 个故事日"与"最近 12 条"的更短者（窗口一无节点时退回最近 12 条），复用 `ev_line`；超预算时先丢最早的无 `state_changes` 节点、再丢最早节点，至少留 1 条，末尾再按 800 字硬截（`tchars_local`）；只留一句"按时间点判断可变属性，持续状态无改变交代默认延续"，不带写章长规则；events 空返回空串。写章用 `timeline_block` 一字未动。
- `crates/saobing-core/src/novel/n18/memory_ckpt.rs`：`prompt2` 在"旧卡里不可逆/已终结的事实必须原样保留"后加粗插入可变属性整行替换要求（同一条属性只留当前值、不累积多行「（第N章）」、没改变的持续状态照旧一行、程序不代拼新旧值）；`NOVEL_CARD_KEEP` 回填与 `cast_merge` 未出场人物整块保留逻辑不改。
- `crates/saobing-core/src/novel/n18/plot_fact_merge.rs`：`novel_other_facts_block` 尾注补"带章号的行是按时间累积的记录：可变属性以最新那条为准，无改变交代的持续状态默认延续；数量与不可逆事实仍按已写定记录核对"。`_plot_fact_merge` 程序合并行为不变（不整表重写模型输出、不加清理脚本）。
- `crates/saobing-core/src/novel/n14.rs`：事实复核调用处新增 `let tl_audit = timeline_audit_block(name, n);` 并透传；草稿检查两处透传。

## REQ-001 实现与验证
- 四处注入点：`fact_audit_prompt`、`draft_check_prompt`、`plan_fact_check_prompt` 共用 `CONTINUITY_RULES`；验收侧用 `CONTINUITY_RULES_SHORT` 自成一条；旧章历史侧用 `CONTINUITY_OLD_HISTORY_EXEMPT`。口径四条（按章号理解/默认延续/最新明确改变为准/仍报硬矛盾）逐条保留，数量、[不可逆]、[作者确认]硬校验不删。
- 验证：`n15.rs::continuity_rules_tests`（统一口径四条齐全、事实复核提示词含统一口径并可注入精简时间线、写前计划核对提示词含统一口径）、`n14/draft.rs::continuity_tests`、`n16/novel_req_hard.rs::continuity_req_tests`（短条目 ≤60 字）、`n15.rs::old_history_audit_tests` 增断言。

## REQ-002 实现与验证
- 调用链：写章流水线 → 草稿检查 `check_chapter_draft(..., &timeline_audit_block(name,n))`；写后 `novel_fact_audit(..., &tl_audit)`。时间线读 时间线.json 的 `events`/`current`，纯机械裁剪。
- 验证：`n21.rs::timeline_audit_tests`（空 events 返空串、只取当前天及最近两天、同日多条按 12 条上限取最近、超 800 字先丢无状态变化的最早节点并守住上限、不含写章长规则字样）；草稿侧断言时间线索出现在【上下文】之后且上下文仍被截到 10000 字。

## REQ-003 实现与验证
- 提示词侧要求新值整行替换；程序侧 `cast_merge` 整块替换＋仅回填 `NOVEL_CARD_KEEP` 标记行，天然满足"标记行不被覆盖、可变属性不跨章累积"。旧账本清理不做（测试期重新导入/重写）。
- 验证：`n18/cast_merge.rs::continuity_tests`（旧可变属性行不保留、新值在位、[不可逆]/[作者确认]回填、未出场人物整块保留）。

## REQ-004 实现与验证
- 写章 `timeline_block`（`n21.rs:287`）与 `prompt_defaults/write_chapter.md` 未改；只新增校验侧块函数，注入量 ≤800 字/次。
- 验证：`git diff` 确认写章注入点无改动；`cargo test --offline --workspace` 全量（基线 210 → 新增脱敏用例后全绿）。

## 影响与回滚
- 涉及仓库/文件：controller 单仓 9 个 Rust 文件（见上）。不改前后端接口、不改数据文件格式、不改配置、不碰模型进程与弹窗。
- 兼容性：函数签名变化（`novel_fact_audit`、`check_chapter_draft`）仅影响 crate 内调用点，已全部更新；`fact_audit_prompt`/`plan_fact_check_prompt`/`timeline_audit_block*` 为新增 pub 项。旧书状态卡里已累积的多行可变属性不做迁移。
- 回滚：`git revert` 本次提交即可；无数据迁移、无落盘格式变化，回滚后旧提示词与注入行为完全复原。

## 验证层次
- 本地离线：`cargo fmt --all`、`cargo test --offline --workspace`（落 `/tmp/qck239-test.txt`）、`cargo build --offline --workspace`（落 `/tmp/qck239-build.txt`）、`git diff`（落 `/tmp/qck239-diff.txt`）。
- 业务验收：由用户下次自然写章/校验时确认跨天换装与携带物不再被误报（本次不做真机弹窗、导入、写章测试，不读真实书内容）。
- 外部授权：空闲重启（仅在 `novel_job_status` busy:false 时 `systemctl --user restart`）与提交推送已获 2026-12-20 授权；不 kill 8083/8089。
