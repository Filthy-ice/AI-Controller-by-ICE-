Change: QCK-145
Version: v0.1
Spec-Hash: 0da4caafcee0a0b3a2d7a255e5eaf50f465a4f0178b7a88e54ff859a92f3c63d

# QCK-145 Design

## 实现与验证
- `n10.rs`：新增 `StyleCb`、`novel_style_text`/`novel_style_prompt_block`、`novel_style_profile_apply_chosen`（按 original/optimized 写模式头，写前备份旧文笔）、`novel_style_profile_confirm`（propose 后经回调展示/选择，使用回调返回的编辑后文本；无回调兼容优化版）。
- `n08.rs`：`novel_import` 新增 `styleprofile` 与 `style_cb`，在切章后、记忆/蓝图/计划生成前执行文笔确认并写入；取消则中止并清理新建半成品；结果并入导入报告。
- `n06.rs`/`n04.rs`/`n05.rs`：所有章节/全书计划提示词前置 `novel_style_prompt_block`，确保选定文笔参与排大纲、续排、校准、细化卷。
- `lib.rs`：新增 `ask_style` 走 `ask_ui("style_profile")`；导入与手动 styleprofile 都传回调；移除导入后静默应用优化版。
- `app.js`/`dialog.js`/`style.css`：新增左右可编辑原文笔/优化版弹窗；点哪个按钮就用哪个编辑框当前内容返回 `{choice,text}`；隐藏 seed 防 WebKit innerHTML 丢值。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、node --check、构建通过；服务与界面重启，模型进程保持存活。
