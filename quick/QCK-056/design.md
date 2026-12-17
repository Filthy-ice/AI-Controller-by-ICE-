Change: QCK-056
Version: v0.1
Spec-Hash: 5eb95c7e5531a2047c0da25fe9209cf8c69ce64df58e67b71d2756666e8db894

# QCK-056 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs`：新增 `CATALOG_PROVIDERS`（本软件厂商 -> models.dev 厂商键）；`catalog_models` 读取 24h 本地缓存，缺失/过期立即返回内置快照并在后台线程拉取 `https://models.dev/api.json` 刷新缓存；`models_catalog_fallback.json` 内置 12 厂商 627 个文本模型（可读名称/上下文/思考标记）；providers 上下文默认与档位更新（DeepSeek 默认 1M、档位含 1M，其余厂商补充 1M/256K 等）；内置模型列表更新为当前目录模型；curl 开启 compressed。
- `crates/saobing-app/src/lib.rs`：`remote_fetch_models` 不再强制要求 Key：已知厂商无 Key 直接返回目录；有 Key 拉实时列表并合并目录显示名/上下文；实时失败时提示原因并用目录兜底；自定义厂商仍走实时接口。
- 验证：`cargo test --offline --workspace` 131 项通过；本机 socket 移除缓存后 deepseek 无 Key 0.0s 返回目录（DeepSeek V4 Pro/Flash，ctx 1048576），snapshot 显示 deepseek ctx_default=1000000；模型 PID 1036589 未重启。
