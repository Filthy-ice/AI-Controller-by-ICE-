Change: QCK-057
Version: v0.1
Spec-Hash: bec2ab4b627740abb5288e044a80254dc4751853e1e9d21cd2a4078345399c34

# QCK-057 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：子标签顺序改为 本地模型 / 模型引擎 / 可用服务 / 远程模型；面板标题与远程模型说明中的「在跑服务」改为「可用服务」。
- `crates/saobing-app/app/app.js`：统计卡「在跑的服务」改为「可用服务」。
- 验证：`node --check crates/saobing-app/app/app.js`；重建重启界面；模型 PID 1036589 未重启。
