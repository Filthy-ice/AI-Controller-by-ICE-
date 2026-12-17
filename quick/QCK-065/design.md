Change: QCK-065
Version: v0.1
Spec-Hash: f4ae8448246ce8792bb76f2c2f2df7b0c656a6edc5da431078cedbb7e9918d35

# QCK-065 Design

## 实现与验证
- `crates/saobing-core/Cargo.toml`：加入 `ring = "0.17.14"`（本地缓存可用，离线编译通过）。
- `crates/saobing-core/src/remote.rs`：AES-256-GCM `protect_key/reveal_key/mask_key`；主密钥 `remote_models.key` 32 字节 0600；`RemoteModel.api_key` 跳过序列化、`api_key_enc` 持久化；`list` 解密到内存并自动迁移旧明文；`save` 加密并设置配置 0600；`key_get/key_set` 支持查看/修改/清空。
- `crates/saobing-app/src/lib.rs`：dispatch 增加 `remote_key_get/remote_key_set`。
- `crates/saobing-app/app/index.html` + `app.js`：远程模型表新增 API Key 掩码列；操作列新增查看/修改按钮（删除保持最后）；查看弹框展示解密 Key，修改表单加密覆盖。
- 验证：`cargo test --offline --workspace` 132 项；dummy key 冒烟覆盖加密/查看/修改/删除；当前 D老师条目自动迁移为 `api_key_enc` 且权限 0600；未读取真实 Key。
