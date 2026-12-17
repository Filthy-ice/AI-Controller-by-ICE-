Change: QCK-038
Version: v0.1
Spec-Hash: 31328a4e0052f8c9cf13673252d57ed9b08ed251cb84f4cab025a0da669554d8

# QCK-038 Design

## REQ-001/002 实现与验证
- `n05.rs::novel_plan_rows` 返回全部计划行，不再截断 400。
- `lib.rs::novel_detail` 按当前已写章号窗口截取 200–400 行返回 `{rows,total,start,limit}`；`app.js` 适配对象结构并在计划说明显示窗口范围。
- `n06.rs::novel_extend_outline`：`章节计划` 提示只带最近 30 行；`n04.rs::novel_calibrate_plan`：未来计划最多 60 行；其它提示继续使用最近已写行切片。
## REQ-003 实现与验证
- `n06.rs`：新增 `摘要归档.md` 路径/读取/最近块注入；`novel_archive_maybe(name, n, progress)` 当 `n % 25 == 0` 时取该块 `大纲.md【已写章节】` 摘要，模型压成 160 字内一条 `第X-Y章｜...` 追加（去重）。`n18::_novel_update_memory` 末尾每 25 章触发；`n06` 续排/蓝图建计划、`n05` 细化本卷、`n14` 写章注入最近阶段摘要块。
## REQ-004 实现与验证
- 蓝图导入/新书格式与模板提示词新增无限流/副本按世界写规则、人物、任务、时间跨度、收获和收束。
## REQ-005 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。
