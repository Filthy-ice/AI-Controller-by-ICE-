# QCK-067 · 远程模型思考开关/强度分离、确认前测通、列表可调与启动可达状态

## 原始意图与来源
- 2026-12-17 用户：思考开关和思考强度要分开（开关用开关样式、强度用下拉）；添加模型/填 API Key 界面要先测试连通性，绿色通过后确定按钮才可用，否则置灰；远程列表里上下文和最大输出要能调整；接口地址不展示；状态改为启动时测试所有远程模型，显示可达/不可达。

## 目标与非目标
- 目标：RemoteModel 增加 think_level（auto/low/medium/high），思考开关与强度独立保存；远程列表列改为 显示名称/模型 ID/厂商/上下文长度(下拉)/最大输出(下拉)/思考(开关)/思考强度(下拉)/状态(可达/不可达/测试中)/API Key/操作；移除接口地址列；新增 remote_ctx_set/remote_max_out_set/remote_think_set(on/level)；添加模型与修改 Key 弹框加「测试连接」按钮，测试通过才启用确定，任何输入变化重新变灰；status 由服务启动后异步测试所有远程模型并写入内存状态，snapshot 返回 reachable/reach_text/reach_msg；添加/改 Key 时预测试通过则跳过重复测试并更新可达状态；测试连接可选图片按钮保留。
- 非目标：不改本地模型；不读/打印真实 API Key；不把上下文/输出调整放到新弹框。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 增加 think_level 与 normalize/effective 逻辑、think_set(on/level)/ctx_set/max_out_set/test_draft；`lib.rs` 增加 remote_test_all 启动异步测试、REMOTE_REACH 状态、snapshot 附带可达字段、dispatch 新命令、pre_tested 逻辑；`main.rs` 服务启动 2 秒后触发 remote_test_all；`app.js/dialog.js/index.html/style.css` 列表控件、开关/下拉、测试门禁、Key 修改弹框 | remote.rs、lib.rs、main.rs、app.js、dialog.js、index.html、style.css，2026-12-17 |
| VERIFIED_RUNTIME | 本地 mock 冒烟（无真实 token）：remote_test_draft 成功；remote_add（think off/level low）成功；列表初始 think_on=false/level=low；think on→low、level=high、off 保留 high；ctx 200000、max_out 32768 更新成功；test 后状态可达；D老师启动测试显示可达（think_on=true, level=medium）；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 132 项通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 思考开关与强度分离
WHEN 显示远程模型表 THEN 思考列 SHALL 为开关、思考强度列 SHALL 为下拉；开关关闭 SHALL 保存 off 且保留强度；重新开启 SHALL 使用所选强度。
### REQ-002: 确认前测试门禁
WHEN 添加远程模型或修改 API Key THEN 弹框 SHALL 提供测试连接；测试成功 SHALL 显示绿色并启用确定按钮；失败或输入变化 SHALL 显示失败/重置并置灰确定按钮。
### REQ-003: 列表内联调整与精简列
WHEN 在远程列表修改上下文长度或最大输出 THEN SHALL 立即保存生效；列表 SHALL NOT 显示接口地址列。
### REQ-004: 启动可达性状态
WHEN 软件服务启动 THEN SHALL 异步测试所有远程模型连通性；状态列 SHALL 显示 可达/不可达（测试中显示测试中），悬停显示测试信息。
### REQ-005: 回归
WHEN 验证 THEN `cargo test --offline --workspace` 与本地 mock 冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；连通性测试用本地 mock，不花真实 token。
## 时间估算
- 约 0.7 小时。
