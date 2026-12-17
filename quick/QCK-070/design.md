Change: QCK-070
Version: v0.1
Spec-Hash: 7b5a141d9b34e55267b7389ea94d945d35ed9115bc3e244adfe4f82edddbde98

# QCK-070 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：删除远程表操作列测试连接按钮及 data-remote-test 处理；操作列只留删除。
- `crates/saobing-app/app/index.html`：操作列宽 84。
- `crates/saobing-app/src/lib.rs`：移除无用的 remote_connection_test 调度与函数（保留 remote_test_draft/remote_test_all）。
- 验证：`node --check app.js`；`cargo test --offline --workspace` 132 项；重建重启界面；模型 PID 1036589 未重启。
