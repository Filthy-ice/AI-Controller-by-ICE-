Change: QCK-164
Version: v0.1
Spec-Hash: 71d413467a5cb58c28afac453594c6b25e169790324f1949b4cbe60f2d65d6d2

# QCK-164 Design

## 实现与验证
- 新增 `novel/n06/plan_chunk.rs`：`append_plan_chunk` 托管工具、固定路径校验、章号连续/重复/越界/已写校验、纯文本合并、备份/原子写、幂等与 `_章节计划续排.json` 断点。
- `novel/n06/novel_extend_outline.rs`：拆出单批生成 `extend_plan_one_batch`，`novel_extend_outline_stop` 循环续排直至总章数，按批传滚动上下文、补问缺失章、失败重试当前批、支持取消，取消/失败保留断点，完成清理断点；`novel_extend_outline` 保持旧签名兼容。
- `novel/n06/novel_archive_path.rs`：`generate_plan_from_blueprint` 首批过滤到 10 章并校验从起始章连续覆盖，随后自动续排到总章数；未完成时返回已排进度与原因。
- `saobing-app/src/novel_ui.rs` / `app/app.js`：`plan_extend` 接入可取消自动续排并同步计划时间线；更新按钮说明。
- 验证：`cargo test --offline --workspace` 166 通过；`cargo clippy --offline --workspace --all-targets` 无阻断 error；测试专用书真实回归从第 15 章自动续排第 16-25、26-30 两批到第 30 章，时间线新增 91 条计划节点，断点文件完成后清理。
