Change: QCK-064
Version: v0.1
Spec-Hash: bd4b88eb5e549d9a8d0666752a6329390dc6745343ac0990dcfec82ab568eb45

# QCK-064 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs`：`effective_think` 按调用方 `opts.think` 与模型档位决定 off/low/medium/high/auto；显式 false 发 `reasoning_effort=none`；`think_headroom` 为思考增加 4096/8192/16384 token 余量；`RemoteModel.max_out` 默认 16384 并作为输出预算（请求 max_tokens = max_out + 思考余量）；Anthropic/Gemini 同步使用。
- `crates/saobing-app/src/lib.rs`：remote_add 透传 max_out。
- `crates/saobing-app/app/app.js`：新增最大输出长度下拉（4K/8K/16K/32K/64K/128K 默认16K）、outLabel 格式化、远程表新增「最大输出」列；`index.html` 表头同步。
- 验证：`cargo test --offline --workspace` 131 项通过；用远程 D老师 完整导入测试书成功（261秒、记忆卡/蓝图/30章计划/关系表/文笔格式齐备），说明思考预算修复有效；模型 PID 1036589 未重启。
