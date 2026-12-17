Change: QCK-021
Version: v0.1
Spec-Hash: 255fedac6e01e9bf9ce09f1af18d8c37f40516faf1c5e210776d851d17c656c0

# QCK-021 Design

## REQ-001 实现与验证
- `app/app.js` 导入表单 `cont` 复选 label 改为「导入后 AI 规划后续（由模型判断是否已完结；已完结就不排后续；不勾＝只反推已有记忆，大纲以后手动补）」。

## REQ-002 实现与验证
- `n06.rs _novel_memory_prompt` 在【续写计划】指令前加判断规则：“先判断原书到结尾是否已经完结：已完结→第一行只写「已完结：是」然后停止，不要编后续；未完结/写断/烂尾→第一行写「已完结：否」，再按下面格式排续写计划”。
- 新增 `pub fn _import_plan_judged_finished(plan_txt: &str) -> bool`（正则 `(?m)^\s*(?:已)?完结[:：]\s*是`）；`_novel_import_memory` 在 cont && 判已完结时不调续写计划逻辑，改 `novel_outline_set(name, Some("总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，未规划后续；若要续写请手动补全书计划与章节计划。）"), None)` 并 got 提示。
- 单测：判完结函数 + prompt 含已完结规则。
