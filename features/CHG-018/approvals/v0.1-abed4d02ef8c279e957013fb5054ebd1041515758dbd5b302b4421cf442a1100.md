# CHG-018 · 导入收尾人物修补链前移到段1

## 原始意图与来源
- 用户 2026-12-26 原话："还有导入最后的人物称呼什么的有一次修补，也放在人物提取后面，不要放在最后面了。"
- 用户 2026-12-26 原话："那就仅仅挪最后的吧，提取顺序保持不变。"
- 主会话定稿（实施单 .qwen-progress/chg018-cast-repair-move.md 设计成稿 A-E）：把导入收尾段（ModelChain）的文本类人物修补链整体前移到段1（人物表扫建/清洗之后、停 gate_cast 人物闸之前）；提取顺序 人物→势力→物品 不变；收尾段只留状态卡对账两步。

## 目标与非目标
- 目标：
  1. 新增 pre_gate_cast_repair 五步修补链（按原文复核关系→补缺失关系→多轮完善（2轮）→核对称呼→补全空称呼），在段1 停人物闸之前执行，替换原 supplement_cast_calls 两步补称呼；
  2. 段1 的四个落闸入口（port=0、沿用路、新扫路、记忆路）全部挂上修补链；
  3. 收尾段（ModelChain）两变体删除上述文本类五步，只保留状态卡对账两步（reconcile_card＋fill_profiles）；收尾段不再有任何"第二轮补称呼"兜底。
- 非目标：不改 人物→势力→物品 提取顺序；不改状态卡对账两步在收尾段的位置与锚点；不改前端 app.js/index.html（进度文案透传 core）；不改势力/物品/记忆闸流程。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | 现状 supplement_cast_calls（with_cast_in_import.rs :145-178）只做 fill_calls＋infer_calls 两步，调用点 4 处（:761/:832/:1050/:1608） | 现树代码 |
| FACT | 收尾段两变体各含文本类五步：沿用路 audit_relations(0.83)/fill_relations(0.84)/refine_p(0.86+0.09pc)/fill_calls(0.96)/infer_calls(0.97+0.025pc)（:876-939）；新扫路同五步（0.675/0.68/0.71+0.22pc/0.94/0.945+0.035pc）（:1095-1158） | 现树代码 |
| FACT | 状态卡对账（reconcile_card/fill_profiles）依赖人物状态.md；新导入段1 时记忆段未跑、卡不存在，只能留在收尾段 | 现树代码口径 |
| FACT | pause_at_gate gate_cast 进度值 0.62；修补链锚点全部 <0.62 且单调 | with_cast_in_import.rs |
| ASSUMPTION | 用户在人物闸改表后新缺的称呼由写章后自动补称呼＋手动按钮兜底，收尾段不重跑本链可接受 | 主会话定稿 |

## 行为与验收
### REQ-001: 段1 五步修补链
supplement_cast_calls SHALL 删除（全仓零残留），原位置新写 pre_gate_cast_repair：五步顺序＝audit_relations→fill_relations→refine_p(2轮)→fill_calls→infer_calls，各以 guarded_cast_step 容错、port=0 也照样尝试（失败出口出说明）；progress 锚点＝0.08/0.14/0.20＋0.28pc/0.50/0.52＋0.06pc（全部 <0.62 且单调）；步名与文案按设计成稿 A。四个落闸入口（port=0 ScanClean 口、沿用路 ScanClean 口、新扫路 ScanClean 口、记忆路口）SHALL 全部改为调用 pre_gate_cast_repair，对应 act_log 文案按 B 同步。验收：单测 分段导入段1修补链先于停人物闸——五个步标记全部出现在"已暂停"之前且按序（position 递增）。

### REQ-002: 收尾段只留状态卡对账
沿用路收尾段 SHALL 保留 reconcile_card(0.80)＋fill_profiles(0.825+0.01pc)，删除 audit_relations/fill_relations/refine_p/fill_calls/infer_calls 五步整块；新扫路 SHALL 保留 reconcile_card(0.63)＋fill_profiles(0.665+0.02pc)，删除五步整块并保留其后"正在入库"0.985 起逻辑；两处 progress 删除后仍单调；沿用路 say 文案改"…继续按状态卡对账补档案"；文件头 ScanClean/ModelChain doc 同步。验收：源码守卫测试——pre_gate_cast_repair 恰 5 处（1 定义＋4 调用）；收尾段两区域（对账标记到收尾标记之间）不含五步任一调用、含 reconcile_card 与 fill_profiles。

## 未决问题
无。

## 允许动作与停止条件
- 批准范围 local-delivery：本地实现、离线测试（cargo 一律 --offline）、写本 SDD 记录；不跑真实书稿（夹具脱敏）；不 restart 服务、不碰 8083/8089；提交推送按简报授权。
