Change: QCK-001
Version: v0.1
Spec-Hash: 5f862a0be2916b4edb7cb26173dfc8b49985e19933ae20ec04495e37da32e149

# QCK-001 Design

## REQ-001 实现与验证
- `crates/saobing-core/src/srv.rs` `server_status`：`busy` 判定补上 `state == "processing"`（与既有 `is_processing` 取或）。
- `crates/saobing-app/app/app.js:918`：徽标文案 `ready ? (busy ? '繁忙' : '空闲') : '未就绪'`；class `ready && !busy ? 'ok' : 'warn'`。
- 验证：`node --check` 语法检查 + `cargo test --offline --workspace` 回归 + 实机界面目检（生成中显示繁忙、停下显示空闲）。

## REQ-002 实现与验证
- 仅改徽标与 `busy` 判定，槽位/meta/启停不动；`cargo test --offline --workspace` 回归。
