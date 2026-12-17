Change: QCK-008
Version: v0.1
Spec-Hash: 1c6dc2770804c6325cab7ee8054d5d1174c685b640902a0b9d2231427bb1a72e

# QCK-008 Design

## REQ-001 实现与验证
- `crates/saobing-app/app/index.html`：把 `<button ... data-nv="root">作品目录…</button>` 移到 `btn-row` 第一个。
- 验证：python 断言工具条内 root 出现在 new 之前 + 实机目检。
