Change: CHG-026
Version: v0.1
Spec-Hash: 0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

# CHG-026 设计（实施镜像 .qwen-progress/chg026-written-plan.md 设计成稿）

镜像 n22 emotion_extract 提取范式做「已写章反推任务单」：机械拼接已写章分镜/摘要材料 → 模型输出标准「｜」任务单行（本地模型 JSON 不可靠既定纪律，不用 JSON）→ novel_task_parse 机械校验 → 受控补丁写进大纲【已写计划】段。语义判断交模型，代码只做机械拼接/解析/校验/落盘。覆盖导入收口自动＋旧书手动两个复发入口；n22/n23 不改（plan_sha 漂移自然重提）。

## REQ-001 实现与验证
crates/saobing-core/src/novel/n25.rs（novel.rs 照 n22/n23 挂载）：written_have 复用 emotion_have（正文文件最大章号）；written_chapter_nos=novel_chapters 章号文件集合升序。written_plan_material(name)：逐已写章 no<=have 拼材料——章名（_novel_storyboard_title）＋该章分镜文件场景表行（_novel_storyboard_find 读盘，只搬表格行与原话行，代码不解读正文）；无分镜退【已写章节】该章摘要行；有界：单章场景 ≤600 字＋总量 ≤1500 字（镜像 n04 QCK-238 已写计划截断口径），超出从最近章往前保留。written_plan_fingerprint(name)：sha1_hex8（have＋逐已写章分镜文件内容 sha＋摘要行），机械字段，不含计划行与 written 标记。written_plan_extract(name,force,progress,stop)：幂等门（见 REQ-002）→stop 取消→cur_port()==0 报无模型→render("written_plan_extract", name/material/plan_fmt)→chat_semantic_auto→逐行 novel_task_parse 校验（no∈1..=have 且 events 非空才算行，不合格行丢弃计数）→written_plan_apply→meta written_plan_sha＝指纹→act_log；落库前 progress<1.0。plan_fmt＝既有格式常量 NOVEL_PLAN_FMT 的【章节计划】任务单段原文机械切片。验证：Rust 测试 material/fingerprint/apply/幂等门。

## REQ-002 实现与验证
幂等门：非 force 且【已写计划】已覆盖全部已写章（novel_plan_rows 行集含每个已写章号且 events 非空）且 novel_meta written_plan_sha==当前指纹→跳过（返回真＋"已写章任务单与分镜一致，跳过提取"）；force=true 重建；门先于模型调用判断，绝不静默全书重提。验证：Rust 测试 幂等门三态（覆盖全＋指纹一致跳过／缺行放行／force 放行），port=0 夹具下跳过态不触网。

## REQ-003 实现与验证
crates/saobing-core/src/novel/n08/with_cast_in_import.rs finish_segmented_import：分镜补漏遍 novel_storyboard_decompose_book 之后、_timeline_import_tail 之前加一步 guarded_cast_step("已写章任务单反推", || written_plan_extract(name,false,adapt,stop))，复用本模块既有 guarded（panic/失败只记说明不阻断收口），断点 fp/.导入中照删；进度并入收口段 0.93-0.97 内细分（0.96+0.01*f），不新开端点。验证：Rust 源码守卫 include_str! 断言调用恰 1 处、位置在 decompose 后 _timeline_import_tail 前、包在 guarded_cast_step 内。

## REQ-004 实现与验证
crates/saobing-app/src/novel_ui.rs novel_job 加 "written_plan_extract" 分支（镜像 emotion_extract，novel::written_plan_extract(&name, a["force"].as_bool().unwrap_or(false), &mut prog, &stop)）。不加 novel_sync 写口。前端按钮/确认弹框/归档锁归 T-005（前端派）。验证：Rust 源码守卫断言 novel_ui.rs 分支存在且 force 透传。

## REQ-005 实现与验证
crates/saobing-core/src/prompts.rs PROMPTS 加 PromptSpec{id:"written_plan_extract", name:"已写章任务单反推", file:"written_plan_extract.md", category:"规划", role:"user", placeholders:["name","material","plan_fmt"], optional_placeholders:[], default_text:include_str!("prompt_defaults/written_plan_extract.md"), note 通用脱敏}。prompt_defaults/written_plan_extract.md：要求模型读材料逐已写章反推「第N章 名｜事件：1.…2.…｜情绪：1.…（逐场原话）｜钩子：…（章末原话）」每章恰一行、只输出任务单行不输出解释/JSON；示例只用脱敏夹具（人物甲/乙/丙、势力甲、物品甲、测试书甲、庚城）。验证：Rust 测试断言 spec 注册字段＋默认模板含三占位符＋夹具脱敏（无真实书名人名）。

## REQ-006 实现与验证
零改动口径：app.js 已写章节表两级来源、n22/n23 自动提取门、n14 写章注入均不动；written_plan_apply 受控补丁只写【已写计划】已写章行（同章旧行在【章节计划】则整行搬入【已写计划】并替换，镜像 QCK-238 段序语义），未写章行原样；备份走 _novel_bak（回收站/修改前/记忆卡/大纲.<ts>.md／章节计划.<ts>.md，不 rm）。验证：Rust 测试 apply 断言未写章行逐字不变、备份生成、不整表重写。

## REQ-007 实现与验证
Rust 守卫挂 n25.rs #[cfg(test)]（材料/指纹/幂等门/受控补丁/导入挂钩/parse 黄金/模板脱敏/job 分支七组）；node 守卫 app/tests/chg026-written-plan.test.mjs 归 T-006（前端派）；三套回归 cargo/node/fmt。验证：cargo test --offline --workspace＋cargo fmt --check --all 全绿；node 由前端派收口。

## 影响与回滚
涉及仓库 controller：新增 n25.rs＋prompt_defaults/written_plan_extract.md；改动 novel.rs（挂载）、n08/with_cast_in_import.rs（收口尾巴加一步）、prompts.rs（登记一行条目）、novel_ui.rs（job 分支一条）。数据影响：大纲【已写计划】段受控补丁（写前备份）。回滚条件：提取写坏【已写计划】→ 从 回收站/修改前/记忆卡 恢复 大纲.md/章节计划.md；挂钩异常不阻断收口（guarded），无需回滚。
