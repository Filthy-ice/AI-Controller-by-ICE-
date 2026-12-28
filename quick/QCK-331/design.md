Change: QCK-331
Version: v0.1
Spec-Hash: a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

# QCK-331 · Design

## 实现方案
人物表补一条独立的叙事角色链路，改动分三块。core（crates/saobing-core）：①people 行新字段 nrole/nrole_manual、factions 行新字段 important，load/save/merge/sanitize 全链透传（现场核 merge.rs/store.rs 是否重建 people 对象，重建则显式带上新字段），nrole 词表＝男主/女主/主角/重要配角/重要反派，词表外值视为空；②refine.rs 照 novel_cast_infer_calls（:426）骨架新增 novel_cast_infer_roles——材料 people_desc＋正文（无正文退化蓝图＋author_idea＋必须遵守.md，全空 fail「没有可推理的材料」），提示词按叙事视角判定，输出逐行竖线格式「人名|角色|≤30字依据」＋势力段「势力名|主要|≤30字依据」，人名别称归一对不上丢弃＋act_log、越界丢弃、nrole_manual=true 行跳过、用户手动置过的 important 保留模型只填空缺；③挂点：导入链在势力闸过闸（势力表落定）之后追加一轮——仍在 infer_calls 之后、失败不阻断导入，一次跑齐 nrole＋important（原「人物闸 infer_calls 紧后」挂点执行时势力表尚未提取，势力段无料可判，故后移）、开书链尾探测工坊人物表已存在才自动跑一轮（不存在跳过；现状开书不生成工坊表，新书主要靠手动按钮，按钮的蓝图材料路径已覆盖「新书根据蓝图推理」）、RPC cast_infer_roles（novel_ui.rs，走 novel_job kind 通用分发，lib.rs 零改动）；reconcile.rs 不挂（避免每章覆盖）；④prompt_graph.rs cast_block_from_value（:1820-1877）最终文本非空时最前拼机械声明行「本书叙事角色：甲（男主）、乙（女主）；主要势力：A、B」，某段空省略该段、两段全空不加行，写章/续排/改章/排章同函数一处生效。前端（crates/saobing-app/app）：app.js＋index.html＋样式——castPeople（:6372-6386）与 ensureMapCast（:5434-5439）映射接 nrole，保存 payload 构建点带上 nrole/nrole_manual 与 important；人物表加「叙事角色」内联 select 列＋有值行整行底色＋名字旁徽标；castGraphSvg（:7944）节点按 nrole 加 nr-* 类分级配色＋图下图例（只列出现过的角色）＋中心优先取主角系（男主＞女主＞主角）；势力表星标切换＋势力图主要势力金色加粗＋星标；感情线主角线徽标＋底色；sortPeopleByRole/rankPerson/pwSortEntities/emSortLines 改「nrole 优先、kinds 词表兜底」；工具栏 castrow:psort 旁加「重推叙事角色」按钮。CSS 新增 --nr-* 语义变量族（深浅主题各一份），零硬编码暗底。权威设计＝.qwen-progress/nrole-lead.md（成稿 A/B/C 与配色表逐字落盘）。行号为快照（HEAD=40ac3fc），落盘前现场 re-grep。前端改动涉及 brotli 重嵌：build.rs 不监视 app/，装载前须 cargo clean -p saobing-app 强制重建并解包 tauri-codegen-assets 与源 app.js 做 sha256 比对（明文 grep 前端串是假阴性，不得当判据）。文笔库人物表零改动。

## REQ-001 实现与验证
字段往返：cast 存储层（store.rs load/save/save_file、merge.rs sanitize 并表）people 行透传 nrole/nrole_manual、factions 行透传 important，nrole 词表校验（不在 男主/女主/主角/重要配角/重要反派 内＝空）；Rust round-trip 测试覆盖 save→load 字段不丢与词表外清空。推理轮：refine.rs 新增 `pub fn novel_cast_infer_roles(novel_root, style_root, name, port, model, progress) -> (bool, String)`，照 infer_calls 的 anchor/load/save 模式；材料组装 people_desc「名字｜性别｜年龄｜故事内身份｜别称」＋正文（正文超 60000 字用首部 40000＋尾部 20000 拼接采样，对齐 relation_audit 既有 60000 字口径；无正文取蓝图＋author_idea＋必须遵守.md，全空 fail「没有可推理的材料」）；提示词讲清叙事视角判定：视角跟着谁走、谁的成长线是主线、主线对立面＝重要反派、戏份重非主角＝重要配角，女主/男主可多人；输出逐行「人名|角色|≤30字依据」，势力另起段「势力名|主要|≤30字依据」；解析测试覆盖：合法行回填、词表外丢弃、人名对不上（含别称归一命中）丢弃＋act_log、nrole_manual=true 行跳过、important 只填空缺不覆盖用户星标。挂点：①with_cast_in_import.rs 导入链势力闸过闸（势力表落定）之后追加一轮——仍在 infer_calls 之后，guarded 容错失败不阻断导入，一次跑齐 nrole＋important（人物闸紧后挂点执行时势力表尚未提取，势力段无料可判，故后移）；②开书链尾探测工坊人物表已存在才自动跑一轮（不存在跳过；现状开书不生成工坊表，新书主要靠手动按钮，按钮的蓝图材料路径已覆盖「新书根据蓝图推理」）；③RPC cast_infer_roles（novel_ui.rs，走 novel_job kind 通用分发，lib.rs 零改动——infer_calls 同构口径，kind 字面在 novel_ui.rs）；reconcile.rs 不挂。验证：Rust 单测＋cargo 全绿。

## REQ-002 实现与验证
prompt_graph.rs cast_block_from_value：最终 text 非空时在最前拼「本书叙事角色：…；主要势力：…\n」——people 按表序取 nrole 非空者「名字（角色）」顿号连；factions 取 important 者标准名顿号连；某段空省略该段（分号随之省略）；两段全空 SHALL 不加行。纯机械拼接不调模型。Rust 测试三态：有值出句、无值不出、单段省略正确。验证：单测＋注入调用方（写章/续排/改章/排章 n14/n13/n17/n05/n04）零改动确认（同函数生效，grep 调用点核）。

## REQ-003 实现与验证
app.js：①装载/保存映射——castPeople 接 nrole/nroleManual，保存 payload 构建处（现场 grep cast_sync/cast_save 的 people 重建点）带 nrole/nrole_manual，势力行带 important，ensureMapCast people 映射加 nrole；②人物表——表头「叙事角色」列（紧凑列宽），行内 select（空/男主/女主/主角/重要配角/重要反派），change 即写 castPeople[i].nrole＋nroleManual=true＋置脏旗（点保存才落盘）；行 class 按 ascii 映射 nr-male/nr-female/nr-lead/nr-villain/nr-support 整行底色，名字旁徽标 span；③工具栏——index.html castrow:psort 旁加 castrow:nrole「重推叙事角色」ibtn（data-tip：模型从全书/蓝图推理回填，手动改过的行不覆盖），处理器 confirmBox→call cast_infer_roles→toast→重载人物表；④关系图——castGraphSvg 节点渲染处按 castPeople 查 nrole（名字/别称匹配 n.full）加 nr-* 类，描边/底色/字重按配色成稿（男主金/女主玫红/主角琥珀橙＝2px＋12%＋加粗，反派深绯红＝2px＋10%，配角青蓝＝1.5px＋8%）；center 选择优先 nrole 主角系词表序，无则维持现规则；图下方图例 div（色块＋标签，只列本图出现过的角色，势力图出现 important 时列「主要势力」）；⑤势力表——行「主要势力」星标切换落盘 important；势力图 important 节点金色加粗＋星标字符；⑥感情线——pair 任一人主角系（nrole 或 kinds 词表兜底）的 em-card 与表格行加 lead class＋「主角线」徽标＋金色系底色；⑦排序——sortPeopleByRole 三级（nrole 词表序[男主,女主,主角,重要反派,重要配角]→kinds 命中 LEAD_ROLE_WORDS→n 降序），rankPerson＝1 主角系（nrole 或词表）＞2 配偶子女红颜＞3 重要反派＞4 朋友＞5 其他，pwSortEntities/emSortLines 联动。CSS：--nr-male/--nr-female/--nr-lead/--nr-villain/--nr-support 变量族深浅主题各一份，行底色/节点描边/徽标/图例样式全走语义变量零硬编码。验证：node 守卫测试＋brotli sha256 重嵌比对＋真机目视（装载后）。

## REQ-004 实现与验证
Rust：字段 round-trip 测试、推理输出解析测试（竖线行、越界丢弃、manual 跳过、势力段）、注入声明三态测试。Node：新建 app/tests/qck331-nrole.test.mjs（参照既有读源码断言模式），断言 app.js 含 castrow:nrole、nr- 类名族、图例串、主角线徽标、sortPeopleByRole 新块序；chg013-logic.test.mjs/chg032-map-enhance.test.mjs 断言改至新口径（属本票意图），测试数量只增不减。

## REQ-005 实现与验证
回归四件套：cargo test --workspace --offline 基线 669 passed/0 failed/1 ignored 只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）基线 263 只增不减；cargo build --offline exit0。日志 /tmp/qck331-cargo.log、/tmp/qck331-fmt.log、/tmp/qck331-node.log、/tmp/qck331-build.log。

## 影响与回滚
新字段对老 JSON 向后兼容（缺字段＝空/未标，既有书加载行为不变）；排序口径改「nrole 优先、词表兜底」，未跑推理的老书排序结果与现状一致；注入声明行只在有值时出现，两段全空零影响；reconcile 链、文笔库表、事件链零改动。推理失败不阻断导入/开书（act_log 记录）。manual 优先是铁律：模型永不覆盖人工改过的行。前端改动涉及 brotli 重嵌，装载须走强制重建＋sha256 比对。回滚：revert 本票提交即恢复现状（字段在旧代码下被忽略，JSON 中残留无害）。

## 验证层次
本地：V-001 cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（空闲门双槽 busy:false 后：cargo clean -p saobing-app 强制重建→brotli 解包 sha256 比对重嵌→debug 二进制裸 grep 后端串「cast_infer_roles」「本书叙事角色」各 ≥1→restart controller＋GUI（unit saobing-gui-qck331）→IsViewable/lstart＞mtime→ping/pong、双槽复查、journal panic=0；8083/8089 模型进程全程不碰）——required，装载收口另起单。无沙箱/生产/跨仓契约，environment local。ACCEPTED 留给用户真机目视。
