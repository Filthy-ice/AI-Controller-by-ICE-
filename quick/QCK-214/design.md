Change: QCK-214
Version: v0.1
Spec-Hash: d44e0155dd7f34cbd2af55c625fd2cd1723bfc0d7050e3ee4038e85f6e0d94a7

# QCK-214 · Design

## REQ-001 实现与验证
- `n14.rs`：草稿循环在 `round >= 1` 执行修改分支后记录日志并 `break cur`，直接采用修改后的草稿进入正文写作，不再下一轮复核。
- `app.js`：第二轮主按钮文案改为「按最优方式改完并写正文」，提示说明改完直接写正文不再弹第三次确认；保留「确认草稿，写正文」。
- 验证：`cargo test --offline --workspace` 通过；构建重启服务与界面。
