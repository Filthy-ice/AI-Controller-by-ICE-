Change: QCK-179
Version: v0.1
Spec-Hash: a3337f70866499fbcd04cebbc46a648159f2806ee4359eaf765a3e1bb7d01cc0

# QCK-179 Design

## 实现与验证
- `index.html`：移除作品列表顶部 `data-nv="delete"` 按钮；操作列宽度 96→128px。
- `app.js`：书目行操作列新增 `data-book-del` 图标按钮，点击选中该行并调用原删除流程（回收站确认与删除接口不变）；导出/进入/删除并排。
- 验证：`node --check app.js` 通过；构建并重启桌面界面，服务与模型进程保持运行。
