Change: QCK-244
Version: v0.1
Spec-Hash: ae5532b55607125884ccbdc59856bf6625e28c3beff3a69cae75ff5a789383c6

# QCK-244 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit 9955967 ＋ QCK-243 后端落地后的工作树。
- 本单分两派实施：
  - T-001（本派）＝后端字面补全：`crates/saobing-core/src/cast/age.rs`、`crates/saobing-core/src/cast/scan_core.rs`、`crates/saobing-core/src/cast.rs`（仅测试），对应 REQ-001＋REQ-004。
  - T-002（下一派）＝前端：`crates/saobing-app/app/app.js`、`crates/saobing-app/app/index.html`，对应 REQ-002＋REQ-003＋REQ-004。
- 总原则：语义判断（这句年龄写的是谁）继续交模型；程序只做机械字面处理（数字串扫描、前后缀字面匹配、逐字定位原句）。代码/测试/文档只用 人物甲/乙/丙、第N章、X岁 一类占位符。
- 后端两派共用 `cast_age_digit_before_sui` 这一个字面口径出口：`cast_age_value_num`（`age.rs:137-149`）、`cast_age_src_of`（`age.rs:196-215`）、`cast_age_union` 都复用它，改一处即全线受益，不改它们的裁决逻辑。

## REQ-001 实现与验证
- 落点 `cast_age_digit_before_sui`（`crates/saobing-core/src/cast/age.rs:152-192`）：保留既有「ASCII 数字串 / 中文数字串（`CN_AGE_CHARS`）＋可选空白＋紧跟『岁』」两条分支，在同一趟扫描里增加两个命中条件——
  1. 后缀也认「周岁」：跳过空白后接下来两个字符为 `周岁` 亦命中（单字 `岁` 先判，按串顺序判，避免把「周岁」里的「岁」当单字命中）。
  2. 前缀形式：数字串起点 `i` 处取 `cs[..i]` 去尾部空白，若以「年方」「年满」「年仅」「年已」之一结尾，则该数字串直接命中（不要求后接『岁』）。ASCII 与中文数字都支持前缀形式，中文数字仍走 `cast_age_cn_parse`（「十五六」歧义拒绝规则不变）。
  命中即返回第一个值；文档注释一行说明新增口径，并保留「仍只做机械字面初判、不做归属裁决」。
- 落点 `_locate_age_sentence`（`crates/saobing-core/src/cast/scan_core.rs:43-80`）候选集合：在 `{n}岁`、`{cn}岁`、原始年龄串之外补 `{n}周岁`、`{cn}周岁`、`年方/年满/年仅/年已` ＋ `{cn}`/`{n}` 组合；切句、优先含 who、去空白、截 60 字等其余逻辑不动。
- 落点 `crates/saobing-core/src/cast.rs` 的 `#[cfg(test)] mod tests`（参照既有 `扫描单独记录年龄依据并定位明写原句`，`cast.rs:226-242`）：正例覆盖 年方二十/年满十二/年仅十六/年已四十/十八周岁/18周岁/年方 二十/年方12 与既有 才十二岁/他今年 12 岁；反例覆盖 第二十年/十五六/约二十岁（先跑实测再定断言）与「人物甲的12岁生日」→12 保持；来源初判覆盖 `cast_age_src_of` 三条例外组合；定位覆盖含「年方二十」「年满十八周岁」的句子命中。
- 验证：`cargo test --offline --workspace`（V-001）；`SCAN_PROMPT` 文案不改（本单是让代码兑现已承诺的形式）。

## REQ-002 实现与验证
- 落点 `crates/saobing-app/app/index.html:316-340`：在 `#cast-state`（`:318`）之后插一行表级工具条，两颗按钮 `data-castrow="recheck"`、`data-castrow="reextract"`，不改既有按钮结构与顺序。
- 落点 `crates/saobing-app/app/app.js`：`ICONS` 补两枚图标键；`BTN_META`（既有 `castrow:*` 条目 `:218-224`）补 `'castrow:recheck'`、`'castrow:reextract'` 两条 `[act, 中文名, 完整说明]`，由既有 `applyIconButtons`（`:261-283`）自动图标化并写 `data-tip`。
- 落点 `onCastRowAct`（`:4579-4611`）新增两个分支，沿用开头 `!castFile || !castObj` 守卫（无表只提示不起作业）：`recheck` 走 `castDirty && saveCast` 后 `startNovelJob('cast_age_recheck', { ...nvSrv() })`；`reextract` 先 `confirmBox` 列旧表人数/关系数、说明软删进回收站可还原、整本重扫会重跑关系与年龄复核，确认后才 `startNovelJob('cast_reextract', { ...nvSrv() })`（口径与 `ecall` 分支 `:4607-4611` 一致）。静态绑定 `:5046` 已覆盖 `[data-castrow]`，动态渲染处照既有链路走 `applyIconButtons`。
- 后端 arm 已就绪：`cast_age_recheck`（`crates/saobing-app/src/novel_ui.rs:789-802`）、`cast_reextract`（`:803-876`），本单不改 Rust 作业逻辑。
- 验证：`node --check crates/saobing-app/app/app.js`（V-002）＋浏览器人工看点（真机验收由用户执行，不重启服务、不碰 8083/8089）。

## REQ-003 实现与验证
- 落点 `app.js:2949-2964`（`blueprint_save` 成功路径）：保存成功后先 `startNovelJob('cast_age_recheck', { ...nvSrv() })`，并把「按新蓝图校准章节计划」`confirmBox`（`:2962`）与随后的 `plan_align_blueprint`（`:2963`）挂到作业完成钩子，避免与 `cast_age_recheck` 争抢 `novel_job` 单槽（`novel_ui.rs:535` 前缀 `novel:` 互斥）。
- 落点 `checkNovelJob` 的完成钩子（`app.js:2800-2833`，`prevBusy && !js.busy` 段 `:2823-2831`）：仅当刚结束的 kind 是本单挂上的 `cast_age_recheck` 时弹延后的校准确认框，确认后才 `startNovelJob('plan_align_blueprint', …)`；原校准入口与文案不丢不换。
- 幂等与边界：`startNovelJob`（`:2576-2584`）是 fire-and-forget，待决状态用模块级变量保存、弹出后即清空；用户没保存蓝图、保存失败、或人物子页未打开时 SHALL NOT 起 `cast_age_recheck`；作业失败同样只提示不静默改计划。
- 验证：`node --check`（V-002）＋离线测试不受影响（V-001）；真机保存一次蓝图观察两步顺序由用户验收。

## REQ-004 实现与验证
- `cargo test --offline --workspace` 全绿（基线 257 条，本单新增后增加），不为过测试放宽既有断言；`cargo build --offline` 成功；`cargo fmt --all -- --check` 无差异；`node --check crates/saobing-app/app/app.js` 通过。
- 测试只用占位书名/人名，临时目录结束清理；`git status --porcelain` 核验本派未触碰 `crates/saobing-app/app/`。
- 验证：V-001（cargo test，覆盖 REQ-001..004）、V-002（node --check，覆盖 REQ-002..004），均 kind=VERIFIED_CODE、environment=local、required=true。

## 影响与回滚
- 影响面：字面年龄识别（扫描定位、来源初判、值取数）、人物子页新增一行工具条、蓝图保存后的后续动作顺序。`cast_age_shift`/`cast_age_is_approx`/`cast_age_union` 的裁决口径、导入早退策略、作业后端逻辑均不改。
- 数据兼容：无 schema 变化；新增前缀形式只会把原先判 inferred 的明写行改判 explicit，不会把已 explicit 的行降级。
- 回滚：后端 `git revert` 本派提交即可；前端两颗按钮是独立 DOM 行＋两个 `BTN_META` 条目＋两个 `onCastRowAct` 分支，删除即回到 QCK-243 状态；REQ-003 的确认框延后若引发问题，可退回「保存即弹校准框」的原顺序。
- 风险：`cast_age_union` 复用同一函数，前缀规则若误命中（如「年满十二载又三」）会把 inferred 提前定成 explicit——用反例测试锁定；`novel_job` 单槽下自动复核可能占用用户正要起的其它作业，故只在 `blueprint_save` 成功路径触发。

## 验证层次
- 本地静态：`cargo fmt --all -- --check`、`node --check`、源码 grep（无真实人名/书名）。
- 本地离线：`cargo test --offline --workspace`、`cargo build --offline`。
- 无 Mock／沙箱／生产写入；不做真机测试、不重启服务、不碰 8083/8089（本单边界）。
- 业务验收：代码级验收＝离线测试全绿＋两颗按钮与自动复核按 REQ-002/REQ-003 实现；真机点按钮与观察复核召回率由用户在 implementation 后确认并记录。
