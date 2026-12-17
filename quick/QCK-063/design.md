Change: QCK-063
Version: v0.1
Spec-Hash: 985be73979c390366342083f60706390361f1aa9b7e4c4c7e30b3e36a6835bc7

# QCK-063 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：删除可用服务页 `.svc-bench` 区块（实测标题 + `#bench-rows`）。
- `crates/saobing-app/app/style.css`：清理 `.svc-bench` 相关样式。
- `crates/saobing-app/app/app.js`：`pollBench` 对 `#bench-note/#bench-rows` 判空；行内「实测 ctx」启动后留在本地模型页，用 `#bench-mini` 显示进度、toast 显示结果。
- 验证：`node --check app.js`；重建重启界面；模型 PID 1036589 未重启。
