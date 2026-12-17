Change: QCK-052
Version: v0.1
Spec-Hash: 13da664073568f15913c68fcf1decfcd6ae047dcadfae8122facb6e3c4c08e64

# QCK-052 Design

## REQ-001/002/003 实现与验证
- `crates/saobing-core/src/remote.rs`：抽出 `curl_request`（GET/POST，请求体/配置 0600 临时文件）与 `curl_get/curl_post`；新增 `fetch_models(provider, base_url, api_key)`：OpenAI 兼容 GET `/models`（Bearer）、Anthropic GET `/v1/models?limit=1000`（x-api-key + anthropic-version）、Gemini GET `/v1beta/models` 并过滤 `generateContent`，统一返回 `{id,label}`；新增 mock 单测 `fetch_models_openai_mock`。
- `crates/saobing-app/src/lib.rs`：dispatch 增加 `remote_fetch_models`。
- `crates/saobing-app/app/app.js`：添加远程模型改为自定义弹框（`script: remote_model`），厂商选项带 `data-base`，默认地址填入可编辑的接口地址框；模型 ID 为下拉 + 手动输入兜底；新增 `PROVIDER_LOGOS`/`providerLogo`；远程表厂商列只显示 Logo（title/aria-label 提供厂商名）。
- `crates/saobing-app/app/dialog.js`：`collect('remote_model')` 收集 `rm_*` 字段；内置脚本处理厂商切换填默认地址、清空/拉取模型列表（`cmd_bg` 调 `remote_fetch_models`）、API Key 失焦自动拉取、按钮手动拉取、请求序号防旧请求覆盖。
- `crates/saobing-app/app/index.html` + `style.css`：厂商列宽度调整；补充 `.mf select`、`.mf-inline`、`.prov-logo` 与提示状态样式。

## REQ-004 实现与验证
- `node --check crates/saobing-app/app/app.js`、`node --check crates/saobing-app/app/dialog.js`；`cargo test --offline --workspace`（131 项）；本机 socket 对本地 mock HTTP 调 `remote_fetch_models` 返回 mock-alpha/mock-beta；重建重启后模型 PID 1036589 未重启。
