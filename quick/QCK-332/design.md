Change: QCK-332
Version: v0.1
Spec-Hash: 7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

# QCK-332 · Design

## 实现方案
QCK-331 链路上的增量改动，分四块。core（crates/saobing-core）：①cast.rs NROLE_WORDS 由 5 扩 9（[男主,女主,主角,重要配角,配角,重要反派,反派,灰度,路人]），norm_nrole 逻辑不动（精确匹配否则 ""）；②cast/merge.rs sanitize_relation_gender 的 nrole 预清洗由「词表外清键」改「trim 后非空即保留原值、空/全空白删键」（nrole_manual 口径不动），该函数跑所有 save/load/注入路径，一处改全链生效；③cast/refine.rs ROLE_INFER_Q 词表段扩九词各带一句判定定义＋优先规则句（核心主角性别明确选男主/女主、不选主角），parse_role_lines/apply_role_lines 零改动（norm_nrole 自然按九词过滤，模型词外丢弃＋act_log 纪律不变）；④cast/prompt_graph.rs nrole_decl_line people 段条件由 norm_nrole 非空改 trim 非空，自定义词原词照拼「名字（原词）」，势力段不动。前端（crates/saobing-app/app）：⑤app.js——renderCastEditors 的 nrole 单元格 select 改 `<input type="text" list="nrole-dl" data-pf="nrole">`，提交挂 change＋blur（trim 后与加载值比较，有变才写 row.nrole 原词＋nrole_manual=true＋置脏＋重渲染行 class/徽标；空串＝删字段）；CHG013 块 NROLE_WORDS/NROLE_SORT_ORDER 扩九词序[男主,女主,主角,重要反派,反派,重要配角,配角,灰度,路人]、NROLE_CLS 补 nr-minvil/nr-cast/nr-gray/nr-pass、nrClass 非空词表外落 nr-custom；nrOptions 退役改 datalist（选项静态在 index.html）；sortPeopleByRole 三块（九词块→自定义词块按首次出现稳定→无角色块）；rankPerson 新档（3=重要反派/反派/灰度、4=朋友/配角、5=其他/路人/自定义）；图例 chip 与节点 class 覆盖十类，加粗仍只男主/女主/主角，自定义/灰度/路人节点用配角档规格（1.5px＋8%）；⑥index.html 加全局 `<datalist id="nrole-dl">` 九项 option；⑦style.css 新增 --nr-minvil/--nr-cast/--nr-gray/--nr-pass/--nr-custom 五组变量（含 -bg/-node 变体）深浅主题各一份：反派 #c084fc/#7c3aed、配角 #34d399/#047857、灰度 #cbd5e1/#334155、路人 #94a3b8/#64748b、自定义 #a3e635/#65a30d，行底色/徽标/节点/图例规则补齐，零硬编码暗底。测试：⑧rust 四组（norm_nrole 九词、sanitize 自定义词、decl 原词照拼、parse 词外丢弃）＋node 三文件同步（qck331-nrole 改组合框断言、chg013 新块序、chg032 新档）。装载：⑨同 QCK-331 装载专项（brotli 三件、grep「nrole-dl」「灰度」、空闲门、GUI unit saobing-gui-qck332），派收口单前 leader 先向用户确认 GUI 表内改动已存盘（现有一本暂停在人物闸的导入，断点在盘上安全）。权威设计＝.qwen-progress/nrole332-lead.md（词表成稿表逐字落盘）。行号为快照（HEAD=4c132c6），落盘前现场 re-grep。文笔库人物表零改动。前端改动涉及 brotli 重嵌：build.rs 不监视 app/，装载前须 cargo clean -p saobing-app 强制重建并解包比对（index.html 走特征验证，codegen 注 nonce 无逐字节命中）。

## REQ-001 实现与验证
cast.rs NROLE_WORDS 九词、norm_nrole 不动；refine.rs ROLE_INFER_Q 词表段九词各一句定义（男主＝男性核心主角；女主＝女性核心主角；主角＝性别化lead称谓不适用时的核心主角：中性视角/群像/双视角并列；重要配角＝主角阵营或主线重戏份配角；配角＝有戏份但未到重要的辅线/中立配角；重要反派＝主线对立面核心；反派＝对立阵营戏份较多但非主线大反派；灰度＝立场中立或两营摇摆、道德灰度但叙事重要：仲裁者/第三方头面/反英雄；路人＝有名有句但戏份可忽略）＋优先规则句；parse_role_lines 九词过滤纪律不变。验证：rust 单测（norm_nrole 九词＋词外空、parse 词外丢弃）＋cargo 全绿。

## REQ-002 实现与验证
app.js renderCastEditors nrole 单元格 input[list=nrole-dl]＋change/blur 提交（trim 比较、空串删字段、manual 置真、重渲染）；index.html datalist 九项；merge.rs sanitize nrole「trim 非空即保留、空删键」；prompt_graph.rs nrole_decl_line people 段 trim 非空即拼、自定义词原词照拼；sortPeopleByRole 三块新序；rankPerson 新五档；pwSortEntities/emSortLines 联动；主角线词表与图中心优先序不动。验证：rust 单测（sanitize 自定义词保留/空删键、decl 原词照拼）＋node 组合框断言＋真机目视（装载后）。

## REQ-003 实现与验证
style.css 五组新变量×双主题（值见实现方案⑦）＋行底色/徽标/节点描边底色/图例 chip 规则覆盖十类；app.js nrClass 十类映射（词表外非空→nr-custom）、节点加粗只三 lead 词、自定义/灰度/路人节点配角档规格、图例每出现词一 chip 色块取档色。验证：node 断言（nr-custom 类、图例、十类 class 族）＋CSS 变量双主题 grep＋真机目视（装载后）。

## REQ-004 实现与验证
Rust 四组单测（见 REQ-001/002 验证段）；Node：qck331-nrole.test.mjs 改组合框断言（input[list=nrole-dl]、datalist 九项、nr-custom、排序块序含自定义词块）、chg013-logic.test.mjs 新块序、chg032-map-enhance.test.mjs rankPerson 新档；测试数量只增不减。

## REQ-005 实现与验证
回归四件套：cargo test --workspace --offline 基线 680 passed/0 failed/1 ignored 只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）基线 274 只增不减；cargo build --offline exit0。日志 /tmp/qck332-cargo.log、/tmp/qck332-fmt.log、/tmp/qck332-node.log、/tmp/qck332-build.log。装载 V-004 同 QCK-331 口径（grep 串「nrole-dl」「灰度」、GUI unit saobing-gui-qck332），派单前 leader 存盘确认闸。

## 影响与回滚
老 JSON 兼容：sanitize 改保留非空后，老书既有值全在五词内行为不变；新档词与自定义词只在新数据出现；排序新块序对无 nrole 老书结果与现状一致（全落无角色块）。注入声明行对老书（五词值）输出与 QCK-331 一致。回滚：revert 本票提交即恢复 QCK-331 现状（自定义词残留 JSON 在旧代码下被 sanitize 清掉，无害）。

## 验证层次
本地：V-001 cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（空闲门双槽 busy:false 后：cargo clean -p saobing-app 强制重建→brotli 解包 sha256 比对（index.html 特征验证）→debug 二进制裸 grep「nrole-dl」「灰度」各 ≥1→restart controller＋GUI（unit saobing-gui-qck332）→IsViewable/lstart＞mtime→ping/pong、双槽复查、journal panic=0；8083/8089 模型进程全程不碰；派单前 leader 向用户确认 GUI 表内改动已存盘）——required，装载收口另起单。无沙箱/生产/跨仓契约，environment local。ACCEPTED 留给用户真机目视。
