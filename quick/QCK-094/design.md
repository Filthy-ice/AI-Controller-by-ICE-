Change: QCK-094
Version: v0.1
Spec-Hash: 8c570c00a11cefa4108b19b9eba76829b8016d126a66877145c0c263c0ea48ea

# QCK-094 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：新增 `confirmDeleteBox(title,msg)`，确认框包含 `#dlg_hard`「彻底删除（不进回收站，删除后无法还原）」勾选；删书/删章/小说保存点/人物表/人物表保存点/文笔库删除选中均改用该框并将 `hard` 传入对应接口。
- `crates/saobing-app/app/dialog.js`：`collect('delete_confirm')` 返回 `{hard: checkbox.checked}`；`style.css` 增加深色/浅色勾选样式。
- `crates/saobing-core/src/style.rs`：新增 `delete_hard` 与共用 `delete_mode`，勾选彻底删除时删除条目/向量文件并保存索引、不写回收站；`crates/saobing-app/src/lib.rs` `style_delete` 读取 `hard` 分流。
- 验证：`cargo test --offline --workspace` 137 passed（新增彻底删除文笔库单测）；无头校验取消/勾选返回；OCR 5 个改动文件已审；重新构建并重启服务与界面，模型 PID 1036589 保持存活。
