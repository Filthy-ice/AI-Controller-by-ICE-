Change: QCK-069
Version: v0.1
Spec-Hash: c3a97dd8d6fbaf8a02f124aa191aebae2b7586daaa4e9698eacf0b31116dcc50

# QCK-069 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：API Key 列移除单独的查看按钮，仅保留一个查看/修改图标；点击读取 remote_key_get 后打开合并弹框（textarea 预填当前 Key），修改走原有 remote_key_edit 测试门禁与 remote_key_set(pre_tested)。
- `dialog.js`：合并弹框提示「只查看可直接关闭；修改后先测试连接，通过后才能点确定」。
- 验证：`node --check app.js/dialog.js`；重建重启界面；模型 PID 1036589 未重启。
