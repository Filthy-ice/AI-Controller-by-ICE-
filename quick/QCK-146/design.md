Change: QCK-146
Version: v0.1
Spec-Hash: 5bc16ee2898447868c602f2f6f628b8e24f7f5c5d7671fdbe1c8644532a0b91b

# QCK-146 Design

## 实现与验证
- `n10.rs`：文笔总结提示改为同时提取文笔+原作者文风，读取本书 genre 仅作参考；解析兼容旧标题；优化版强制包含「## 作者文风（写章用）」；文件新名为 `文笔和文风.md`，兼容读取旧 `文笔格式.md`，保存前备份并统一走 `novel_style_save_text`；注入块与技能块提示按文笔和文风。
- `lib.rs`/`n08.rs`/`n19.rs`/`app.js`：同步读写入口、导入报告、提示词和界面弹窗/菜单/表单/按钮命名改为文笔和文风。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、node --check、构建通过；服务与界面重启，模型 PID 保持存活；测试书验证提取结果含文风且可选用落盘。
