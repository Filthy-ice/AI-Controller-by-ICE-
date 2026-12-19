Change: QCK-180
Version: v0.1
Spec-Hash: 438ff6b1e4016d35edae0754fbc1e43e66ef1854ded2888b3347ea6cab632be0

# QCK-180 Design

## 实现与验证
- `with_cast_in_import.rs`：新增 `ensure_import_cast_for_blueprint`，在有文本模型且尚未建表时于记忆/蓝图生成前先 `style_cast_scan` 预提取人物表与关系表（panic 容错、不阻断导入）。
- `novel_memory_prompt.rs`：注入 `novel_cast_block` 人物表/关系表和通用人物事实规则（标准姓名、不得合并/串人、性别/年龄/身份/关系与事件主体相容、不新增主要角色）。
- `novel_archive_path.rs`：新增 `audit_blueprint_characters` 用模型按人物/关系事实校对蓝图；`generate_plan_from_blueprint` 与 `audit_plan_against_blueprint` 的上下文注入人物表/关系表。
- `import_plan_judged_finished.rs` / `novel_create.rs`：导入蓝图草稿在确认前走人物事实校对（人物表+人物状态）；新书开书蓝图用设定卡/人物状态/故事线校对。
- 验证：`cargo test --offline --workspace` 176 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
