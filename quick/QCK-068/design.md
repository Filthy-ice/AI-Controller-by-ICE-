Change: QCK-068
Version: v0.1
Spec-Hash: db79c36fe6303c81efe3bdbd1afc258eaf2ef04a87628ee048f3ef01cffa2f5e

# QCK-068 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：API Key 单元格使用 `.key-cell` 包裹掩码与查看/修改两个小图标按钮；操作列保留测试连接、删除。
- `crates/saobing-app/app/index.html`：API Key 列宽 196，操作列宽 120。
- `style.css`：`.key-cell`/`.key-mask`/`.ibtn-xs` 样式。
- 验证：`node --check app.js`；重建重启界面；模型 PID 1036589 未重启。
