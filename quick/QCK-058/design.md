Change: QCK-058
Version: v0.1
Spec-Hash: 69c715fa7bfa431c2977e580ae68d5a06a31dcefcb7bb9a06812b4ad6c15c3d2

# QCK-058 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：从 Qoder 安装包 `app.asar` 中提取官方 SVG：DeepSeek(cVt)、阿里云百炼(aVt)、OpenAI(hVt)、Google(lVt)、Kimi(dVt)、GLM(gVt)、MiniMax(uVt)、OpenRouter(fVt)，替换 `PROVIDER_LOGOS` 对应项并移除 SVG 内 title/style/aria 属性。
- 验证：`node --check crates/saobing-app/app/app.js`；重建重启界面；模型 PID 1036589 未重启。
