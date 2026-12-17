# QCK-065 · 远程模型API Key加密存储与查看修改

## 原始意图与来源
- 2026-12-17 用户：当前 API Key 怎么存的；要求用对称或非对称加密，不要明文落盘，防止病毒拿到明文；在远程模型表增加一列显示中间带星号的 Key，并提供查看/修改按钮；不要读取/输出当前已有 Key 的值。

## 目标与非目标
- 目标：API Key 用 AES-256-GCM 加密后存为 `api_key_enc`（`enc:v1:<hex(12B nonce + ciphertext+tag)>`），不再写明文 `api_key`；随机 256-bit 主密钥存 `remote_models.key`（Unix 0600），`remote_models.json` 也设为 0600；已有明文 Key 由程序在加载时自动加密迁移（不在对话中读取/打印其值）；远程模型表新增 API Key 列显示中间星号掩码（如 `sk-****abcd`），操作列新增「查看 API Key」「修改 API Key」（删除仍在最后）；查看通过后端解密显示，修改通过 `remote_key_set` 加密覆盖；旧配置默认兼容；提供加密单测与 dummy key 冒烟。
- 非目标：不引入系统密钥环/主密码（当前环境无 secret-tool）；不在日志/快照/列表返回明文 Key；不改厂商请求协议。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 引入 `ring` AES_256_GCM：`protect_key/reveal_key/mask_key`、主密钥文件 0600、`RemoteModel.api_key` 仅内存/skip_serializing、`api_key_enc` 持久化、`list` 自动迁移明文并解密到内存、`key_get/key_set`；`lib.rs` 新增 `remote_key_get/remote_key_set`；`app.js/index.html` 远程表新增 API Key 列与查看/修改按钮 | Cargo.toml、Cargo.lock、remote.rs、lib.rs、app.js、index.html，2026-12-17 |
| VERIFIED_RUNTIME | 重建重启后仅用临时 dummy key 冒烟：加密保存、`remote_key_get` 还原 dummy、`remote_key_set` 覆盖、掩码显示、删除清理均通过；当前 D老师条目已自动迁移为 `api_key_enc`（旧 `api_key` 字段消失、enc 前缀正确），`remote_models.json` 与 `remote_models.key` 权限 0600；未读取/输出其 Key 值；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 132 项通过（含 crypto_roundtrip_and_mask 篡改测试） | 2026-12-17 |

## 行为与验收
### REQ-001: 加密落盘
WHEN 保存远程模型 THEN API Key SHALL 仅以 AES-256-GCM 密文写入 `api_key_enc`，明文 `api_key` SHALL NOT 出现在 `remote_models.json`；主密钥文件 SHALL 为 32 字节且权限 0600。
### REQ-002: 已有 Key 自动迁移
WHEN 加载包含旧明文 `api_key` 的配置 THEN 程序 SHALL 自动加密并改写为 `api_key_enc` 且移除明文，不在界面/日志/对话输出明文。
### REQ-003: 查看与修改界面
WHEN 查看远程模型表 THEN 显示掩码 Key 列（中间带星号）及查看/修改按钮；WHEN 点查看 THEN 解密展示当前 Key；WHEN 点修改 THEN 输入新 Key 后加密覆盖保存；删除按钮保持在操作列最后。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、dummy key 运行冒烟 SHALL 通过。

## 未决问题
- 本机无系统密钥环组件，主密钥保存在同用户 0600 文件；可防配置/备份泄露明文，但若恶意程序已取得用户完整文件读取权限，仍可能同时读取密钥文件（后续可接系统密钥环/主密码）。
## 允许动作与停止条件
- 本地修改与验证；不读取/输出当前真实 API Key。
## 时间估算
- 约 0.6 小时。
