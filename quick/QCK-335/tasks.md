Change: QCK-335
Version: v0.1
Spec-Hash: c7f64b94ba5dcf20b9abf09e8255bf95998a6774d8f693c67e636d04548245ea

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 装备栏子标签与两级一页：index.html data-sub=slots＋app.js renderSlotsEditors（上半槽位定义表行内编辑＋cap 派生徽标＋exc 例外编辑，下半人物选择器＋占用格子三态弹层＋非槽位携带区＋老书空表态）＋style.css 配套 | controller | REQ-001
  Code/Test: crates/saobing-app/app/style.css
- [x] T-002 受控词表与手改优先＋后端预览通道最小增量：槽位名下拉不放手输＋手改行 man:true 随 cast_save slots 载荷写回；重提取走 novel_job kind cast_slots_reextract→差异文本＋slots_preview 弹层（确认合并随 cast_save 落盘清预览/取消 cast_slots_preview_drop 零写入）；后端增量＝slots.rs 预览写读删＋cast_view slots_preview 键＋lib.rs 路由与 cast_save 成功后清预览＋Rust 单测 | controller | REQ-002
  Code/Test: crates/saobing-app/src/lib.rs
- [x] T-003 跳转改造：人物行 data-itembag 改落装备栏选中人物＋物品页降二级入口＋格子物品名定位物品详情＋物品页占用人物回链，双向通 | controller | REQ-003
  Code/Test: crates/saobing-app/app/index.html
- [x] T-004 测试与回归：node 新增渲染/载荷/弹层/跳转断言 276 只增不减＋cargo 698/0/1 持平只增＋fmt 零＋build exit0，日志 /tmp/qck335-*.log，diff 落 /tmp/qck335-impl.diff | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/app.js
