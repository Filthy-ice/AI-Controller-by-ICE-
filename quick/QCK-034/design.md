Change: QCK-034
Version: v0.1
Spec-Hash: 67991195935fafcf0fc2d4a42773c5c5b262418a8c4c5fd80818763d480523e6

# QCK-034 Design

## REQ 实现与验证
### 蓝图数据与提示词
- `n06.rs`：`novel_blueprint_path/read/save/block` 操作 `续写蓝图.md`；`NOVEL_BLUEPRINT_IMPORT_FMT`/`NOVEL_BLUEPRINT_NEW_FMT` 要求模型补全结局走向、重要人物成长（含婚姻/子女姓名/师承/遭遇/最终结果）、关键阶段；作者想法明确写到内容必须落实。
- `_novel_memory_prompt` 增加作者想法段；`_novel_import_memory` 先保存记忆卡与续写蓝图，通过 `BlueprintCb` 暂停等作者确认（重读任务无回调时保留已有蓝图），再调用 `generate_plan_from_blueprint`。
### 新书创建
- `novel_create` 提示词移除内联大纲，改为输出设定卡/人物状态/故事线/其他/续写蓝图；解析保存卡片后弹蓝图确认，确认后调用 `generate_plan_from_blueprint`（floor_no=0，从第 1 章排），失败写占位大纲并回报；取消清理半成品目录。
### 回调、存储与后续约束
- `n08.rs` `novel_import`/`novel_model_reread` 透传 `author_idea` 与 `BlueprintCb`；取消时返回失败交给任务清理半成品。
- `lib.rs` 新增 `ask_blueprint` 调用 `ask_ui("blueprint", {name,draft,idea})`；`novel_sync` 增加 `blueprint_save`；`novel_detail` 返回 `blueprint_txt`。
- `n06::novel_extend_outline`、`n05::novel_detail_volume`（含补问）、`n04::novel_calibrate_plan`、`n14::_novel_write_chapter` 注入 `novel_blueprint_block(name)`。
### 界面
- `app.js` 导入表单增加「续写想法」textarea；新书想法标签说明模型补全；`handleNovelAsk` 新增 `blueprint` 弹框（textarea 可编辑、取消、按蓝图生成计划），`dialog.js collect('blueprint')` 取文本；大纲页加「续写蓝图…」按钮和 `blueprint_save` 保存；`MODAL_ICONS` 增加按钮图标映射。
### 验证
- `cargo test --offline --workspace`（新增 `import_prompt_embeds_author_idea_and_blueprint`）；真实 socket 导入/新书流程回归验证蓝图标记保存和计划生成。
