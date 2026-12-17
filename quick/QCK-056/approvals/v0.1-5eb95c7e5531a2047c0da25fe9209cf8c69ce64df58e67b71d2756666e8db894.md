# QCK-056 · 远程模型目录免认证与DeepSeek上下文/名称修正

## 原始意图与来源
- 2026-12-17 用户：要求查看 Qoder 获取模型列表的接口方式、是否需要认证；指出 DeepSeek 在 Qoder 里上下文是 1M 而不是 128K；质疑下拉里 DeepSeek Chat / DeepSeek Reasoner 这些旧内置名称。
- 本机调查：Qoder CN 的 BYOK 模型下拉来自其账号侧模型目录（`catalog-v7` 加密缓存 + Qoder 网关/账号认证），不依赖厂商 API Key；DeepSeek 当前目录模型为 deepseek-v4-pro/flash 等，上下文约 1M，并带可读名称。

## 目标与非目标
- 目标：新增免认证公共模型目录（models.dev `https://models.dev/api.json`），按厂商映射提取适合文本对话的模型（含可读显示名、上下文长度、思考标记）；本地缓存 24 小时，后台刷新；内置目录快照兜底，缓存缺失/过期时立即返回不阻塞；未填 API Key 时直接显示当前厂商模型目录；填 Key 时拉厂商实时列表并与目录元数据合并（名称/上下文），实时失败时提示原因并用目录兜底；DeepSeek 厂商默认上下文改为 1M，档位含 1M；内置旧模型列表更新为当前目录模型；所有厂商档位补充 1M 等合理选项。
- 非目标：不调用 Qoder 私有账号接口，不读取/复制 Qoder 加密缓存内容；不要求真实外部厂商 Key 做验证。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 新增 `CATALOG_PROVIDERS` 映射、`catalog_models`（缓存 + 后台刷新 + 内置快照）、`models_catalog_fallback.json`（12 厂商 627 个文本模型）；providers 更新上下文默认/档位和内置模型；`lib.rs remote_fetch_models` 改为目录优先、无 Key 直接显示目录、实时成功合并元数据、失败目录兜底；curl 增加压缩 | remote.rs、lib.rs、models_catalog_fallback.json，2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 冒烟：移除缓存后 deepseek 无 Key 0.0s 返回目录 4 个模型（DeepSeek V4 Pro/Flash 等，ctx 1048576）；snapshot deepseek ctx_default=1000000、ctx_options 含 1000000；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 131 项通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 免认证模型目录
WHEN 点开模型下拉且未填 API Key THEN 系统 SHALL 立即显示当前厂商模型目录，包含可读显示名、模型 ID 与上下文长度；目录优先用 24h 本地缓存，缺失/过期时立即用内置快照并后台刷新。
### REQ-002: 实时列表与合并
WHEN 填写 API Key 拉取实时列表 THEN 成功时 SHALL 合并目录中的显示名/上下文长度；失败时 SHALL 提示原因并用目录兜底。
### REQ-003: DeepSeek上下文与名称
WHEN 选择 DeepSeek 厂商 THEN 默认上下文 SHALL 为 1M 且档位含 1M；模型下拉 SHALL 显示当前目录模型（DeepSeek V4 Pro/Flash 等）而不是旧的 deepseek-chat/deepseek-reasoner；选中模型后上下文滑杆 SHALL 按模型目录上下文定档（约 1M）。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、本机 socket 目录冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实付费外部厂商 API。
## 时间估算
- 约 0.6 小时。
