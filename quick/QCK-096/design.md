Change: QCK-096
Version: v0.1
Spec-Hash: ff73abbf27fc1dc77e78f98b653b6cf89f52da34e93c4b2fdf203eb0d09dfbf4

# QCK-096 Design

## 实现与验证
- `crates/saobing-app/app/style.css`：浅色主题变量加深（--txt/--dim/--faint/--line）；补齐标题、提示、记忆卡、监控芯片、关系按钮、占位/状态文字等低对比颜色；浅色 ghost/primary/danger/disabled/on 按钮与激活态、禁用态清晰分级；加强运行行绿色强调，新增自启徽标与浅色覆盖。
- `crates/saobing-app/app/app.js`：模型行操作顺序改为启动、停止、日志、实测、随软件启动；随软件启动的行显示「自启」徽标；主题继续由 `applyTheme` -> `data-theme` 驱动全部样式自动切换。
- 验证：`node --check`、`cargo test --offline --workspace` 139 passed；OCR 2 个改动文件已审；重启界面生效，服务保持 active，模型 PID 1036589 未重启。
