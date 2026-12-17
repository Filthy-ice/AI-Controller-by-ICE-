Change: QCK-043
Version: v0.1
Spec-Hash: d57fbc511310a9cd86b18b664766d9c0e97549748098e2eaf1104e99d6f335d1

# QCK-043 Design

## REQ-001 实现与验证
- `lib.rs`：create/import 分支移除 `ask_blueprint` 回调和 helper，向 `novel_create`/`novel_import` 传 `None`。
- `n06.rs`：现有 `blueprint_after_confirm` 对 None 直接采用模型草稿并保存；导入重读保留已有蓝图逻辑不变。
- `app.js`：更新新书/导入想法说明与 `nvact:blueprint` 描述。

## REQ-002 实现与验证
- `node --check`；`cargo test --offline --workspace`。
