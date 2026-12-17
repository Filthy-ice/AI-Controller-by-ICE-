Change: QCK-103
Version: v0.1
Spec-Hash: 53bd2e26b0d62bd8e03859a92e2904404a65c62092c46f8c99814f4ee23a5927

# QCK-103 Design

## 实现与验证
- `crates/saobing-core/src/cast.rs`：`delete_file` hard 分支删除人物表文件后继续删除 `snap_root(fn_path)` 和 `hist_root(style_root, cast.book)`，并新增清理回归测试。
- `crates/saobing-core/src/novel/n01.rs`：新增 `cleanup_book_trash`，hard 删书后清理根回收站及未完成目录下带时间戳的同名书旧备份，仅匹配 `<name>.<timestamp>` 形态。
- 验证：`cargo test --offline --workspace` 142 passed；OCR 2 个改动文件已审；重新构建并重启服务，模型 PID 1036589 保留。
