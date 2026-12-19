Change: QCK-176
Version: v0.1
Spec-Hash: f7fa52458bb0723504af5639902d5bceb6b55ab728c2735a7f9a7792e6214293

# QCK-176 Design

## 实现与验证
- `n01.rs`：NOVEL_PLAN_FMT 去掉“3～5 卷”固定卷数，改为按剧情阶段/蓝图关键阶段拆分、卷数不限、已写阶段章号范围原样沿用不得合并/拆分/改号。
- `plan_volume.rs`：新增 `parse_stage_ranges` 解析蓝图阶段章号，新增 `volume_breaks_stage` 检查卷是否跨越/合并阶段边界；分卷询问提示要求逐阶段沿用章号；生成结果不满足边界时带原因重试；已有分卷违反阶段边界时重建并用模型补齐；单测覆盖合并坏例与对齐好例。
- `novel_archive_path.rs`：`novel_plan_align_blueprint` 校准前调用 `ensure_plan_volumes_for_book`，由模型修复旧分卷。
- 验证：`cargo test --offline --workspace` 176 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
