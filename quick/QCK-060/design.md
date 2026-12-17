Change: QCK-060
Version: v0.1
Spec-Hash: db2d6f7d0f142c39b738e9d32baf4d7f52ea5c6e76f7deed3285764f01ba4c54

# QCK-060 Design

## 实现与验证
- `crates/saobing-app/src/lib.rs`：`novel_view` 为 `engine=remote` 服务补充 `label/provider_name/think_name`。
- `crates/saobing-app/app/app.js`：按 `remote_models` 端口映射，远程服务在侧栏服务摘要、可用服务统计卡/卡片、写章模型下拉中显示「D老师 · deepseek-flash（DeepSeek 深度求索 · 上下文 1M · 思考强度 中）」，不再显示虚拟端口；本地模型端口显示不变。
- 验证：`node --check app.js`；`cargo test --offline --workspace` 131 项通过；socket 验证 `novel_view` 远程服务含 label=D老师、ctx=1000000、think_name=中；模型 PID 1036589 未重启。
