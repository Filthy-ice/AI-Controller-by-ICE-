Change: QCK-066
Version: v0.1
Spec-Hash: c2d2c68a894edfb204cb53a793d5c530dd70dd5b2ee476cbfd290cf75a0fa7ac

# QCK-066 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs`：`think_set` 开关思考（off/medium，保留已有强度）；`test_connection` 用关闭思考、max_out=128、64 token 的最小请求测试；`test_by_id` 按 id/port 测试。
- `crates/saobing-app/src/lib.rs`：dispatch 新增 `remote_think_set`、`remote_connection_test`；`remote_add` 与 `remote_key_set` 自动测试并在 msg 中返回结果与 `test_ok`。
- `crates/saobing-app/app/app.js/index.html/style.css`：思考列改为滑动开关 + 关闭/强度文字；操作列新增测试连接按钮（查看/修改/测试/删除）；添加/改 Key toast 在测试失败时标红但保留已保存配置。
- 验证：`cargo test --offline --workspace` 132 项；用本地 mock HTTP 完成添加自动测试、手动测试、思考开关 off/on、改 Key 自动测试、删除；未使用真实远程 Key；模型 PID 1036589 未重启。
