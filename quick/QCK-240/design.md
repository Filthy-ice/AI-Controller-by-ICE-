Change: QCK-240
Version: v0.1
Spec-Hash: 5126bd5372649e4a58ace95b55502af310349080d0f2f3f8dd5b5739a3dfc3e4

# QCK-240 · Design

- Spec 版本：v0.1 / SHA-256 `5126bd5372649e4a58ace95b55502af310349080d0f2f3f8dd5b5739a3dfc3e4`
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit 727b833（QCK-239）。
- 总原则：语义判断（这句话写的是谁的年龄、原文到底有没有明写）继续交本地模型；程序只做字符串算术、来源初判、锚点记录与落盘。人物表与状态卡一律走字段级/行级受控补丁，不整表重写。

## REQ-001 实现与验证
- 提取口径：`crates/saobing-core/src/cast/scan_core.rs` SCAN_PROMPT 的 age 字段说明改为「原文明确写出年龄必须照抄精确值、禁止区间/约数、依据须含该年龄原话」，并把原 3.1 拆成 3.1（明写必须照抄）＋3.2（无线索才推断），保留无线索推断要求与 cue 逐字抄依据；`cast/update.rs` CAST_UPDATE_PROMPT 规则3 同步口径并允许「写出时间过了多久」即换算新年龄；`PROFILE_FILL_Q` 规则2 同步。
- 并表优先级：新增 `cast/age.rs` 的 `cast_age_src_of`（值精确＋cue 含「N 岁」→ explicit，否则 inferred，仅初判）与 `cast_age_union`（推断不压明确、后到明确覆盖先到明确、同推断维持先到、胜方带「N 岁」的依据补进 cues）。调用点：`cast/merge.rs` 并表（替换原 first-wins）与 `cast/scan_core.rs` 块内并入，两条建表路径同规则；`fill_profile_from_card`、`novel_cast_fill_profiles`、`apply_cast_patch` 写年龄时一并落 `age_src`。
- 导入收口校正：`novel_cast_fill_profiles` 开头先跑 `cast_age_correct_from_cues`（区间/约数＋逐字依据含明确「N 岁」且依据字面含本人姓名或别称 → 定死精确值），再按时间线打锚，有变化才落盘；其余已有值不动。
- 验证：`cast/age.rs` 单测（来源初判、并表三种冲突、依据校正的本人字面约束）＋ `cast/merge.rs` 并表单测 ＋ `cast.rs` 的 SCAN/UPDATE 提示词断言。

## REQ-002 实现与验证
- 锚点字段：人物记录新增 `age_base`/`age_anchor_day`/`age_anchor_no`/`age_src`，派生 `age_now`/`age_years`；`cast_age_pin` 只写锚点、`age_base` 首次写入后不覆盖。
- 时钟：`cast_story_clock(novel_root, name)` 读该书 `时间线.json` → 归一化后 **events 为空即返回 None（停推）**，非空取 `current.day` 与最大章号；判据不是 `day == 1`，故故事第 1 天照常推算，n21 的跨夜推断（时段倒退 +1 天）不受影响。
- 推算：`cast_age_elapsed = floor((cur_day - anchor_day)/365)`（只前进不倒退）；`cast_age_shift` 只平移紧跟「岁」的数字与区间两端，年份一类数字不动，中文数字与「不详」原样返回；`cast_age_advance` 写 `age_now`/`age_years`，**不改 `age`**，锚点缺失者按当前故事日就地打锚（不追溯）。
- 验证：`锚点按365天取整推进`、`推进写派生字段不覆盖锚点值`（含同刻二次调用幂等）、`时间线为空停推_第一天不停推`、`章号对不上时取当前故事日`。

## REQ-003 实现与验证
- 写章后：`cast_age_sync_book` 在 `novel/n18/memory_ckpt.rs` 的 `timeline_apply_chapter` 之后调用 —— 先 `cast_age_repin_changed`（模型本章改过年龄/新增的人把锚点重钉到当前故事日，避免重复加岁），再 `cast_age_advance` 推算全书人物（含未出场者），有变化才落盘；随后 `cast_card_age_sync` 对 `人物状态.md` 做行级年龄同步（只改「卡里数字仍等于锚点原值」那一行，并更新「截至第N章」），其余行、其余文件、合并器与 [不可逆]/[已终结]/[作者确认] 回填一律不变。
- 人物表路径：`cast/reconcile.rs` 的 `novel_cast_update` 在落盘前同样 repin＋advance，保证走人物表更新链路（非记忆卡链路）也推进。
- 提示词：`memory_ckpt.rs` 卡片格式行的年龄说明改为「明确写几岁照抄，写出时间过了多久就换算新值」，并在可变属性段后追加年龄随时间流逝更新的硬要求，同时说明未出场者由程序推算。
- 文案统一：`prompt_defaults/detail_volume.md`、`detail_volume_confirmed.md`、`plan_extend.md` 与 `novel/n05/volume.rs` 的【时间规则】由"沿用……人物年龄"改为"沿用时间跨度并按故事时间推进人物年龄"。
- 审计对齐：`novel/n06/novel_extend_outline.rs` 批次收口在现实常识自查后追加一次 `audit_plan_chronology`（沿用本批已构造的 facts，改后仍过 `validate_plan_chunk`，不合格保留原批）；`novel/n05/volume.rs` 细化收口对 `made` 行跑同一审计并只回写有变化的行；两处形态参照 `novel/n06/novel_archive_path.rs:1026/1039`。
- 注入截断：`plan_chronology_facts` 追加「人物年龄锚点与推算」独立事实节（`cast_age_facts`，最多 80 人，不受状态卡 6000 字截断影响）；`novel_cast_block` 在内存里先按当前故事日推算再渲染，人物块人数上限 10 → 14，年龄行渲染成「推算当前（出场X｜年龄按第N章起算｜推断值）」。
- 验证：`状态卡年龄只换停在锚点原值的那行`、`模型改过年龄的人重钉锚点避免重复加岁`、`续排与细化收口都挂时间线年龄审计`、`细化与续排时间规则统一要求推进年龄`。

## REQ-004 实现与验证
- 建表/更新/注入/落盘：`cast/merge.rs` 新建记录模板补 `age_src`，并表时把 `age_base`/`age_anchor_day`/`age_anchor_no` 一并继承（先到锚点优先，不被后到的空值覆盖）；`cast/scan_core.rs` 块内模板补 `age_src`；`cast/update.rs` 三处写年龄的入口都落来源标记与出场年龄快照；`cast/store.rs` 是整份 JSON 落盘，新字段天然持久化。
- 注入：`cast/prompt_graph.rs` 的 `cast_prompt_block` 年龄栏改用 `cast_age_cell`，`novel_cast_block` 先跑内存推算。
- UI 回填：`crates/saobing-app/app/app.js` 载入人物表时读入 `age_base`/`age_now`/`age_src`/`age_anchor_no`/`age_anchor_day`，年龄输入框 title 提示「推算当前／出场年龄／起算章号／来源」并说明改这一格等于改锚点；`buildCastOut` 原本 `Object.assign({}, p.orig)` 保留未知字段，故保存不会丢锚点。
- 只读兜底：所有读取处对新字段缺失（旧表）都按 0/空处理 → 无锚点即就地打锚、无 `age_now` 即回退 `age`，不报错、不猜测。
- 验证：`并表保留年龄锚点与来源字段`、`年龄注入带上锚点与推算值`。

## REQ-005 实现与验证
- 全部新增用例为脱敏合成数据（人物甲/乙、第N章、X岁），不读任何真实书；测试专用书目录只由被测代码路径访问，不做手工改动、不读其内容。
- `cargo fmt --all` → `cargo test --offline --workspace`（落 `/tmp/qck240-test.txt`）→ `cargo build --offline --workspace`（落 `/tmp/qck240-build.txt`）→ `git diff`（落 `/tmp/qck240-diff.txt`）。既有用例仅同步更新了两条随提示词措辞变化的断言（`年龄性别提示要求上下文推断`），未放宽任何校验断言。

## 影响与回滚
- 涉及仓库：仅 controller。改动文件：`cast.rs`、`cast/age.rs`（新增）、`cast/scan_core.rs`、`cast/merge.rs`、`cast/update.rs`、`cast/reconcile.rs`、`cast/prompt_graph.rs`、`novel/n18/memory_ckpt.rs`、`novel/n21.rs`（新增 `timeline_load_at`，`timeline_load` 改为复用它）、`novel/n05/volume.rs`、`novel/n06/novel_extend_outline.rs`、`novel/n06/novel_archive_path.rs`、`novel/n06/plan_audit.rs`（测试）、`prompts.rs`（测试）、`prompt_defaults/detail_volume*.md`、`prompt_defaults/plan_extend.md`、`crates/saobing-app/app/app.js`。
- 兼容性：老人物表/状态卡无新字段 → 只读兜底，首次推进时就地打锚；不写迁移脚本。时间线为空的书完全不受推算影响。
- 代价：续排批次与细化本卷各多一次 `audit_plan_chronology` 模型调用（与全书计划收口同量级）；人物块多列 4 人。
- 回滚：`git revert` 本次提交即可；无数据格式破坏性变更（新字段仅新增，旧字段语义未变，`age` 仍是锚点年龄）。

## 验证层次
- 本地静态：`cargo test --offline --workspace` 覆盖全部规则分支与注入/收口挂点。
- 本地构建：`cargo build --offline --workspace`。
- 业务验收：由用户下次自然导入/写章时观察（本次按简报不做真机弹窗、导入、写章测试）。
- 外部授权：无（不部署、不写外部系统；重启属本机空闲操作，按会话授权执行）。
