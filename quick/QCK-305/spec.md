# QCK-305 · 前端闸名文案同步三段核对闸

## 原始意图与来源
CHG-017（commit 89f8875）在 core 落了 gate_faction/gate_items 两个新闸（crates/saobing-core/src/novel/n08/with_cast_in_import.rs 的 import_gate_label 已有四闸文案），前端 app.js/index.html 的闸名硬编码文案未同步：进书 toast 会把新闸误标成「记忆闸」，兜底 msg 同样错位。主会话 2026-12-26 出实施单（.qwen-progress/qck305-gate-labels.md），用户同日原话授权："开始吧，我睡觉去了。和昨天一样完成后跑回归，最后全部完成后，执行一次性关机。你设计好再派活。"

## 目标与非目标
目标：把前端闸名映射与兜底文案补齐到四闸（人物闸/势力闸/物品闸/记忆闸），兜底文案与 core import_gate_label 逐字一致；nv-resume 按钮提示覆盖四闸。
非目标：不改 core（import_gate_label 为单源，不动）；不改续跑链 RPC 与断点文件语义；不改闸的实际行为，仅文案与映射。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | core 单源措辞：gate_cast「已暂停：人物表已提取并补称呼，暂停等你修改，改完点 ▶ 继续」；gate_faction「已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续」；gate_items「已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续」；gate_memory/gate_relations「已暂停：记忆卡已完成，暂停等你核对，改完点 ▶ 继续」 | with_cast_in_import.rs:50-59，2026-12-26 现树 grep |
| FACT | 前端消费点：app.js checkImportGate :2956 兜底 msg（现只分 gate_cast/其余两支）、:2958 announce toast 闸名（现只分人物闸/记忆闸两支）；index.html :175 nv-resume data-tip（现只提人物闸/记忆闸） | 当前源码 grep |
| FACT | 前端其余硬编码：app.js :3288 gates 复选框 label/tip 仍写旧「段2 关系闸」流程说明；:2948-2949 注释仅述两闸。dialog.js/editor.js/dialog.html 零命中 | 当前源码 grep，清单落 /tmp/qck305-guard.txt |
| ASSUMPTION | g.stage 取值集合＝core 五名（gate_cast/gate_faction/gate_items/gate_memory/gate_relations），未知 stage 按记忆闸兜底可接受 | 现树消费点＋core 断点写入逻辑 |

## 行为与验收
### REQ-001: checkImportGate 闸名映射与兜底文案按四闸补齐
app.js checkImportGate 兜底 msg 改按 stage 映射（与 core import_gate_label 单源措辞逐字一致）：
- gate_cast → '已暂停：人物表已提取并补称呼，暂停等你修改，改完点 ▶ 继续'（现文案不变）
- gate_faction → '已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续'
- gate_items → '已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续'
- 其余（gate_memory/gate_relations）→ '已暂停：记忆卡已完成，暂停等你核对，改完点 ▶ 继续'（现文案不变）

announce toast 的闸名映射改为：gate_cast→人物闸、gate_faction→势力闸、gate_items→物品闸、其余→记忆闸。映射抽成可测纯函数/常量表（BEGIN/END 标记块），单测覆盖四 stage。
- 回归：现树两分支文案逐字不变；g.msg 优先逻辑不动。
### REQ-002: index.html nv-resume 提示覆盖四闸
「停在人物闸（改表）或记忆闸（核对记忆卡）时用」改为覆盖四闸：「停在人物闸（改表）、势力闸/物品闸（核对）或记忆闸（核对记忆卡）时用」（data-tip 与 title 所在行，仅动 data-tip 文案）。
### REQ-003: 前端其余闸名硬编码清查对齐
grep app.js/index.html/dialog.js 的 gate_*、闸名、已暂停 文案，同类映射一并对齐（app.js :3288 gates 复选框说明改为人物闸→势力闸→物品闸→记忆闸现流程；:2948 注释同步），清查清单（含零残留结论）落 /tmp/qck305-guard.txt。
- 判定口径：通过＝回归绿＋push 成功＋闸名映射单测覆盖四 stage＋残留 grep 清零。发现别的闸名消费点结构复杂→停下回报，不硬改。

## 未决问题
无。

## 允许动作与停止条件
仅本地实现与验证（node --check、node --test、cargo test --offline --workspace）；不碰 core、不碰 8083/8089、不 restart。停止条件：回归红或发现结构性闸名消费点→停下回报。

## 时间估算
开发 0.3h；验证约 15min（cargo workspace 回归）。
