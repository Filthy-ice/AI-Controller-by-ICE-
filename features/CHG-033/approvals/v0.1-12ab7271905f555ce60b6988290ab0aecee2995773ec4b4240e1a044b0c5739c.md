# CHG-033 势力语义去重：模型判定＋未绑闸＋去重后才绑

## 原始意图与来源
用户 2026-12-27 问「势力现在有去重验证吗？这块可能不能用代码，得用模型。而且去重多余的势力前，人物表得是没有关联的状态，去重后才绑。」主会话只读核查：现状只有机械归一（同名并/别称表/fedges 判重），无语义去重；且建表与归属绑定同一步连做，无去重间隔。出单一方案（模型判语义＋作者确认＋机械应用＋未绑闸＋去重后才绑），用户点头「开始吧，完成后一起装载」。成稿设计见 `.qwen-progress/chg033-faction-dedup.md`。

## 目标与非目标
目标：势力语义去重模型步（提示词外置、逐行输出、机械校验）；导入顺序闸（有重复→暂停绑定停在势力闸，确认/拒绝后才绑）；确认弹框与机械合并应用（含物品归属名回刷）；手动去重入口与未绑闸（已绑拒收＋解绑动作）；增量入口 pending 拒收闸；全入口守卫。
非目标：增量路径不加内联语义去重调用；不改势力提取提示词；不动 fedges 语义与归档/写章/实力/情感管线；本票不装载不重启（另单）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 建表纯机械（faction_table_from_model faction.rs:376）；绑定同一步（with_cast_in_import.rs:383-394）；提取提示词不喂已建势力表（:218-240） | 工作树 8db5057 2026-12-27 核对 |
| FACT | 分段暂停闸现成：gate_faction 消息表 :53、pause_at_gate :1822、续跑分支 :1826；gates 默认 true（app.js:3666） | 同上 |
| FACT | 物品 owner.type=faction 名过 faction_canon（items.rs:402-448）；cast_save_faction_payload 一次落两文件并 affil canon 同步（faction.rs:1099/1043/1067）；人物表保存自动双留底 | 同上 |
| FACT | 提示词外置注册模式 prompts.rs PromptSpec＋include_str!（:220 power_extract 样例），缺占位符回退内置默认 | 同上 |
| HYPOTHESIS | 本地模型对逐行合并组格式输出可用（JSON 不可靠先例）；不可认输出按无重复处理不阻断 | 解析容错兜底；装载后真书目视兜底 |

## 行为与验收
### REQ-001: 语义去重模型步与机械解析
WHEN 势力表建成或手动去重扫描 THEN 系统 SHALL 用外置提示词 faction_dedup（prompts.rs 注册，placeholders name/material，默认 include_str!）让模型判「异名同势力」，输出逐行 `标准名|被并名1、被并名2|依据`，无重复输出 `无`；代码 SHALL 机械校验：名过 faction_canon 归一后必须在表内、标准名在表内、组间不相交、拒自并；坏行跳过记警告；模型失败/输出不可认 SHALL 按零组处理并记核对说明，不阻断导入。语义判断只在模型，代码不做任何同义判定。
### REQ-002: 导入顺序闸（去重后才绑）
WHEN 导入势力步建表后 THEN 零组 SHALL 照旧立刻绑定落盘（零回归）；有组 SHALL 落未合并势力表＋写 pending（groups＋按未合并表算好的 new_people＋ts），不写人物表，且无论 gates 选项开关流程 SHALL 停在 gate_faction；pending 存在时续跑 SHALL 拒收并提示先处理去重确认；势力步重跑时 pending 已存在 SHALL 不重扫不覆盖直接返回暂停消息（幂等）。
### REQ-003: 确认合并与机械应用
WHEN 作者在确认弹框逐组勾选后点〔合并所选〕 THEN 系统 SHALL 机械合并：merge_faction_row 并行（别称并入标准行、描述去重拼接、「有」粘住）、parent/fedges 过 faction_validate、物品 owner 名过新 canon 回刷并计数、pending.new_people 经 cast_save_faction_payload 落人物表（affil canon 同步＋union 去重）、清 pending；〔全部拒绝〕 SHALL 原表＋pending.new_people 照落＋清 pending；保存走现有自动留底；确认前不落任何合并。
### REQ-004: 手动去重入口与未绑闸
WHEN 作者点势力页去重按钮 THEN pending 存在 SHALL 直接开确认弹框；人物表有 affil 事件 SHALL 拒收并提示先解绑，提供〔解绑全部归属〕动作（确认后机械清空所有人 affil 走 cast 保存留底）；未绑 SHALL 起去重扫描 job 完成后开弹框；无表/空表/不足 2 行 SHALL 机械预检提示不调模型。
### REQ-005: 增量入口闸
WHEN pending 存在时任何调用方走 cast_update_from_text THEN SHALL 整次拒收并提示先处理去重确认再读章；闸在归属写入函数本体。
### REQ-006: 守卫与回归
Rust 守卫 SHALL 覆盖：解析校验（表外名/相交组/自并/坏行）、已绑拒收、未绑放行、合并正确性（别称/parent/fedges）、物品 owner 回刷、pending 拒续跑、增量拒收、零组照旧绑、重跑幂等；node 守卫 SHALL 覆盖按钮三件套、弹框勾选与两动作、拒收与解绑提示、pending 徽标；全部老守卫过；cargo build/test/fmt 全绿；单票 validate 过。装载与真机目视另单（required 验证 V-005 留装载单）。

## 未决问题
无阻塞问题。逐行格式可用性为 HYPOTHESIS，已有零组兜底不阻断，不阻塞批准。

## 允许动作与停止条件
批准仅允许本地代码实施＋脱敏测试＋cargo/node 验证＋提交推送（standing 授权）。不装载/重启/停进程；不动 8083/8089；不读书稿内容；测试字面量全脱敏夹具（人物甲/乙/丙、势力甲/乙/丙、测试书甲）。若实施发现现实与方案冲突（结构对不上、既有测试口径矛盾）即停手回报，不自行改设计。

## 时间估算
开发：core 新模块＋导入闸＋增量闸＋GUI 按钮/弹框/徽标＋命令注册，约 2-3.5h；验证：cargo workspace＋node 全量＋fmt 约 0.5-1h。装载与真机目视不在本票实施段（另单，用户已授权合并装载）。
