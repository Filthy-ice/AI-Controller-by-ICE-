# QCK-053 · 厂商下拉带Logo与模型下拉自动获取

## 原始意图与来源
- 2026-12-17 用户：厂商下拉里 Logo 没显示在厂商名前面；点「获取模型列表」获取不了，要求点模型下拉时自动获取并直接展示所有可用模型。

## 目标与非目标
- 目标：添加远程模型弹框的厂商选择改为自定义下拉，每项 Logo 在前、厂商名在后，选中后按钮同样显示 Logo+厂商名，并带出默认接口地址；模型 ID 改为自定义下拉，点开时自动调用后端按当前厂商/接口地址/API Key 拉取可用模型并直接列出，选中即填入；获取中/失败/空列表在菜单内和提示文字显示原因，点击失败提示可重试；保留手动填写模型 ID 兜底；curl 请求增加重定向跟随与 User-Agent 提升兼容性。
- 非目标：不改远程模型表结构、聊天协议或本机配置格式。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 远程弹框厂商/模型改为 `.rm-dd` 自定义下拉（厂商选项内置 `providerLogo` Logo+名称）；`dialog.js remote_model` 脚本处理厂商选择、模型下拉点开自动拉取、失败可点击重试、输入变更清空旧列表并带请求序号防竞态；`style.css` 新增下拉样式；`remote.rs` curl 配置加 `location` 与 `user-agent` | app.js、dialog.js、style.css、remote.rs，2026-12-17 |
| VERIFIED_RUNTIME | 重建重启后本机 socket 冒烟 `remote_fetch_models` 仍返回 mock-alpha/mock-beta；`cargo test --offline --workspace` 131 项通过；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 厂商下拉Logo在名称前
WHEN 打开厂商下拉 THEN 每个厂商选项 SHALL 在厂商名前显示对应 Logo；选中后按钮 SHALL 同样显示 Logo+厂商名；切换厂商 SHALL 更新接口默认地址并清空已选模型。
### REQ-002: 模型下拉自动获取
WHEN 点击模型 ID 下拉 THEN 系统 SHALL 自动调用 `remote_fetch_models` 拉取当前厂商可用模型并直接展示在下拉中供选择；WHEN 获取失败或为空 THEN 下拉和提示 SHALL 显示原因，点击失败区域 SHALL 可重试，并 SHALL 可手动填写模型 ID。
### REQ-003: 回归
WHEN 验证 THEN `node --check`（app.js/dialog.js）、`cargo test --offline --workspace`、本地 mock `remote_fetch_models` 冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实外部厂商 API。
## 时间估算
- 约 0.4 小时。
