Change: QCK-055
Version: v0.1
Spec-Hash: b0b5a6af950d6bb1958f5bc835e609341115141ac2c28ed15be2d0a2483ba80e

# QCK-055 Design

## 实现与验证
- `crates/saobing-app/app/style.css`：`.rm-dd-menu` 改为绝对定位悬浮（`position: absolute; top: calc(100% + 6px); left: 0; right: 0; z-index: 40`）并增加阴影，展开不再撑开表单行。
- 验证：`node --check crates/saobing-app/app/dialog.js`；重建重启界面；模型 PID 1036589 未重启。
