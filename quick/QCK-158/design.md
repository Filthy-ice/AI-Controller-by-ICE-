Change: QCK-158
Version: v0.1
Spec-Hash: 3d387b2c15b73225d1cd520dddda141bc3f8b96b6f3a8ddd77f416ba2e6717de

# QCK-158 Design

## 实现与验证
- `novel/common.rs` 补充收敛 copy_tree/fs_move/move_path/split_after_chars/tail_n/ws_re/vi/vstrs 等重复工具；删除各 nXX 重复定义。
- `saobing-app/src/lib.rs` 抽出 `remote_ui.rs`、`style_ui.rs`、`cast_ui.rs`、`logs_ui.rs`，dispatch 通过子模块调用，行为不变。
- 验证：`cargo test --offline --workspace` 158 通过；构建重启后测试专用书真实回归（snapshot/novel_detail/style_view/cast_view/logs_sources/timeline_get/requirements 读写/styleprofile 模型任务取消）通过。
