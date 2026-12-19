Change: QCK-174
Version: v0.1
Spec-Hash: 16dd4ac3d9a7f016889901337a50d5377168bfb604326f31de08649aeb18f1db

# QCK-174 Design

## 实现与验证
- `n01.rs`：NOVEL_PLAN_FMT 改为按全书计划分卷范围排本卷章节计划，去掉“只排10章”说明，补“没分卷先按剧情阶段拆卷，不固定每卷10章”。
- `novel_extend_outline.rs`：无总数回退替换同步新模板文案；清理按卷提示中的固定 10 章示例；注释更新。
- `novel_archive_path.rs`：首批计划 plan_fmt 与大书/小书规划提示改为先分卷、按当前卷排，不再要求先排10章。
- `n14.rs`、`app.js`：写章提醒与细化章节计划按钮/无分卷确认框文案改为按卷续排。
- 验证：全仓检索固定 10 章仅剩负面规则/格式示例/无关提示；`cargo test --offline --workspace` 175 通过；`node --check` 通过；服务/界面重启，8083/8089 保持运行。
