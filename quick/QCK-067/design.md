Change: QCK-067
Version: v0.1
Spec-Hash: 5254839f5945c87d7787ffd2292c302fb35bfc63e5d2de3f48b792e871371bfc

# QCK-067 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs`：RemoteModel 增加 think_level；think_set(on/level) 分离保存开关与强度；ctx_set/max_out_set/test_draft；list_ui 返回 think_on/think_level。
- `crates/saobing-app/src/lib.rs`：REMOTE_REACH 内存表与 remote_test_all 启动异步测试；snapshot 合并 reachable/reach_text/reach_msg；新 dispatch：remote_ctx_set/remote_max_out_set/remote_test_draft/remote_test_all；remote_add 与 remote_key_set 支持 pre_tested 跳过重复测试并更新可达状态。
- `crates/saobing-app/src/main.rs`：服务启动 2 秒后触发 remote_test_all。
- `crates/saobing-app/app/app.js`：远程表内联上下文/最大输出下拉、思考开关、思考强度下拉、状态可达/不可达（移除接口地址列）；修改 Key 弹框改为测试门禁自定义弹框；添加弹框增加测试连接按钮与门禁。
- `dialog.js`：remote_model 与 remote_key_edit 脚本实现测试按钮/绿色失败提示/确定按钮禁用与输入变更失效。
- 验证：`cargo test --offline --workspace` 132 项；mock 冒烟覆盖 draft 测试、添加、开关/强度、ctx/max_out 更新、可达状态；D老师启动测试显示可达；模型 PID 1036589 未重启。
