Change: QCK-305
Version: v0.1
Spec-Hash: 26982f5fe3a9b673b470a20b8cb3c876147b3a5c64631d4e57d24eada236b089

# QCK-305 · Design

## 实现方案
仓库 controller@main（基线 89f8875）。只改 crates/saobing-app/app/app.js 与 crates/saobing-app/app/index.html 的闸名/文案；core 的 import_gate_label 保持单源不动。映射抽成 BEGIN-QCK305-LOGIC 标记块内的常量表＋纯函数，供 tests/qck305-labels.test.mjs 提取脱敏单测（并直接读 core 源文件逐字比对措辞，防再漂移）。

## REQ-001 实现与验证
app.js checkImportGate（:2950 一带）：:2956 兜底 msg 改 `g.msg || gateFallbackMsg(g.stage)`，:2958 闸名改 `gateNameLabel(g.stage)`；gateFallbackMsg/gateNameLabel 与常量表放 BEGIN-QCK305-LOGIC 标记块（纯逻辑不碰 DOM）：gate_cast→人物闸文案、gate_faction→势力闸文案、gate_items→物品闸文案、其余→记忆闸文案；闸名同理 其余→记忆闸。:2948-2949 注释同步为四闸。验证：单测断言四 stage 闸名＋四条兜底文案逐字等于 core import_gate_label 对应臂。

## REQ-002 实现与验证
index.html :175 nv-resume 的 data-tip：「分段导入停在人物闸（改表）或记忆闸（核对记忆卡）时用」改为「分段导入停在人物闸（改表）、势力闸/物品闸（核对）或记忆闸（核对记忆卡）时用」；title 与按钮行为不动。

## REQ-003 实现与验证
grep 全前端（app.js/index.html/dialog.js/editor.js/dialog.html）gate_*、闸名、「已暂停」硬编码：除 REQ-001/002 消费点外仅 app.js :3288 gates 复选框 label/tip 仍是旧「段2 关系闸」说明——改为现流程（人物闸→势力闸→物品闸→记忆闸），纯文案；dialog.js/editor.js/dialog.html 零命中。清查清单落 /tmp/qck305-guard.txt（含零残留结论）。

## 影响与回滚
影响文件：crates/saobing-app/app/app.js、crates/saobing-app/app/index.html、新增 tests/qck305-labels.test.mjs。兼容性：只补文案分支，g.msg 优先与续跑链不动；回滚＝git revert 本票 commit。

## 验证层次
node --check app.js；node --test tests/*.test.mjs（node v24 通配符）；cargo test --offline --workspace 全量回归（本单不动 core，应全绿）。V-001 静态证据。
