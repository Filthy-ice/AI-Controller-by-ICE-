Change: QCK-076
Version: v0.1
Spec-Hash: 49da6ebd4c9bd3a5f5acb7564d6e9faef662cf75da14e662078b0effd1f47406

# QCK-076 Design

## 实现与验证
- `crates/saobing-core/src/prompts.rs` + `prompt_defaults/*.md`：Prompt Registry（6 模板）、本地/远程文件 `~/小说/提示词/<id>.md` / `<id>-远程.md`、默认模板生成、占位符扫描与校验（必需/未知）、渲染注入。
- `n06.rs`：`generate_plan_from_blueprint` → plan_from_blueprint、`novel_extend_outline` → plan_extend；`n04.rs` → plan_calibrate；`n05.rs` → detail_volume/detail_volume_confirmed；`n14.rs` → write_chapter，代码只组装固定数据块。
- `lib.rs`：新增 `novel_prompt_list/read/write`。
- `app.js/dialog.js/style.css`：Skill/提示词弹窗合并列出技能与功能模板；功能模板编辑器带占位符芯片插入、错误提示、保存前必需/未知占位符校验。
- 验证：`cargo test --offline --workspace` 134 项；prompt list 12 项/read 成功/缺占位符拒绝/原样保存成功；模型 PID 1036589 未重启。
