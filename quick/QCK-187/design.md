Change: QCK-187
Version: v0.1
Spec-Hash: 7244dcc50eb95ccb38f01646c20c8d04c9f8c0fe8d61085358a6930cd2878387

Change: QCK-187
Version: v0.1

# QCK-187 Design

## 实现与验证
- `cast/merge.rs`：`sanitize_relation_gender` 在兜底去重后按无序对检查夫妻/夫妇与父女/母女/父子/母子并存；按 `cues` 数、`n`、夫妻优先排序保留，摘掉冲突边；新增单测。
- 关系提示词（扫描/更新/状态卡对账/补关系/多轮完善/关系证据复核）补上互斥规则与“后来发现亲戚可改对关系”。
- `novel/n06/novel_cleanup_partial.rs`：取消/失败时带 `.导入中` 的目录直接 `remove_dir_all`；`novel_drop_empty_book.rs` 空壳直接删除；`with_cast_in_import.rs` 早期失败直接删除本次新建目录；不再写入 `回收站/未完成`。
- 清理现有 `回收站/未完成` 中的未完成导入残留。
- 验证：`cargo test --offline --workspace` 182 通过、clippy 无阻断错误；构建并重启服务与界面。
