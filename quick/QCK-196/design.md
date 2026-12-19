Change: QCK-196
Version: v0.1
Spec-Hash: abab8ab9bddc3e138ca46fe548ddc2d671e443715564032d220cad77a40d4eff

Change: QCK-196
Version: v0.1

# QCK-196 Design

## 实现与验证
- `plan_audit.rs`：新增 `audit_plan_chronology`（全计划章节逐条校对时间/年龄/重复里程碑）、`duplicate_title_groups`（机械标记完全同名章名）、`repair_plan_duplicate_lines`（独立修复重复章名，改写后续重复章节并使标题不重复）；新增脱敏单测。
- `novel_archive_path.rs`：`finalize_plan_chronology` 在自动分批续排完成后执行全计划时间线/年龄复核与重复章名修复；`novel_plan_align_blueprint` 在分卷范围审查后同样执行。
- 验证：`cargo test --offline --workspace` 184 通过、clippy 无阻断错误；构建并重启服务与界面。
