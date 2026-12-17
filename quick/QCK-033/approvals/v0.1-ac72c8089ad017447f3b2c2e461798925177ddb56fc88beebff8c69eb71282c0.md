# QCK-033 · 按钮同组拖动排序、恢复默认与负向按钮置末

## 原始意图与来源
- 2026-12-17 用户：停止/删除等负向按钮都放在按钮列最后边；左侧菜单、每个模块子标签、模块其它按钮都可在合理范围内拖动，不能把操作按钮拖到上面作品按钮；恢复默认也得有。

## 目标与非目标
- 目标：主界面各按钮行内的负向按钮（停止/删除/取消/清空等）统一排到行末；左侧菜单、模块子标签、各工具栏按钮支持同组拖动排序并持久化；禁止跨组拖放；提供恢复默认按钮顺序；拖动不误触发点击。
- 非目标：不改模态弹框底部常规取消/确定顺序；不支持跨按钮组/跨页面拖放；不改表格行内 icon 操作逻辑。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `index.html` 调整顶部/文笔库/人物表关系/opencode/SillyTavern等负向按钮位置；`app.js` 动态模型操作列停止置末；CSS `.cast-rel-btn` 等已有样式；新增 `initButtonDrag`/`applyButtonLayouts`/`resetButtonLayouts` 按钮拖动与 localStorage 持久化；`#btn-layout-reset` 位于侧栏底部 | `index.html`、`app.js`、`style.css`，2026-12-17 |
| VERIFIED_CODE | 拖动组限定 `#nav/.subtabs/.btn-row/.ph-actions/.nv-sub-actions/.nv-detail-bar/.top-right`，target 必须同组；按钮 key 用 id/data 属性；恢复默认清 `sb_btn_order_*` 并 reload；`node --check` 通过 | 同文件，2026-12-17 |

## 行为与验收
### REQ-001: 负向按钮置末
WHEN 渲染主界面操作按钮栏 THEN 停止/删除/删选中/取消任务/清会话/清日志等负向按钮 SHALL 排在所在按钮行末尾；动态模型行操作列停止按钮 SHALL 在启动/日志/实测/自启之后。

### REQ-002: 同组拖动排序与持久化
WHEN 用户按住左侧菜单/子标签/工具栏按钮拖动超过阈值 THEN 系统 SHALL 在同一个按钮组内按指针位置重排；松手保存顺序到 localStorage；拖动过程显示拖动副本与目标高亮且不触发按钮点击；WHEN 拖到其它组按钮上 THEN SHALL 不移动。重启后 SHALL 按保存顺序恢复。

### REQ-003: 恢复默认按钮顺序
WHEN 用户点击侧栏底部「恢复默认按钮顺序」并确认 THEN 系统 SHALL 清除所有保存的按钮顺序并恢复默认布局（重载界面）。

### REQ-004: 回归验证
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与 `cargo test --offline --workspace` SHALL 通过。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改与验证（单测、脚本检查、真实本地流程回归）。外部写入/部署不在本次范围。

## 时间估算
- 约 1 小时（含实现与回归）。
