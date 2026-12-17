Change: QCK-005
Version: v0.2
Spec-Hash: 64190e85c0d756a80b9ddede535d219b6532640a0d95f53851e24e80486864d2

# QCK-005 Design

## REQ-001 实现与验证
- `crates/saobing-app/app/index.html`：调整 `data-subs="nv"` 内 6 个 `.subtab` 按钮顺序（data-sub 不变，只挪位置；`on` 仍在 write）。
- design 与 panel 的对应靠 `data-sub == data-val`，顺序无关；`showSub` 及事件绑定按 DOM 查找，无需改 JS。
- 验证：python 断言 `data-sub="write,outline,cards,cast,plan,chapters"` 在 DOM 中依次出现；`node --check`。
