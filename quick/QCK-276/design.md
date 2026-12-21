Change: QCK-276
Version: v0.1
Spec-Hash: 7b019f48f2a22be262c4d6ca0b0e38ae87695c2cea1e5b3e6f86b87a6f384282

# QCK-276 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 1c2586f＋未提交工作树）。
- 15 个文件（/tmp/qck276-s1-diff.patch）：`crates/saobing-core/src/novel/` 下 common.rs、n04.rs、n05/volume.rs、n06/{novel_archive_path,novel_extend_outline,novel_memory_prompt,plan_audit,plan_state}.rs、n15.rs、n16/novel_req_hard.rs；`prompt_defaults/` 下 plan_from_blueprint.md、plan_calibrate.md、detail_volume.md、detail_volume_confirmed.md；`prompts.rs`。
- 纯提示词/口径文本与共用常量改动：不改 Tauri RPC 契约、不改数据库/schema、不写任何书数据文件、不改盘上手改模板、无外部写（提交推送按用户授权）。
- 全脱敏：设计描述只用「人物／物件／计划行」通用词，不含具体书名、人物名、物件名。

## REQ-001 实现与验证
- `common.rs:206/:219/:223`：三常量改写为三层语义（持续/恒定事实默认延续；具体时刻佩戴/持有状态属可变属性，随场景自然变化不算矛盾，动词列举不限；有明确改变记录以最新为准；同章同时点自相矛盾/不可逆/跨度内不可能/数量件数错照报）；SHORT 压至 58 字（≤NOVEL_REQ_ITEM_CHARS=60）。写章链四道关引用共用常量自动跟随。
- 验证：V-001（workspace 回归）、V-004（`连续性` 过滤守卫：关键短语在位＋旧混写口径清零）。

## REQ-002 实现与验证
- `common.rs:230` 新增 `CONTINUITY_RULES_PLAN`（含「计划没提到某持续事实不等于它改变/丢失，不得据此判倒退或改写」）；`common.rs:243` 新增 `CONTINUITY_RULES_BLUEPRINT`（起点承接既定事实、可规划后续改变但不得无依据把起点写成已改变、校对时没提到不算矛盾）。
- 验证：V-001、V-004（三层语义守卫断言两个新版关键句）、V-005（注入点 grep 计数）。

## REQ-003 实现与验证
- PLAN 版注入：plan_audit.rs 六道（:38/:346/:361/:392/:479/:545）；novel_archive_path.rs 蓝图对齐审核（:649）＋渲染注册（:955/:971）；novel_extend_outline.rs 分批续排 total_rule（:710）＋单章补排 q2（:891）；volume.rs 本卷细化渲染两处（:251/:281）＋单章计划补排（:690）；n04.rs 校准变量注册（:491）。
- BLUEPRINT 版注入：novel_memory_prompt.rs:118 续写蓝图生成拼装；novel_archive_path.rs:381/:488 两道蓝图校对（audit_blueprint_characters／audit_blueprint_against_plan）。
- 临时状态卡推进新增第 4 条：plan_state.rs:61（持续事实无明确改变默认延续，计划没提到不等于改变/丢失，不得从卡上删掉）。
- 各处「不许倒退」死规则句加口径限定。
- 验证：V-001、V-004（`注入` 与 `临时状态卡` 守卫）、V-005（逐文件 PLAN/BLUEPRINT/卡条 grep 计数）。

## REQ-004 实现与验证
- prompts.rs:27/:71/:105/:135 四模板占位符列表加 `continuity_plan`，:218 注册含义说明（计划版口径含义）。
- plan_from_blueprint.md、plan_calibrate.md、detail_volume.md、detail_volume_confirmed.md 加 `{{continuity_plan}}` 占位符，组装段引用。
- 验证：V-001、V-004（`计划模板含连续性占位符且已注册` 守卫）、V-005（prompts.rs 计数＋四模板占位符 grep）。

## REQ-005 实现与验证
- 豁免不加：NOVEL_BLUEPRINT_NEW_FMT／novel_create.rs（开书蓝图）、n21.rs（时间线锚点）、write_chapter.md（写章生成）、导入提取、n18/plot_fact_merge.rs。本单 diff 不含上述文件。
- 验证：V-001、V-006（git diff 名单排除式 grep）。

## REQ-006 实现与验证
- common.rs tests mod 新增 7 守卫（含 concat 构造禁字面防自命中、具体物件名禁字面）；n15.rs、n16/novel_req_hard.rs 旧断言更新到新措辞。
- `cargo fmt --all -- --check` 通过（空输出 exit 0）；`cargo test --workspace` saobing-core 367 passed／0 failed、saobing-app 7 passed／0 failed；`cargo build -p saobing-app` 成功。
- 验证：V-001、V-002、V-003、V-004。

## 影响与回滚
- 涉及仓库：controller 仅 15 个 saobing-core 文件。无盘上 schema 变化、无数据迁移；旧口径文本随常量更新，读盘书数据不受影响。
- 行为面：计划/蓝图链模型按三层语义判定，随场景自然摘戴不再被判矛盾，持续事实不再被机械判倒退；缺占位符的盘上手改模板按已知机制退回默认模板（只读探测已统计，见 evidence）。
- 回滚：`git checkout -- <15 文件>` 回基线 1c2586f 工作树。

## 验证层次
- 本地：`cargo test --workspace`（V-001）、`cargo fmt --all -- --check`（V-002）、`cargo build -p saobing-app`（V-003）、守卫测试子集（V-004）、结构注入 grep（V-005）、豁免名单（V-006）。
- 运行态：真机对受影响书重排计划（持续物件不被写丢、审核不误判）——待用户业务验收，本单停在 VERIFIED 不 accept。
- 记录：check 输出落 `quick/QCK-276/evidence/`；既有日志 /tmp/qck276-s1-test.log、/tmp/qck276-s1-build.log、/tmp/qck276-s1-fmt.log、diff /tmp/qck276-s1-diff.patch；模板探测 /tmp/qck276-s2-template-probe.log。
