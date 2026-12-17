Change: QCK-095
Version: v0.1
Spec-Hash: 634bcd3e7e275ecf87bcbd175c75ce3fcf8ffb1bf16dcd0306aa834534d83672

# QCK-095 Design

## 实现与验证
- 新增 `crates/saobing-core/src/novel/n20.rs`：历史产物收集（`保存点/`、`回收站/`、`.写前/`、`*.bak`、根回收站同名旧书）、最小可逆 tar 读写、gzip 最高级压缩、归档清单与路径校验、归档标记 `.归档.json`、归档列表与回档解压；在 `novel.rs` 注册并导出模块，在 `rt.rs` 书目列表排除 `归档/` 并返回 `archived`。
- `crates/saobing-app/src/lib.rs`：`novel_sync` 新增归档/列表/回档分支并在归档时拦截同书正在跑的任务；非只读同步操作对已归档书返回锁定错误；`novel_job` 入口拦截已归档书；`novel_detail` 返回 `archived`。
- `crates/saobing-app/app/{index.html,app.js,dialog.js}`：作品栏新增「归档收官…」「归档列表…」，列表显示已归档徽标；详情页显示已归档并禁用修改按钮/输入（保留只读查看、导出、打开文件夹与归档列表）；归档列表弹框支持回档和打开归档文件夹。
- 验证：`cargo test --offline --workspace` 139 passed（含归档/回档与空历史归档单测）；`node --check`；OCR 8 个改动文件已审；重新构建并重启服务/界面，模型 PID 1036589 保持存活。
