# QCK-331 · 人物表叙事角色（主角/反派/配角）推理回填＋图表分级配色＋注入声明

## 原始意图与来源
用户 2026-12-28 晚对话：问主角（男主/女主/多女主）、书中主要势力、最重要的事情在软件页面上怎么展现；leader 核查现状后指出可沿用「身份」列词表，被用户纠正——「人物的身份仅在那个书的故事中……不是他在这个小说中对于读者来说的身份」：身份列（kinds）是故事内身份（掌柜、修士），叙事角色必须独立建字段；填写时点也被用户纠正——「应该是模型阅读完小说之后得到的结论……新书的话根据蓝图去生成……应该是推理出来的」，即回填推理而非独立判定动作。用户补充要求：相关的图（关系图/示例图/人物图）上按角色分级区分，男主、女主、重要配角、重要反派各配颜色，「颜色和字体……以及它那个框的背景都可以做一个区分」，并要有图例。事件级「最重要的事情」重要度标记经沟通不进本票。用户批准原话：「开始实施吧」＋上述补充＝全链授权。权威设计＝.qwen-progress/nrole-lead.md（成稿 A/B/C 与配色表以该文件为准，逐字落盘）。

## 目标与非目标
目标：①人物表新字段 nrole（叙事角色，单选词表：男主/女主/主角/重要配角/重要反派，空＝未标）＋ nrole_manual（bool，人工改过置 true，模型重推不覆盖）；势力行新字段 important（主要势力星标）。②推理回填 novel_cast_infer_roles：导入书挂补全链（infer_calls 之后，材料＝全书正文＋人物表）、新书挂蓝图确认后（材料退化为蓝图＋author_idea＋必须遵守.md）、手动 RPC cast_infer_roles 入口＋人物页「重推叙事角色」按钮；输出每行竖线格式「人名|角色|依据」（项目纪律：长结构化输出逐行格式），词表校验、别称归一、manual 行跳过。③注入声明：cast_block_from_value 最终文本最前机械拼「本书叙事角色：甲（男主）、乙（女主）；主要势力：A、B」，两段全空整句省略；写章/续排/改章/排章全链一处生效。④界面分级配色：人物表新列内联下拉＋有值行整行底色＋名字旁徽标；关系图节点描边/底色/字重按角色分级＋图例（只列出现过的角色）＋图中心优先取 nrole 主角系；势力表星标切换＋势力图主要势力加粗；感情线主角线徽标＋底色。⑤既有三处排序（sortPeopleByRole/rankPerson/pwSortEntities/emSortLines）改「nrole 优先、kinds 词表兜底」，老书行为不变。⑥守卫测试＋回归四件套基线只增不减。
非目标：事件级重要度标记（未获用户点头，后续单独规划）；文笔库人物表（只动工坊书目录内那份）；写章后 reconcile 链挂推理（避免每章覆盖）；kinds 身份列语义改动；nrole 多选（一人一叙事角色，多女主＝多行标女主）；表格结构大改（人物表仅加一列，紧凑单屏口径）。
仓库范围：controller（crates/saobing-core：cast/refine.rs、cast/prompt_graph.rs、cast 字段往返相关、novel/n08/with_cast_in_import.rs、novel/n06 开书链、novel_ui RPC；crates/saobing-app：lib.rs dispatch、app/app.js、app/index.html、样式文件、app/tests/）。行号为快照（HEAD=40ac3fc），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | kinds 身份列是故事内身份，主角词表命中靠运气；既有三处排序均踩此假设 | 用户 2026-12-28 纠正；app.js:6444 LEAD_ROLE_WORDS、:6456 sortPeopleByRole、:5334 rankPerson |
| FACT | 人物表行编辑为内联 input 模式，formBox 字段类型仅 textarea/check/select | app.js:6682-6760 renderCastEditors、:793-826 formBox |
| FACT | castGraphSvg 解析 mermaid 子集渲染关系图与势力图（同一渲染器），节点 label=name<br/>sub，无图例 | app.js:7944-8000、:6473 facGraphMermaid |
| FACT | 感情线地图 em-card 三态渲染，emSortLines 按 rankPerson 排序 | app.js:4886-4935、:5394 |
| FACT | 补称呼推理 infer_calls 挂导入链与写章后 reconcile；材料组织 people_desc 模式可照抄 | refine.rs:426-515、with_cast_in_import.rs:196、reconcile.rs:515 |
| FACT | cast_block_from_value 是写章/续排/改章/排章共用人物表注入渲染口，势力/物品段已有追加注入模式 | prompt_graph.rs:1820-1877 |
| FACT | 势力表 JSON kind=factions 含 factions/fedges 行，保存点树按 kind 分流 | snapshots.rs:46-66 |
| FACT | 工坊与文笔库人物表双表分离，工坊表在书目录 .人物/ 内 | 项目记忆「小说工坊与文笔库人物表双表分离存储」 |
| FACT | 前端资源编译期 brotli 嵌入，改前端须强制重建并解包比对 sha256；二进制明文 grep 前端串是假阴性 | 项目记忆（12-27 实测）、QCK-330 V-004 实跑 |
| FACT | 回归基线：cargo 669/0/1、node 263/0、fmt 零、build exit0 | QCK-330 收口实测（HEAD=40ac3fc） |
| ASSUMPTION | 新字段在 load/save/merge/sanitize 往返不丢（若 core 重建 people 对象须显式带上），以 round-trip 测试验证 | V-001 |
| ASSUMPTION | 既有测试 chg013-logic/chg032-map-enhance 的断言随口径变更可改（属本票意图），数量只增不减 | V-002 |

## 行为与验收
### REQ-001: 字段与推理回填（core）
WHEN 人物表行带 nrole/nrole_manual、势力行带 important THEN load/save/merge/sanitize 往返 SHALL 不丢字段，nrole 词表外值视为空。推理轮 novel_cast_infer_roles SHALL：照 infer_calls 骨架（anchor/load）；材料＝people_desc＋正文（无正文取蓝图＋author_idea＋必须遵守.md，全空 fail「没有可推理的材料」）；提示词按叙事视角判定（视角跟随、主线成长线、主线对立面＝重要反派、戏份重非主角＝重要配角；女主/男主可多人）；输出逐行「人名|角色|≤30字依据」＋势力段「势力名|主要|≤30字依据」；人名对不上（含别称归一）丢弃＋act_log；角色越界丢弃；nrole_manual=true 行 SHALL 跳过不覆盖；用户手动置过的 important SHALL 保留，模型只填空缺；回填走既有 save（自动备份口径不变）。挂点：①导入链 infer_calls 之后（失败不阻断导入，act_log 记录）；②开书蓝图确认且人物表生成后自动一次；③RPC cast_infer_roles＋saobing-app lib.rs dispatch 一行。写章后 reconcile 链 SHALL NOT 挂推理。
边界：文笔库表零改动；不新增外部依赖。

### REQ-002: 注入声明
WHEN cast_block_from_value 产出非空文本 THEN SHALL 在最前拼机械生成声明行「本书叙事角色：甲（男主）、乙（女主）；主要势力：A、B」——people 按表序取 nrole 非空者「名字（角色）」顿号连，factions 取 important 者标准名顿号连，某段空省略该段（分号随之省略），两段全空 SHALL 不加行。写章/续排/改章/排章零额外改动（同函数生效）。

### REQ-003: 前端展现（app.js/index.html/css）
WHEN 装载人物表 THEN castPeople 与 ensureMapCast 映射 SHALL 接 nrole（保存 payload 构建处带 nrole/nrole_manual，important 同理随势力行）；人物表 SHALL 加「叙事角色」列：内联 select（空/男主/女主/主角/重要配角/重要反派），change 即写 nrole＋nrole_manual=true＋置脏旗（点保存才落盘）；有值行整行底色（角色主色 8~12% 透明）＋名字旁徽标。WHEN 渲染关系图 THEN 节点 SHALL 按 castPeople 查 nrole（名字/别称匹配）加 nr-* 类：男主金/女主玫红/主角琥珀橙＝描边2px＋底色12%＋名字加粗，重要反派深绯红＝描边2px＋底色10%，重要配角青蓝＝描边1.5px＋底色8%；图下方 SHALL 有图例（色块＋标签，只列本图出现过的角色）；图中心 SHALL 优先取 nrole 主角系（男主＞女主＞主角），无则维持现规则。WHEN 渲染势力表 THEN 行 SHALL 有「主要势力」星标切换（落盘 important）；势力图主要势力节点金色加粗＋星标。WHEN 渲染感情线 THEN pair 任一人属主角系（nrole 或 kinds 词表兜底）的配对线卡片与表格行 SHALL 加「主角线」徽标＋金色系底色。排序口径：sortPeopleByRole 三级（nrole 词表序[男主,女主,主角,重要反派,重要配角]→kinds 命中 LEAD_ROLE_WORDS→n 降序）；rankPerson＝1 主角系（nrole 或词表）＞2 配偶子女红颜＞3 重要反派＞4 朋友＞5 其他；pwSortEntities/emSortLines 联动。CSS SHALL 新增 --nr-* 语义变量族（深浅主题各一份），零硬编码暗底。工具栏 castrow:psort 旁 SHALL 加「重推叙事角色」按钮（confirmBox→call cast_infer_roles→toast→重载）。

### REQ-004: 守卫测试
WHEN 本票落地 THEN Rust SHALL 有：字段 round-trip 测试；推理输出解析测试（竖线行、越界丢弃、manual 跳过、势力段）；注入声明三态测试（有值出句/无值不出/单段省略）。Node SHALL 新建 tests/qck331-nrole.test.mjs 断言 app.js 含 castrow:nrole、nr- 类名族、图例、主角线徽标、sortPeopleByRole 新块序；chg013-logic/chg032-map-enhance 断言改至新口径，测试数量只增不减。

### REQ-005: 回归
WHEN 实施完成 THEN cargo test --workspace --offline SHALL 669 passed/0 failed/1 ignored 之上只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）263 之上只增不减；cargo build --offline exit0。

## 未决问题
无阻塞问题。事件级重要度（「最重要的事情」标记）明确不在本票，留待用户后续裁定单独开票。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户全链授权原话在案）。装载受 QCK-311 空闲门约束：socket 双槽 busy:false 才可重启 controller/GUI；8083/8089 模型进程全程不碰。停止条件：core 侧 people 对象重建导致字段无法透传且需大改存储层、既有测试意图与新口径不可调和、发现 kinds 词表被其他未盘点链路依赖导致改口径回归、cargo/node 基线回归 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
core 字段往返与推理轮约 60 分钟；挂点与 RPC 约 30 分钟；注入声明约 20 分钟；前端人物表/关系图/势力/感情线/排序约 90 分钟；CSS 变量族约 20 分钟；测试与回归四件套约 40 分钟（前端改动需强制重建）；票面收口约 15 分钟。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 669/0/1 只增不减），日志 /tmp/qck331-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 基线 263 只增不减，日志 /tmp/qck331-fmt.log、/tmp/qck331-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck331-build.log。
V-004 真机装载核验（空闲门双槽 busy:false 过门；cargo clean -p saobing-app 强制重建后 brotli 重嵌验证＝解包 tauri-codegen-assets 与源 app.js sha256 比对一致；debug 二进制裸 grep 后端串「cast_infer_roles」「本书叙事角色」各 ≥1；restart controller＋GUI 惯例流程；ping/pong、双槽复查、journal panic=0）——required:true，装载收口另起单。
