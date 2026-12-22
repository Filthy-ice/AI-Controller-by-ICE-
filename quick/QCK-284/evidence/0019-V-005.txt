# QCK-284 · 导入续写开关真正生效：打通 reread 链 cont 传递＋标签与缺计划引导

## 原始意图与来源
- 2026-12-22 用户原话：「我需要的是，增加一个按钮，续写开关，如果不点就不续写，也就是说续写用到的流程都可以跳过。」并澄清「导入时不续写，不等于导入后不续写」。范围经选项确认＝只在导入表单、只影响当次导入。
- 实测现状（本仓 controller，基线 commit f03a4b2，2026-12-22 定点核对）：
  - `crates/saobing-app/app/app.js:3118` 表单里有 `cont` 勾选框（默认 true），`:3129` 提交映射 `memory: f.memory, reread: f.memory, cont: f.cont`；
  - `crates/saobing-app/src/novel_ui.rs:1189` 把 `cont` 传进 `novel::novel_import`；
  - `crates/saobing-core/src/novel/n08/with_cast_in_import.rs:880` 的非 reread 分支把 `cont` 一路传到 `_novel_import_memory`，**reread 分支 :937 调 `novel_model_reread` 时根本没有 cont 形参**；
  - `crates/saobing-core/src/novel/n08/novel_model_reread_2.rs:137` 调 `_novel_import_memory` 时第 5 个实参硬编码 `true`。
- 结论：勾了「导入时让模型逐章读一遍」（表单里 `memory`，它同时决定 `reread`）时，续写流程永远照跑，续写开关形同虚设。
- 缺文件下游兜底已存在（`novel.rs:261-265`、`novel_archive_path.rs:250-256`、`n02.rs:240-268`、章节计划空态 `app.js:2558`、写章守卫 `app.js:2622-2624`），本单不新增兜底逻辑。
- 全脱敏：本 Spec 只用「测试书甲／人物甲／人物乙／第N章／事件A」通用词，不含真实书名、人物名、章节正文。

## 目标与非目标
- 目标：让 `cont` 在两条导入路径上都真实生效——关掉时本趟导入跳过所有只服务续写的步骤，保留全部「整理已有章节」的步骤；且关掉之后这本书的续写能力一点不受损。
- 目标：导入表单里这个勾选框的标签以「续写开关」开头，把勾与不勾各自跑什么、缺的东西之后怎么补写清楚，引用的按钮名必须是界面上真实存在的原文。
- 目标：不续写导入后写进 大纲.md 的待补模板，引导指向真实按钮，让作者知道想让模型来排该点哪几个。
- 非目标：不新增任何书级「是否续写／是否 AI 规划过」标志位或字段；不改 `memory` 与 `reread` 的既有耦合（`reread: f.memory` 保持）；不改手动「重读全书」的行为；不改切章、人物表、关系表、素材提取、记忆卡、伏笔清单、台账、分镜、时间线、风格档案的口径；不改已批准旧单的 spec/design 字节；不改 tools/sdd.py；不重启服务与界面（重启归后续单独一单）；不读写任何真实书稿内容。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | reread 分支 `novel_model_reread(&name, progress, stop, Some(&parts), Some(&titles), author_idea, blueprint_cb)` 无 cont 形参；`_novel_model_reread` 内 `_novel_import_memory(…, true, …)` 硬编码 true。 | with_cast_in_import.rs:937、novel_model_reread.rs:7-29、novel_model_reread_2.rs:7-15/:132-140，基线 f03a4b2，2026-12-22 |
| VERIFIED_CODE | 续写步骤的门控点已在 `_novel_import_memory` 内：`cont && !blueprint_raw.is_empty()`（审查/作者确认/蓝图落盘/按蓝图生成计划/失败回退分批续排）与 `cont && !plan_txt.is_empty()`（legacy 续写计划解析落盘）；`!cont` 写待补大纲模板。 | import_plan_judged_finished.rs:98-168/:169-234/:235-239，基线 f03a4b2 |
| VERIFIED_CODE | 记忆提示词的续写段由 `cont` 门控（原书现状段＋作者想法段＋蓝图格式与蓝图版连续性口径；`n_sections` 勾上 5／不勾 4，不勾时把开头句改成「只反推已有长期记忆」）。 | novel_memory_prompt.rs:67-84/:85/:117-128 |
| VERIFIED_CODE | 四张记忆卡写盘、伏笔清单、逐章台账与真实章名、分镜拆解都不受 `cont` 影响。 | import_plan_judged_finished.rs:56-76、novel_model_reread_2.rs:148-169 |
| VERIFIED_CODE | 手动「重读全书」按钮调 `novel::novel_model_reread(&name, &mut prog, &stop, None, None, "", None)`；全仓 `novel_model_reread` 调用点只有 with_cast_in_import.rs:937 与 novel_ui.rs:1079 两处（另 `_novel_model_reread` 仅 novel_model_reread.rs:20 一处转发）。 | rg 全仓实测，2026-12-22 |
| VERIFIED_CODE | 界面真实按钮原文：index.html:165「续写蓝图…」、:307「全书计划…」、:308「细化章节计划…」、:216「写下一章」、:286「写计划全文…」、:290「补任务单」；app.js:186/:190 计划页同名按钮。 | 基线 f03a4b2 |
| ASSUMPTION | 关掉开关后模型仍可能自发写出「续写蓝图」段，但门控点在落盘侧（`cont &&`），不勾就不会生成蓝图文件与计划，故提示词段数与落盘门控两处一致即可。 | 推断，2026-12-22 |

## 行为与验收
### REQ-001: 两条导入路径的 cont 一致生效
WHEN 作者在导入表单勾了「导入时让模型逐章读一遍」（走 reread 链）且没勾续写开关 THEN 系统 SHALL 把该 `cont=false` 一路传到 `_novel_import_memory`；`novel_model_reread`／`_novel_model_reread` SHALL 新增 `cont: bool` 形参（位置在 `titles` 之后、`author_idea` 之前），`novel_model_reread_2.rs` 原先硬编码的 `true` SHALL 改为该形参，`with_cast_in_import.rs` 的 reread 分支 SHALL 把 `cont` 传进去；SHALL NOT 改动 `memory` 与 `reread` 的既有耦合。非 reread 分支行为 SHALL 不变。

### REQ-002: 关掉时跳过的续写步骤清单
`cont=false` 的本趟导入 SHALL NOT 执行：续写蓝图生成、蓝图对照作者规划/人物事实的审查、作者确认弹框、蓝图落盘、按蓝图生成全书计划、失败回退分批续排、legacy 续写计划解析落盘；记忆提示词 SHALL NOT 含续写段（原书现状、作者想法与分卷要求、蓝图格式与蓝图版连续性口径），小标题数 SHALL 为 4。

### REQ-003: 关掉时必须保留的整理步骤
`cont=false` 的本趟导入 SHALL 照常执行：切章与原书目录、元信息与占位卡、风格档案、人物表预提取与全套人物表/关系表、逐章素材提取与混总、四张记忆卡（设定卡/人物状态/前情摘要/故事线）、伏笔清单、逐章台账与真实章名、分镜拆解、时间线重建（无计划时其计划节点子步自行空转）。逐章素材提取与混总、台账/章名、分镜、伏笔清单 SHALL NOT 被 `cont` 门控。

### REQ-004: 不落盘书级标志位且导入后入口照旧
系统 SHALL NOT 因本次不续写而写入任何书级「是否续写／是否 AI 规划过」标志位或新字段；导入后「续写蓝图…」「全书计划…」「细化章节计划…」「写下一章」的可用性 SHALL 一律按当前实际文件内容实时推导，SHALL NOT 因导入时没续写而变灰或不可用。`cont=false` 时写进 大纲.md 的待补模板 SHALL 在保留「总章数：／结局：／分卷：」三行结构不变的前提下，补上指向真实按钮的引导（想让模型来排：点「续写蓝图…」生成蓝图并确认，或点「全书计划…」「细化章节计划…」）。

### REQ-005: 手动「重读全书」行为不变
界面手动「重读全书」按钮 SHALL 显式传 `cont=true`，其规划后续的行为与本单改动前完全一致，不受导入表单勾选影响。

### REQ-006: 续写想法与必须遵守的要求照旧保存
WHEN `cont=false` THEN 作者填的「续写想法」与「必须遵守的要求」SHALL 照旧落盘保存（不因本次不续写而丢弃或改写），供之后续写使用；表单文案 SHALL 说明不勾续写开关时这两项本次不用但会保存，之后续写仍可用。

### REQ-007: 回归全绿与新增脱敏测试
SHALL 新增脱敏单元测试：①`_novel_memory_prompt` 在 `cont=false` 时小标题数为 4 且不含续写蓝图/续写计划段、`cont=true` 时为 5；②`cont=false` 走 `_novel_import_memory` 后四张记忆卡仍落盘、蓝图文件不生成、大纲写入待补模板；③reread 链把 `cont=false` 真传到 `_novel_import_memory`（以大纲待补模板与蓝图文件缺失为可观测证据）。`cargo test --offline --workspace`、`cargo build --offline -p saobing-app -p saobing-core -p saobing-cli`、`node --check crates/saobing-app/app/app.js` SHALL 全绿；测试只用临时目录，SHALL NOT 读写真实书稿。

### REQ-008: 导入表单续写开关标签文案
表单 `cont` 勾选框标签 SHALL 以「续写开关」开头，说清：勾上＝导入后由模型判断原书是否已完结并规划后续（续写蓝图＋全书计划＋章节计划）；不勾＝这趟只整理已有章节（记忆卡/人物表/关系表/分镜/时间线/伏笔清单/台账章名），蓝图与计划都不生成，且导入后随时可补、不影响以后续写。key SHALL 仍为 `cont`，默认值 SHALL 仍为 true。文案 SHALL NOT 写死任何书名/人名/情节例子，SHALL 与现有表单中文风格一致。

## 未决问题
- 真机业务验收（拿一本真实导入的书勾/不勾各跑一趟）由用户在界面上完成，本单只到 VERIFIED；本单不重启服务与界面，故真机验收需等后续重启单。
- 关掉开关后 大纲.md 只有待补模板、章节计划为空：写章与时间线计划节点的既有空态提示已覆盖，本单不新增提示。

## 允许动作与停止条件
批准仅允许本地设计、实现与验证。发现 `novel_model_reread` 存在证据之外的调用点、或门控点与本 Spec 描述不符时，停止实施并回报，不自行扩大改动面。
