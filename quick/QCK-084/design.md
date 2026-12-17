Change: QCK-084
Version: v0.1
Spec-Hash: 21357ca3c017dda83a7ee6f25f82c8741194f93158b0b75b4dfe9e142b512269

# QCK-084 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`castGraphSvg(src, centerName)` 以当前人物/人物表第一人为中心，收集配偶关系对象作为贴身中心环；其余人物按 BFS 关系跳数分环，环内按连到上一层的方位排序并选旋转角均匀落位；孤立人物并入最外环；连线按矩形边界裁剪并轻度弯曲，标签沿用避碰；调用处传入当前人物。
- `crates/saobing-app/app/style.css`：新增 `.cg-ring` 淡色虚线同心环。
- 验证：`node --check app.js` 通过；Node 验证当前人物表中心周国强 726×654、中心周强 931×920，12 人 0 重叠，多配偶合成用例可生成；服务/界面重启，模型 PID 1036589 未重启。
