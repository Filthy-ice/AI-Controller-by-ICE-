Change: CHG-006
Version: v0.1
Spec-Hash: f352c4880ba60f1d885c313769900e93318f6079423b8d75a3c0979a133312c4

# CHG-006 Design

## REQ-001 实现与验证
- `app/app.js` 导入表单（`onNvNewImport` import 分支）加 `{key:'cont', label:'导入后续写：…', type:'check', value:true}`，args 传 `cont: f.cont`。
- `lib.rs` import 分支：`novel::novel_import(..., a["cont"].as_bool().unwrap_or(true))`。
- `n08.rs novel_import` 新增 `cont: bool` 尾参；调用 `_novel_import_memory(&name,&parts,progress,"",cont)`；n08:922 的 reread 路径传 `true`。
- `n06.rs _novel_memory_prompt(..., cont: bool)`：cont=false 时把导语改为“只反推已有长期记忆（不规划后续续写）”，并在尾部截掉 `【续写计划】…` 指令段；`_novel_import_memory(..., cont: bool)`：cont=false 时不走续写计划解析，改调 `novel_outline_set(name, Some(模板), None)` 写【全书计划】骨架（总章数：/结局：/分卷：+ 手动补法说明）。
- 验证：单测断言 cont false 的 prompt 不含【续写计划】、cont true 含；cargo test。

## REQ-002 实现与验证
- `n05.rs` 新增 `novel_plan_set_text_at(d, text)` / `novel_plan_set_text(name, text)`：读合并文本，用 `_outline_cut` 定位【章节计划】整段替换为新正文（无该段则插在【已写章节】前或末尾），写前留底 `回收站/修改前/记忆卡/章节计划.<ts>.md`，调 `novel_outline_write_at` 落盘。
- `lib.rs` novel_sync 新 op `plan_text_save` → `novel_plan_set_text`。
- `app/index.html` 章节计划工具栏加 `data-nvplan="full"` 按钮「写计划全文…」；`app/app.js` BTN_META 加 `nvplan:full`；`onNvPlanAct('full')`：formBox textarea 预填 `nvDetail.plan.plan` → `novel_sync plan_text_save` → `loadNovelDetail()`。
- 验证：n05 单测（临时目录：替换/插入【章节计划】并保留其它段）+ `node --check` + 实机目检。

## REQ-003 实现与验证
- 勾选续写路径只多了默认 true 的参数；`cargo test --offline --workspace` 回归。
