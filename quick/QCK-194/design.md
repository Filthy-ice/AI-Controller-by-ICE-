Change: QCK-194
Version: v0.1
Spec-Hash: c385d3d30ad421d693c2f832e464c39b683521da1c335bc9b84c0f0af2100fe6

Change: QCK-194
Version: v0.1

# QCK-194 Design

## 实现与验证
- `plan_volume.rs`：新增 `parse_author_volumes` 解析“续写第X卷（第A-B章）：内容”；`ensure_volumes_in_block` 优先采用覆盖续写范围（floor_no+1..total）的作者分卷，不再自动补原书前缀卷；新增单测（内容已脱敏）。
- `plan_audit.rs`：新增 `audit_plan_volume_scope`，按作者全卷划分+本卷内容+蓝图阶段逐章复核，明确其他卷事件不得提前/错放、非末卷不得写结局。
- `novel_archive_path.rs`：蓝图校准在全局审查后按卷执行范围审查，并传入作者全卷划分。
- `novel_extend_outline.rs`：每批生成后按当前卷执行范围审查，同样带作者全卷划分；蓝图审查提示补“阶段/结局必须落在蓝图规定章序范围，后续事件不得提前”。
- 验证：`cargo test --offline --workspace` 183 通过、clippy 无阻断错误；服务重启；对当前书校准后卷划分已变为作者 4 卷、错位事件已修正。
