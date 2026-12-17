Change: QCK-010
Version: v0.1
Spec-Hash: cf1f8e8f39785e0d74be864506ee687d58747b8a803dad8ec84b9830e05d50d2

# QCK-010 Design

## REQ-001 实现与验证
- `app/app.js` `ICONS.export` 路径改为向下箭头+托盘：`<svg viewBox="0 0 24 24"><path d="M12 4v11M7.5 10.5L12 15l4.5-4.5"/><path d="M4 15v5h16v-5"/></svg>`。
- 验证：`node --check` + 实机目检。
