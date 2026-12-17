Change: QCK-020
Version: v0.1
Spec-Hash: eef646a3af64b32931601bb90bdef28ad1b39ddc6ed744561af3d62f973c5d4d

# QCK-020 Design

## REQ-001 实现与验证
- `app/index.html`：删除记忆卡工具栏里的 `data-nvcard="statefmt"` 按钮行；其余 handler/BTN_META/后端不动。
- 验证：python 断言 `data-nvcard="statefmt"` 不在 index.html；实机目检。
