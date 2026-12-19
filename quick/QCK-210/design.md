Change: QCK-210
Version: v0.1
Spec-Hash: 0f9e3d8d5785685b0f01ea4dda00c3c8e0db7c4d7adf16df4b17c4220398b250

# QCK-210 · Design

## REQ-001 实现与验证
- `style.css`：年份输入 `flex:1 1 36px; width:auto; min-width:36px`，日输入固定 34px；故事日单元格布局自适应。
- `index.html`：故事日表头加 `data-min` 初始最小宽度。
- `app.js`：`setupTableResize` 支持 `data-min` 最小列宽，均分时先扣最小宽度再均分剩余；拖动夹紧、历史列宽也补足最小宽度；`renderTimelineTab` 按最大年份位数更新最小宽度，变化时重建列宽分配。

## REQ-002 实现与验证
- `style.css`：时间线表头全部居中；时段输入居中；操作列与按钮组居中；序号/锁定沿用已有居中样式。
- 验证：`node --check` 与本地构建通过；重启界面加载新样式和列宽逻辑。
