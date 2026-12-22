# QCK-285 · 本书写作要求：UI 说法统一＋全入口注入补齐＋验收只判违反

## 原始意图与来源
- 2026-12-22 用户原话：「编辑必须遵守的要求难以理解，要改成"编辑本书写作要求"」；「那这样就需要给书本的右键增加一个写作要求编辑了…因为这个要求是跟随所有章节的，如果仅仅因为导入时没有写，后续却要续写导致丢失这块，得不偿失。」核查结论：右键「编辑必须遵守的要求…」入口已存在（app.js:1866/1893/1939），无需新增入口，只需改名＋补齐注入。
- 注入缺口范围经选项确认＝**所有缺口一次补齐**（按入口类别分片实现，见 REQ-002/003/005/006）；验收经选项确认＝**以「只判违反」形态重新引入**。
- 硬约束（用户口径）：语义判断交本地模型，代码只装配提示词/解析/机械守卫；不许硬编码人名、关系组合、情节例子；不许新增一次性标志位。
- 本片（第一片）实现 REQ-001/002/003/004 与回归护栏（REQ-008 的本片部分）；REQ-005/006 由后续片实现，REQ-007 是「不做」断言。
- 实测现状（本仓 controller，基线 commit bfe4cdb，2026-12-22 定点核对）：
  - 要求存盘：`crates/saobing-core/src/novel/n06/novel_archive_path.rs:314` `NOVEL_REQUIREMENTS_FILE = "必须遵守.md"`；`:317` read、`:327` save（空文本删文件）、`:341` `novel_requirements_block`（空→空串，非空→硬性要求块）。全仓只有 3 处 save（novel_create.rs:29、n08/with_cast_in_import.rs:725、novel_ui.rs:541，均为用户显式保存/清空），不会被其它流程覆盖。
  - 已注入要求的入口：写下一章主稿 n14.rs:90-92、写后事实复核 n15.rs:1372/1436、开书 novel_create.rs:69、导入记忆反推 novel_memory_prompt.rs:49、蓝图两道校对 novel_archive_path.rs:365/464、计划审查 :620、全书计划 :966、续排主提示词 novel_extend_outline.rs:746、分卷 plan_volume.rs:310、细化本卷主提示词 n05/volume.rs:288、校计划主提示词 n04.rs:497。这些入口本单不动。
  - 未注入的改写正文类：模型改章 n17/novel_revise_chapter.rs:542-545、两步走清理点名 n17/novel_clean_junk.rs:41-58、续写追加 n17/novel_append_chapter.rs:73、整章扩写润色 n13.rs novel_expand_whole（n14.rs:1761 流水线内也是这个函数）。
  - 未注入的写前判定类：写前问答 n13.rs novel_open_questions（提示词拼装 :1222-1263）、写前事实核对 n15.rs:953 `plan_fact_check_prompt`、写前常识核对 n15.rs:896 `novel_plan_common_sense`（后两者签名无 name，调用点在 n14.rs:225/242）。
  - 验收（QCK-230 后）：`novel_req_set`（n16/novel_req_hard.rs:273）不读全书要求文件；n14.rs:2197 注释明言不把全书要求交给验收模型。验收的 3 个调用点：n14.rs:2200、n17/novel_revise_chapter.rs:890、n17/novel_clean_then_append.rs:94。
  - 现成「约束」机制：条目带 `"约束": true` 时（novel_req_hard.rs:222 用法），判定规则（n15.rs:584）只核正文有没有违反，正文没写到相关情节不算没写、判「没违反」；分批机制按条目 `"批"` 字段（novel_req_audit n15.rs:818），一批最多 `NOVEL_REQ_MAX_ITEMS`＝8 条（模型串行答错行的实测边界，不许调大）。
- QCK-230 批准行为（本单部分取代）：其 REQ-001 规定验收「不传整份章节计划 MD、大纲、全书要求原文」。本单**只取代「不传全书要求原文」这一句**，授权出处＝用户本轮选项结论（验收以「只判违反」形态重新引入）；**其余保证必须继续成立**：仍只传当前章计划行、仍不传整份章节计划/大纲、仍保留通用人物状态/关系约束。QCK-230 的 spec/design 字节不改。
- 全脱敏：本 Spec 只用「测试书甲／人物甲／人物乙／第N章／事件A」通用词，不含真实书名、人物名、章节正文。

## 目标与非目标
- 目标：把「必须遵守的要求」这一用户可见说法统一改为「本书写作要求」（右键菜单、弹框、提示、回执、开书与导入表单字段标签）；数据文件名 `必须遵守.md`、后端 op 名 `requirements_read`/`requirements_write`、模型提示词里既有的「必须遵守的硬性要求」硬约束措辞一律不改。
- 目标：本书写作要求补注入到改写正文类与写前判定类全部缺口入口（REQ-002/003 本片；REQ-005/006 后续片），让「要求跟随所有章节、导入时没写也不丢」真正贯穿创作链。
- 目标：验收重新拿到全书写作要求，但只以「约束」形态判违反，且绝不挤占本章计划事件/情绪/钩子的条数预算。
- 非目标：不新增书级标志位或新字段；不改数据文件名与 op 名；不改已注入入口；不注入 REQ-007 列出的两处纯机械操作；不改 QCK-230/QCK-284 等旧单 spec/design 字节；不改 tools/sdd.py；本片不提交、不推送、不重启服务与界面、不跑全量回归驱动（后续片做）；不读写任何真实书稿内容。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 全仓 requirements save 仅 3 处且均为用户显式动作（开书表单、导入表单、右键弹框保存），不存在被其它流程覆盖丢失的路径 | novel_create.rs:29、with_cast_in_import.rs:725、novel_ui.rs:541，基线 bfe4cdb，2026-12-22 |
| VERIFIED_CODE | 右键入口已存在：app.js:1866 菜单项、:1893 分派、:1939 editBookRequirements（:1943 读失败提示、:1944 弹框标题、:1945 字段说明、:1948 requirements_write） | 基线 bfe4cdb |
| VERIFIED_CODE | novel_req_set 现有构单顺序：本章要求(note)→情绪/钩子→计划事件→卡约束，统一编「批」号分批送验收；cut 恒空，条目只分批不被丢弃；NOVEL_REQ_MAX_ITEMS=8、NOVEL_REQ_ITEM_CAP=11（n15.rs:43/45） | novel_req_hard.rs:273-417，基线 bfe4cdb |
| VERIFIED_CODE | 验收判定规则已含【约束】口径：只核有没有违反、没写到不算没写判「没违反」（n15.rs:584-592），解析按此口径回填 verdict（:688 起）；新增约束条目无需改判定代码 | 基线 bfe4cdb |
| VERIFIED_CODE | 写前事实核对/常识核对的调用点各只有一处（n14.rs:242/225），且 n14.rs 调用处持有 name，可直接读要求文件传入；plan_fact_check_prompt 为纯函数已有测试（n15.rs:1724） | rg 全仓实测，2026-12-22 |
| VERIFIED_CODE | novel_open_questions(name, no, note, plan_line, card_txt, found) 持 name；novel_expand_whole(name, n, body, words, note, progress) 持 name；novel_append_chapter/novel_revise_chapter/novel_clean_junk 均持 name | n13.rs:1150/283、n17 各文件头，基线 bfe4cdb |
| ASSUMPTION | 全书要求拆条后逐条走【约束】判定不会出现「整段要求被判没写到」：req_is_constraint 与新增规则句共同兜底 | 推断，2026-12-22，单测覆盖 |

## 行为与验收
### REQ-001: UI 说法统一为「本书写作要求」（本片）
右键菜单项 SHALL 为「编辑本书写作要求…」；弹框标题 SHALL 为「本书写作要求 ·《书名》」；读不到时的提示、保存与清空回执、开书表单与导入表单的该字段标签 SHALL 同步改为「本书写作要求」说法。数据文件名 `必须遵守.md` SHALL NOT 改；后端 op 名 `requirements_read`/`requirements_write` SHALL NOT 改；模型提示词里「必须遵守的硬性要求」等硬约束措辞 SHALL NOT 改。保存回执里「之后…都会按它执行」的覆盖面描述 SHALL 与实际注入入口一致。

### REQ-002: 改写正文类入口注入全书写作要求（本片）
以下入口在构造模型提示词时 SHALL 注入本书写作要求（要求文件为空时注入块为空串、提示词与本改动前一致）：模型改章（n17/novel_revise_chapter.rs 整章重写提示词）、两步走清理的点名趟（n17/novel_clean_junk.rs，以「只作识别参照、不得据此扩大指认范围」的限称形态注入，防止诱导多删正文）、续写追加（n17/novel_append_chapter.rs）、整章扩写/润色（n13.rs novel_expand_whole，含写章流水线 n14.rs:1761 那一趟，同一函数一处注入即覆盖）。注入走共享的 `novel_requirements_block`，SHALL NOT 在各入口复制粘贴要求块文案。

### REQ-003: 写前判定类入口注入全书写作要求（本片）
写前问答（n13.rs novel_open_questions）、写前事实核对（n15.rs plan_fact_check_prompt/novel_plan_fact_check）、写前常识核对（n15.rs novel_plan_common_sense）SHALL 拿到本书写作要求作为核对/提问的对照口径，并以通用规则句说明「只用于判断计划与要求是否冲突或需要向作者拍板；与本章无关的要求不用管；不据此改写已有事实」。无 name 形参的核对函数 SHALL 以新增 `req_text: &str` 形参的方式拿到要求（由调用方 n14.rs 读文件传入），三个函数口径保持一致；常识核对的提示词拼装 SHALL 提取为纯函数便于离线断言。

### REQ-004: 验收以「约束」形态重新拿到全书写作要求（本片）
`novel_req_set` SHALL 读取本书写作要求文件、把非空内容拆成条目（沿用既有拆条函数），**全部标 `"约束": true`、`src="全书要求"`**，追加进验收清单并走现有【约束】判定规则（只判有没有违反；正文没写到相关情节不算没写，判「没违反」）。要求条目 SHALL 单独成组、编在本书条目之后的独立「批」号段，每批不超现有上限（8 条一批，不许为此调大上限），SHALL NOT 削减本章计划事件/情绪/钩子条数（对照：同一输入下除要求条目外其余条目集合与分批不因要求存在而变化）。与本章无关、以及后面章节才该发生的要求事件 SHALL NOT 被判违反：验收提示词 SHALL 补一条通用规则句说明之（不含任何具体人名/情节例子）。n14.rs、n17/novel_revise_chapter.rs、n17/novel_clean_then_append.rs 三个验收调用点 SHALL 全部生效（都经 novel_req_set）；n14.rs 原「不把全书要求交给验收模型」注释 SHALL 更新为与新行为一致。**继续不传整份章节计划 MD 与大纲**（QCK-230 其余保证不变）；要求文件为空时验收行为 SHALL 与改动前完全一致。

### REQ-005: 计划/任务单类入口注入（后续片实现，本片只写规格）
补任务单 n03.rs:100、按原话拆 n03.rs:260、细化章节计划拆节拍 n04.rs:1040-1073、计划六道子审查 plan_audit.rs:53/347/362/394/481/560、细化本卷修复子趟 n05/volume.rs:433/450/612/827/944/1051、续排单章补排 novel_extend_outline.rs:892、校计划卷交界 n04.rs:723、按蓝图校准的连续性/常识/年代子步 novel_archive_path.rs:1341/1476、分卷规范化 plan_volume.rs:38、蓝图锚点 blueprint_regex.rs:169、修订候选 n16/novel_revise_problems.rs:147 与 n14/draft.rs:540/771、补收尾补钩子 n14.rs:~1960 SHALL 注入本书写作要求（主提示词已注入的入口不重复）。修订候选与补钩子会新增或改写创作内容，故与计划类同吃硬性约束块，不用「只作参照」形态（v0.2 归类纠正：原 REQ-006 误列为参照形态、REQ-007 误列为不注入）。**v0.3 增列**（第三片覆盖表清出的 spec 未列缺口，经裁定并入同一批准范围）：草稿查问题 n14/draft.rs:251 `draft_check_prompt` SHALL 注入硬性约束块——它核对的是已写创作稿，要求作为「找违反」的对照口径；本趟原有「只列明确需要修改的关键问题、不要改写草稿」的限定 SHALL 保留、不被要求块推翻；说明对照口径的附加句 SHALL 只在要求非空时出现，要求文件为空时提示词与注入前逐字一致。

### REQ-006: 分镜/章后/卡片/事实提取类入口以「只作参照」形态注入（后续片实现，本片只写规格）
分镜生成 n11/novel_storyboard_dir.rs:986、章后记忆更新 n18/memory_ckpt.rs:257、记忆压缩 n16/novel_revise_problems.rs:670、改卡 n16/novel_req_hard.rs:787/1192、伏笔补核/更新 n09.rs:924/1035/1323、人物状态卡 plan_state.rs:77/351 与 n10.rs:1074/1169/1322、故事线/剧情卡 n18/plot_fact_merge.rs:264/302/347、档案/前情摘要 novel_archive_path.rs:113、文笔文风总结 n10.rs:517/597、时间线审查/同步 n21.rs:892/998/1459/1522/1861 SHALL 注入本书写作要求，且 SHALL 用「只作参照」形态：新增共享 helper（建议 `novel_requirements_ref_block(name)`，置于 novel_archive_path.rs 紧邻现有 block），空要求返回空串；非空时明写「这是作者对后续创作的硬性要求，此处只作参照，不得据此改写或新增已有章节的事实/文风/时间线，提取与整理只按原文」。本条只覆盖「从已有正文提取/总结/记录」的事实提取类入口（v0.2 归类纠正：修订候选三处已移入 REQ-005 硬约束形态）。实施时若某锚点实为创作生成，SHALL 改按 REQ-005 硬块注入并在覆盖表注明。**v0.3 增列**（同属覆盖表清出的 spec 未列缺口，逐处核对后均为「从已有正文/已有素材提取、总结、记录」趟，按参照形态注入，要求文件为空时提示词与注入前逐字一致）：导入逐章摘要 n07.rs:868 `novel_import_summaries`、逐章素材提取 n08/novel_extract_material.rs:65（提示词组装点 n08/novel_extract_prompt.rs:8 `_novel_extract_prompt`）、台账卡提取 n08/novel_ledger_cards.rs:23 `novel_ledger_cards`、逐章台账 n08/novel_ledger_rows.rs:97 `novel_ledger_rows`、素材滚总 n08/novel_material_text.rs:142 `novel_big_rolling_digest`、粘贴文本拆镜 n11/novel_storyboard_dir.rs:1159 `novel_storyboard_from_text`。

### REQ-007: 两处纯机械操作明确不注入
重新分段（n19.rs:208/291）SHALL NOT 注入要求：该步硬规则是「字不许改」，注入要求会诱导模型改字。查重定点重写（n14.rs:2082）SHALL NOT 注入：那是按程序定位、只许换说法的机械改写（剧情/人物/时间线都不许变），要求块只会稀释改写指令。补钩子（n14.rs:~1960）SHALL NOT 列入本条：它要往正文里写新内容，属创作生成类，按 REQ-005 吃硬约束块（v0.2 归类纠正）。本条只保留这两处纯机械操作。理由 SHALL 写入 design.md；实施 REQ-005/006 时 SHALL NOT 把本条两处夹带进去。

### REQ-008: 回归全绿与新增脱敏测试（本片做定向，后续片做全量驱动）
SHALL 新增脱敏单元测试（临时目录构造测试书甲/人物甲/第N章/事件A，绝不出现真实书名人名）：①要求文件非空时改章/追加/扩写/写前问答/写前事实核对/写前常识核对的提示词含要求块、空时不含；②验收条目全部带 约束=true 且 src="全书要求"、本章计划事件/情绪/钩子条数不因要求注入而减少、验收提示词含「与本章无关的要求跳过／不得因后续章节事件未在本章出现而判违反」规则句、且仍不含整份章节计划/大纲注入；③要求文件为空时 novel_req_set 行为与改前一致。后续片 SHALL 跑 `cargo test --offline --workspace`（core ≥389、app ≥8、0 failed）与 `cargo build --offline -p saobing-app -p saobing-core -p saobing-cli`、`node --check crates/saobing-app/app/app.js`；`cargo fmt` 只许动本次改到的文件。本片不提交、不推送、不重启。

## 未决问题
- REQ-005/006 的实际注入效果需真机观察（后续片连全量回归与重启验收一并做）。
- 要求条目很多时（拆条上限 8 条）超出部分本次不核，沿用既有拆条上限口径，不另造机制。

## 允许动作与停止条件
批准仅允许本地设计、实现与定向验证（提交/推送/重启/全量回归归后续片）。发现某注入点实际拿不到 name、或 novel_req_set 分批机制与规格描述不符时，停止该点实施并回报，不自行扩大改动面。
