Change: QCK-085
Version: v0.1
Spec-Hash: f5f5f46c427a85d2680a45c35997c22a6ecc3e85d01681206c69280a41270162

# QCK-085 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：ComfyUI 说明去掉 16 GB、20～60 秒、qwen-image、~/ComfyUI/output 等写死内容；写作台提示改为支持本地/远程模型；下载按钮文案改为下载到下载目录。
- `crates/saobing-app/app/app.js`：去掉工具提示/确认框/状态中的 8089、~/下载、个人示例路径、comfy-start 脚本与固定耗时。
- `crates/saobing-app/src/lib.rs`：ComfyUI 显存提醒按 `gpu::probe_quick()` 当前占用/总显存与运行服务列表生成。
- `crates/saobing-core/src/style.rs`：用户文案里的 8089 端口去掉，改为通用编码器描述。
- 验证：`node --check app.js`；`cargo test --offline --workspace` 136 项通过；服务/界面重启，模型 PID 1036589 未重启；复扫无硬编码个人配置提示。
