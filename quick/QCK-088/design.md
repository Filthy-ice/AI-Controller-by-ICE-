Change: QCK-088
Version: v0.1
Spec-Hash: b7656e1cf22b38331472f561265b19984969c1f66661c3ba493b5f085eb34f01

# QCK-088 Design

## 实现与验证
- `crates/saobing-core/src/comfy.rs`：就绪提示去掉固定加载耗时；失败/关闭提示去掉 `~/comfy.log`、`~/comfy-start.sh` 等路径描述并改为通用“ComfyUI 日志/本软件启动”。
- `crates/saobing-app/src/lib.rs`、`crates/saobing-core/src/srv.rs`：引擎说明去掉固定 15.1GB/374MiB/11秒与个人目录作为提示；保留软件默认相对安装位置规则。
- `crates/saobing-core/src/novel/n03/n06/n08/n09/n14/n16/n17.rs`：任务进度去掉固定分钟/秒估算与特定模型名建议，8089 改为“编码服务”。
- `crates/saobing-app/app/app.js`：路径占位符从 `/home/...` 改为通用 `~/...`。
- 验证：复扫无固定显存/耗时/8089/个人路径用户提示；`node --check`、`cargo test --offline --workspace` 136 项通过；OCR 11 个改动文件已审；服务/界面重启，模型 PID 1036589 未重启。
