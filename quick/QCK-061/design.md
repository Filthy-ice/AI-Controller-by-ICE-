Change: QCK-061
Version: v0.1
Spec-Hash: 34f875951350b670c954559312f5b3e64da2906a72ac40ccc922d65c08e6761a

# QCK-061 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：run 面板中把「实测 ctx」标题与 `#bench-rows` 包进 `.svc-bench` 独立区。
- `crates/saobing-app/app/style.css`：`#services` 使用 `flex:1 1 0; min-height:90px; overflow:auto` 内部滚动；`.svc-bench` `flex:0 0 auto` + 分隔线，`#bench-rows` 最高 160px 内部滚动；避免模型多时挤压/遮挡。
- 验证：`cargo test --offline --workspace`；重建重启界面；模型 PID 1036589 未重启。
