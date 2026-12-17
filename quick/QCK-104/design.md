Change: QCK-104
Version: v0.1
Spec-Hash: 8f80170ad024f8b860216b96ea56d8eec3107d3a6e0c07f1506e4d4475f8285a

# QCK-104 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：移除详情栏的「归档列表…」按钮，作品列表工具栏入口保持不变。
- 验证：OCR 已审；`cargo build --offline --workspace`、`cargo test --offline --workspace` 142 passed；重启界面加载新资源（新 PID 3770520），服务 active，模型 PID 1036589 保留。
