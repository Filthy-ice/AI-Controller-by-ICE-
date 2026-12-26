# CHG-024 · 实力体系（通用·模型驱动维度·表里双值·势力不完全揭示）

## 原始意图与来源
用户 2026-12-26 发起「对了，还有战斗力，我不知道要不要再单开一个类似于势力和人物表这种…」，经两轮修正（「并不是所有小说都有全力战力…让模型提取类型和决定是否有两套战力」「势力实力…有的势力甚至在灭亡时也没有全面展示所有战力」），主会话给出通用「实力体系」结论式方案后用户原话「可以」批准落 spec 走 SDD 交付。实施单：.qwen-progress/chg024-power-system.md。

## 目标与非目标
目标：新增与人物表/势力表/情感线平级的通用「实力体系」模块（core n23，单源 实力体系.json）。维度由模型提取定义（含是否表/里双值，模型按维度定，非硬编码非预设模板）；实体（人物/势力）按标准名绑定维度值（表值必有、里值仅双值）；势力＝已揭示组合明细（人物/底蕴/关系/物品/持有者）＋未揭示余量标注，绝不臆造完整总和；锚点＋评定/对比/推断交模型，代码只存结构＋机械规则＋读取时派生视图；章节计划带实力变化规划（升降/幅度/原因/表达，锚定章号，存 changes 不改 plan schema）；写章注入 power_arc；提示词外置＋脱敏默认模板；前端实力子页签（维度配置＋人物/势力表里双列＋势力组合视图＋变化时间线，图标化）；全链路同步（导入/提取/计划/写章注入/持久化/UI/旧数据兜底）。
非目标：不改 plan 行 schema；不硬编码任何题材/维度/战力特例；不复制人物/势力档案（只名引用）；不臆造势力完整总和或未知值；不动 8083/8089、不 restart（装载另开窗口）；不读真实书稿、不打印 key/env。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | n22 情感线骨架（单源 JSON＋normalize/load/save/view 派生/extract 幂等门/arc_block 注入）可镜像 | 现树 n22.rs |
| FACT | 模块注册 novel.rs:1327（n22 后）；写章注入 n14.rs:658/715-716；novel_detail novel_ui.rs:149/248；计划行 n05/plan_rows.rs:105 字段 | 现树 grep |
| FACT | 提示词外置 CHG-022 机制（novel_prompt_list/preview/read＋注册 category/role/占位＋默认模板） | 现树＋CHG-022 |
| ASSUMPTION | 维度定义经作者确认弹窗（镜像文笔提取确认）；实力变化规划存 changes 不入 plan 行 | 主会话设计 |

## 行为与验收
### REQ-001: 通用维度模型（模型驱动，非硬编码）
dimensions[] 由模型提取定义：{id,name,kind,dual,scale,anchor_rule,expr}。dual（是否表/里双值）由模型按维度定；代码不写任何题材/维度特例分支。单值维度 normalize 剔除 hidden。维度定义经 power_dimensions 作业＋作者确认弹窗落盘。
- 判定口径：Rust/node 守卫断言 dual 为维度字段、单值维度 hidden 被剔除、无题材硬编码分支；power_dimensions 注册＋确认弹窗存在。
### REQ-002: 实体实力绑定（人物/势力，表里双值）
chars[]/factions[] 按标准名绑定 values[{dim,surface,hidden?,anchor,note}]；hidden 仅 dual 维度。势力 values 含 known[{type∈人物/底蕴/关系/物品/持有者,ref,contribution,evidence}]＋unrevealed{exists,note,confidence}。代码只存名引用＋结构，不复制档案，不臆造总和/未知值。
- 判定口径：守卫断言 name 引用、hidden 仅 dual、势力 known/unrevealed 结构、无臆造总数逻辑；values.dim 不存在丢弃＋act_log。
### REQ-003: 单源持久化＋读取时派生视图
实力体系.json 单源；power_save 旧文件备份 回收站/修改前/实力体系/<ts>.json 不 rm＋meta power_sha。power_view 读取时派生 lit⟺anchor<=have、locked=!lit、current=该实体该 dim anchor<=have 最后 change，不落盘。power_have=novel_chapters max。
- 判定口径：Rust 测试断言备份不 rm、派生 lit/locked/current 正确、have 取值；view 不写盘。
### REQ-004: 提取作业幂等门＋模型语义
power_extract 幂等门双指纹 power_plan_sha（计划行机械字段 no/title/events/mood/moods/hook，不含 written）：非 force 且文件存在且一致跳过；force=true 重建。模型评定实力/势力组合/未揭示/变化，代码只 normalize＋save。power_dimensions 提议维度。提示词外置注册（category=实力,role=user,占位 name+material）＋纯夹具脱敏默认模板（人物甲/乙/丙/势力甲/物品甲/测试书甲/庚城，无真实书名人名剧情，通用规则非特例）。
- 判定口径：Rust 测试断言幂等门跳过/force 重建；守卫断言提示词脱敏（无真实书名人名）、注册存在、无特例清单。
### REQ-005: 计划集成＋写章注入
实力变化规划存 changes（source=plan，锚定章号，升降/幅度/原因/表达），计划生成/补齐提示词产出（有 dimensions 才产），不改 plan 行 schema。power_arc_block(name,n)＝当前状态＋下一锁定方向＋维度 expr 措辞，无→空。n14 write_chapter optional_placeholders 加 power_arc（emotion_arc 后），正文 {{emotion_arc}} 后 {{power_arc}}；更新 write_chapter.baseline.txt golden 守逐字节。
- 判定口径：守卫断言 n14 power_arc 注入＋baseline 更新；Rust 测试 arc_block 当前/锁定/空；plan schema 未改。
### REQ-006: RPC＋前端子页签＋全链路同步
novel_detail power=power_view；novel_sync power_get/power_save；job power_extract/power_dimensions(args.force)；lib.rs 零改动。前端 data-sub="power" 子页签＋#pw-* 语义变量＋维度配置＋人物/势力表里双列（单值隐里列）＋势力 known/unrevealed 视图＋变化时间线（三态＋frontier，pan/zoom）＋行编辑＋savePowerTab＋自动提取一次守卫＋applyNvArchiveLock data-nvpw＋localStorage；BTN_META nvpw＋applyIconButtons 加 nvpw，图标化沿用约定。全链路：导入/提取/计划/写章注入/持久化/UI/旧数据空值兜底接通。
- 判定口径：守卫断言 RPC/子页签/BTN_META/图标化/自动提取守卫；node 纯函数与 Rust 同规则；三套回归全绿＋./sdd validate CHG-024 通过。

## 未决问题
无（维度自定义 vs 模板已定＝模型驱动；双值与否＝模型按维度定；势力不完全揭示＝已知＋未揭示标注）。

## 允许动作与停止条件
仅本地实现与验证（node --test、cargo test --offline、cargo fmt --check）；动 crates/saobing-core/src/novel/n23.rs（新）/novel.rs（注册）/n14.rs（注入）/n05 或计划提示词（实力变化规划产出）/提示词注册＋默认模板/novel_ui.rs（RPC）/write_chapter.baseline.txt（更新）/app/index.html/app.js/style.css/dialog.js（如需）/新测试文件/本票账本。不碰 8083/8089、不 restart、不读真实书稿、不打印 key/env、不导入真实书。真机确认与装载重启留用户另开窗口。停止条件：现树结构与实施单冲突、或回归红、或需新增业务判断→停下回报。

## 时间估算
后端派（n23 纯函数＋提取＋提示词＋注入＋RPC＋Rust 测试）约 2-3h；前端派（子页签＋纯函数＋渲染＋编辑＋图标化＋node 守卫）约 1.5-2h；验证约 10min。无外部等待。
