Change: QCK-285
Version: v0.3
Spec-Hash: 0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

# QCK-285 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit bfe4cdb）。
- 本片改动文件（REQ-001/002/003/004＋脱敏单测）：
  1. `crates/saobing-app/app/app.js`：:1866 菜单项 label→「编辑本书写作要求…」；:1943 提示→「读不到本书写作要求」；:1944 弹框标题→`本书写作要求 ·《${nm}》`；:1945 字段说明开头改「本书写作要求是作者硬性规定…」并保留注入面描述；:3090/:3116 表单字段标签开头改「本书写作要求（…）」。op 名与 key 不动。
  2. `crates/saobing-core/src/novel/n06/novel_archive_path.rs`：save 回执文案（:334/:337）改「本书写作要求已清空」/「本书写作要求已保存（之后蓝图/计划/写章/改章/验收都会按它执行）」；doc 注释同步改说法。`NOVEL_REQUIREMENTS_FILE` 文件名与 `novel_requirements_block` 的模型硬约束措辞不动。新增测试模块用例（块注入形态）。
  3. REQ-002 注入（全部走共享 `novel_requirements_block(name)`，要求文件为空返回空串＝行为不变）：
     - `n17/novel_revise_chapter.rs`：整章重写 prompt 的【作者的要求】块之后 push `novel_requirements_block(name)`。
     - `n17/novel_append_chapter.rs`：【作者的要求】块之后 push `novel_requirements_block(name)`。
     - `n13.rs` `novel_expand_whole`：【作者对这一章的要求】（或其后）push `novel_requirements_block(name)`；写章流水线 n14.rs:1761 调同一函数，自动覆盖。
     - `n17/novel_clean_junk.rs`：点名提示词的段清单之前注入限称形态 `【本书写作要求（只作识别参照，不得据此扩大指认范围、不得据此指认正文段落）】`（该趟是「只指认不改写」，用标准硬性块会诱导多删，故用限称形态；空要求不注入）。
  4. REQ-003 注入（三个函数统一「新增 req_text: &str 形参」口径，调用方 n14.rs 传 `novel_requirements_read(name)`）：
     - `n15.rs` `plan_fact_check_prompt(plan_text, state_text, req_text)` 与 `novel_plan_fact_check` 同步加形参；非空时追加 `【本书写作要求（只用来判断计划是否与之冲突；与本章无关的要求不用管）】` 段＋一句通用规则（计划与要求直接冲突的按冲突报）。既有测试调用补 `""` 实参。
     - `n15.rs` `novel_plan_common_sense` 的提示词拼装提取为纯函数 `plan_common_sense_prompt(plan_text, state_text, req_text)`（沿用 QCK-239 把 fact 提示词提纯函数的先例），非空时同上注入＋规则句（要求里禁止出现在计划中的按毛病报；不据此改判现实常识口径）。
     - `n13.rs` `novel_open_questions`：【作者填的本章要求】之后注入 `novel_requirements_block(name)`（要求块自带硬约束措辞，问答模型据此把冲突提给作者拍板）。
     - `n14.rs:225/:242` 两个调用点补传 `novel_requirements_read(&name)`。
  5. REQ-004 验收（`n16/novel_req_hard.rs` `novel_req_set`）：
     - 池子编批完成后（items 已带「批」），读 `novel_requirements_read(name)`；非空时 `novel_req_items(&req, "")` 拆条，过滤 `_req_meta_only` 与既有条目文本重复，逐条 `约束=true`、`src="全书要求"`。
     - 预算策略：要求条目单独成组，批号从 `本章条目最大批号+1` 起、每 `NOVEL_REQ_MAX_ITEMS`(8) 条一批追加在 items 尾部——本章事件/情绪/钩子/卡条目的集合与分批完全不因要求存在而变化；不动 `NOVEL_REQ_MAX_ITEMS`/`NOVEL_REQ_ITEM_CAP` 上限（8 条一批是模型串行答错行的实测边界）。
     - 三个调用点（n14.rs:2200、novel_revise_chapter.rs:890、novel_clean_then_append.rs:94）都经 `novel_req_set(name,…)`，无需改调用点本身；n14.rs:2197 注释更新为新口径（只写 WHY）。
     - `n15.rs` `_audit_prompt` 的【约束】规则区补一句通用规则：与本章无关的【约束】条目一律判「没违反」，不得因后面章节才该发生的事没在本章出现而判违反。判定解析（:688 起）与「没违反」口径现成，不改。
  6. 测试（全脱敏：测试书甲/人物甲/人物乙/第N章/事件A，临时目录＋假 llama-server，沿用 QCK-284 `cont_switch_tests` 的 tmp_root/env_at/fake_server 手法）：
     - `n06/novel_archive_path.rs`：`book_requirements_block_present_and_absent`（非空含原文与硬约束头、空→空串）。
     - `n16/novel_req_hard.rs`：`book_requirements_rewrite_entries_inject_shared_block`（对改章/追加/扩写/问答源文件断言共享块注入行在位、清理趟限称形态在位——注入行即共享 `novel_requirements_block`，块内容由 n06 用例证明）；`book_requirements_not_injected_into_mech_ops`（n19.rs 源码不含 novel_requirements，机械守卫生成 REQ-007 之一半；另一半 n14 定点重写由静态 V 核对）。
     - `n15.rs`：`book_requirements_precheck_prompts_carry_requirements`（两个纯提示词函数带/不带 req_text 的注入断言）；`book_requirements_audit_prompt_has_skip_rule`（_audit_prompt 含新规则句）。
     - `n16/novel_req_hard.rs`：`book_requirements_accept_constraint_items_separate_batch`（要求条目全带约束=true 且 src="全书要求"；同一输入有/无要求两次跑，非要求条目的文本集合与批号一致＝本章预算不被挤占；要求条目所在批不含其它来源条目）；`book_requirements_accept_empty_unchanged`（空文件时 novel_req_set 输出与注入改动前口径一致——无「全书要求」来源、条数不变）；`book_requirements_not_injected_into_resegment`（n19.rs 源码不含 novel_requirements，机械守卫生成 REQ-007 之一半；另一半 n14 定点重写由静态 V 核对）。
     - `n13.rs`：`book_requirements_open_questions_prompt_includes_block`（记录型假服务器捕获请求体：要求文件存在时提示词含要求原文，空书目录不含）。
     - 改章/追加/扩写三处的注入由机械守卫（对源文件断言 `novel_requirements_block(name)` 在对应提示词拼装区出现）＋静态 V 锚点覆盖：函数体过长且驱动需整套书环境，不在本片起全链路假服务器。
- 新增标志位：无。新增共享 helper：本片复用既有 `novel_requirements_block`；`novel_requirements_ref_block` 归 REQ-006 后续片。
- 边界：不改数据文件名、op 名、模型既有硬约束措辞；不改 tools/sdd.py；不改旧单 spec/design 字节；本片不提交/推送/重启/全量回归；测试只用临时目录，不读写真实书稿；不动 8083/8089。

## REQ-001 实现与验证
- app.js 五处文案＋novel_archive_path.rs 回执两条；「之后…都会按它执行」覆盖面与实际注入一致（蓝图/计划/写章/改章/验收）。
- 验证：V-003 静态核对（逐处新文案锚点、op/key/文件名未动）＋V-006 `node --check`。

## REQ-002 实现与验证
- 四个入口按上述锚点注入共享块；clean_junk 用限称形态（见设计第 3 条），WHY 已写入 spec。
- 验证：V-004 静态锚点＋源码守卫测试 `book_requirements_rewrite_entries_inject_shared_block`（改章/追加/扩写/问答文件含 novel_requirements_block 注入行）。

## REQ-003 实现与验证
- req_text 形参方案（n15 两函数＋plan_common_sense_prompt 提取；n13 问答走共享块；n14 调用点补传）。
- 验证：V-001 定向测试（纯提示词函数注入/不注入）＋V-004 静态锚点（调用点实参在位）。

## REQ-004 实现与验证
- novel_req_set 追加「全书要求」独立批组；_audit_prompt 补通用规则句；n14.rs 注释更新。
- 验证：V-001 定向测试（约束标记、src、预算不变、独立批、空文件回归）＋V-005 静态核对（仍不传整份计划/大纲：novel_req_set 内只取 cur_line/beats；三调用点传参形态不变）。

## v0.2 归类纠正裁定理由
- 判定标准只有一条：**这一趟会不会往创作内容里新增/改写东西**。会新增或改写创作内容（排计划、写正文、改正文、生成候选、回写计划行、补钩子、写续写规范）＝吃硬约束块；只从已有正文里提取/总结/记录/整理（不动创作）＝吃「只作参照」块；程序定位的纯机械改写（一个字都不许改内容，只许改分段或换说法）＝不注入。
- 修订候选三处（`n16/novel_revise_problems.rs:147` 验收修订候选口径、`n14/draft.rs:540` 草稿修订候选、`n14/draft.rs:771` 问答回写计划行）产出的是要落进正文/计划的改写口径，补钩子（`n14.rs:~1960`）直接往正文里写新内容，四者都属"新增/改写创作内容"，故从 REQ-006 参照形态移入 REQ-005 硬约束形态。第二片已按硬块实现，代码不回退。
- REQ-007 的「不注入」只保留两处真正的机械操作：重新分段（`n19.rs:208/291`，硬规则是字不许改）与查重定点重写（`n14.rs:2082`，只许换说法）。补钩子从本条移出，理由同上；`n17/novel_revise_chapter.rs` 里同语义的查重定点重写趟按同口径一并不注入（覆盖表已注明）。
- 参照块措辞（"仅供参照：提取/总结/记录已有内容时不得据此改写、新增或删除已有章节的事实、文风、时间线；后续创作才按它执行"）本身就是给"不许动已有内容"的趟子写的；用在创作趟会把硬要求降级成背景，模型可以不遵守，故不可混用。

## REQ-005 实现与验证（第二片已实现）
- 第二片按锚点清单逐入口注入 `novel_requirements_block(name)`（已注入的主提示词不重复）：n03 两处、n04 两处、plan_audit 六道、plan_volume 分卷规范化（req_text）、blueprint_regex 蓝图锚点（req_text）、volume 修卷 10 子趟、extend 单章顶补、revise_options/draft 候选与回写（req_text/name）、n14 补收尾补钩子、n13 分场润色趟，共 28 处硬块。
- v0.2 增列的修订候选三处与补钩子即在上述 28 处之内；验证＝V-005 静态锚点＋`book_requirements_plan_entries_inject_hard_block`（源文件静态守卫）。

## REQ-006 实现与验证（第三片）
- 逐入口注入 `novel_requirements_ref_block(name)`，共 13 处，覆盖 17 个模型趟：分镜 `n11/novel_storyboard_dir.rs:911`；章后记忆 `n18/memory_ckpt.rs:261`（改的是四张卡共用的 `head` 前缀，一处覆盖本章一句话/人物状态/故事线/前情摘要四趟）；记忆压缩 `n16/novel_revise_problems.rs:676`；改卡 `n16/novel_req_hard.rs:749` 与多卡联改 `:1149`；伏笔提取 `n09.rs:1033`（补核 `n09.rs:1399` 转调同函数，不重复拼）；计划临时卡 `n06/plan_state.rs:72` 与年龄副本 `:344`；文笔提取 `n10.rs:507` 与状态卡整理 `n10.rs:1320`；档案阶段摘要 `n06/novel_archive_path.rs:99`（两个分支共用一个 `req_ref`）；时间线提取 `n21.rs:890` 与节点提取 `:979`。
- 锚点实为创作/规划生成的改判硬块并在覆盖表注明：`n10.rs:590`（优化版文笔＝续写规范）、`n21.rs:1439/1514`（计划时间线锚点规划与审查，共用 `let req`）、`n21.rs:1850`（计划时间线节点生成）。
- 锚点核对后的偏差（已按"读代码为准"处理并写进覆盖表）：spec 写的 `novel_archive_path.rs:113` 指到的 `novel_archive_block` 只拼文本块、不送模型，真正的模型趟是同文件 `archive_summarize_text`，参照块注在后者的提示词里；`n09.rs:924`（`_fs_verdicts`）与 `n18/plot_fact_merge.rs:264/302/347`、`n10.rs:1074/1169` 经核对都是「只回答一个字/一个词」的二值复核趟，判为不适用不注入（`_fs_verdicts` 更是通用解析封装、没有自有提示词）；`n10.rs:517/597` 两条锚点分别是提取趟与规范生成趟，前者参照、后者硬块。
- 验证＝V-005 静态锚点＋新增脱敏测试：`n06/plan_state.rs` 记录型假服务器 2 条（参照形态进提示词＋书名占位不错位、空要求文件时两次请求体逐字一致）、`n18/memory_ckpt.rs` 记录型假服务器 2 条（同上，走 `novel_update_memory` 全流程）、`n16/novel_req_hard.rs` 源文件静态守卫 3 条（提取趟参照处数逐文件核定、n21/n10 改判硬块处数、二值与机械趟负向守卫）。局限写明：假服务器对所有请求回同一段文本，只证明提示词装配，不证明模型输出质量。

## v0.3 增列 7 处缺口实现与验证（第四片）
- 覆盖表 /tmp/qck285c-coverage.txt 清出 7 处 spec 未列缺口，按批准范围一次补齐。硬块 1 处：`n14/draft.rs:264` 的 `draft_check_prompt`（核对已写创作稿，要求当找违反的对照口径；附加口径句只在要求非空时出现，原「只列明确问题/不改写草稿」限定与「只按本章核对」限定都保留）。参照块 6 处：`n07.rs:853` 导入逐章摘要、`n08/novel_extract_prompt.rs:42`（`novel_extract_material` 的提示词组装点，简报锚点 n08/novel_extract_material.rs:65 是调用点）、`n08/novel_ledger_cards.rs:21`、`n08/novel_ledger_rows.rs:93`、`n08/novel_material_text.rs:90`（`let req_ref` 在窗口循环外读一次，121 行进 `base_q`）、`n11/novel_storyboard_dir.rs:1147` 粘贴文本拆镜。
- 七处逐一看过提示词装配方式，没有一处是创作生成（都不往正文里新增未发生的事实），故不改判硬块；也没有一处「不送模型」，故无不适用项。拼接一律走 `{}` 前置占位或 `push_str`，空要求＝空串，逐字与注入前一致。
- 副作用记录：逐章提料的提示词进了 `material_cache_key`，有写作要求的书重读时会重新提料一次（缓存键变化，不是数据丢失）；无要求的书缓存键不变。
- 验证＝新增脱敏测试 7 条：`n14/draft.rs` 纯函数 2 条（硬块进提示词＋排在分场表前＋不改写限定保留；无文件与全空白文件两次产出逐字一致）、`n08/novel_extract_prompt.rs` 纯函数 2 条（参照形态＋含「不得据此改写」＋不吃硬块；空要求逐字一致）、`n11/novel_storyboard_dir.rs` 记录型假服务器 2 条（拆镜请求体含参照块与书名占位；空要求两次请求体剥头后一致）、`n16/novel_req_hard.rs` 源文件静态守卫 1 条（七处注入点存在、处数不多不少、附加口径只在非空分支）。既有守卫 `book_requirements_ref_block_in_extraction_entries` 的 n11 处数按事实由 1 改 2。
- 测法局限：假服务器对所有请求回同一段文本，只证明提示词装配，不证明模型输出质量；纯函数用例不经过网络。

## REQ-007 实现与验证
- 不改动 `n19.rs` 重新分段与 `n14.rs` 查重定点重写（含 `n17/novel_revise_chapter.rs` 同语义趟）；补钩子按 v0.2 归 REQ-005 注入。验证：`book_requirements_not_injected_into_mech_ops`（n19 源码无 novel_requirements 引用）、`book_requirements_not_injected_into_dedup_rewrite`（n14 定点重写段负向守卫）、`book_requirements_not_injected_into_binary_verifiers`（二值/机械趟负向守卫）。

## REQ-008 实现与验证
- 第一片：定向测试全绿＋`cargo build --offline -p saobing-app -p saobing-core -p saobing-cli`＋`node --check`＋fmt 只动本次文件（--all 若污染无关文件则逐文件 rustfmt）。
- 第三片（本片）补齐全量驱动：`cargo test --offline --workspace`（core ≥389、app ≥8、0 failed 的阈值口径，不写死总数）、`cargo build --offline -p saobing-app -p saobing-core -p saobing-cli`、`node --check` 两个 js、`rustfmt` 只动本片改到的 9 个 .rs；提交/推送/重启与旧单证据统一重录归下一片。
- 验证：V-001（定向 command）＋V-002（全量 command）＋V-006（node --check）＋V-003/V-004/V-005（静态 record，证据源＝覆盖表 /tmp/qck285c-coverage.txt 与本片源文件）。
- 已知 flake：`opencode::tests::清会话先留底再删干净` 偶报 Text file busy，单独重跑该测试处置，不改代码掩盖。

## 风险与回退
- 验收新增要求条目会多烧验收批次（每 8 条一批一次模型调用）：这是用户选项确认的代价；要求文件为空（多数存量书的常态之外的新默认）时零变化。
- 【约束】规则句对全部批次生效：只放宽「与本章无关不判违反」方向，不会把原来判「没违反」的判成违反，误拦风险方向为降。
- clean_junk 的限称注入仍可能让模型多看要求一眼：prompt 明确「不得据此指认正文段落」＋程序侧逐字对原句的双锁未动，删除动作仍只认程序对得上的指认。
- 改签名函数只有单一调用点＋测试，编译期暴露漏改。
- 回退＝revert 本改动（无数据迁移、无标志位、无文件名变化）。
