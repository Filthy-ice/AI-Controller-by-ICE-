Change: QCK-330
Version: v0.1
Spec-Hash: ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 models_ui.rs 新增 model_remove（守卫顺序：目录前缀→is_file→分片展开纯函数 model_remove_group→在跑硬拦；hard 真删/默认挪 data_dir/回收站/模型/<ts>-<名>；目录不碰；成功后清 prefs 三处残留并计数；返回文案成稿逐字）＋lib.rs 分发加 model_remove 一行 | controller | REQ-001
  Code/Test: crates/saobing-app/src/models_ui.rs
- [x] T-002 app.js 行 ops 追加 ibtn-danger 移除按钮（data-row-remove、ICONS.del、tooltip 成稿）＋bindModelRowHandlers 新增处理器（在跑 toast 拦、confirmDeleteBox('移除模型') 取 {hard}、call model_remove、成功刷新）；表格列结构与 colspan=9 不动，零新增弹框字段 | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 守卫测试：Rust model_remove_group tempdir 测试（分片成套不含单文件与目录、单文件只列自己）＋候选键生成测试；node 新建 tests/qck330-model-remove.test.mjs 断言前后端关键串；回归 cargo 665/0/1 只增、fmt 零、node 260 只增、build exit0，日志 /tmp/qck330-*.log | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/tests/qck330-model-remove.test.mjs
