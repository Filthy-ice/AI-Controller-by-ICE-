# QCK-243 · 人物表年龄：明写精确值不再被推断区间锁死；写章更新走并表裁决；补档案升级为按蓝图复核；新增重提取入口

## 原始意图与来源
- 2026-12-21 用户报告："不是人物，是人物表。好几次导入了。按理来说，他就应该识别一次12岁。昨天都还没这个问题呢。"——某角色原文明写 X 岁，人物表里却存成推断区间（如 约15~18岁），反复导入仍不自愈；前一天（QCK-240 之前）没有该问题。
- 同一条消息里用户还提到："我导入后删除掉，然后重新导入的时候…文笔和文风…突然间弹出来的"——该缓存弹出问题属 QCK-244，本规格不含。
- 代码基线 commit 9955967（QCK-242），仓库 controller（`/home/zhanghaobing/骚冰控制器-rs`，main）。
- 本单只做 Rust 后端＋离线测试；前端按钮留给下一单。规格与测试全部使用 人物甲/乙/丙、第N章、X岁、剧情要点A 一类占位符，不含任何真实书名、人物名、剧情。

## 目标与非目标
- 目标：让原文明写的精确年龄在扫描、写章更新、补档案三条路径上都不再被推断区间覆盖或降级；提供一个能自愈旧错值的重新提取入口。
- 非目标：不改前端（`app.js`/`index.html`/`style.css` 一律不动）；不改导入早退策略（`with_cast_in_import.rs:445` 表已存在即早退，保持原样，自愈由新按钮负责）；不动缓存与文笔/文风弹出（QCK-244）；不重启任何服务、不碰 8083/8089。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cast_age_is_approx`（`crates/saobing-core/src/cast/age.rs:12-26`）把带 约/许/余/来/-/~/～/—/–/+/≥/≤/左右/上下/出头/来岁/不详 的年龄串判为约数。 | commit 9955967，2026-12-21 |
| VERIFIED_CODE | `cast_age_digit_before_sui`（`age.rs:29-53`）只扫 ASCII 数字＋紧跟「岁」，中文数字串（才十二岁）取不到值。 | 同上 |
| VERIFIED_CODE | `cast_age_src_of`（`age.rs:57-76`）依据判定为 `cues.iter().any(\|c\| cast_age_digit_before_sui(c).is_some() \|\| c.contains('岁'))`：依据里只要出现任意「岁」字就判 explicit，与年龄值是否相等无关。 | 同上 |
| VERIFIED_CODE | `cast_age_union`（`age.rs:157-205`）裁决规则：明确值优先于推断值；同为明确值后到覆盖先到；推断值永不压明确值；`age_src` 缺失时按现存 cues 补算。 | 同上 |
| VERIFIED_CODE | `cast_age_pin`（`age.rs:209-223`）的 `age_base` 只写一次不覆盖；`cast_age_advance`（`age.rs:315-347`）只写派生 `age_now`/`age_years`；`cast_age_repin_changed`（`age.rs:486-516`）在 age 变化时重钉锚点。 | 同上 |
| VERIFIED_CODE | `cast_age_correct_from_cues`（`age.rs:351-397`）只在表里是约数/区间、且 cue 同时含本人姓名/别称与字面数字时才改值，且只在 `age_base` 为空时写 base。 | 同上 |
| VERIFIED_CODE | 扫描 cue 闸门（`crates/saobing-core/src/cast/scan_core.rs:277-304`）：身份依据不是原话但名字逐字在片段里时，`:297` 置 `item["kind"]=""`、`:298` 把 `cue` 一并清空——年龄依据被连带清空（该行为自首版扫描即存在）。 | 同上 |
| VERIFIED_CODE | 人物行写表（`scan_core.rs:399-419`）：`:411-418` 的 `block_cues` 直接取被清空的 `cue`，为空时传空 Vec，`cast_age_union` 拿不到依据 → 明写值被判推断；新建行初值 `age:""`、`age_src:""`。 | 同上 |
| VERIFIED_CODE | `SCAN_PROMPT`（`scan_core.rs:78-95`）人物条目只有 `cue`（身份/性别/年龄/关系混用），没有独立的年龄依据字段。 | 同上 |
| VERIFIED_CODE | 写章更新（`crates/saobing-core/src/cast/update.rs:144-155`）无条件写 `people[idx]["age"]` 并重算 `age_src`，未经 `cast_age_union` 裁决，因此推断区间可覆盖表里的 explicit 值并把来源降级。 | 同上 |
| VERIFIED_CODE | QCK-240（commit e679c0e）把 `update.rs:20` 规则 3 放宽为「只要写出时间过了多久就输出新年龄」，与上一条的无条件覆盖相加构成回归：错值再经 `_cast_people_ctx`（`update.rs:332-376`，注入行不带来源标记）回注给模型，形成自我复制。 | commit e679c0e / 9955967，2026-12-21 |
| VERIFIED_CODE | 补档案 `novel_cast_fill_profiles`（`update.rs:534-704`）只补空：`:558-566` 只挑 sex 或 age 为空的人，`:652` 只在 `age` 为空时写年龄；已有推断区间不会被复核，导入收口因此无法自愈。 | commit 9955967，2026-12-21 |
| VERIFIED_CODE | `crates/saobing-app/src/cast_flow/with_cast_in_import.rs:445` 表已存在即早退，故反复导入不会重扫，不自愈。 | 同上 |
| VERIFIED_CODE | `novel_job`（`crates/saobing-app/src/novel_ui.rs:521-555`）在 `:545-552` 解析 port/model/ctx 并 `set_env`，`:555` 起按 `kind` 分派，各 arm 求值为 `(bool,String)`；现成 arm 见 `:771-788`（`cast_clean`／`cast_calls_fill`）。 | 同上 |
| VERIFIED_CODE | 可复用 API：`cast::anchor`（`cast/book.rs:47`）、`cast::load`/`save`/`delete_file(style_root,path,hard)`（`cast/store.rs:11/20/152`，hard=false 挪进 `文笔库/回收站/人物表.<ts>/`）、`novel::novel_meta(name)`（`novel/rt.rs:96`，含 `src`/`genre`）、`novel::style_cast_scan(path,progress,stop,resume,merge,known,genre)`（`novel/rt.rs:484`）、`cast::novel_cast_audit_relations`（`cast/relation_audit.rs:135`）。 | 同上 |
| ASSUMPTION | 模型在提示词要求逐字抄年龄原话时会给出 `age_quote`；给不出时程序退化为在片段里机械定位「N岁」句子，仍不猜语义。 | 待真机观察，2026-12-21 |

## 行为与验收
### REQ-001: 扫描时年龄依据与身份依据分离
WHEN 模型给出一块片段的人物条目 THEN 软件 SHALL 用独立的年龄依据（`age_quote`）判年龄来源，SHALL NOT 再用支撑身份/性别/关系的 `cue` 兼任年龄依据。WHEN 身份依据因不是原话被剔除、但明写年龄的句子逐字校验通过 THEN 软件 SHALL 把身份记「不明」并照常进「未核」，同时 SHALL 把该明写年龄按 explicit 进表（`age_src = explicit`），SHALL NOT 连带清空年龄依据。WHEN 模型没给可核的年龄依据而片段里确有「N岁」原句 THEN 软件 SHALL 机械定位该句作为年龄依据。WHEN 片段里既无模型依据也定位不到原句 THEN 年龄依据 SHALL 为空，按既有裁决处理（推断值不压明写）。

### REQ-002: 并表与来源初判只认相等的字面年龄
WHEN 判定年龄来源 THEN 软件 SHALL 先取年龄值的数字（ASCII 与中文字面数字都 SHALL 可识别，如「才十二岁」→12、「他今年 12 岁」→12），并 SHALL 只在依据里出现与该值相等的字面「N岁」时判 explicit；WHEN 依据含「岁」但数字不相等（如表值 12 岁、依据写 15 岁）或根本没有数字 THEN 软件 SHALL 判 inferred。WHEN 先到推断区间、后到明写值 THEN `cast_age_union` SHALL 让明写赢；WHEN 先到明写、后到推断区间或约数 THEN SHALL NOT 覆盖、SHALL NOT 把 explicit 降为 inferred。既有裁决规则（同为明确值后到覆盖先到、空值与「不详」不参与裁决）SHALL 保持不变。

### REQ-003: 写章更新年龄必须走并表裁决
WHEN 写章后更新把新年龄落到已有人物 THEN 软件 SHALL 经 `cast_age_union` 裁决后再写，SHALL NOT 直接覆盖 `age`/`age_src`；因此推断区间 SHALL NOT 把表里的明写精确值改成区间或降级来源。WHEN 注入现有人物给模型 THEN 非明写或约数的年龄 SHALL 标注为推断值（可被原文精确值纠正），明写精确值 SHALL 保持原样不加后缀。WHEN 本次正文没写新年龄但写出时间过了多久 THEN 提示词 SHALL 仍允许据此推算新年龄（保留 QCK-240 能力），并 SHALL 明确禁止把表里已有的精确年龄改成区间/约数、禁止在毫无时间线索时凭感觉改；提示词例子 SHALL 只用占位符。

### REQ-004: 补档案在只补空之外增加推断值复核
WHEN 补档案运行 THEN 软件 SHALL 先完整执行既有「只补空」流程（候选挑选、提示词、写入口径、返回消息 SHALL 不变），之后 SHALL 对「年龄非空且（来源非 explicit 或是约数）」的人物（按表内顺序最多 20 个）发起复核。WHEN 候选为空 THEN 软件 SHALL 跳过复核且 SHALL NOT 发起模型请求。WHEN 复核条目要落表 THEN SHALL 同时满足：按姓名/别称匹配到已有的人；新值清洗后非空且不是约数/区间；现值不是明写精确值；逐字依据在【人物状态卡】或【续写蓝图】里逐字命中；依据里的字面年龄数字与新值相等。任一不满足 SHALL 丢弃该条。WHEN 复核改写了年龄 THEN 软件 SHALL 写 `age`/`age_src=explicit`/覆盖 `age_base` 为新值并把依据并入 cues（去重、上限 5），SHALL 在时间线有时钟点时重钉锚点并推算，时间线为空时不钉不推；SHALL NOT 改动任何已标 explicit 的人。WHEN 复核的模型调用失败或没按 JSON 回 THEN 软件 SHALL NOT 让整个补档案失败，SHALL 把原因写进返回说明并保留已完成的补空结果。没有任何改动时 SHALL NOT 写盘。

### REQ-005: 新增两个后端作业入口
WHEN 前端以 `kind:"cast_age_recheck"` 请求 `novel_job` THEN 软件 SHALL 只跑补档案（含只补空与 REQ-004 复核），port 为 0 时 SHALL 返回「没有可用的文本模型服务」而不发起调用。WHEN 以 `kind:"cast_reextract"` 请求 THEN 软件 SHALL 依次：拒绝在没有人物表或原书 txt 不存在时继续（SHALL NOT 删表）；把旧表软删进回收站（SHALL NOT 硬删）；用原书 txt 整本从零重扫（`resume=false`、`merge=false`）；再复核关系；最后复核年龄；成功消息 SHALL 汇总旧表人数/关系数与三步说明，空说明段 SHALL NOT 留下多余分隔符；重扫失败时 SHALL 在返回里提示旧表在回收站可还原。port 为 0 时 SHALL 在软删之前返回失败。WHEN 本单完成 THEN 前端 SHALL NOT 被改动（按钮由下一单挂）。

### REQ-006: 离线不回归
WHEN 跑 `cargo test --offline --workspace` THEN 软件 SHALL 全绿（QCK-242 后基线 250 条，本单新增年龄测试后条数增加），SHALL NOT 为通过测试放宽既有断言；既有断言「`cast_age_src_of("12", &["才十二岁"]) == explicit`」SHALL 靠中文字面解析继续成立而非 `contains('岁')`。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。WHEN 跑 `cargo fmt --all` THEN SHALL 无残留格式差异。测试不读取任何真实书内容，临时目录用占位书名并在结束清理。

## 未决问题
- 复核提示词在真实资料（人物状态卡/续写蓝图）上的召回率待用户真机点按钮观察；本单不做真机测试。
- 已错值的老表需用户点「重新提取」才自愈（导入早退策略不改），是否后续把复核并入导入另议。

## 允许动作与停止条件
- 允许：本地修改 Rust、`cargo fmt`、离线测试、离线构建、SDD 记录到 IMPLEMENTING。
- 停止条件：不 kill 任何进程、不碰 8083/8089、不重启服务、不读取或输出用户小说正文/章节计划/续写蓝图/时间线/人物状态卡/人物表内容、不输出任何 API Key、不改前端文件、不提交不推送。
- `/home/zhanghaobing/小说` 仅 `测试专用书` 可用，本单不需要真机测试；`/home/zhanghaobing/文笔库` 不读内容。
- 若发现语义判断需要用词表/规则代替模型裁决，停止并回报，不在程序里硬编码人物关系、人名或剧情例子。

## 时间估算
- age.rs 字面数字与来源初判：15 分钟；scan_core 依据分离＋定位：20 分钟；update.rs 并表裁决＋注入标记＋复核流程：35 分钟；novel_ui 两个 job arm：15 分钟；单元测试＋离线测试/构建：30 分钟；SDD 记录：10 分钟。合计约 2 小时。
