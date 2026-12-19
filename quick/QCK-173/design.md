Change: QCK-173
Version: v0.1
Spec-Hash: cafa138b7ec0c2622569b9e1ed0344228ff49fcafc8bd1730f056648e7c3ed79

# QCK-173 Design

## 实现与验证
- 新增 `novel/n06/plan_volume.rs`：解析分卷行、计算连续覆盖范围、模型补卷（保留用户已有卷范围，只补缺口，禁止机械每卷 10 章）、回写全书计划分卷段；`ensure_plan_volumes_for_book` 在续排前/循环中固化分卷。
- `novel_extend_outline.rs`：按当前卷范围确定批次起止（不再固定 10 章），所有前文计划/锚点限定在当前卷内（新卷不带上一卷详细计划）；每批连续性审查后追加 `audit_plan_against_blueprint` 对照续写蓝图/必须遵守要求校验；提示词按实际批次章数和本卷说明动态生成。
- `novel_archive_path.rs`：首批续写计划生成时先固化分卷，并把首批章节裁剪到当前卷范围。
- 验证：`cargo test --offline --workspace` 175 通过（含分卷解析/回写单测）；`cargo clippy` 无阻断错误；服务和界面已重启，8083/8089 保持运行。
