Change: QCK-059
Version: v0.1
Spec-Hash: 688ec70a446882ed98e905586034e6e25ba307b0496d4ebc8ae049109fa325e6

# QCK-059 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`openAddModel` 移除来源选择弹框，默认 `local`；本地「添加模型」传 `local`，远程「添加远程模型」传 `remote`。
- 验证：`node --check crates/saobing-app/app/app.js`；重建重启界面；模型 PID 1036589 未重启。
