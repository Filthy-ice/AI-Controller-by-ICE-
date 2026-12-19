Change: QCK-216
Version: v0.1
Spec-Hash: 3d676010a4eb0d707b63d46170dfa3617aca8aae50f73a71eb8220159e4439e5

# QCK-216 · Design

## REQ-001 实现与验证
- `logs.rs`：新增 `open_log_pair(path, truncate)` 返回同文件 stdout/stderr 两个追加句柄。
- `srv/lifecycle.rs`、`comfy.rs`、`opencode.rs`、`st.rs`：长期子进程改为 `Stdio::from(file)` 直接写日志文件，移除以 `Stdio::piped()` + `spawn_pump` 的日志泵。
- 验证：本地测试与编译通过。

## REQ-002 实现与验证
- 重启控制器加载新二进制；停止并重新启动 8083/8089 模型服务，检查 `/v1/chat/completions` 正常返回 HTTP/JSON，日志文件能继续更新。界面同步重启。
