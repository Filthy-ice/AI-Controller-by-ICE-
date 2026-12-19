Change: QCK-206
Version: v0.1
Spec-Hash: 2b46120dd3b451f75e2eccdd6ad4169adef07fd3747568ce6dec41c5dd5d2d1b

# QCK-206 · Design

## REQ-001 实现与验证
- `style.css`：`#tl-table td` 改为 `vertical-align: top`；`.tl-seq` 使用与输入框一致的 `line-height: 28px`；锁定列 `.ctr` 增加顶部内边距保持复选框居中。
- 验证：本地编译检查通过；构建并重启界面加载新样式。
