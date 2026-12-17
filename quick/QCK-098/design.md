Change: QCK-098
Version: v0.1
Spec-Hash: de4dd9ca9967bc46032187602e8bed430e78123c5c26341dc990a227921274a8

# QCK-098 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：设置弹框「目录」三个路径下分别加浅灰说明：配置目录（主题/自启/作品根目录/远程模型与密钥/模型缓存）、运行数据（日志/状态/CTX 档案/回收站留底）、下载目录（安装向导/组件下载默认位置）。
- `crates/saobing-app/app/style.css`：新增 `.dir-note`（11.5px、var(--faint)、行高 1.5），浅/深主题自动切换浅灰颜色。
- 验证：`node --check`、`cargo build --offline --workspace`、`cargo test --offline --workspace` 139 passed；OCR 2 个改动文件已审；重新构建并重启界面，模型 PID 1036589 保留。
