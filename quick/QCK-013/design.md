Change: QCK-013
Version: v0.1
Spec-Hash: dc54b1c523cf12c73025d007de622a54c5caadac8e6a33f066ef4c8b3a69b3cb

# QCK-013 Design

## REQ-001 实现与验证
- `app/index.html`：人物表两个表容器加类 `cast-tbl`：`class="table-wrap tall cast-tbl"`。
- `app/style.css` 末尾（更靠后、更高优先级）：
  `#nv-detail .tabpane .col-stack { flex: 1 1 auto; min-height: 0; overflow-y: auto; }`
  `#nv-detail .table-wrap.tall.cast-tbl { flex: 0 0 auto; min-height: 0; max-height: 240px; overflow: auto; }`
- 验证：实机看关系表出现滚动条且可滚到底。
