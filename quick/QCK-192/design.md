Change: QCK-192
Version: v0.1
Spec-Hash: e2963bb732d5d2ed7e8455b250ed2be81eb54bb05889250ef8f29928218cad31

Change: QCK-192
Version: v0.1

# QCK-192 Design

## 实现与验证
- `crates/saobing-app/src/cast_ui.rs`：`cast_view` 读取后先 `sanitize_relation_gender` 再返回界面；实测返回只剩三条正确关系（父女、母女、夫妻），冲突父女已摘。
- `cast/scan_core.rs`、`cast/update.rs`、`cast/relation_audit.rs`：补充第三人称谓指代通用规则。
- 验证：`cargo test --offline --workspace` 182 通过、clippy 无阻断错误；构建并重启服务与界面。
