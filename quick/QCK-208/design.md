Change: QCK-208
Version: v0.1
Spec-Hash: 3c7be2514c9335144beb566c1687629e0dd24d855973b560fc7fe02e1a12844d

# QCK-208 · Design

## REQ-001 实现与验证
- `app.js`：表格故事日列改为 `data-tlf="year"` 与 `data-tlf="doy"` 两个输入框；`collectTimelineRows` 用 `(year-1)*365+doy` 换算 `day`，并将该年第几天夹在 1～365；整行编辑弹框同步改为第几年/该年第几天输入并换算保存。
- `index.html`：表头改为「故事日（年/日）」并加宽列。
- `style.css`：增加年/日输入组紧凑布局；保留单元格悬停显示合计天数。
- 验证：本地构建检查通过；重启界面加载新表格和弹框。
