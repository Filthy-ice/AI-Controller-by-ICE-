Change: QCK-093
Version: v0.1
Spec-Hash: 3bcce0e49abbd7ce2bfc957b319557a2a5e211d2bee2df2fef595faf3fdd4067

# QCK-093 Design

## 实现与验证
- `crates/saobing-app/app/dialog.js`：`updateFocusBtn` 按 `focusId` / `selectedId` / 中心人物输出三种按钮状态（「取消聚焦」network、「聚焦关系网」related、「聚焦」none）与提示；新增 `clearAll` 供按钮「取消聚焦」和双击空白共用，清除聚焦与选中；按钮点击按状态执行 关系网→失焦、人物相关边→关系网、失焦→默认中心人物关系网。
- 验证：无头三态交互测试通过；`node --check`、`cargo test --offline --workspace` 136 passed；OCR 1 个改动文件已审；重新构建并重启界面，服务保持 active，模型 PID 1036589 未重启。
