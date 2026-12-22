# QCK-282 · 别称分裂源头修复：扫描逐块回喂人物册＋边端点机械归一兜底

## 原始意图与来源
- 2026-12-22 用户确认：同一个人在人物表是一行、在关系表/关系图里被拆成两条（例：人物表只有「人物甲」一行，关系里却同时出现「人物甲—人物乙」和「昵称甲—人物乙」两条边），根因是导入扫描时模型逐块认人但**每块都看不到前面已累积的人物册**，同一人的不同写法被当成不同人各报一次，边端点各挂各的字面。
- 实测代码根因（本仓 controller，基线 commit bfe83b0）：
  - `crates/saobing-core/src/cast/scan_core.rs:465-468` `known_line` 只在扫描 while 循环外算一次，且实际调用方恒传 `opts.known=None`（如 `style/harvest.rs:568`）→ 每块 `__KNOWN__` 都是空串，模型对已认过的人/别称完全失忆；
  - `scan_core.rs:499-503` 注入编号写死 "8."，与既有规则 8 撞号；
  - `scan_core.rs:607-637` 关系边 a/b 取模型原始字面（cast_short 12），无任何别称→标准名映射；
  - 全流程唯一一次边归一在 `cast_merge` 尾部（`scan_core.rs:1177-1193`），只重写端点不去重合并，且 cast_merge 的三个早退分支（人太少 :951、模型失败 :1005、空 groups :1016）全部跳过归一；其余各生产落盘入口（补关系/精修/年龄/审计/更新/检查）也都不归一。
- 用户批准方案（原话存档于 approve reference）：「那就派单执行吧。」方案核心＝**从源头用模型解决**（扫描逐块回喂人物册）＋**机械归一只做兜底且一条边不删**＋悬空端点交模型判归属。
- 全脱敏：本 Spec 只用「测试书甲／人物甲／昵称甲／人物乙」通用词，不含真实书名、人物名、章节正文。

## 目标与非目标
- 目标（REQ-001 逐块回喂）：扫描 while 循环内每块用当前已累积 `people`（`opts.known` 为 Some 时作为第一块前的初始种子并与累积行合并、别称不丢）现场构造临时册调 `roster_line`；注入块编号改 "9."，不再与规则 8 撞号。
- 目标（REQ-002 提示词标准名纪律）：SCAN_PROMPT 人物/关系 schema 说明与注入块补通用规则——name 用册子标准名、aliases 只收原文真出现过的别称、关系 a/b 用标准名、这一段出现的新叫法写进那个人的 aliases 而不是新建人；既有纪律（JSON 首字符、逐字依据、可留空、条数上限、性别/方向一致、排行词等）不削弱。规则只写全称通用判断，不写死任何具体关系组合/人名/剧情例子。
- 目标（REQ-003 机械兜底不删边）：新增 `canon_edge_endpoints(cast:&mut Value)->(usize,usize)`：由 people 建 name+aliases→标准名映射；边 a/b 命中映射才改写，未命中原样保留，**绝不删边**（含归一后 a==b 的自环边也保留）。
- 目标（REQ-004 重复边合并）：改写后按 `rel|无序对` 去重合并：n 相加、cues 去重合并（≤3）、aa 去重合并（≤4）、ar/br 取先非空、layer 取最小（沿用 norm_layer 口径）、at 取先非空；返回（改写端点数, 合并掉的重复边数）。
- 目标（REQ-005 悬空端点交模型判）：cast_merge 并组提示词新增一段，列出端点不在任何人 name/aliases 里的边（rel＋cues 首条≤30字＋两端字面），请模型逐条判「归到谁/不是同一人/看不准」；代码只应用模型确认的归属（字面加进那人 aliases＋改写端点＋走去重合并），"不是同一人"/"看不准"/模型失败/空返回→边原样保留，条数写进返回 msg 与 act_log。语义判断全交模型，代码只组装与机械应用。
- 目标（REQ-006 全入口守卫）：canon 挂到全部 18 个生产落盘入口（scan_core.rs:548/812/834/871/926/1198、calls.rs:491、relations.rs:345、refine.rs:553/882、age.rs:749、relation_audit.rs:297、update.rs:792/895/1022、reconcile.rs:101/180/409），优先调用方就地归一后再 save；cast_merge 三个早退分支也先归一再返回。只挂一个＝没修好。
- 目标（REQ-007 存量书自动修复）：「人物表检查」路径（novel_cast_cleanup / novel_cast_reconcile_card / novel_cast_update 最终落盘）经 REQ-006 守卫自动把存量表边端点归一并合并重复边；不手改任何用户书数据。
- 目标（REQ-008 定向测试）：新增脱敏单元测试 T1..T6（临时目录），覆盖逐块回喂与编号、未知端点不删、三个早退仍归一、同 rel 无序对合并、cleanup 落盘已归一、别称边与标准名边并成一条。
- 非目标：本单不做全量回归/build/fmt/SDD checks/VERIFIED/提交推送/重启服务（下一单执行）；不改 tools/sdd.py；不改已批准旧单 spec/design 字节；不改关系图渲染口径/layer 语义/sanitize 机械边界；不读写真实书稿正文与人物表；不 kill 模型进程。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | known_line 在 while 外只算一次且调用方恒传 None；注入编号 "8." 撞号；边创建无别称映射；唯一归一段在 cast_merge 尾部且不去重；三个早退跳过归一。 | scan_core.rs:465/499/607/951/1005/1016/1177，基线 bfe83b0，2026-12-22 实测 |
| VERIFIED_CODE | 生产落盘入口共 18 处（见 REQ-006 清单），各处的 cast/目标变量均为可就地改写的绑定。 | rg save( 实测，2026-12-22 |
| VERIFIED_CODE | roster_line（model.rs:360）已输出「标准名（别称≤8）」＋"照册子里的写法报" 指引，可直接复用；_cast_canon（update.rs:59）已有 name+aliases→标准名映射口径可参照。 | 基线 bfe83b0 |
| ASSUMPTION | 逐块回喂＋标准名纪律能显著降低别称分裂率；兜底 canon 保证即使模型仍分裂，同一人同一关系最终一条边。需真机重扫验证。 | 假设，2026-12-22 |
| ASSUMPTION | 悬空端点判定为模型能力范围内（有 cues 依据行可看），"看不准"占比可控。 | 假设，2026-12-22 |

## 行为与验收
### REQ-001: 扫描逐块回喂人物册
scan_core 扫描 while 循环内 SHALL 每块用当前累积 people（叠加 opts.known 种子、别称不丢）重新渲染 known_line 并注入；注入编号 SHALL 为 "9."；`build_known_block`（或同职责纯函数）SHALL 可单测。

### REQ-002: 提示词标准名纪律（通用规则，零硬编码）
SCAN_PROMPT 的 name/aliases/a/b schema 说明 SHALL 强化为「册子已有此人照册子标准名写；新叫法进那个人 aliases（原文真出现过才收）；确实是新人才新建；关系两头用标准名」。SHALL NOT 写死具体关系组合/人名/剧情例子；开放枚举用「等，不限于所列」。既有纪律条款 SHALL 保留不削弱。

### REQ-003: 机械兜底 canon_edge_endpoints 不删边
canon SHALL 只按 name+aliases→标准名映射改写命中端点，未命中 SHALL 原样保留，SHALL NOT 删除任何边（含自环）；SHALL 返回（改写端点数, 合并边数）。

### REQ-004: 重复边合并口径
合并 SHALL 按 rel|无序对：n 相加、cues 去重≤3、aa 去重≤4、ar/br 先非空、layer 取最小（沿用 norm_layer 口径）、at 先非空。

### REQ-005: 悬空端点交模型判
cast_merge 提示词 SHALL 在存在悬空端点时新增列举段与逐条判定指令；代码 SHALL 只应用模型明确确认的归属（加 aliases＋改端点＋走 canon 合并）；判「不是同一人/看不准」、模型失败或空返回时 SHALL 保留边原样并计数写进 msg 与 act_log。

### REQ-006: 全入口守卫
18 个生产落盘入口每处 save 之前 SHALL 先对该 cast 调 canon_edge_endpoints（就地归一，保持内存与盘一致）；cast_merge 三个早退分支 SHALL 先归一（有改动时落盘）再返回；cast_merge 尾部原手工 canon 段 SHALL 改为调用同一函数（补去重合并）。

### REQ-007: 存量书自动修复
「人物表检查」三个入口（cleanup/reconcile_card/update）SHALL 经 REQ-006 守卫在最终落盘前自动归一存量表；本单 SHALL NOT 直接读写任何真实用户书数据。

### REQ-008: 定向单元测试（全脱敏）
T1 第 N 块注入含前块累积别称且编号为 9 不与既有 8 撞号；T2 未知端点一条不删（边数不减、字面原样）；T3 早退分支仍机械归一且不删边；T4 同 rel+无序对合并（n 相加、cues/aa 去重、layer 取最小）；T5 cleanup 落盘后端点已归一；T6 别称端点与标准名边并成一条。`cargo test --offline -p saobing-core cast::` SHALL 全绿（本单只跑该定向，全量回归归下一单）。

## 未决问题
- 全量回归（cargo test --workspace/build/fmt/node --check/./sdd validate）与真机重扫业务验收、提交推送：本单明确不做，下一单执行并收口 VERIFIED。
- 逐块回喂使每块 prompt 变长（≤40 人册子行）：块大小与 max_tokens 不变，册子行截断已由 roster_line limit 控制；若真机出现截尾挤压 JSON 输出，回来调 limit，不算口径变化。

## 允许动作与停止条件
- 允许：编辑 scan_core.rs/model.rs/reconcile.rs/calls.rs/relations.rs/refine.rs/age.rs/relation_audit.rs/update.rs 与本单测试；临时目录单测；SDD 记录（approve/plan-stamp/seal-plan/transition IMPLEMENTING）；跑定向 `cargo test --offline -p saobing-core cast::`。
- 停止并如实回报：./sdd 状态机或校验拦截（含手机号正则误拦 artifact_hash）、18 入口清单与实测不符、canon 挂点处 cast 不可变且克隆会破坏调用方后续逻辑、模型早退测试无法稳定构造；不擅自改 tools/sdd.py、不扩大到其他模块、不碰真实书数据、不提交推送。
