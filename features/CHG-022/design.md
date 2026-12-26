Change: CHG-022
Version: v0.1
Spec-Hash: 8d3d000154a713f560741e21e35d1a23b00ea2d5d5e23d00ce92d163d0b0c8a9

# CHG-022 · Design

按主会话实施单 .qwen-progress/chg022-prompt-selfservice.md 设计成稿 A-F 落地；行号以现树 grep 为准（基线 main HEAD=3529cd8）；与现树冲突时做最小机械调整语义不变，调整记入偏差。仓库=本仓（controller 指向同仓），分支 main。

## REQ-001 机制扩展（prompts.rs A1-A6/A9）
- A1 PromptSpec（现树 :6-13）在 placeholders 后增 `category: &'static str`、`role: &'static str`、`optional_placeholders: &'static [&'static str]`。
- A2 现有 6 条逐条补：plan_from_blueprint/plan_extend/plan_calibrate/detail_volume/detail_volume_confirmed → category="规划"，role="user"，optional_placeholders=&[]；write_chapter → category="正文"，role="user"，optional_placeholders=&[]（不动其条件块与占位符集）。
- A3 validate_template（现树 :311-346）：missing 检查仍对 spec.placeholders；unknown 检查改对 `allowed = placeholders ∪ optional_placeholders`。placeholder_tokens（:278）不动。
- A4 render（现树 :420-448）：替换循环改为先构 `names: Vec<&str> = placeholders ∪ optional_placeholders（去重保序）`，`for name in &names`。
- A5 list_files（现树 :362-396）json 增 `"category": sp.category, "role": sp.role`。
- A6 placeholder_desc（现树 :179-245）补三条："genre_line"＝本书题材/类型行（程序按书生成）、"requirements_ref"＝本书写作要求参照块（无要求时为空）、"material"＝全书逐章素材（程序喂入）；"name" 已有「书名」沿用。
- A9 新增 `pub fn preview(root,&id)->Result<Value,String>`（spec 未注册报「未注册的提示词」；每占位符（含可选，去重）填 `format!("【示例数据·{}】", placeholder_desc(name))` 调 render 返回 json{text,id,name}）与 `pub fn reset_file(root,&path)->Result<String,String>`（path_checked 后 create_dir_all(parent) 再 write default_text，返回含路径与 char 数的成功文案；不 rm）。

## REQ-002 foreshadow_ledger 注册与默认模板（prompts.rs A7 ＋ prompt_defaults/foreshadow_ledger.md）
- A7 PROMPTS 数组末尾追加 foreshadow_ledger 条目：id/name=伏笔清单整理/file=foreshadow_ledger.md/category=伏笔/role=user/placeholders=["genre_line","requirements_ref","name","material"]/optional=[]/default_text=include_str!("prompt_defaults/foreshadow_ledger.md")/note=整坨逐章素材交给模型整理伏笔清单；占位符由程序插入，必须保留。
- A8 新模板文件内容＝novel_ledger_cards.rs 现树 :9-18 format! 字面量按续行规则（`\`+换行+前导空白删除；`\n` 真换行）解析后逐字文本，`{}` 按序换 `{{genre_line}}{{requirements_ref}}`、`《{{name}}》`、末尾 `{{material}}`；首行无前置换行、末尾无换行。逐字节以 E2 黄金回归 oracle 为准。

## REQ-003 试点改线（novel/n08/novel_ledger_cards.rs B）
- B1 现树 :8-24 的 `let prompt = format!(...);` 整段替换为 `crate::prompts::render(&crate::novel::novel_root(), "foreshadow_ledger", &[("genre_line", genre_line_for(name)), ("requirements_ref", novel_requirements_ref_block(name)), ("name", name.to_string()), ("material", _novel_feed_material(material))])`（三函数现树实测均返回 String，name 为 &str 需 to_string；QCK-285 参照注释随 format! 移入测试）。chat_semantic_auto/解析/写盘/meta 逻辑一字不动。
- E2 黄金逐字节回归（放 prompts.rs tests）：oracle 函数逐字保留原 format! 字面量（g,r,n,m 四参）；tempdir root → ensure_defaults → render == golden，两组脱敏 vars（requirements_ref 空串 / 非空各一）。不等→修模板不改 oracle。
- E3 源码守卫测试（prompts.rs tests 内读 novel_ledger_cards.rs 源文件）：含 `prompts::render` 与 `"foreshadow_ledger"`，不含原 format! 主体串。

## REQ-004 RPC（novel_ui.rs C1 ＋ lib.rs C2）
- C1 novel_prompt_write（现树 :121-129）后加 novel_prompt_preview / novel_prompt_reset 两 pub(super) fn：各取 novel_prompt_root()，转调 saobing_core::prompts::preview/reset_file，preview 成功回 json{ok,text,name}，reset 成功 ok(m)，失败 fail(e)。fail/ok/json! 已在作用域（同文件既用）。
- C2 lib.rs dispatch（现树 :105-107 novel_prompt_* 三臂旁）加 "novel_prompt_preview" / "novel_prompt_reset" 两臂。
- prompts.rs tests 加 preview/reset 行为测试：preview 文本含示例标记且不含未替换 `{{`；reset 越界路径拒绝；reset 覆盖后文件内容＝default_text。

## REQ-005 面板骨架（app.js D ＋ dialog.js D3）
- D1 openNovelSkills（现树 :2433）：tableHtml thead（:2455）「类型」后插 `<th style="width:90px">类别</th>`；rowsFor 空态（:2454）colspan 5→6；rowOf（:2442-2448）类型 td 后插类别 td（it.category 或技能行「技能」）；顶部说明（:2456）追加「功能提示词按类别分组；编辑时可注入预览（示例数据）与恢复默认。」
- D2 openPromptEditor（现树 :2410-2431）：.prompt-editor div 加 `data-pid` / `data-ppath`；ph-head span 行右侧加 `[data-ppreview]`（ICONS.reread 复用「重读」图形，data-tip 注入预览说明）与 `[data-preset]`（ICONS.rebuild 复用）两 ibtn ibtn-sm 按钮；编辑器下方加隐藏 `[data-ppanel]` 只读预览面板（pre.mono，带「注入预览 · 示例数据」标题行与关闭钮）。
- D3 dialog.js prompt_edit 脚本（现树 :707-777）：容器取 data-pid/ppath；[data-ppreview] click → call('novel_prompt_preview',{id}) → 成功把 text 填入 data-ppanel 显示（面板含 name/示例标注），失败 emit('toast')；[data-preset] click → 二次点击确认式：第一次把按钮文案改「确认覆盖（当前 X 字 → 出厂默认）」并计时 5 秒（X＝ta.value.length），第二次执行 call('novel_prompt_reset',{path}) → ok 则重读 novel_prompt_read 回填 ta＋sync()＋emit toast，失败 emit toast。既有 chip/sync/ph_status/prompt_err 逻辑不动。
  - 适配说明：弹框为单实例（main.rs dialog_open 复用唯一 DIALOG 槽并关闭旧窗），编辑器之上再开嵌套只读 modal 会杀掉编辑器窗口丢失未存内容，故预览=编辑器内只读面板、确认=窗内二次点击算账式（dialog.js :345 既有先例）；行为意图不变。

## REQ-006 测试与门禁（E4/E5）
- E4 node 单测 crates/saobing-app/app/tests/chg022-prompt-selfservice.test.mjs：源码守卫——app.js 含类别列 th/data-pid/data-ppath/data-ppreview/data-preset/data-ppanel 与说明追加；dialog.js prompt_edit 含 novel_prompt_preview/novel_prompt_reset 调用与「确认覆盖」算账文案、二次点击后先 reset 再 read 回填顺序；空态 colspan="6"。
- E5 门禁：`cd crates/saobing-app/app && node --test tests/*.test.mjs`；`cargo test --offline --workspace`；`cargo fmt --check --all` 零漂移；日志落 /tmp/chg022-*.log。既有 tests 对 prompt/技能面板无硬断言冲突（实测 grep 后如命中则最小同步）。
