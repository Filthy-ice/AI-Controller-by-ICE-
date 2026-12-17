Change: QCK-016
Version: v0.1
Spec-Hash: 7bc0ccbb67e70294c11cb41e08492715f4b72f5da69cf9d813da4d77de05301d

# QCK-016 Design

## REQ-001 实现与验证
- `app/style.css` 末尾追加：
  `#nv-detail .tabpane .col-stack { flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; gap: 8px; overflow-y: auto; }`
  `#nv-detail .tabpane .col-stack > .panel.inner { flex: 1 1 0; min-height: 120px; display: flex; flex-direction: column; }`
  `#nv-detail .table-wrap.tall.cast-tbl { flex: 1 1 auto; min-height: 0; max-height: none; overflow: auto; }`
- 验证：CSS 断言规则存在 + 实机目检两面板等高。
