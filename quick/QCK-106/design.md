Change: QCK-106
Version: v0.1
Spec-Hash: 28443fb0c4cb3db0698416133862985e2115aedbab0bb9490ebfe50288adee39

# QCK-106 Design

## 实现与验证
- 新增 `crates/saobing-app/src/progress.rs`：StageMeter 按阶段表归一化进度，读取/保存 `data_dir/progress_weights.json`（键 `write|local`/`write|remote`），首次权重均分、结束后按阶段实测耗时更新；提供阶段标记拆分与无标记回退。
- `crates/saobing-app/src/lib.rs` 写章任务改用 StageMeter，移除 map_remote 和 cast 固定区间，多章按章窗口分摊；n14 写章进度改为阶段标记 + 局部进度（准备/草稿/正文/复核/记忆），子流程转发也带阶段；write_two 剥离标记。
- 验证：`cargo test --offline --workspace` 143 passed；OCR 已审；重新构建并重启服务/界面（service 3880091、UI 3880175），模型 PID 1036589 保留。
