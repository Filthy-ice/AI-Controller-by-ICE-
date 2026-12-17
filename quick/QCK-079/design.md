Change: QCK-079
Version: v0.1
Spec-Hash: efc8da71eecdf4934aaeacf4a9b4bae2d6dad4a8bcffae134002e8d28c58614f

# QCK-079 Design

## 实现与验证
- `crates/saobing-app/app/editor.js`：新增共享编辑层，维护输入框/文本域撤销重做历史，拦截 Ctrl+Z/Y/C/X/V/A，提供带快捷键提示的右键菜单；文本插入统一走历史栈并派发 input 事件；剪贴板优先调用原生 Tauri 命令并保留浏览器回退。
- `crates/saobing-app/app/index.html`、`dialog.html`：加载 `editor.js`。
- `crates/saobing-app/app/dialog.js`：主按钮选择器改为 `.btn-primary, .ibtn-primary`，修复带图标确定按钮无法置灰；占位符插入改用共享编辑器插入以支持撤销。
- `crates/saobing-app/src/main.rs`：新增 GTK 剪贴板 `clipboard_read`/`clipboard_write` 命令。
- `crates/saobing-app/app/style.css`：编辑器右键菜单快捷键样式。
- 验证：`cargo test --offline --workspace` 135 项；`node --check`；无头 Chrome 验证添加远程模型/修改 API Key 初始置灰→测试通过解禁→修改后重新置灰，提示词占位符动态与撤销联动，以及撤销/重做/复制/粘贴/剪切；服务与界面重启，模型 PID 1036589 未重启。
