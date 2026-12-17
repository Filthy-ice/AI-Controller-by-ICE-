# QCK-001 · 模型服务状态显示空闲/繁忙

## 原始意图与来源
- 2026-12-16 用户反馈：“有一个小点，模型在运行时，我在再跑服务界面看到槽位是占用的，但是状态还是就绪，应该是空闲/繁忙吧？”

## 目标与非目标
- 目标：模型服务卡片的状态徽标在服务就绪时按是否在处理中显示「空闲」或「繁忙」，不再一律显示「就绪」；未就绪仍显示「未就绪」。
- 非目标：不改槽位数值、显存、ctx、启停、引擎判定等其它行为。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 服务卡片徽标按 `s.ready` 显示「就绪/未就绪」，meta 行另有 `槽 ctx_used/ctx_slots` 与 `· 生成中` | `crates/saobing-app/app/app.js:918-919`，`3ded512`，2026-12-16 |
| VERIFIED_CODE | `server_status` 从 `/slots` 的 `is_processing` 算 `busy`、`ctx_used`；实测 basalt `/slots` 含 `is_processing`、`state`(idle/processing)、`ctx_used`（空闲时也有残值） | `crates/saobing-core/src/srv.rs:1479-1506`，本机 8083 实测，2026-12-16 |

## 行为与验收
### REQ-001: 状态徽标显示空闲/繁忙
WHEN 模型服务就绪（`/v1/models` 可达）THEN 服务卡片状态徽标 SHALL 按是否处理中显示「空闲」或「繁忙」（`/slots` 任一条 `is_processing=true` 或 `state="processing"` 视为繁忙）；服务未就绪仍显示「未就绪」。

### REQ-002: 其余显示不变
WHEN 查看服务卡片 THEN 槽位、显存、ctx、pid、启停按钮与其它页面口径 SHALL 保持现有行为。

## 未决问题
- 无。

## 允许动作与停止条件
- 批准仅允许本地修改与验证（`node --check`、`cargo test --offline --workspace`、重启界面目检）；不部署、不改生产数据。

## 时间估算
- 约 0.5 小时（改 1 处前端徽标 + 1 处 busy 判定，验证与目检）。
