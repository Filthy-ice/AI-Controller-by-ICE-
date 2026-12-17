# QCK-079 · 编辑器撤销复制粘贴与测试后确定置灰修复

## 原始意图与来源
- 2026-12-17 用户：编辑器里不能撤回复制粘贴，应该具备正常编辑器功能；添加远程模型时没测试不应允许点确定；修改 API Key 时同样没有置灰确定按钮。

## 目标与非目标
- 目标：新增共享 `editor.js` 并加载到主界面和独立弹框，为所有输入框/文本域提供可靠编辑能力：`Ctrl+Z` 撤销、`Ctrl+Y`/`Ctrl+Shift+Z` 重做、`Ctrl+X` 剪切、`Ctrl+C` 复制、`Ctrl+V` 粘贴、`Ctrl+A` 全选，以及右键编辑菜单（含快捷键提示与禁用态）；使用自维护历史栈并覆盖占位符按钮插入/文本恢复，剪贴板走 Tauri/GTK 原生桥（`clipboard_read`/`clipboard_write`）并保留浏览器剪贴板回退。
- 目标：修复弹框主按钮置灰选择器：确定按钮带图标时类名为 `.ibtn-primary` 而非 `.btn-primary`，统一选择 `.btn-primary, .ibtn-primary`；添加远程模型弹窗与查看/修改 API Key 弹窗初始确定置灰，测试通过才可点击，修改模型/接口地址/API Key 后立即重新置灰。
- 非目标：不改模型连通性测试接口本身；不改提示词/API Key 的后端存储；不调用真实远程模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 根因：MODAL_ICONS 使「确定」按钮带图标渲染为 `ibtn ibtn-primary`，旧脚本只查 `.btn-primary` 得到空 Node，导致 `primaryBtn().disabled` 从未生效；现三处选择器均兼容两类类名。| app.js MODAL_ICONS、dialog.js 2026-12-17 |
| VERIFIED_CODE | 新增 `editor.js`（主界面/弹框均加载）：自维护撤销/重做历史、程序插入文本走同一历史、原生剪贴板命令、右键菜单；`main.rs` 新增 GTK 剪贴板 `clipboard_read`/`clipboard_write` 命令（非 Linux 返回不支持）。| editor.js、index.html、dialog.html、dialog.js、style.css、main.rs，2026-12-17 |
| VERIFIED_RUNTIME | Chrome 无头验证：API Key 弹窗与添加远程模型弹窗均 `initial_disabled=true; after_test_disabled=false; after_edit_disabled=true`；prompt 编辑器删除占位符置灰/点标签恢复/撤销再次置灰验证通过；editor.js 撤销/重做/复制/粘贴/剪切验证通过；`node --check` 通过；`cargo test --offline --workspace` 135 项通过；服务与界面重启、模型 PID 1036589 未重启。| 2026-12-17 |

## 行为与验收
### REQ-001: 编辑器标准操作
WHEN 焦点位于文本域或输入框 THEN `Ctrl+Z/Y/C/X/V/A` SHALL 生效；右键 SHALL 显示撤销/重做/剪切/复制/粘贴/全选菜单；占位符按钮插入 SHALL 可撤销，撤销/重做/粘贴触发输入事件让占位符状态与业务监听同步更新。
### REQ-002: 添加远程模型未测试置灰
WHEN 打开添加远程模型弹窗 THEN 确定按钮 SHALL 初始置灰；测试连接通过 SHALL 解禁；修改厂商/接口地址/API Key/模型 ID 等影响连通性的内容 THEN SHALL 立即重新置灰并提示重新测试。
### REQ-003: 修改 API Key 未测试置灰
WHEN 打开查看/修改 API Key 弹窗 THEN 确定按钮 SHALL 初始置灰；测试当前/新 Key 通过 SHALL 解禁；API Key 内容变化 THEN SHALL 立即重新置灰并提示重新测试。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、`node --check`、无头弹窗/编辑器交互测试、服务与界面重启 SHALL 通过。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、测试、重建重启服务与界面；不调用真实远程模型。
## 时间估算
- 约 45 分钟。
