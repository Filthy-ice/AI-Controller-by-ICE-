Change: QCK-033
Version: v0.1
Spec-Hash: ac72c8089ad017447f3b2c2e461798925177ddb56fc88beebff8c69eb71282c0

# QCK-033 · Design

## REQ 实现与验证
## REQ-001 实现与验证
- `index.html` 顶栏顺序改刷新→全部停止；关系区删除置末尾；文笔库删除选中/取消任务置末尾；opencode 停止/清会话/清日志置末尾；SillyTavern 停止置末尾；`app.js` 模型行操作数组把停止按钮移到末尾。

## REQ-002 实现与验证
- `app.js` 新增按钮组 key/按钮 key 映射、`getDragButtons`（只取组内直接 button）、`reorderButtonsInGroup`（占位注释保持非按钮兄弟位置）、`applyButtonGroupOrder`/`applyButtonLayouts`、mousedown+mousemove+mouseup 拖动（6px 阈值、ghost 克隆、drop 目标高亮、click 捕获抑制）、`saveButtonGroupOrder` localStorage `sb_btn_order_<group>`；排除 `#nav-add/#btn-layout-reset/#side-toggle/#nv-back`；`loadLogSources` 重绘后恢复顺序；`showPage` 应用顺序。

## REQ-003 实现与验证
- `index.html` 侧栏底部新增 `#btn-layout-reset`；`app.js::initButtonDrag` 绑定确认框→`resetButtonLayouts` 清除 `sb_btn_order_` 前缀后 `location.reload()`；折叠侧栏隐藏按钮。
- 样式新增拖动副本/目标高亮/抓取 cursor/侧栏恢复按钮样式。

## REQ-004 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。

## 影响与回滚
- 涉及仓库：`controller`；改动集中在 `crates/saobing-core`、`crates/saobing-app` 与 SDD 记录。回滚方式：Git 回退本次提交即可；不改变外部服务配置与用户数据格式的向后兼容读取。
