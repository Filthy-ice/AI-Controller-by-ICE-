# QCK-060 · 远程模型界面隐藏虚拟端口并显示名称上下文

## 原始意图与来源
- 2026-12-17 用户：已配置远程模型「D老师」，远程模型上下文也是能获取到的，为什么还显示端口？

## 目标与非目标
- 目标：远程模型在界面上不再显示内部虚拟端口；可用服务卡片/左侧服务摘要/统计卡/写章模型下拉改显示显示名称、模型 ID、厂商、上下文长度、思考强度；后端 `novel_view` 服务项补充远程 label/provider_name/think_name；端口仅保留内部路由用途。
- 非目标：不改远程模型表（原本无端口）、不改远程调用协议、不改本地模型端口显示、不删后端虚拟端口分配。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 增加 remote_models 按端口映射与 `svcDisp`，可用服务卡片/侧栏/统计卡/写章下拉对 `engine=remote` 改为显示 D老师/模型/厂商/上下文/思考强度；`lib.rs novel_view` 为远程服务补充 label/provider_name/think_name | app.js、lib.rs，2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 验证 `novel_view` 远程服务含 label=D老师、ctx=1000000、think_name=中；重建重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 远程不显示端口
WHEN 可用服务、左侧服务、统计卡或写章模型下拉展示远程模型 THEN SHALL NOT 显示虚拟端口，改为显示显示名称/模型/厂商/上下文/思考强度；本地模型仍显示端口。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js`、`cargo test --offline --workspace` 与 socket 验证 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.2 小时。
