Change: CHG-008
Version: v0.1
Spec-Hash: 95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

# CHG-008 Design

入口：仓库 controller（本仓，分支 main，基线 HEAD=55b6db3）。涉及 crates/saobing-core（cast 子系统、导入链、注入链）、crates/saobing-app（novel_ui.rs、lib.rs、app/index.html、app/app.js）。设计由主会话按 2026-12-24 代码现状撰写，坐标均已 Read 核实。

## 实现方案（总体）

### 存储布局
- 势力表独立 JSON 文件：`<书目录>/.人物/势力/<ckpt_key>.json`，与人物表 `<ckpt_key>.json`（`cast_file` `store.rs:6`）同 ckpt_key 配对，路径由人物表文件路径机械推导：`faction_file(cast_fn) = cast_fn.parent()/.人物下 势力/<同名>.json`（新函数放 `cast/faction.rs`）。
- 选子目录而非同层后缀名的原因：`scan_book_field`（`workshop.rs:17-34`）扫 `.人物/` 顶层 `*.json` 按 `book` 字段认主表，子目录名不带 `.json` 天然不被误认；`stash_for_rebuild`（`workshop.rs:107`）等只挪主表的入口另挂守卫（REQ-008）。
- 保存点复用 `snapshots.rs`：`snap_root` 按 `fn_path` 哈希（`snapshots.rs:7-10`），势力表文件传入即得独立保存点树 `.人物/势力/保存点/<hash>/`，`snap_save/snap_restore` 零改动可用；快照清单里 `people/edges` 计数改读 `factions/fedges`（按文件内 `kind` 字段分流，见下）。
- 文件内 `"kind":"factions"` 作第二道机械判别：任何 load 入口读到 `kind=="factions"` 的文件不得当人物表用，读到人物表（无 kind 或 kind 缺省）不得当势力表用。
- schema（全 JSON Value，沿用 cast 子系统无强类型惯例）：

```json
{
  "kind": "factions",
  "book": "<书txt绝对路径>", "key": "<ckpt_key>", "title": "<书名>", "ts": 0,
  "schema": 1,
  "factions": [
    {"name":"标准名","aliases":["别称"],"type":"类型自由词","parent":"上级标准名或空",
     "desc":"一句话描述","n":0,"cues":["原文逐字引句"],"src":"明写|推断|手填"}
  ],
  "fedges": [
    {"a":"势力甲","b":"势力乙","rel":"关系词（模型自由判）","n":0,
     "cues":["原文逐字引句"],"src":"明写|推断|手填"}
  ],
  "note": "未检出势力结构时记说明，空串＝正常"
}
```

- 人物行（`people[]`，现字段 name/aliases/kinds/kind/age/sex/n/cues/age_* 见 `model.rs`、`age.rs`）新增 `affil` 事件数组：

```json
"affil": [{"f":"势力标准名","act":"加入|退出","no":章号,"day":故事日,"cue":"原文逐字引句","src":"明写|推断|手填"}]
```

- **不存"当前所属势力"派生字段**（derive-state-not-flag）：任何展示/注入现场按故事日折叠推导。归属事件存人物行上，随人物表保存点/并组/删人天然带走（spec ASSUMPTION 落地）。

### 推导与校验（新模块 `cast/faction.rs`）
- `affil_current(rec:&Value, day:i64, no:i64) -> Vec<String>`：事件按 `(day,no)` 全序排序（day≤0 的按 no 排，两者皆缺按数组原序垫底），顺序折叠：加入→集合插入 f、退出→集合移除 f（退出未匹配加入时忽略该事件并记警告，不造归属）；返回该时点所属标准名集合（可多个）。
- `faction_canon(facs:&Value) -> HashMap<String,String>`：标准名＋全部别称→标准名（照 `_cast_canon` `update.rs:63-79` 模式）。
- `parent_chain(facs,name) -> Result<Vec<String>,String>`：沿 parent 上溯，成环或指向不存在标准名→Err（调用方机械拒收该上级并记警告，不改写数据）。
- fedges 去重：`rel＋无序{a,b}` 对照现有（照人物 edges 去重口径）；端点先过 `faction_canon` 归一。
- cue 校验：模型产出的 cue 用 `_cast_cue_ok`（`update.rs:97` 同款 verbatim 命中）对相应原文核；对不上→`src` 降"推断"＋记警告，不标"明写"；`src=="手填"` 不强制 cue（Q-003 口径）。
- 提示词纪律：类型词、关系词、势力边界（组织 vs 临时结伴）、家庭类书"家族＝最小势力单元"全部交模型按原文判；代码与本设计不预设枚举、不写任何具体势力名/关系组合/剧情例子（grep 守卫见 REQ-008）。

### 后续票边界（Q-004 留档，本期不做）
势力关系图＋双击势力节点钻取该势力成员人物关系图＋成员按身份从高到低排序（主要人物靠前；身份高低语义交模型判）。本期约束：现有「看关系图」（`castrow:graph`）保持纯人际关系，不叠加势力；人物表不按势力拆分；「人」表只加只读归属列。后续票在本票 ACCEPTED 后另立，复用本期 faction.rs 推导与 fedges 数据。

## REQ-001 实现与验证
- `cast/faction.rs`（新文件，`cast.rs` 加 `mod faction;` 与 pub 再导出）：上述 schema 的 `faction_file/faction_load/faction_save`（save 照 `store.rs:20-38` 刷 book/key/title/ts，pretty_write）、`faction_canon`、`parent_chain` 环检测、fedges 去重、cue 校验降档。
- 上级链：`parent` 存标准名；成环/悬空→机械拒收（保存与补丁两个写入口都过 `parent_chain`，拒收记 notes 警告）。任意深度链（宗→门→联盟）自然支持，无层数上限。
- 验证：脱敏单测（势力甲/乙/丙 夹具）覆盖 建表存取/多级链/环拒收/悬空上级拒收/别称归标准名/fedges 去重/cue 降档。

## REQ-002 实现与验证
- `affil_current`（见上）＋ `affil_events(rec)` 只读取事件数组；人物行 `affil` 缺省＝无事件＝推导空集，旧表零迁移。
- 某章故事日复用 `cast_chapter_story_day`（`age.rs:501`）与 `cast_story_clock`（`age.rs:472`）：时间线有该章节点用节点最大故事日，否则退回当前故事日；时钟整体缺失（新书/无时间线）→ day=no=0，折叠退化为"按数组序全量折叠"（导入初扫时事件即按此落）。
- 可同时属多势力：集合语义天然支持；退出不匹配加入→忽略＋警告（不造归属、不删历史）。
- 验证：单测覆盖 换势力（加入A→退出A→加入B 按 day 折叠各时点正确）/同时多属/事件缺 day 排序兜底/空事件/退出无加入警告。

## REQ-003 实现与验证
- fedges 行结构见 schema；关系词模型自由判（提示词只写通用规则：按原文判定两势力间关系并用原文词，程序不列关系词表、不给组合示例）。
- 新关系：端点 `faction_canon` 归一 → `rel＋无序对` 去重 → cue 校验（对不上降"推断"）。
- 从属关系与 `parent` 链一致性：fedges 里 rel 语义为从属/隶属类而两端与 parent 链矛盾时**只记警告不自动改**（关系词语义程序不判，冲突检测只做机械比对：fedge 两端若一方是另一方 parent 链成员则视为一致，否则不检查——语义相容性交模型提示词约束）。
- 依据可逐字回查：cues 数组存原文逐字引句，UI 展示、校验用 `_cast_cue_ok` 同款命中。
- 验证：单测覆盖 去重（同 rel 同对换序不重收）/cue 校验降档/parent 链一致警告路径。

## REQ-004 实现与验证
- 挂点：段1 `CastPhase::ScanClean` 收口（`with_cast_in_import.rs:302-316`）与新扫建路径的人物闸 return（`:1072-1095` 一带，实施时以 Grep `pause_at_gate(name, "gate_cast"` 找全**每一个**落闸入口）——在 `supplement_cast_calls` 之后、`pause_at_gate("gate_cast")` 之前插入 `extract_factions(name, progress)`；守卫挂满所有 gate_cast 落闸入口，漏一个＝没修好。
- `extract_factions`（新函数，`with_cast_in_import.rs` 或 `cast/faction.rs`）：`guarded_cast_step` 容错包裹；模型输入＝原书 txt 分批读（照 `cast_scan` `scan_core.rs:441` 的分批口径与进度条分段）＋已建人物表（人名/别称/身份）；输出 JSON：`{"有势力结构":"有|无","势力":[{名称,别称,类型,上级,描述,原文}],"初始归属":[{人物,势力,加入或退出,章号,原文}],"势力关系":[{甲,乙,关系,原文}],"说明":""}`；提示词只写通用规则（组织判定交模型、家庭类书家族可作最小势力单元、没有就不报）。
- "无势力结构"→ 势力表落 `{"factions":[],"fedges":[],"note":"未检出势力结构：<模型说明>"}`，不硬造；失败/无服务 → 只记说明文案（进暂停消息与活动日志），**不阻断落闸**，▶ 续跑可重试。
- 续跑/重复导入防重扫：`extract_factions` 开头查势力表文件——已存在且（factions 非空或 note 非空）→ 跳过并记"势力表已建过，没再整本扫"（照 QCK-298 first-version-wins 语义）；用户删掉势力表文件或点"重新提取"才会重扫。
- 初始归属事件锚：导入收口（`:634` 打年龄锚同处）有故事日后，把 `affil` 事件缺 day 的按章号从时间线补 day（机械，`cast_chapter_story_day` 同款）。
- 验证：脱敏单测三路（有势力/无势力/无服务）＋续跑跳过路径；用 `~/小说/测试专用书` 真机冒烟归 V-004。

## REQ-005 实现与验证
- `CAST_UPDATE_PROMPT`（`update.rs:16-33`）扩展：输入加【现有势力】（标准名｜类型｜上级｜别称）与【现有势力关系】（甲-关系-乙）两段；输出 JSON 加三类：`"归属变更":[{"姓名","势力","加入或退出","原文"}]`、`"新增势力":[{"名称","类型","上级","别称":[],"原文"}]`、`"新增势力关系":[{"甲","乙","关系","原文"}]`；规则条目照现有风格写通用约束（只报本章新变化、已有势力用标准名、别称不新建、原文逐字抄依据、抄不出不报）。
- 新函数 `apply_faction_patch(cast:&mut Value, facs:&mut Value, patch:&Value, text:&str, no:i64, day:i64) -> Vec<String>`（`update.rs`）：人名过 `_cast_canon`、势力名过 `faction_canon`；归属变更→人物行 `affil` 追加事件（cue 校验，对不上降"推断"＋警告；**只追加不覆盖历史**）；新增势力→环检测＋去重后加行；新增势力关系→归一＋去重＋cue 校验。模型未报的字段一律不动。
- 接线：`cast_update_from_text`（`update.rs:444`）加载/回传势力表；`novel_cast_update`（`reconcile.rs:188`）在保存人物表（`:182` 一带 `save`）处同步 `faction_save`；无模型服务→既有 `bad.push` 路径天然跳过，不误改盘上表。
- 验证：单测覆盖 换势力事件追加（历史不覆盖）/新势力并入（别称归标准名不重收）/新关系去重/cue 对不上降档/无服务不动表。

## REQ-006 实现与验证
- `index.html` cast pane（`:317-348`）col-stack 加第三个 `panel inner`「势力」：内并两表——势力表（列：标准名｜别称（、隔开）｜类型｜上级势力｜描述｜依据）＋势力关系表（列：甲｜乙｜关系｜依据）；按钮栏照 `data-castrow` 惯例：`fadd`（加一个势力）/`fdel`（删选中，弹确认报连带数）/`feadd`（加一条势力关系）/`fedel`（删选中）/`fsnap`（保存点，照人物表交互）；表格百分比自适应、不横向滚动、图标按钮带 hover 提示（GUI 既定约定）。
- 「人」表（`:333`）加只读列「归属」：渲染 `affil_current` 按当前故事日的推导结果（一行式 `标准名（类型·上级链）`，多属顿号隔开）；双击/按钮进事件明细弹框：只读事件列表（势力/动作/章/故事日/依据/来源）＋「手动记一笔」入口（加入/退出＋势力下拉＋可选依据，`src=手填`，Q-003 不强制）；派生值本身不可编辑。
- 数据链：RPC 不新增命令——`cast_view` 返回结构扩 `factions/fedges/affil_derived`（按当前故事日推导好给前端），`cast_save` 接受势力表改动一次落两文件（改前对两文件各 `snap_save`）；`lib.rs:134-152` 白名单无需扩；`novel_ui.rs:890-992` 书侧动作（cast_clean/cast_build/cast_reextract/cast_kill）连带势力表（见 REQ-008）。
- `app.js`：命令表（`:215-227` 惯例）加 `castrow:fadd/fdel/feadd/fedel/fsnap` 条目；`loadCastFile`（`:4122`）/`renderCastEditors`（`:4173`）/`buildCastOut`（`:4405`）扩势力表读写；新 `renderFactionEditors`；「人」表行渲染加归属列（只读单元格）。
- 验证：`node --check app.js`＋单测（cast_view/cast_save 势力扩展的 core 侧）＋实机目检归 V-004。

## REQ-007 实现与验证
- `cast_block_from_value`（`prompt_graph.rs:1798`）加参数 `facs: Option<&Value>`：`novel_cast_block`（`:1769`，有 style_root+src 可推导势力表路径加载）传 `Some`；`novel_cast_block_temp`（`:1830`，QCK-274 临时副本）与文笔库侧路径传 `None`＝势力段整段省略（兼容不扩行为）。调用点全链同步（Grep `cast_block_from_value|novel_cast_block` 找齐，含 n13/n14/n17 写章/扩写/改章入口）。
- 渲染：复用函数内已算好的 `ch_day/ch_no`（`:1820-1822`）；出场人物（现有块口径）逐个 `affil_current(rec, ch_day)` → 人物行尾加 `归属：<标准名（类型·上级一行式）>`（多属顿号）；涉事势力关系＝fedges 两端都在出场人物归属并集里的边 → 块尾加一段 `【势力关系】甲—关系—乙`（每边一行，带不出 cue 全文只给关系词）；无势力表/空表/`facs=None` → 整段省略，其余注入一字不变；不覆盖不改写年龄/关系既有段落。
- 验证：单测三路（有表有事件/空表/时间线缺节点退回当前故事日）断言块文本；既有注入回归不红。

## REQ-008 实现与验证
守卫挂满每一个复发入口（实施时 Grep 找齐调用点，逐个挂）：
- 删人物（UI `pdel` 与 core 删人路径）：`affil` 随行删除天然满足；确认弹框文案不变。
- 删势力（UI `fdel`）：连带清所有人物行 `affil` 中该势力事件＋fedges 该端点行＋其他势力 `parent` 指向该名的置空；弹确认报连带数量（口径同删人连带关系边，QCK-273 模式）。
- 重新提取人物表（`cast_reextract`/`stash_for_rebuild` `workshop.rs:107`）：势力子目录整树随主表挪历史（`势力/` 目录 rename 进 `历史/<钥匙>/势力.<ts>/`＋还原说明追加两行），重扫同轮重建。
- 删书/软删（`cast_kill` 等进回收站路径）：`.人物/` 整树挪则天然覆盖；若实现为逐文件挪，补势力子树；彻底删除清账同 QCK-250 口径。
- 保存点/还原：两文件各自 snap 树；UI 还原势力表只还原势力表（互不串）。
- 并组/别称归名（`cast_merge`）：两人合并→`affil` 事件数组拼接去重（`f+act+day+no` 全等去重）按 `(day,no)` 排序；势力别称归标准名时同步归一所有 `affil[].f` 与 fedges 端点。
- 硬编码守卫：单测 grep 断言 `faction.rs/update.rs/with_cast_in_import.rs/prompt_graph.rs` 新增提示词常量无具体书名/人名/势力名/关系组合/剧情例子（脱敏夹具 人物甲/势力甲/测试书甲/第N章 除外）。
- 验证：上述各路径脱敏单测＋`cargo test --offline --workspace` 全量回归（基线 core 439/app 9/cli 0 只增不减）。

## 影响与回滚
- 涉及文件：`cast.rs`（mod 声明）、`cast/faction.rs`（新）、`cast/update.rs`、`cast/reconcile.rs`、`cast/prompt_graph.rs`、`cast/workshop.rs`、`cast/snapshots.rs`（清单计数分流，若需）、`novel/n08/with_cast_in_import.rs`、`novel/rt.rs`（wrapper 签名）、`saobing-app/src/novel_ui.rs`、`saobing-app/src/lib.rs`（若 RPC 结构变化）、`app/index.html`、`app/app.js`、`app/style.css`（如需）。
- 兼容性：旧书无势力子目录→所有路径按空表处理（注入省略、UI 显示未建、续导不重扫已建）；旧人物 JSON 无 `affil` 字段→推导空集，零迁移；`cast_block_from_value` 加参用 `Option` 兼容临时副本路径。
- 回滚：git revert 即可；势力表文件独立成树，回滚后残留 `.人物/势力/` 不被旧版读取，无脏数据风险；用户可手动删。
- 风险：模型对势力边界/关系词判定召回未知（spec ASSUMPTION），真机观察归 V-004；大书分批扫描耗时→进度条按实际动作分段（既定约定）。

## 验证层次
- 本地离线：V-001 `cargo test --offline --workspace`（全部 REQ 单测＋回归）、V-002 `node --check crates/saobing-app/app/app.js`（REQ-006）、V-003 `cargo fmt --all --check`（全部）。
- 真机：V-004 用 `~/小说/测试专用书` 冒烟——导入段1 势力提取落表（有/无势力结构两态至少其一＋失败不阻断闸）、写一章归属补丁与注入、UI 面板增删改保存点、删势力连带；需服务重启窗口（另按会话授权）；口径照 QCK-295 V-004（`./sdd record` 附脱敏 source）。
- 业务验收：用户实际使用（家庭类书路径由用户真书验证）后 accept。
