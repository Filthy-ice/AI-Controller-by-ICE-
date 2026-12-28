# QCK-332 · 叙事角色词表扩九词＋可编辑组合框＋自定义词全链语义

## 原始意图与来源
用户 2026-12-28 晚会话验收 QCK-331 时连环追问：下拉固定词表「不够用了怎么办」→leader 给两路（可编辑组合框＋中性兜底／配置化词表）→用户裁定「五个词汇不够，扩展。例如路人等等」→leader 补立场轴分析（三立场×轻重两档矩阵，缺口＝中立但分量重）补「灰度」成九词→用户追问「能覆盖所有种类的小说吗」得题材无关性结论→最终批准「可以，那就改吧，记住，需要能选择能编辑」＝全链授权（开票→实施→回归→审diff→提交推送→装载）。权威设计＝.qwen-progress/nrole332-lead.md（词表成稿表与控件成稿以该文件为准，逐字落盘）。

## 目标与非目标
目标：①NROLE_WORDS 由 5 扩 9（补 反派/配角/灰度/路人），提示词词表段九词各带一句判定定义＋男主/女主优先规则（核心主角性别明确选男主/女主；「主角」只留中性视角/群像/双视角并列主角）。②人物表「叙事角色」控件由固定 select 改可编辑组合框：input[list=nrole-dl]＋index.html 全局 datalist 九项——九词可选、也允许手输自定义词；change＋blur 提交（trim 后与加载值比较，有变才写）、空串＝清除、手改置 nrole_manual=true。③自定义词全链语义：merge.rs sanitize 改「trim 非空即保留」（不再词表过滤）；模型路径纪律不变（parse_role_lines 仍九词过滤、词外丢弃＋act_log，模型永不产自定义词）；注入声明行自定义词原词照拼；排序自定义词块在九词块后按首次出现稳定排；rankPerson 档 5；不进主角线词表、不进图中心优先序。④分级配色新增五档（反派紫/配角翠绿/灰度银灰/路人板灰/自定义 lime，深浅主题各一份），行底色/徽标/图节点描边底色/图例 chip 覆盖十类。⑤排序序[男主,女主,主角,重要反派,反派,重要配角,配角,灰度,路人]；rankPerson 档 3＝重要反派/反派/灰度、档 4＝朋友/配角、档 5＝其他/路人/自定义。⑥守卫测试＋回归四件套基线只增不减。
非目标：配置化词表文件（重，用户未选）；自定义词独立专色（共用 lime 一档）；叙述者/视角人物等新词（叙事手法轴不与分量轴混）；QCK-331 的三处推理挂点、60000 字采样口径、manual 铁律、势力星标与主要势力注入、主角线标记（男主/女主/主角）、图中心优先序（男主＞女主＞主角）零改动；文笔库人物表零改动。
仓库范围：controller（crates/saobing-core：cast.rs、cast/merge.rs、cast/refine.rs、cast/prompt_graph.rs；crates/saobing-app：app/app.js、app/index.html、app/style.css、app/tests/）。行号为快照（HEAD=4c132c6），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | QCK-331 已 VERIFIED 推送 HEAD=4c132c6：五词词表、select 控件、sanitize 词表外清键、decl 行 norm_nrole 非空口径 | QCK-331 收口实测 2026-12-28 |
| FACT | select 选项由 app.js CHG013 块 nrOptions 现场生成，改控件只动 renderCastEditors 与选项生成处 | QCK-331 diff 审查 |
| FACT | sanitize_relation_gender 跑在所有 save/load/注入路径，词表过滤语义改动即全链生效 | QCK-331 design |
| FACT | 前端 brotli 重嵌与装载 gate 口径同 QCK-331；index.html 因 codegen 注 nonce 无逐字节命中走特征验证 | QCK-331 V-004 实测 |
| FACT | 回归基线：cargo 680 passed/0 failed/1 ignored、node 274 pass/0 fail、fmt 零、build exit0 | QCK-331 收口实测 |
| FACT | 用户当前有一本暂停在人物闸的导入：断点在盘上（.导入中保留），controller 重启安全；GUI 内可能有未存盘手改 | with_cast_in_import.rs:42 暂停语义；用户截图 2026-12-28 |
| ASSUMPTION | input[list] datalist 组合框为纯 HTML 无新依赖；若真机 WebKitGTK 不弹候选列表，回退「select 九词＋旁挂自定义词输入框」两件式并停下回报 | V-004 目视 |
| ASSUMPTION | qck331-nrole/chg013-logic/chg032-map-enhance 断言随口径变更可改（属本票意图），数量只增不减 | V-002 |

## 行为与验收
### REQ-001: 词表与推理提示词（core）
NROLE_WORDS SHALL 为九词[男主,女主,主角,重要配角,配角,重要反派,反派,灰度,路人]；norm_nrole 精确匹配九词否则 ""（逻辑不变）。ROLE_INFER_Q 词表段 SHALL 九词各带一句判定定义：男主＝男性核心主角；女主＝女性核心主角；主角＝性别化lead称谓不适用时的核心主角（中性视角/群像/双视角并列）；重要配角＝主角阵营或主线重戏份配角；配角＝有戏份但未到重要的辅线/中立配角；重要反派＝主线对立面核心；反派＝对立阵营戏份较多但非主线大反派；灰度＝立场中立或两营摇摆、道德灰度但叙事重要（仲裁者/第三方头面/反英雄）；路人＝有名有句但戏份可忽略；并加优先规则句：核心主角性别明确时选男主/女主、不选主角。parse_role_lines SHALL 仍按 norm_nrole 九词过滤，模型词外输出丢弃＋act_log（模型永不产自定义词）。
边界：推理挂点三处、60000 字采样、manual 跳过铁律、important 只填空缺——零改动。

### REQ-002: 可编辑控件与自定义词全链语义
人物表 nrole 单元格 SHALL 由 select 改 `<input type="text" list="nrole-dl">`，index.html SHALL 加全局 `<datalist id="nrole-dl">` 九项 option。提交时机＝change＋blur：trim 后与加载值比较，有变才写 row.nrole=原词、nrole_manual=true、置脏旗、重渲染行 class 与徽标；空串＝删除该字段（保存 payload 不带键）。merge.rs sanitize_relation_gender 的 nrole 预清洗 SHALL 改「trim 后非空即保留原值，空/全空白删键」；nrole_manual 口径不变。nrole_decl_line people 段条件 SHALL 由 norm_nrole 非空改 trim 非空，自定义词原词照拼「名字（原词）」；势力段不变。排序 SHALL 三块：九词块按序[男主,女主,主角,重要反派,反派,重要配角,配角,灰度,路人]→自定义词块（按首次出现稳定）→无角色块；块内口径继承 QCK-331（主角系 kinds 词表兜底块维持原位逻辑由现实现决定，不得倒退）。rankPerson SHALL＝1 男主/女主/主角（nrole 或 kinds 词表兜底）＞2 配偶子女红颜＞3 重要反派/反派/灰度＞4 朋友/配角＞5 其他/路人/自定义；pwSortEntities/emSortLines 联动。主角线词表（男主/女主/主角）与图中心优先序（男主＞女主＞主角）SHALL NOT 变。

### REQ-003: 分级展现（css/图/图例）
CSS SHALL 新增五组语义变量 --nr-minvil/--nr-cast/--nr-gray/--nr-pass/--nr-custom（含 -bg/-node 变体，深浅主题各一份）：反派 #c084fc/#7c3aed、配角 #34d399/#047857、灰度 #cbd5e1/#334155、路人 #94a3b8/#64748b、自定义 #a3e635/#65a30d；零硬编码暗底。行底色/名字徽标/关系图节点描边＋底色/图例 chip SHALL 覆盖十类（九词＋nr-custom）；nrClass(word)＝九词映射表内取对应 class、非空词表外取 nr-custom。节点加粗 SHALL 仍只男主/女主/主角三词；自定义词节点用配角档规格（描边1.5px＋底色8%）；灰度/路人节点规格同配角档。图例 SHALL 每出现过的词一个 chip（含自定义词），色块取该词档色；「主要势力★」chip 机制不变。势力星标切换与势力图金色加粗零改动。

### REQ-004: 守卫测试
Rust SHALL 有：norm_nrole 九词＋词外空测试；sanitize 保留自定义词/空删键测试；decl 行自定义词原词照拼测试；parse_role_lines 模型词外丢弃测试（既有词表断言改九词）。Node SHALL 改 tests/qck331-nrole.test.mjs 为组合框断言（input[list=nrole-dl] 存在、datalist 九项、nr-custom 类、排序块序含自定义词块）；chg013-logic.test.mjs 排序新块序；chg032-map-enhance.test.mjs rankPerson 新档；测试数量只增不减。

### REQ-005: 回归与装载
回归四件套基线只增不减：cargo test --workspace --offline 680/0/1；node --test tests/*.test.mjs（cwd crates/saobing-app/app）274；cargo fmt --check 零；cargo build --offline exit0。装载 V-004 口径同 QCK-331：cargo clean -p saobing-app 强制重建→brotli 解包 app.js/style.css 与源 sha256 比对（index.html 特征验证）→debug 二进制 grep「nrole-dl」「灰度」各 ≥1→空闲门双槽 busy:false（60s×15）→restart controller＋GUI unit saobing-gui-qck332→IsViewable/_NET_WM_PID/lstart＞mtime→ping/pong→双槽复查→journal panic=0；8083/8089 不碰。**派装载收口单前 leader SHALL 先向用户确认 GUI 表内改动已存盘或可重载**（现有一本暂停在人物闸的导入，断点在盘上安全）。

## 未决问题
无阻塞。WebKitGTK 对 input[list] 的候选弹出兼容性是唯一真机验证点，回退口径在假设表。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户全链授权原话在案；装载一步另经 leader 存盘确认）。停止条件：WebKitGTK input[list] 不弹候选且两件式回退也不可用、sanitize 语义改动导致老书装载字段丢失或注入行异常、cargo/node 基线回归、发现词表常量被未盘点链路硬编码五词依赖 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
core 词表/sanitize/提示词/decl 约 40 分钟；前端控件＋五档配色＋排序/图例约 60 分钟；测试与回归四件套约 40 分钟；票面收口约 15 分钟。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 680/0/1 只增不减），日志 /tmp/qck332-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 基线 274 只增不减，日志 /tmp/qck332-fmt.log、/tmp/qck332-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck332-build.log。
V-004 真机装载核验（口径同 QCK-331 V-004，grep 串换「nrole-dl」「灰度」，GUI unit saobing-gui-qck332；派单前 leader 存盘确认闸）——required:true，装载收口另起单。
