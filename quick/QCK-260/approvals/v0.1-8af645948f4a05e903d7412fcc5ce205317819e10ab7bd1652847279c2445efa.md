# QCK-260 · 人物表年龄链修复：认人并组、年龄选优、存证、复核重试与原文句、按章故事日、导入打锚

## 原始意图与来源
- 2026-12-19～2026-12-20 用户会话：人物表年龄链存在多处失真——扫描认人只认正名导致别称行重复；收尾并组把年龄连带覆盖；cast_merge 整行选优丢明写年龄；复合名带尾注不匹配；首写年龄不存依据导致复核无法溯源；复核一次性失败即放弃且不带原因；复核资料源只有卡/蓝图没有原书年龄句；写章后年龄推进无复核补口；区间/推断值被错标明写不自愈；计划与写章年龄按当前故事日而非本窗末章故事日推算，导入收口不打锚。
- 前两批（同工作树未提交）已完成 A–I 实现并各自测过（并发期间 325/332 交错）；本单第 1 步修正扫描日志 kind 硬编码，随后重跑干净全量回归确认合并态并补本规格记录。
- 本规格全脱敏：只用 人物甲／12岁／测试书甲／第N章 占位，不含任何真实书名、人物、剧情。

## 目标与非目标
- 目标：修复人物表年龄链九段行为（A 扫描认人认 name∪别称；A2 收尾按别称机械预并组且日志 kind 按库路径区分；B cast_merge 年龄单独选优；C 复合名剥括号尾注归一；D 首写年龄同规则存字面依据；E 复核解析失败≤3 轮重试且带上轮原因与上轮输出片段；F 复核资料源新增原书机械定位年龄句（`locate_age_sentences`＋`__SRC__` 占位）；G 写章后 reconcile 补 `novel_cast_recheck_ages` 复核；H 明写无字面依据自动降回推断（`cast_age_demote_unsupported`）；I 计划事实块按窗末章故事日、写章图谱按时间线末章＋1 故事日渲染、导入收口 `cast_age_sync_book` 打锚）。
- 非目标：不改人物表磁盘 schema 与既有字段语义；不改扫描/合并的其它字段选优口径；不新增 RPC 与前端交互；不重启服务、不 kill 8083/8089、不做真机导入/续排/写章测试；不 accept（真机验收未做）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | A 认人按 name∪别称：`person_idx_by_name_or_alias`（`cast/scan_core.rs:168`），关系归属调用点 `:700`；脱敏用例 `:1234` 断言正名/别称命中同一行、空串不命中。 | 工作树，基线 commit b5206c8 之后，2026-12-20 |
| VERIFIED_CODE | A2 收尾机械预并组：`merge_rows_by_alias`（`cast/scan_core.rs:290`），扫描块循环内累计 `premerge`（`:796`），>0 时记一条活动日志（`:823-830`）；用例 `:1247` 断言并组后明写年龄胜出。 | 同上 |
| VERIFIED_CODE（本单第 1 步修正） | 并组日志 kind 原硬编码「文笔库」，而扫描两库共用；改为按 `style_root` 路径组件机械区分：含「文笔库」组件 → kind「文笔库」，否则 kind「小说工坊」（`cast/scan_core.rs:824-828`）。 | 本单改动，2026-12-20 |
| VERIFIED_CODE | B 年龄单独选优：`pick_group_age`（`cast/scan_core.rs:232`），`cast_merge`（`:942`）合并组内调用（`:1088`）；用例 `:1265` 断言低频明写胜过高频区间。 | 同上 |
| VERIFIED_CODE | C 复合名剥括号归一：`strip_name_paren`（`cast/scan_core.rs:185`），cast_merge 三处调用（`:1029/:1044/:1059`）；用例 `:1288` 覆盖全/半角、嵌套、未闭合、纯括注。 | 同上 |
| VERIFIED_CODE | D 首写年龄存依据：`cast/age.rs:330` 起首写分支与覆盖分支同规则写入年龄依据（否则 explicit 无字面证据会被 H 误降）；用例 `age.rs:1161`。 | 同上 |
| VERIFIED_CODE | E 复核 ≤3 轮重试：`cast/update.rs:688-703` `for turn in 0..3`，解析空或调用失败均计一轮不合格，第 2 轮起提示词追加「上次输出不合格：{原因}。上次输出前200字：…」；3 轮仍败放弃并汇报原因。 | 同上 |
| VERIFIED_CODE | F 原书机械定位年龄句：`locate_age_sentences`（`cast/update.rs:828`）按人名抠含年龄字面的原句、条数与字数封顶（`cap_chars`）；`PROFILE_RECHECK_Q` 尾部 `__SRC__` 占位（`:547`）在 `:814` 注入（`:657` 生成 `src_ctx`）；依据逐字校验 `:760-763` 允许命中原句块归一文本；用例 `:1156/:1167/:1179/:1189`。 | 同上 |
| VERIFIED_CODE | G 写章后补复核：reconcile 年龄推进之后调用 `novel_cast_recheck_ages`（`cast/reconcile.rs:410-414`，定义 `cast/update.rs:797`），逐字明写把推断值升明写并计入「年龄复核：N 人」备注。 | 同上 |
| VERIFIED_CODE | H 错标自愈：`cast_age_demote_unsupported`（`cast/age.rs:383`）把无字面依据的明写降回推断，扫描收尾调用（`cast/scan_core.rs:831`），有降级即回存；用例 `age.rs:1175`。 | 同上 |
| VERIFIED_CODE | I 按章故事日与导入打锚：计划事实块 `plan_chronology_facts(name, lines, win_end_no)`（`novel/n06/novel_archive_path.rs:603`），本批窗末章故事日经 `cast_chapter_story_day` 取节点日（`:629-635`），首批与续排调用点 `:670-675`、`:1279-1284`；写章图谱按时间线末章＋1 故事日渲染（`cast/prompt_graph.rs:1696-1702`）；导入收口 `cast_age_sync_book`（`cast/age.rs:720`）在 `novel/n08/with_cast_in_import.rs:420` 打锚。 | 同上 |
| VERIFIED_CODE | 干净全量回归合并态：`cargo test --workspace` 332 passed／0 failed（基线 322＋本链新增 10 个脱敏用例），`cargo fmt --all -- --check` 通过，`cargo build -p saobing-app` Finished。 | 本机 2026-12-20，日志 `/tmp/qck261-test.log`、`/tmp/qck261-build.log` |
| ASSUMPTION | 明写/降级的字面依据判定依赖 `_cue_quote_norm` 归一口径，真机原文变体（文言年龄写法）覆盖面需真机导入观察。 | 口径，2026-12-20 |

## 行为与验收
### REQ-001: 扫描认人按 name∪别称
WHEN 扫描把关系句里的称呼归属到人物行 THEN 软件 SHALL 用 `person_idx_by_name_or_alias` 同时匹配正名与别名列表，命中任一即归同一行；WHEN 称呼为空串或未命中 THEN SHALL 返回不命中并走既有兜底，SHALL NOT 把别称写成第二个人物行。

### REQ-002: 收尾按别称机械预并组且日志 kind 按库路径区分
WHEN 扫描收尾发现多行人名互为别称 THEN 软件 SHALL 机械预并组（`merge_rows_by_alias`），同组年龄等字段按既有选优口径合并；WHEN 并组数 >0 记活动日志 THEN 软件 SHALL 按 `style_root` 路径组件机械决定 kind：路径含「文笔库」组件写「文笔库」，否则写「小说工坊」，SHALL NOT 硬编码单一 kind；SHALL NOT 依赖语义判断或模型调用。

### REQ-003: cast_merge 组内年龄单独选优
WHEN cast_merge 合并多来源人物行 THEN 软件 SHALL 用 `pick_group_age` 对年龄字段单独选优：明写（有字面依据的精确值）优先于区间/推断，同级按低频胜出规则；SHALL NOT 因整行选了别的来源而丢掉组内明写年龄。

### REQ-004: 复合名剥括号尾注归一
WHEN 人名形如「姓名（乳名）」或带半角括注 THEN 软件 SHALL 用 `strip_name_paren` 剥去尾部成对括号得到标准名参与匹配与写回；未闭合括号与整串纯括注 SHALL 按用例口径处理（未闭合不剥、纯括注剥空）；SHALL NOT 把带尾注名与裸名判成两个人。

### REQ-005: 首写年龄同规则存字面依据
WHEN 年龄第一次写入人物行（含推断/区间与明写） THEN 软件 SHALL 与覆盖分支同规则记录年龄依据字段，明写值 SHALL 带逐字原话依据，使 explicit 标记有字面证据可被 H 自愈校验。

### REQ-006: 复核解析失败 ≤3 轮重试并带上轮原因
WHEN 年龄复核模型输出解析为空或调用失败 THEN 软件 SHALL 最多重试 3 轮；第 2 轮起提示词 SHALL 附上轮不合格原因与上轮输出前 200 字片段，并重申「只输出 JSON 数组，第一个字符必须是 [」；3 轮仍失败 SHALL 放弃并在活动日志汇报原因，SHALL NOT 静默吞掉。

### REQ-007: 复核资料源加原书机械定位年龄句
WHEN 复核提示词组装 THEN 软件 SHALL 用 `locate_age_sentences` 从原书正文机械抠出含人名与年龄字面的原句（条数与总字数封顶），注入 `PROFILE_RECHECK_Q` 的 `__SRC__` 占位；WHEN 逐字校验依据 THEN SHALL 允许依据命中卡、蓝图或原句块归一文本之一；原句年龄归属由模型判断，程序 SHALL NOT 猜测归属。

### REQ-008: 写章后 reconcile 补年龄复核
WHEN 写完一章触发 reconcile 且人物表有服务端口 THEN 软件 SHALL 在年龄推进之后调用 `novel_cast_recheck_ages` 一道复核：卡/蓝图/原书定位句里逐字明写的精确年龄把推断值升明写，并在收尾备注里报「年龄复核：N 人」；复核失败 SHALL 只记失败计数不阻断写章链路。

### REQ-009: 明写无字面依据自动降回推断
WHEN 扫描/收尾时人物行年龄标为明写但依据串在资料归一文本中逐字找不到（或不含可核对数字） THEN 软件 SHALL 用 `cast_age_demote_unsupported` 把该值降级为推断并记录被降名册，有降级 SHALL 回存人物表；SHALL NOT 保留无证据的明写标记。

### REQ-010: 年龄按本窗末章故事日推算与导入打锚
WHEN 生成计划事实块 THEN 软件 SHALL 接受 `win_end_no` 参数，按本批窗末章在时间线的故事日（无该章节点退回当前故事日）推算年龄；WHEN 写章人物图谱渲染 THEN 软件 SHALL 按时间线末章＋1 的故事日渲染本章年龄（无节点同样退回当前故事日）；WHEN 导入收口 THEN 软件 SHALL 调用 `cast_age_sync_book` 给缺锚人物按时间线打锚（时间线为空不推）。

### REQ-011: 回归与守卫不回归
WHEN 跑工作区测试 THEN 软件 SHALL 通过上述十条链路的 10 个新增脱敏用例（`age.rs:1161/:1175`、`scan_core.rs:1234/:1247/:1265/:1288`、`update.rs:1156/:1167/:1179/:1189`），既有 322 条基线 SHALL NOT 回归（合并态 332 passed／0 failed）；测试与日志 SHALL NOT 出现真实书名、人物名或剧情。

## 未决问题
- 真机导入一本有文言年龄写法与大量别称的书，观察 H 降级与 F 原句定位的召回，本单只到 VERIFIED，不 accept。
- 并组预合并是否需要向作者展示合并明细（交互侧），另行评估。

## 允许动作与停止条件
- 本地修改（本单仅第 1 步 kind 修正一处）、格式化、离线测试、构建、写本 SDD 记录、重启本机服务与只读冒烟、按用户授权提交推送。
- 不 kill 8083/8089、不触发真机导入/续排/写章；忙碌检查 busy=true 时不重启不提交。
- `./sdd validate` 若因未到 ACCEPTED 阻断推送，按实回报，不伪造 accept。

## 时间估算
- 开发 0.2 人时（kind 修正一处）；验证 0.5 人时（干净全量回归＋build＋重启冒烟）；SDD 记录 0.3 人时；真机验收等待不计入。
