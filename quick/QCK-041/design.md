Change: QCK-041
Version: v0.1
Spec-Hash: bce537bb865c741b4e74a89c8b9276c88d0fe59b49cd865a126031db92196e08

# QCK-041 Design

## REQ-001 实现与验证
- `app.js`：ICONS 增加 `blueprint`（折页地图）、`plan_form`（表单）、`plan_full`（文稿）、`compress`（压缩横线+向内箭头）、`sessions_clear`（列表+叉）、`log_clear`（文档+叉）；重画 `root`（文件夹+向上箭头）、`snaps`（书签+横线）、`snap`（书签+加号）、`revert`（重置箭头+横线）。
- `BTN_META` 更新相应图标键；用脚本检查 index.html 静态按钮栏无重复图标。

## REQ-002 实现与验证
- `node --check`；`cargo test --offline --workspace`。
