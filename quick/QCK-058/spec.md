# QCK-058 · 厂商Logo替换为Qoder同款真实SVG

## 原始意图与来源
- 2026-12-17 用户：远程模型厂商 Logo 不对，特别是 DeepSeek 和阿里（对照 Qoder 里显示的厂商标志）。

## 目标与非目标
- 目标：从本机 Qoder 安装包中提取官方 SVG 标志，替换 DeepSeek、阿里云百炼（Qwen）、OpenAI、Google、Kimi、智谱、MiniMax、OpenRouter 的原有自绘 Logo，保持表格与厂商下拉中的 Logo 显示；清理 SVG 内多余 title/style/aria 属性。
- 非目标：不改其他厂商（Anthropic/xAI/Groq/SiliconFlow/自定义）已有图标逻辑和功能。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 从 `/opt/Qoder-CN/resources/app.asar` 提取 `cVt(DeepSeek)`、`aVt(Alibaba Cloud Model Studio)` 等 8 个官方 SVG 并替换 `app.js PROVIDER_LOGOS` 对应项 | app.js，2026-12-17 |
| VERIFIED_RUNTIME | `node --check app.js`；重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: Logo替换
WHEN 显示远程模型表格或厂商下拉 THEN DeepSeek、阿里云百炼等厂商 SHALL 显示与 Qoder 一致的官方 SVG Logo。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.2 小时。
