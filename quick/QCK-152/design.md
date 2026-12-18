Change: QCK-152
Version: v0.1
Spec-Hash: ece591f1c1544b3226cd814375ac535dbf6c3f6a923b0b0aeb8d8fbe841d674c

# QCK-152 Design

## 实现与验证
- `n06.rs`：新增通用 `NOVEL_CONSTRAINT_RULE`，注入 `NOVEL_BLUEPRINT_IMPORT_FMT`/`NOVEL_BLUEPRINT_NEW_FMT`、`_novel_memory_prompt` 作者想法块、`plan_from_blueprint` 与 `plan_extend`；新增 `audit_plan_against_blueprint` 在计划生成后对照蓝图+设定卡+人物状态做一次模型审查，只输出并替换违规章节行，截断/不可解析重试一次，失败明确报错。
- `n04.rs`/`n05.rs`：校准大纲、细化本卷/按确认节拍提示词前置否定约束规则。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule 通过；未重启运行中的任务。
