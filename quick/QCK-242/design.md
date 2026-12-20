Change: QCK-242
Version: v0.1
Spec-Hash: 8a74548ebc3d03da2c04d51b7fb34d7db38c4a09e99ba46be12e773c52911482

# QCK-242 · Design

- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit 767993c（QCK-241）。
- 范围：纯前端表现层，只动 `crates/saobing-app/app/index.html` 与 `crates/saobing-app/app/app.js`；不改 Rust、不改 CSS、不改任何点击处理函数与后端 RPC 口径。
- 图标风格：沿用 `ICONS` 既有约定 —— `<svg viewBox="0 0 24 24">` 描边路径，不写 fill/stroke 颜色，描边由 `.ibtn` CSS 统一控制，故与同排已有按钮自动一致。

## REQ-001 实现与验证
- `app.js` 的 `ICONS` 在 `del` 之后新增三键：`skills`（文件轮廓＋内部尖括号，代码文件语义）、`archive`（箱盖＋箱体＋向下箭头，归档入库）、`archives`（箱盖＋箱体＋两条列表线，归档清单）。三枚形状互不相同，且与相邻已占用图标（`new` 文件加号、`import` 文件夹下箭头、`root` 文件夹上箭头、`dir` 文件夹、`export` 托盘下箭头、`del` 垃圾桶）不撞形：`skills` 用文件非文件夹，`archive`/`archives` 用开口箱形非文件夹形。
- `app.js` 的 `BTN_META` 在 `nv:root` 之后新增 `'nv:skills'`／`'nv:archive'`／`'nv:archives'` 三条，均为 `[iconKey, 中文名, 完整说明]` 三元组，文案照既有按钮口径（开弹框的动作名保留尾部省略号）。`applyIconButtons()` 无需修改即命中这三颗：它们带 `data-nv` 属性、类是 `btn-ghost`，会被换成 `ibtn`、写入 `ICONS[key]`、`data-tip = 名 + '\n\n' + 说明`、`aria-label`。HTML 里的按钮标签、顺序、`tb-sep` 分隔符全部不动。
- `updateArchiveBtn()` 改为分支维护提示：已归档 → `disabled = true`，`title` 与 `dataset.tip` 同设为「归档收官…\n\n这本书已经归档了；先到「归档列表」回档后再操作」；未归档 → `disabled = false`，`title = ''`，`dataset.tip` 由 `BTN_META['nv:archive']` 现拼（`m[1] + '\n\n' + m[2]`），不在函数里重复硬编码文案。函数名与两个调用点（列表刷新、行选中）保持不变。
- 时序：`applyIconButtons()` 在 `app.js:5103` 同步初始化时执行，书籍列表是异步拉取后调 `updateArchiveBtn()`，因此覆盖顺序为「先基础提示 → 后按归档态改写」，不会出现置灰原因被初始值盖掉。
- 验证：源码断言 `ICONS` 含三新键、`BTN_META` 含三条、`updateArchiveBtn` 同时写 `title` 与 `data-tip` 且未归档分支从 `BTN_META` 取文案；`index.html` 里三颗按钮的 `data-nv` 值与顺序未变。

## REQ-002 实现与验证
- `index.html` 详情顶栏 `nv-detail-bar` 删除整行 `<button class="btn-danger small" data-nv="delete">删除这本书</button>`；同排 cast／blueprint／snaps／dir／export 五颗及其顺序不动。
- `app.js` 的 `applyNvArchiveLock(locked)` 删除开头专门遍历 `detail.querySelectorAll('[data-nv="delete"]')` 上归档锁的那一段；其后的 `readOnly` 表与通用锁定循环原样保留。
- 删书入口保留两条，均在作品页：表格行内 `data-book-del`（继续用 `ICONS.del` 与内联 `data-tip`）和右键菜单 `{ act: 'delete', icon: 'del' }`；两者都仍走 `onNvButton('delete')` → `confirmDeleteBox` → `novel_sync op:'delete_book'` → 回列表，确认弹窗与回收站还原行为不改。
- 全仓 grep `data-nv="delete"` 在 `crates/saobing-app/` 下已无命中（含 `dialog.html`/`dialog.js` 与动态拼接的 HTML 字符串），故连带删除只服务于那颗按钮的 `BTN_META['nv:delete']` 条目；行内按钮与右键菜单不查 `BTN_META`，删条目无副作用。若后续再有动态拼出 `data-nv="delete"` 的地方，恢复该条目即可（回滚成本一行）。
- 验证：`grep -rn 'data-nv="delete"' crates/saobing-app/` 为空；`grep -rn 'nv:delete' crates/saobing-app/` 为空；`onNvButton` 的 `delete` 分支、`data-book-del` 绑定、右键菜单 `delete` 项三处源码仍在。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js` 校验 JS 语法（该文件无构建步骤，由 Tauri 直接加载）。
- `cargo fmt --all` 后 `cargo fmt --all -- --check` 无改动（本变更不含 Rust，格式化应无 diff）。
- `cargo test --workspace --offline` 应保持 QCK-241 后的 250 条全绿；`cargo build --offline` 出 `target/debug/saobing-app`。两份全量日志落 `/tmp/qck242-test.log`、`/tmp/qck242-build.log`。
- 测试与构建均不读取任何真实书内容；本变更亦不改测试代码。

## 影响与回滚
- 影响面：仅作品页头部按钮排的呈现方式、详情顶栏按钮集合、`updateArchiveBtn` 的提示维护、`applyNvArchiveLock` 去掉一段死代码。无跨页影响：`data-nv` 图标化只在带该属性的按钮上生效，其它页面按钮不查这三条新 META。
- 兼容性：无数据、无配置、无存储格式变化；无 Rust 接口变化。
- 回滚：`git revert` 本次提交即可；或反向手工操作（恢复 HTML 一行、恢复 `BTN_META` 的 `nv:delete`、还原 `updateArchiveBtn` 三元表达式、还原归档锁那段）。图标化三条即使回滚 HTML 也不会报错，只会让那颗按钮显示为垃圾桶图标按钮，故建议整体 revert。

## 验证层次
- 本地静态：`node --check`、全仓 grep 残留引用、源码断言（无占位文案）。
- 本地离线：`cargo test --workspace --offline`（V-001）、`cargo build --offline`。
- 无 Mock／沙箱／生产观察需求：纯 UI 呈现，无外部契约。
- 业务验收：用户下次打开作品页目视确认三颗按钮已成图标、悬停有说明、详情页无删书按钮，且作品页仍能删书。本单不做重启动作。
