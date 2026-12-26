Change: QCK-310
Version: v0.1
Spec-Hash: 6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

# QCK-310 · Design

## 实现方案
单仓 controller（本仓库），branch main。根因（主会话已核定，成稿口径）：crates/saobing-app/app/style.css:1369 `#pw-split .tl-table-pane { display: flex; flex-direction: column; gap: 4px; overflow: auto; }`——ID 选择器特异性 (1-1-0) 高于收起规则 style.css:1014 `.tl-split.table-collapsed .tl-table-pane { display: none; }` (0-3-0)，#pw-split 加 table-collapsed 类时表格区 display:none 被覆盖＝收起不完全。基规则 style.css:1013 `.tl-table-pane { flex: 1 1 0; min-width: 0; min-height: 0; display: flex; flex-direction: column; }` 已提供 display 与 flex-direction；tl-split(index.html:279)/em-split(:296) 无 ID 级 display 规则故正常＝佐证。修复＝删 :1369 规则内 display 与 flex-direction 两声明，保留 gap/overflow。改动业务文件仅 style.css 一行；守卫追加至既有 app/tests/chg024-power-system.test.mjs 一支。不碰 app.js/index.html/dialog.js/任何 crates/*.rs/CSP。

## REQ-001 实现与验证
style.css:1369 改为 `#pw-split .tl-table-pane { gap: 4px; overflow: auto; }`（re-grep 行号确认后精改，其余规则零改动）。验证：收起规则 0-3-0 不再被 (1-1-0) 压过；pw 表格区 collapse 时 display:none 生效；展开态 display:flex/column 由基规则 :1013 提供，视觉不回退。

## REQ-002 实现与验证
chg024-power-system.test.mjs 末尾追加一支 G-QCK310-收起特异性：正则 `#pw-split \.tl-table-pane \{([^}]*)\}` 取规则块，断言块内不含 `\bdisplay\s*:` 与 `flex-direction\s*:`；断言 `.tl-split\.table-collapsed \.tl-table-pane \{[^}]*display:\s*none` 存在；断言基规则 `.tl-table-pane \{[^}]*display:\s*flex[^}]*flex-direction:\s*column` 存在。跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs。

## REQ-003 实现与验证
git diff 仅 style.css 一行＋chg024 测试一支＋quick/QCK-310 账本。不跑 cargo（无 Rust 改动；纯 CSS＋node 测试）。

## 影响与回滚
仅影响实力子页签 #pw-split 表格区收起交互（缺陷修复方向）；展开态布局由基规则承接，零级联位置变化（:1369 仍在 CHG-024 块内原位）。回滚：git revert 本票 style.css 一行即可。

## 验证层次
本地 node --test 全量（基线 149＋本票 1＝150/150，落 /tmp/qck310-node.log）；整机装载＝cargo build --offline 重链（前端编译期嵌入）＋仅 GUI 重启（controller 与模型不动），验证 pong、模型 PID 不变＋双 health、主窗 IsViewable＋_NET_WM_PID、lstart＞mtime、journalctl panic=0。真机目视收起交互留用户。
