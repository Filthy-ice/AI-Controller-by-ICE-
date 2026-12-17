Change: QCK-054
Version: v0.1
Spec-Hash: d637cd6e2fd09d4240226df5d68895a0da985c171e38f200cea81acf758bf586

# QCK-054 Design

## REQ-001/002/003 实现与验证
- `crates/saobing-core/src/remote.rs`：`providers()` 增加每厂商 `ctx_default/ctx_options`（如 128K/200K/400K/1M，DeepSeek 64K/128K，Groq 32K/128K）；`parse_model_array` 解析 `context_length/inputTokenLimit/max_input_tokens/...` 返回 `ctx`；新增 `builtin_models(provider)` 内置常用模型；`curl_request` 对认证类错误翻译为中文。
- `crates/saobing-app/src/lib.rs`：`remote_fetch_models` 未填 Key 的已知厂商直接返回内置模型列表；填 Key 实时获取失败时返回错误原因 + 内置列表兜底；自定义厂商无内置列表保持报错。
- `crates/saobing-app/app/app.js`：远程弹框上下文长度改为隐藏值 + range 滑杆 + K/M 刻度与当前值显示；厂商选项附带 `data-ctx-default/options`；新增 `ctxLabel`。
- `crates/saobing-app/app/dialog.js`：`remote_model` 脚本实现滑杆拖动、按厂商切换默认档位、选中模型按返回 ctx 自动定档（接近档位吸附否则加入新档位）、无 Key/回退/实时成功提示区分。
- `crates/saobing-app/app/style.css`：滑杆与刻度样式。

## REQ-004 实现与验证
- `node --check`（app.js/dialog.js）；`cargo test --offline --workspace`（131 项）；本机 socket 冒烟：deepseek 空 Key 返回内置列表，mock 401 对 openai 回退内置列表并提示认证失败；模型 PID 1036589 未重启。
