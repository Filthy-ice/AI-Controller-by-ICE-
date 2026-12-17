# QCK-028 · 导入人物表：引号归一比对 + 导入后用人物状态卡对账补关系

## 原始意图与来源
- 2026-12-17 复杂关系导入测试（《测试专用书》/`/tmp/测试导入_复杂关系.txt`）实测发现：①模型引句把原文弯引号 “” 写成直引号 ""，verbatim_find 判“不是原话”，把 2 条正确关系（父子 周伯-阿明、夫妻 赵姨-陈伯）扔进「未核」；②导入建表只跑 `cast_scan`+`cast_merge`，不跑 `card_sync`/`card_reconcile`，人物状态卡里写明的关系（陈伯-小陈父女、阿明-小晴父女、小满父母等）没补进表，11 人只有 7 条关系。

## 目标与非目标
- 目标：①cast 引句校验把中文弯引号与直引号视为同一字符（`“”「」『』` ↔ `"`、`‘’` ↔ `'`）后再比对（仅用于 cast 引句校验，不改 `style::verbatim_find` 其它用途）；②导入建表成功后，用人物状态卡跑一遍与写章后相同的对账（`card_sync` + `card_reconcile` + `fix_aa_dir` + `fill_sex_from_card` + 保存），把卡上写明的关系补进表并摆正称呼。
- 非目标：不改人物状态卡生成；不改模型提取上限/提示词；不改其它 verbatim 检查。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `flat_chars` 只去空白，弯/直引号不同字符导致 `verbatim_find` 失败；`cast_scan` 用 `verbatim_find(&piece,&cue0)` 判依据；`_with_cast_in_import` 只见 `style_cast_scan`，不调用 `card_sync/card_reconcile` | `style.rs:1486-1503`、`cast.rs:2948, 2956`、`n08.rs:1052-1056`，2026-12-17 |
| VERIFIED_RUNTIME | 本次真实导入 1512 字复杂关系书：2 条正确关系进「未核」（弯/直引号差），11 人仅 7 边，缺父子/父女/祖孙/岳婿等卡上明写关系 | 本机服务 socket 导入 + 查 `文笔库/.人物/ba32b03c94a8.json`，2026-12-17 |

## 行为与验收
### REQ-001: 引号归一的引句校验
WHEN cast 比对依据句/原文引句时 THEN 中文弯引号/直角引号与直引号 SHALL 视为等价后再做逐字匹配（其它字符仍须逐字一致）。
### REQ-002: 导入后用状态卡对账
WHEN 导入建表成功 THEN 系统 SHALL 跑 `novel_cast_reconcile_card`（card_sync → card_reconcile → fix_aa_dir → fill_sex_from_card → 保存），把人物状态卡里写明的关系/别名补进人物表并摆正称呼方向；报告合并进导入消息。
### REQ-003: 回归
WHEN 回归 THEN `cargo test --offline --workspace` 通过；原有严格逐字（非引号差异）仍判不通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（单测 + 重跑真实导入测试）。
## 时间估算
- 约 0.6 小时。
