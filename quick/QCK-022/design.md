Change: QCK-022
Version: v0.1
Spec-Hash: ca1e48f6364f364d9e3a0d5c55c36a0555d88ce3b4594f8c7d664958265d32ae

# QCK-022 Design

## REQ-001 实现与验证
- `dialog.js`：新增 `computeOutlineRows(startNo, total, rows)`（按顺序自动分配：用户结束章可用则用并夹紧；否则按剩余卷均分；最后一卷结束=total）、`outlineFormRead(body)`、`outlineFormPaint(body)`；`collect('outline_form')` 返回 `{total, ending, volumes:[{start,end,content}]}`；`runBuiltin('outline_form')` 绑定 input/change 重算、`#of-add` 加行、`.of-del` 删行（仅剩一行则清空）。
- `app.js`：`openOutlineForm()` 计算 startNo = 已写最大章号+1、defTotal、预填总章数/结局/现有分卷（来自 `novel_detail.plan_volumes`），组装表单 HTML 调 `modal('全书计划', …, script:'outline_form', collectKind:'outline_form')`；保存调 `novel_sync plan_full_save`。`onNvButton` 加 `plan_form` 分支；BTN_META 加 `nvact:plan_form`。
- `index.html` 大纲全文工具栏加 `data-nvact="plan_form"` 按钮「全书计划…」。
- `style.css` 加 `.of-vols-head/.of-vol/.of-range/.of-start/.of-end/.of-content` 及灰色占位样式。

## REQ-002 实现与验证
- `n04.rs` 新增 `novel_plan_volumes(name) -> Vec<Value>` 解析现有卷行（start/end/content）供表单预填。
- `n05.rs` 新增 `novel_plan_full_save_at/novel_plan_full_save`：生成规范【全书计划】段并替换整段（无则插到【章节计划】前/末尾），写前留底，走 `novel_outline_write_at`。
- `lib.rs` novel_detail 增 `plan_volumes`；novel_sync 增 `plan_full_save`（解析 total/ending/volumes 调 core）。
- 单测：`novel_plan_full_save_at` 替换【全书计划】保留其它段；`novel_plan_volumes` 解析；node 断言 dialog.js 有 computeOutlineRows。

## REQ-003 实现与验证
- `cargo test --offline --workspace` + `node --check app.js dialog.js`。
