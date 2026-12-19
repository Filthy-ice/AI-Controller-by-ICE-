Change: QCK-200
Version: v0.1
Spec-Hash: f2c05e54c99ca590d35747b178ff46e4ab63a777a4086d7e54ee2f0b4c3821f5

Change: QCK-200
Version: v0.1

# QCK-200 Design

## 实现与验证
- `plan_volume.rs`：移除 `parse_author_volumes`、`parse_blueprint_stage_volumes`、`parse_stage_ranges`、`blueprint_branch_text` 等固定格式解析/切片辅助及对应测试；`ensure_volumes_in_block` 统一改为模型读蓝图输出结构化分卷 JSON，代码校验覆盖后采用；模型提示明确蓝图可能是任意自由文本，每卷内容需提取对应要点；移除 normalize 对文本必须含“卷”的限制。
- `novel_extend_outline.rs`：分段批次不再从蓝图正则截取阶段分支，只注入模型拆分出的当前卷内容；没有卷时才注入完整蓝图。
- `novel_archive_path.rs`：按卷校准使用当前卷模型分段内容。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建并重启服务与界面。
