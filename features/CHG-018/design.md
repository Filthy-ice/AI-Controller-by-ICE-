Change: CHG-018
Version: v0.1
Spec-Hash: abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

# CHG-018 设计

## 段1 五步修补链（crates/saobing-core/src/novel/n08/with_cast_in_import.rs）
- 删除 supplement_cast_calls（:145-178 含 doc），原位置新写 pre_gate_cast_repair(name, progress) -> String：五步＝audit_relations→fill_relations→refine_p(2轮)→fill_calls→infer_calls，各以 guarded_cast_step 容错，port=0 也照样尝试（失败出口出说明）；progress 锚点 0.08/0.14/0.20＋0.28pc/0.50/0.52＋0.06pc（全部 < gate_cast 暂停值 0.62 且单调）；步名与文案按实施单 A 逐字。
- 四个落闸入口全部由 supplement_cast_calls 改为 pre_gate_cast_repair：①port=0 ScanClean 口（:761，act_log「段1 补称呼尝试」改「段1 人物修补尝试」，上方注释同步）；②沿用路 ScanClean 口（:832）；③新扫路 ScanClean 口（:1050）；④记忆路口（:1608，act_log 改「人物表已建并完成修补（复核关系/补关系/多轮完善/核对称呼/补称呼），停在人物闸」，:1606-1607 注释同步）。替换后全仓 grep supplement_cast_calls 零残留。
- 测试：改写 分段导入段1补称呼先于停人物闸 → 分段导入段1修补链先于停人物闸，断言五个步标记「复核现有关系/补缺失关系/多轮完善关系和称呼/核对关系里的称呼/自动补全空称呼」全部出现在「已暂停」之前且 position 递增。
- 提交基线：main HEAD=73d652f（controller 仓即本工程）。

## 收尾段只留状态卡对账
- 沿用路（:846-940）：保留 reconcile_card(0.80)＋fill_profiles(0.825+0.01pc) 两步与 notes 收尾；删除 :876-939 五步整块（audit/fill_relations/refine/fill_calls/infer）；:813 say「…继续补档案和多轮完善」改「…继续按状态卡对账补档案」；progress 单调 0.80→0.825→收尾。
- 新扫路（:1064-1159）：保留 reconcile_card(0.63)＋fill_profiles(0.665+0.02pc)；删除 :1095-1158 五步整块，保留其后「正在入库…」0.985 起逻辑；:1064 注释「导入建表后用人物状态卡对账补关系」保留；progress 单调 0.63→0.665→0.985。
- 文件头 :33-34 doc 同步：ScanClean＝扫建/清洗＋修补链，ModelChain＝状态卡对账收尾。收尾段禁止保留任何「第二轮补称呼」兜底。
- 测试（源码守卫，include_str! 自身源码，照 novel_ui.rs src_guard_tests 风格）：supplement_cast_calls 零残留；pre_gate_cast_repair( 恰 5 次（1 定义＋4 调用）；收尾段两区域（对账 progress 锚点之间）不含五步任一 novel_cast_* 调用且含 novel_cast_reconcile_card 与 novel_cast_fill_profiles。断言字面量用拼接构造防自计数污染。
- crates/saobing-app 侧 grep「补称呼/多轮完善」无硬编码断言（novel_ui.rs:912 为独立运行文案、app.js 为透传文案，均不改）；node 测试无相关断言。全量回归 cargo test --offline --workspace。
