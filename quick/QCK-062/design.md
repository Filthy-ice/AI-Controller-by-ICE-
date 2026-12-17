Change: QCK-062
Version: v0.1
Spec-Hash: ac4cbf3d51a9a4552003b44774e78ff1b8557563d2da555bf537b416071d44da

# QCK-062 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：删除实测 CTX 标题旁的 `#btn-bench-stop`，该区只显示进度和日志。
- `crates/saobing-app/app/app.js`：删除面板停止按钮监听；设置弹框新增「实测 CTX」分区与「停止正在进行的实测」按钮（默认自动实测，无需开关）。
- `crates/saobing-app/app/dialog.js`：settings 脚本绑定 `#set-bench-stop` 调 `bench_cancel` 并通过 toast 反馈。
- 保持 `bench.rs` 原 12 档阶梯与添加模型后自动实测逻辑不变。
- 验证：`node --check app.js/dialog.js`；`cargo test --offline --workspace`；重建重启界面；模型 PID 1036589 未重启。
