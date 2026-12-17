Change: QCK-053
Version: v0.1
Spec-Hash: 48557d7c6ea91c3a6e67b51659f6566eb3f3c8bfb9d7bbbd96ebbe58dea9c571

# QCK-053 Design

## REQ-001/002 实现与验证
- `crates/saobing-app/app/app.js`：远程添加弹框厂商/模型字段改为自定义 `.rm-dd` 下拉；厂商选项渲染 `providerLogo` + 厂商名，按钮选中态同样显示 Logo+厂商名；模型为隐藏输入 + 自定义下拉，点开自动获取。
- `crates/saobing-app/app/dialog.js`：`remote_model` 脚本实现厂商选择（更新 Logo/名称、默认接口地址、清空模型）、模型下拉点开自动调用 `remote_fetch_models` 并直接渲染可选模型；加载/失败/空列表状态在菜单与提示显示，点击失败区域可重试；API Key/接口地址/厂商变更时清空旧列表并递增请求序号防竞态。
- `crates/saobing-app/app/style.css`：新增 `.rm-dd*` 下拉与浅色主题样式，移除不再使用的 `.mf-inline`。
- `crates/saobing-core/src/remote.rs`：curl 配置增加 `location` 与 `user-agent`，提升接口拉取兼容性。

## REQ-003 实现与验证
- `node --check`（app.js/dialog.js）；`cargo test --offline --workspace`（131 项）；重建重启后本地 mock 调 `remote_fetch_models` 返回 2 个模型；模型 PID 1036589 未重启。
