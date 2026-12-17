Change: QCK-019
Version: v0.1
Spec-Hash: c2a449c1479121b68d3aba3c592720191547d9d6543e347e71ae3b0376299787

# QCK-019 Design

## REQ-001 实现与验证
- `app/index.html`：从 plan pane btn-row 删除 `<button ... data-nvplan="volume">细化本卷…</button>`；在 outline pane btn-row 的 `data-nvact="plan_calibrate"` 后加回。
- 验证：python 断言 volume 在 outline pane 段内、不在 plan pane 段内。
