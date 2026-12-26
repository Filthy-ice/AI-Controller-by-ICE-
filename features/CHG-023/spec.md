# CHG-023 · 情感线地图：开书/导入全节点·派生点亮·时间线式可编辑表格

## 原始意图与来源
用户 2026-12-26 批准＋细化（原话逐字）：
「写到哪里点亮哪里，这点我的意思是：小数开书/导入后，就有整本书情感线地图，所有节点都有，写到哪里，哪个步骤点亮，就和现在流程式剧情游戏一样，有节点，但是后续都是锁上的，一点点点亮地图。注意导入的小说肯定已经有一部分已经点亮。还有不要做成本书的右键，做成和时间线类似的展示方式，当然图的方式可以不同。也就是说可以展开看表格格式的，然后可以修改，节点序号也要对上。」
设计成稿：`.qwen-progress/chg023-emotion-map.md`（基线 579f998）。

## 目标与非目标
目标：给小说工坊新增「情感线」子页签的后端能力——单一来源文件 `情感线.json`（配对线×阶段节点），
开书/导入后从章节计划由提取模型生成全书地图；点亮纯派生（写到哪点亮哪，锁定的后续节点照在）；
时间线式 RPC（detail 视图＋取/存/提取作业）；写章注入可选占位 `{{emotion_arc}}`（伏笔 fores_blk 条件块先例）。
非目标：不改时间线本体（n21）、不改伏笔链路、不改关系图；前端子页签渲染（F 段）与 node 守卫在后续同票交付；
不改提示词机制本体（CHG-022 已支持 category/role/optional/preview/reset）。
仓库范围：controller（saobing-core + saobing-app）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 时间线先例 empty/normalize/load/save/回收站备份/act_log | 579f998 crates/saobing-core/src/novel/n21.rs:13-220 |
| FACT | have 派生＝novel_chapters 各 novel_chapter_no 取 max | 579f998 crates/saobing-core/src/novel/n05/plan_rows.rs:19-24 |
| FACT | meta sha 先例 foreshadow_sha＝sha1_hex8(_read(文件)) | 579f998 crates/saobing-core/src/novel/n08/novel_ledger_cards.rs:54 |
| FACT | 提示词外置机制支持 category/role/optional_placeholders/preview/reset | CHG-022 prompts.rs |
| FACT | 写章注入走 prompts::render("write_chapter", vars)，fores_blk 条件块先例 | 579f998 crates/saobing-core/src/novel/n14.rs:648-714 |
| FACT | novel_sync/novel_job 经 lib.rs 统一分发，新 op 只需加 match 臂 | 579f998 crates/saobing-app/src/lib.rs:111-116 |
| HYPOTHESIS→RESOLVED | 成稿「emotion_sha==当前计划 sha」两口径冲突：emotion_sha 是文件指纹恒不等于计划指纹 | 落地拆两个 meta 键：emotion_sha（文件指纹，镜像 n08）＋ emotion_plan_sha（提取时写入的计划指纹）；幂等门比 emotion_plan_sha。属技术方案，不改业务行为 |

## 行为与验收
### REQ-001: 情感线单一来源与派生点亮
WHEN 打开/导入一本书 THEN 系统 SHALL 以 `情感线.json` 为单一来源存全书配对线×阶段节点（pair 恰 2 人、
label 由 pair 派生「甲×乙」、阶段 anchor 锚定章号、全局 seq 跨线按 anchor 再按线序稳定排、id 缺失补稳定 id、
不足 2 人的线丢弃）；点亮纯派生：lit ⟺ anchor<=have（have＝已写章号 max），不存 lit 标志、不写迁移；
开书 have=0→全 locked，导入 have>0→前段天然 lit；current＝该线 anchor<=have 的最后一个阶段。
异常/边界：文件缺失/坏 JSON→empty；非对象输入→empty；保存前 normalize；旧文件非空→备份
`回收站/修改前/情感线/<ts>.json`（move-to-bin 语义，不 rm）。

### REQ-002: 提取模型与幂等门
WHEN 开书/导入后计划就绪或手动「提取/重建」THEN 系统 SHALL 用外置提示词 emotion_extract
（category=情感、role=user、placeholders=[name,material]）把章节计划行（no/title/events/情绪含「人物：起→终」过渡）
喂给模型，模型输出 `{"lines":[…]}` JSON；代码只做 normalize/排序/保存/写 meta。
幂等：非强制且 meta emotion_plan_sha==当前计划指纹→跳过不再静默重提；手动重建强制重跑。
计划指纹取计划行机械序列化（no/title/events/mood/moods/hook，不含 written 标志）sha1_hex8。
无可用文本模型服务→报错不动盘。写作过程只靠派生点亮，不触发提取。

### REQ-003: RPC 与只读白名单
novel_detail SHALL 附 `emotion`＝派生视图（have/frontier/每 stage lit/locked/current）；
novel_sync 支持 op=emotion_get（进读类白名单，归档书可读）与 emotion_save（normalize＋备份＋meta emotion_sha）；
novel_job 支持 kind=emotion_extract（args.force 控制幂等门）。

### REQ-004: 写章注入条件块
WHEN 写第 N 章 THEN 系统 SHALL 经 n22::emotion_arc_block 注入：无情感线或无 anchor<=N 阶段→空串；
否则给「各配对线当前阶段（起→终，第anchor章）＋下一锁定阶段方向（第anchor章，锁定）」并声明不许提前写后面章；
write_chapter 模板 optional_placeholders 增 emotion_arc、正文 {{foreshadow}} 后放 {{emotion_arc}}；
不传该变量的旧调用点渲染为空；不改 write_chapter 其余字面量。

### REQ-005: 质量守卫（Rust）
normalize/派生点亮/save 备份与 meta/提取幂等门/arc_block 条件/write_chapter 与 emotion_extract 模板字节等价
golden/提示词守卫（注册、category、optional 规则、preview 脱敏、reset 回退）全部有测试；夹具脱敏（人物甲/乙/丙、
测试书甲/庚），不打真实模型；cargo test --offline --workspace 全绿、cargo fmt --check --all 零漂移。

## 未决问题
无阻塞未决问题。前端渲染（子页签/图/表格/序号对齐）按同票后续任务交付。

## 允许动作与停止条件
批准仅允许本地设计、实现与验证（不部署、不沙箱写、不生产）。业务语义交模型，代码只给机械规则；
不得硬编码真实书名/人名/关系/剧情。外部契约推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
后端开发 2-3h；Rust 测试与回归 1-2h（既有 567+12 基线全跑）；前端段另计（同票后续执行器）。
