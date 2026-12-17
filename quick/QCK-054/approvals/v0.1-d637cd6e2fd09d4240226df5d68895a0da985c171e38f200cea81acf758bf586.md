# QCK-054 · 远程上下文长度按厂商默认滑杆选择与认证错误提示

## 原始意图与来源
- 2026-12-17 用户：远程上下文长度不要手填，按厂商不同有区别，做成类似 Qoder 可左右拖动的档位（200K、400K、1M 等）；同时反馈获取模型列表报 `Authentication Fails (governor)`。

## 目标与非目标
- 目标：各远程厂商配置默认上下文与可选档位（`ctx_default/ctx_options`）；添加远程模型表单去掉手填数字，改为左右拖动滑杆并显示当前档位（K/M）与刻度；切换厂商应用对应默认档位；拉取模型列表时解析厂商返回的上下文长度字段（`inputTokenLimit/context_length/max_input_tokens` 等），选中模型后自动定档（接近现有档位则吸附，否则加入档位）；下拉获取模型列表不强制要求先填 API Key：未填 Key 时直接显示该厂商内置常用模型列表并提示填 Key 可获取实时列表，填 Key 后拉实时列表、失败时提示原因并用内置列表兜底；认证类错误翻译为「厂商认证失败（API Key 无效、填错或粘贴不完整）」。
- 非目标：不改远程聊天协议、模型配置存储格式或远程模型表结构。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` providers 增加每厂商 ctx_default/ctx_options；parse_model_array 解析模型上下文并返回 ctx；fetch_models 对非自定义厂商空 Key 直接拒绝；curl_request 将常见认证错误翻成中文；`app.js` 渲染滑杆与刻度并给厂商选项带 ctx 数据；`dialog.js` 实现滑杆拖动、厂商默认档位、模型 ctx 自动定档；`style.css` 增加滑杆与刻度样式 | remote.rs、app.js、dialog.js、style.css，2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 冒烟：未填 Key 的已知厂商返回内置模型列表；mock 返回 model ctx=200000 正确解析；带 Key 对 mock 401 报错会回退内置列表并提示认证失败原因；snapshot 厂商 ctx_default/options 正常；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 上下文滑杆与厂商默认
WHEN 添加远程模型 THEN 上下文长度 SHALL 为可左右拖动的档位滑杆，不提供手填数字；WHEN 选择不同厂商 THEN 滑杆 SHALL 自动切到该厂商默认上下文与档位（显示 K/M，如 200K/400K/1M）。
### REQ-002: 模型上下文自动定档
WHEN 从厂商拉取到模型且模型带上下文长度字段 THEN 选择该模型后滑杆 SHALL 自动调整到合适档位；WHEN 未提供上下文长度 THEN 保持厂商默认档位。
### REQ-003: 无需先填Key获取列表与认证提示
WHEN 未填 API Key 点开模型下拉 THEN 系统 SHALL 直接显示该厂商内置常用模型列表（不要求先填 Key），并提示填写 Key 后可获取厂商实时列表；WHEN 填了 Key 但实时获取失败 THEN 系统 SHALL 提示失败原因并用内置列表兜底；WHEN 厂商返回认证失败 THEN 提示 SHALL 明确为 API Key 无效/填错/粘贴不完整。
### REQ-004: 回归
WHEN 验证 THEN `node --check`（app.js/dialog.js）、`cargo test --offline --workspace`、本机 socket 冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实付费外部厂商 API。
## 时间估算
- 约 0.5 小时。
