# QCK-244 · 人物表年龄：明写字面形式与提示词承诺对齐（年方/年满/年仅/年已/周岁）；前端两颗可见按钮＋蓝图保存后自动复核

## 原始意图与来源
- 2026-12-21 用户报告："不是人物，是人物表。好几次导入了。按理来说，他就应该识别一次12岁。昨天都还没这个问题呢。"——某角色原文明写 X 岁，人物表里却存成推断区间，反复导入仍不自愈。
- 同一条修复清单用户回复："好都改吧"，其中包含把 QCK-243 已落地的两个后端作业入口在前端挂上可见按钮。
- 代码基线＝QCK-243 后端落地后的工作树（HEAD 9955967，仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main）。QCK-243 已 ACCEPTED，其 spec 非目标明确「不改前端」，故前端入口与本轮新发现的字面契约缺口由本单承接。
- 本单＝QCK-243 的下一单：补「年方/年满/年仅/年已/周岁」这类明写字面形式取不到数字的缺口＋挂前端按钮。规格与测试全部使用 人物甲/乙/丙、第N章、X岁、剧情要点A 一类占位符，不含任何真实书名、人物名、剧情。

## 目标与非目标
- 目标：让程序的字面年龄识别兑现 `SCAN_PROMPT` 已承诺的形式（年满十二/年方二十/十八周岁），使这些明写精确值不再被推断区间锁死；并让人物子页有可直接点击的「按蓝图核对年龄」「重新提取人物表」两颗按钮，蓝图保存后自动跑一次年龄复核。
- 非目标：不改导入早退策略（`crates/saobing-app/src/cast_flow/with_cast_in_import.rs:445` 表已存在即早退，保持原样，自愈由新按钮负责）；不动导入缓存与文笔/文风弹出（另立 QCK-245）；不改 `cast_age_shift`/`cast_age_is_approx`/`cast_age_union` 的既有裁决口径；不重启服务、不碰 8083/8089。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cast_age_digit_before_sui`（`crates/saobing-core/src/cast/age.rs:152-192`）只认「ASCII 数字串或中文数字串（`CN_AGE_CHARS`）＋可选空白＋紧跟『岁』」，ASCII 与中文数字都扫；后缀不认「周岁」，也没有「年方/年满/年仅/年已」这类无「岁」字的前缀形式。 | QCK-243 后端落地后工作树（基线 9955967），2026-12-21 |
| VERIFIED_CODE | `cast_age_src_of`（`age.rs:196-215`）要求依据里字面数字与该年龄值相等（`cast_age_digit_before_sui(c) == Some(n)`）才判 explicit，否则 inferred。因此上述形式取不到数字 → 明写精确值仍被判 inferred，可被推断区间锁死。 | 同上 |
| VERIFIED_CODE | `cast_age_value_num`（`age.rs:137-149`）取数字顺序：纯 ASCII 裸值 → parse；否则 `cast_age_digit_before_sui`；否则整串中文数字解析——本单只改 `cast_age_digit_before_sui`，该函数与 `cast_age_src_of` 自动受益。 | 同上 |
| VERIFIED_CODE | `_locate_age_sentence`（`crates/saobing-core/src/cast/scan_core.rs:43-80`）候选只有 `{n}岁`、`{cn}岁`、原始年龄串，按 。！？；\n 切句、优先含 who 的句、去空白、截 60 字；「年方二十」「十八周岁」这类明写原句定位不到。 | 同上 |
| VERIFIED_CODE | `SCAN_PROMPT`（`scan_core.rs:117-134`）规则 3.1（`:125`）已向模型承诺「『X的12岁生日』『年满十二』『年方二十』『才十二岁』都算明写」，程序侧字面口径未兑现该承诺。 | 同上 |
| VERIFIED_CODE | `novel_job` 的 `cast_age_recheck` arm（`crates/saobing-app/src/novel_ui.rs:789-802`）只跑补档案（含只补空＋QCK-243 REQ-004 复核）。 | 同上 |
| VERIFIED_CODE | `cast_reextract` arm（`novel_ui.rs:803-876`）依次：缺 port/缺表/缺原书 txt 拦截 → 旧表软删进回收站 → 整本重扫（`resume=false`、`merge=false`）→ 关系复核 → 年龄复核 → 汇总消息。 | 同上 |
| VERIFIED_CODE | `novel_job` 的 job kind 前缀 `novel:{kind}`（`novel_ui.rs:535`），同一书单槽互斥，同时只能跑一个作业。 | 同上 |
| VERIFIED_CODE | 小说工坊人物子页（`crates/saobing-app/app/index.html:316-340`）在 `#cast-state`（`:318`）之后直接进分栏，没有任何表级工具条，QCK-243 的两个作业入口前端无触发点。 | 同上 |
| VERIFIED_CODE | `applyIconButtons`（`crates/saobing-app/app/app.js:261-283`）的选择器已含 `button[data-castrow]`，按 `BTN_META`（查表 `:268`）图标化并写 `data-tip`（`:279`）与 `aria-label`（`:280`）。 | 同上 |
| VERIFIED_CODE | 既有 `castrow:*` 条目见 `app.js:218-224`（`padd`/`pdel`/`eadd`/`ecopy`/`edel`/`ecall`/`graph`），每条为 `[act, 中文名, 完整说明]`。 | 同上 |
| VERIFIED_CODE | `onCastRowAct`（`app.js:4579-4611`）开头守卫：`!castFile || !castObj` 直接 toast 返回；`ecall` 分支（`:4607-4611`）先 `castDirty && saveCast`，再 `confirmBox`，再 `startNovelJob(kind, { ...nvSrv() })`。 | 同上 |
| VERIFIED_CODE | 静态 `[data-castrow]` 点击绑定在 `app.js:5046`，新增按钮只要带该属性即可复用同一条派发链。 | 同上 |
| VERIFIED_CODE | 蓝图保存成功路径（`app.js:2949-2964`）：`blueprint_save` 成功 → `loadNovelDetail()` → `confirmBox('按新蓝图校准章节计划', …)`（`:2962`）→ 用户确认后 `startNovelJob('plan_align_blueprint', …)`（`:2963`）。 | 同上 |
| VERIFIED_CODE | `checkNovelJob`（`app.js:2800-2833`）的 `prevBusy && !js.busy` 完成钩子在 `:2823-2831`，已在该处刷新小说列表与人物子页，可挂「作业结束后再弹后续确认框」。 | 同上 |
| VERIFIED_CODE | `startNovelJob`（`app.js:2576-2584`）fire-and-forget：起 job 后只调 `checkNovelJob()`，不 await 作业结束。 | 同上 |
| ASSUMPTION | 模型在真实资料上的复核召回率待用户真机点按钮观察；本单不做真机测试、不重启服务。 | 待用户观察，2026-12-21 |

## 行为与验收
### REQ-001: 字面形式与提示词承诺对齐
WHEN 机械取依据里的字面年龄 THEN `cast_age_digit_before_sui` SHALL 认「ASCII 或中文数字串＋可选空白＋紧跟『岁』或『周岁』」，并 SHALL 认「数字串前紧邻（可隔空白）『年方』『年满』『年仅』『年已』」这一前缀形式（此时不要求后接『岁』）。SHALL NOT 放宽成「句子里出现任意『岁』字就算」，SHALL NOT 引入人名/关系/剧情词表或语义猜测。既有行为 SHALL 保持不变：「才十二岁」→12、「12岁生日」→12、「十五六」这类歧义串仍取不到值、「第二十年」这类时段串仍取不到值。WHEN 定位明写原句 THEN `_locate_age_sentence` 的候选 SHALL 同步补 `{n}周岁`、`{cn}周岁` 以及 `年方/年满/年仅/年已` ＋ `{n}`/`{cn}` 组合，使这些明写原句能被逐字定位。SHALL 新增单元测试覆盖上述正例与反例，并覆盖 `cast_age_src_of("20", &["年方二十"]) == explicit`、`cast_age_src_of("12", &["年满十二"]) == explicit`、`cast_age_src_of("12", &["年方二十"]) == inferred`。

### REQ-002: 人物页两颗可见图标按钮
WHEN 用户进入小说工坊的人物子页 THEN 页面 SHALL 在 `#cast-state` 之后新增一行表级工具条，含两颗图标按钮：「按蓝图核对年龄」（`data-castrow="recheck"`）与「重新提取人物表」（`data-castrow="reextract"`）；SHALL NOT 改动、重排或重新分组任何既有按钮。两颗按钮 SHALL 有 `ICONS` 与 `BTN_META` 条目（中文名＋完整说明），经既有 `applyIconButtons` 图标化并带 hover tip。WHEN 点「按蓝图核对年龄」THEN SHALL 起 `novel_job kind:"cast_age_recheck"`（参数取 `nvSrv()`）。WHEN 点「重新提取人物表」THEN SHALL 先弹确认框列清旧表人数/关系数、说明旧表挪进回收站可还原、整本重扫会重跑关系与年龄复核，确认后才起 `kind:"cast_reextract"`；表有未保存改动时 SHALL 先保存（与 `ecall` 一致）。WHEN 没有人物表 THEN SHALL 沿用 `onCastRowAct` 既有守卫提示，SHALL NOT 起作业。

### REQ-003: 蓝图保存后自动复核年龄
WHEN `blueprint_save` 成功 THEN 软件 SHALL 自动起 `cast_age_recheck`。既有「按新蓝图校准章节计划」确认框 SHALL 延后到该作业完成后再弹（`novel_job` 单槽互斥，SHALL NOT 同时起两个作业），用户确认后再起 `plan_align_blueprint`。SHALL NOT 丢掉或替换原有校准入口，SHALL NOT 在用户没保存蓝图时起作业。

### REQ-004: 离线不回归
WHEN 跑 `cargo test --offline --workspace` THEN 软件 SHALL 全绿（QCK-243 后基线 257 条，本单新增后条数增加），SHALL NOT 为通过测试放宽既有断言。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。WHEN 跑 `cargo fmt --all -- --check` THEN SHALL 无差异。WHEN 跑 `node --check crates/saobing-app/app/app.js` THEN SHALL 通过。测试不读任何真实书内容，临时目录用占位书名并结束清理。

## 未决问题
- 复核提示词在真实资料（人物状态卡/续写蓝图）上的召回率、以及重提取后表里是否落成精确值，待用户真机点按钮观察；本单只交付代码级验收。
- 「年方及笄」「二八年华」这类典故式年龄不在本单口径内（需要语义判断），观察后再议。

## 允许动作与停止条件
- 允许：本地修改 Rust 与前端静态文件（`app.js`/`index.html`）、`cargo fmt`、离线测试、离线构建、`node --check`、SDD 记录到 IMPLEMENTING 与后续验证。
- 停止条件：不 kill 任何进程、不碰 8083/8089、不重启服务、不读取或输出用户小说正文/章节计划/续写蓝图/时间线/人物状态卡/人物表内容、不输出任何 API Key、不提交不推送。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 一律不读内容；本单不做真机测试。
- 若发现需要词表/规则才能判断年龄归属或语义年龄，停止并回报，不在程序里硬编码人物关系、人名或剧情例子。

## 时间估算
- REQ-001 字面分支＋定位候选：25 分钟；REQ-001 单元测试：20 分钟；REQ-002 两颗按钮（HTML 行＋`ICONS`/`BTN_META`＋`onCastRowAct` 分支）：25 分钟；REQ-003 保存后自动复核与确认框延后：20 分钟；REQ-004 离线测试/构建/fmt/node --check：25 分钟；SDD 记录：10 分钟。合计约 2 小时。
