# QCK-085 · 模块提示改为按当前配置与状态说明

## 原始意图与来源
- 2026-12-17 用户：部分模块提示很奇怪，像把作者个人配置写死了（16 GB 显存、固定耗时、qwen-image 工作流、~/ComfyUI/output 等）；别人的配置和我的配置不一样，提示应通用/按实际状态说明。

## 目标与非目标
- 目标：ComfyUI 运行提示去掉固定 16 GB 显存、20～60 秒、qwen-image 8 步、~/ComfyUI/output 等个人环境假设，改为“就绪后自动开浏览器、选择已配置工作流、结果在 ComfyUI 输出目录、显存不足时提醒由用户决定是否停服务”；ComfyUI 显存提醒按实际 GPU 读数与运行服务列表生成，不写死 10GB/16GB；写作台提示支持本地/远程模型；安装向导下载按钮和添加模型提示去掉 ~/下载、/home/zhanghaobing 等个人路径；工具提示去掉 8089 端口、~/comfy-start.sh、固定耗时、特定 prefs/autostart 文件名等内部个人配置；style 编码器状态/错误文案去掉 8089 端口。
- 非目标：不改功能逻辑与端口/路径默认值本身；不改模型目录约定；不调用模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `index.html` 的 ComfyUI 说明、写作台提示、下载按钮文案改为通用；`app.js` 工具提示/状态/确认框去掉 8089、~/下载、个人示例路径、comfy-start 脚本与固定耗时；`lib.rs` ComfyUI 显存提醒按 `gpu::probe_quick()` 实际读数生成；`style.rs` 用户文案去掉 8089。 | index.html、app.js、lib.rs、style.rs，2026-12-17 |
| VERIFIED_CODE | `node --check app.js` 通过；`cargo test --offline --workspace` 通过；服务与界面已重启，模型 PID 1036589 未重启；复扫 UI 无个人路径/16GB/qwen-image/固定耗时提示。 | 2026-12-17 |

## 行为与验收
### REQ-001: ComfyUI 提示通用化
WHEN 查看 ComfyUI 页面提示或收到显存不足提醒 THEN 文案 SHALL 不写死显存容量、加载耗时、特定工作流名称或个人输出路径；显存提醒 SHALL 使用当前 GPU 读数和运行中的服务列表。
### REQ-002: 其他模块提示去个人化
WHEN 查看系统各模块按钮提示/确认框/占位符 THEN SHALL 不假设特定 8089 端口、个人下载目录、comfy-start 脚本或固定文件位置；使用通用/按配置说明；写作台提示 SHALL 说明支持本地/远程模型。
### REQ-003: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace`、服务/界面重启 SHALL 通过。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、检查、构建重启并推送；不调用模型。
## 时间估算
- 约 20 分钟。
