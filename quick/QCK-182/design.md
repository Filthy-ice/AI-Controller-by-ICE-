Change: QCK-182
Version: v0.1
Spec-Hash: 38b0da499b5b7f164b7fd0a2016e08b603b9e336d7f4eaddaa60aca71226118f

Change: QCK-182
Version: v0.1

# QCK-182 Design

## 实现与验证
- `plan_audit.rs`：新增共享 `PLAN_PLAUSIBILITY_RULE`；现实常识审查改用独立校对系统提示，逐章核对人名/年龄/身份/阶段，事实文本超长时保留头尾。
- `novel_extend_outline.rs`：计划生成提示注入人物现实常识硬规则；现实常识审查按当前批次章节行选人物事实，并加入蓝图人物成长与时间线；`novel_archive_path.rs` 首批生成/按蓝图校准同样注入规则与蓝图事实。
- `n01.rs`：修正 `NOVEL_PLAN_FMT` 分卷文案——作者明确分卷/卷数优先，关键阶段仅作内容参考，不得强制一阶段一卷；补充年龄/阶段不得跨人物串写规则。
- `plan_volume.rs`：卷数解析支持“按三卷/三卷写”等非行首、非“共/分成”前缀的明确卷数，继续排除“第一卷/上一卷”等序数/指代；新增 `blueprint_branch_text` 按当前卷起止章号选出全局约束+重叠关键阶段分支，无匹配时回退整份蓝图。
- `novel_extend_outline.rs`：每批提示词只注入当前卷蓝图分支；`plan_audit.rs`/`novel_archive_path.rs` 共用 `normalize_plan_line`/`extract_fix_lines`，剥离 markdown 与字面「章名」占位、拒绝分析行、按逐章结论解析修正行。
- 验证：`cargo test --offline --workspace`、`cargo clippy --offline --workspace --all-targets`，构建并重启控制器与界面。
