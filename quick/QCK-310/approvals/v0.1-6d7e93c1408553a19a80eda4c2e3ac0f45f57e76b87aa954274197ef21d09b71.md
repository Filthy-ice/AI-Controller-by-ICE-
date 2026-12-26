# QCK-310 实力子页签表格区收起不完全修复

## 背景
用户 2026-12-27 报缺陷（附截图）：「实力表表格版虽然收起了，但没有完全收起。」＝实力子页签点收起后图区展开、右侧表格区仍可见。根因（主会话核定，成稿口径）：crates/saobing-app/app/style.css `#pw-split .tl-table-pane { display: flex; flex-direction: column; gap: 4px; overflow: auto; }`，ID 选择器特异性 (1-1-0) 高于收起规则 `.tl-split.table-collapsed .tl-table-pane { display: none; }` (0-3-0)，导致 #pw-split 加 table-collapsed 类时表格区 display:none 被覆盖＝收起不完全。基规则 `.tl-table-pane { flex: 1 1 0; min-width: 0; min-height: 0; display: flex; flex-direction: column; }` 已提供 display 与 flex-direction；tl-split/em-split 无 ID 级 display 规则故正常＝佐证。

## 需求
### REQ-001: 删 pw 覆盖规则中的 display 声明
style.css 中 `#pw-split .tl-table-pane` 规则改为 `#pw-split .tl-table-pane { gap: 4px; overflow: auto; }`——只删 display 与 flex-direction 两声明，其余规则零改动。收起规则 `.tl-split.table-collapsed .tl-table-pane{display:none}` 恢复生效（0-3-0 不再被 (1-1-0) 压过）。
### REQ-002: node 源码守卫
app/tests/chg024-power-system.test.mjs 追加一支守卫：正则取 style.css 中 `#pw-split .tl-table-pane` 规则块，断言块内不含 display 声明与 flex-direction 声明；断言收起规则 `.tl-split.table-collapsed .tl-table-pane { display: none; }` 仍存在；断言基规则 `.tl-table-pane` 仍提供 display:flex 与 flex-direction:column。防后续编辑 reintroduce 特异性覆盖。
### REQ-003: 改动范围
仅 style.css 一行＋守卫测试一支；不改 app.js/index.html/dialog.js/Rust/CSP；不跑 cargo（纯 CSS＋node 测试改动）。

## 验收
V-001 git diff 仅 style.css 该一行＋chg024 测试追加一支＋账本文件。
V-002 守卫新支断言存在且通过。
V-003 node --test tests/*.test.mjs 全绿（基线 149＋本票 1＝150/150），全量落 /tmp/qck310-node.log。
V-004（整机，装载单执行）cargo build --offline 重链→仅 GUI 重启（controller 与模型不动）→验证 pong、模型 PID 不变＋双 health、主窗 IsViewable＋_NET_WM_PID 核对、lstart＞二进制 mtime、journalctl panic/fatal=0。真机目视收起交互留用户。

## 风险
risk_assessment: 全部 false（单仓、前端静态样式一行、可逆、无业务语义变化）。
