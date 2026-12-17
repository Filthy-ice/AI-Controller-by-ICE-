Change: QCK-040
Version: v0.1
Spec-Hash: 4369f89b3f41cbdf83239c40805b8b9056f38de1bcfe591ce7b7b9c118089fbd

# QCK-040 Design

## REQ-001 实现与验证
- `app.js::initTooltip` 在显示提示前将首行 `…+` 去除，避免把动作名的省略号误看成内容截断；正文行不变。
- 验证：`node --check crates/saobing-app/app/app.js`、`cargo test --offline --workspace`。
