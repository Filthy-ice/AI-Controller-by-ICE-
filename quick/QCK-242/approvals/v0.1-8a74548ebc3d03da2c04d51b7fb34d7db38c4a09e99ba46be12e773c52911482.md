# QCK-242 · 作品页三颗文字按钮图标化；删书入口只留在作品页

## 原始意图与来源
- 2026-12-20 用户要求："作品里的三个文字按钮改成图标按钮。进入书后，删掉删除这本书的按钮，只允许在作品页面删除"。
- 代码基线 commit 767993c（QCK-241），仓库 controller（`/home/zhanghaobing/骚冰控制器-rs`，main）。
- 纯前端表现层改动（`crates/saobing-app/app/index.html`、`crates/saobing-app/app/app.js`）；本规格不含任何真实书名、人物名、剧情。

## 目标与非目标
- 目标：作品页头部按钮排里剩余的 3 颗文字按钮（Skill 文件…／归档收官…／归档列表…）改为与同排其它按钮一致的图标按钮，悬停显示「名称＋说明」；书籍详情顶栏不再提供删书按钮，删书只留作品页两个入口（行内图标按钮与右键菜单）。
- 非目标：不改按钮的功能、点击行为、顺序与分组；不重排其它按钮；不动其它页面；不改 Rust 业务逻辑（`novel_sync` 的 `delete_book` 分支、确认弹窗、回收站还原全部原样）；不改作品页行内删书按钮与右键菜单删书项；本变更不含重启动作。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 作品页头部 `#nv-list-view .btn-row` 共 7 颗按钮：root/new/import/skills/(tb-sep)/archive/archives/dir；root、new、import、dir 有 `BTN_META` 条目已被图标化，`nv:skills`／`nv:archive`／`nv:archives` 无条目故仍是文字。 | commit 767993c，`index.html:144-153`，2026-12-20 |
| VERIFIED_CODE | `applyIconButtons()`（`app.js:261-283`）按 `data-nv` 等属性查 `BTN_META`，命中才换类为 `ibtn*`、写入 `ICONS[key]`、`data-tip = 名 + '\n\n' + 说明`、`aria-label`；无条目直接跳过。初始化时 `app.js:5103` 调用一次，静态按钮足够覆盖。 | 同上 |
| VERIFIED_CODE | `ICONS`（`app.js:48-...`）没有 `skills`／`archive`／`archives` 三个键；相邻按钮已占用 `new`（文件加号）、`import`（文件夹下箭头）、`root`（文件夹上箭头）、`dir`（文件夹）、`export`（托盘下箭头）、`del`（垃圾桶）。 | 同上 |
| VERIFIED_CODE | 详情顶栏 `nv-detail-bar` 有 `<button class="btn-danger small" data-nv="delete">删除这本书</button>`（`index.html:169`），与同排 cast/blueprint/snaps/dir/export 并列。 | 同上 |
| VERIFIED_CODE | 作品页删书另有两条独立入口：表格行内 `data-book-del`（`app.js:2162-2168` 点击 → `onNvButton('delete')`）与右键菜单 `{ act: 'delete', icon: 'del' }`（`app.js:1842`）；两者都不查 `BTN_META`（前者直接用 `ICONS.del` 与内联 `data-tip`，后者用 `icon` 字段），删 META 条目不影响它们。 | 同上 |
| VERIFIED_CODE | `onNvButton` 的 `act === 'delete'` 分支（`app.js:2867` 起）走 `confirmDeleteBox` + `novel_sync op:'delete_book'` 后回列表，与按钮来源无关。 | 同上 |
| VERIFIED_CODE | `applyNvArchiveLock`（`app.js:2441` 起）开头有一段专门给详情页 `[data-nv="delete"]` 上归档锁的块；按钮删除后该块为死代码。 | 同上 |
| VERIFIED_CODE | 悬停浮层读 `data-tip`（`app.js:400-433`），原生 `title` 只在没有 `data-tip` 的截断单元格上兜底；`updateArchiveBtn`（`app.js:2045-2052`）原先只维护 `title`，图标化后已归档提示会失效。 | 同上 |
| ASSUMPTION | 图标按钮的视觉尺寸与描边颜色由 CSS 统一控制（`.ibtn` 系列），新增 SVG 不写 fill/stroke 颜色即与同排一致。 | 现状推断，2026-12-20 |

## 行为与验收
### REQ-001: 作品页三颗文字按钮图标化并保持归档置灰提示
WHEN 作品页渲染头部按钮排 THEN 软件 SHALL 把「Skill 文件…」「归档收官…」「归档列表…」三颗按钮呈现为图标按钮，与同排已有按钮同一视觉风格，并 SHALL 在悬停时显示「名称＋说明」；三颗按钮的功能、点击行为、顺序与 `tb-sep` 分组 SHALL NOT 改变。WHEN 当前选中的书已归档 THEN 软件 SHALL 把「归档收官」置为 disabled，并 SHALL 让悬停说明改为指向「先到「归档列表」回档后再操作」的原因（同时维护原生 `title` 与浮层 `data-tip`，避免图标化后提示丢失）；WHEN 选中的书未归档 THEN disabled SHALL 解除且悬停说明 SHALL 恢复为该按钮的基础说明。

### REQ-002: 详情顶栏移除删书按钮且删书仅作品页可发起
WHEN 用户进入某本书的详情视图 THEN 详情顶栏 SHALL NOT 再出现「删除这本书」按钮，同排其它按钮的位置、顺序与样式 SHALL NOT 改变。删书 SHALL 仅能从作品页发起：表格行内图标按钮与右键菜单项，两者的确认弹窗、`delete_book` 行为与回收站可还原能力 SHALL 保持不变。WHEN 书籍处于已归档锁定状态 THEN 原本针对详情删书按钮的归档锁代码 SHALL NOT 残留为死代码，其余只读锁定逻辑 SHALL 保持不变。

### REQ-003: 离线不回归
WHEN 跑 `node --check crates/saobing-app/app/app.js` THEN SHALL 通过。WHEN 跑 `cargo test --offline --workspace` THEN 软件 SHALL 仍全绿（QCK-241 后基线 250 条，本变更不改 Rust 代码，测试数不变），SHALL NOT 为通过测试放宽既有断言。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。测试不读取任何真实书内容。

## 未决问题
- 无阻塞问题。真机悬停观感（三颗新图标是否够辨识）待下次界面自然使用时由用户确认；如需换图标另开小改。

## 允许动作与停止条件
- 本地修改、格式化、离线测试、构建、提交推送。
- 本变更不执行重启（由下一单负责），不 kill 任何进程，不碰 8083/8089 模型端口。
- 不读取、不输出用户小说正文/章节计划/大纲/蓝图/时间线/人物表内容与任何 API Key。
- 若发现 `data-nv="delete"` 仍被别处引用，保留对应 `BTN_META` 条目并回报位置，不强行删除。

## 时间估算
- 前端改动约 10 分钟；离线测试与构建约 8 分钟；SDD 记录与提交推送约 7 分钟。
