Change: QCK-252
Version: v0.1
Spec-Hash: 59c0403332e32ee4de070761f317ee48996e8f3c8693446da534af45145bef84

# QCK-252 · Design

## 实现方案
- 仓库 controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 HEAD `22ba532`。
- 纯前端静态文件改动，共两处：`crates/saobing-app/app/index.html`（318-322 行区域）与 `crates/saobing-app/app/style.css`（614-615 行区域）。不改任何 `.js`/`.rs`。
- 结构：在 `#cast-state` 与 `#cast-table-tools` 外面套一层 `<div class="cast-state-row">`，两者之间插入 `<span class="tb-sep" aria-hidden="true">`；容器与按钮的 id/class/属性/顺序/文案全部原样保留。
- 验证：结构断言脚本（只读文件）＋ cargo fmt/test/build 回归；真机观感交用户复核。
- 不改变已批准业务行为；改变行为必须 revise 并重新批准。

## REQ-001 实现与验证
- 实现：`index.html` 用 `.cast-state-row` 包裹原有两块并加入既有 `.tb-sep` 竖线；`style.css` 定义 `.cast-state-row { display: flex; align-items: center; gap: 8px; margin: 2px 0 6px; min-width: 0; }`，`#cast-state` 由原来的独立行距规则改为行内 `margin: 0; flex: 1 1 auto; min-width: 0`（可自然换行），竖线 `height: 16px; flex: none`。
- 复用点：分隔线零新增样式，仅靠 `style.css:769` 的 `.tb-sep` 加本行的尺寸覆盖。
- 验证：V-001 断言 A1（存在 `class="cast-state-row"`）、A4（分隔线 span 用 `tb-sep`）；V-005 断言 A5（`margin-top: 0` 覆盖规则存在）。

## REQ-002 实现与验证
- 实现：按钮块 `#cast-table-tools` 保持与 `#cast-state` 同级、位于其外层 flex 容器内，绝不作为 `#cast-state` 子节点；`id="cast-table-tools"` 与 `btn-row` class 留在直接装按钮的 div 上，`app.js:838/861/886-889` 的 `id-<容器id>` 分组和「直接子元素」匹配不受影响。
- 异常传播：`textContent` 赋值只清 `#cast-state` 文本节点，按钮在兄弟容器内不受波及。
- 验证：V-001 断言 A2（`#cast-state` 开闭标签之间无 `<button`）、A3（tools 容器直接子 button 恰 2 颗）。

## REQ-003 实现与验证
- 实现：两颗按钮的 HTML 逐字保留（class `btn-ghost small`、`data-castrow="recheck"` 在前、`data-castrow="reextract"` 在后、文案不变）；`app.js:264-285` 全局图标化与 `app.js:5121` 全局 `[data-castrow]` 点击绑定无需改动，本单零 JS/Rust 变更。
- 幂等与并发：纯静态标记，无状态迁移。
- 验证：V-001 断言 A3（顺序与 class 原样）；V-002 `cargo test --workspace`（基线 304 passed 不变）；V-003 `cargo build -p saobing-app` Finished；V-004 `cargo fmt --all -- --check` 无 diff。

## REQ-004 实现与验证
- 实现：`style.css` 只把原 `#cast-state { margin: 2px 0 6px; }` 一条替换为 `.cast-state-row` 四条规则；`.cast-state-row > #cast-table-tools { margin-top: 0; flex: none; }` 依 id 特异性压过 `style.css:754/976` 的 `.btn-row { margin-top: … }` 泛规则，其它页面 `.btn-row`/`.tb-sep` 不受影响；不给状态文字加 nowrap/ellipsis。
- 验证：V-005 静态记录断言 A5（覆盖规则存在）与 A6（`git diff --name-only` 除 SDD 记录外仅命中 index.html/style.css）。
