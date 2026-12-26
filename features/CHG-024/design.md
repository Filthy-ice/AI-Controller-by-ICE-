Change: CHG-024
Version: v0.1
Spec-Hash: 634e795260feda5439da37ccb73982b27f6d2dafe80e984628edd1989ee1a3a9

# CHG-024 设计（实施镜像 .qwen-progress/chg024-power-system.md 设计成稿）

模块镜像 n22 情感线骨架：单源 实力体系.json、normalize 机械规则、save 备份不 rm、view 读取时派生、提取作业幂等门、arc_block 写章注入。语义评定（维度类型/dual/实力/势力组合/未揭示推断/变化/表达措辞）全交模型，代码只做机械规则。

## REQ-001 实现与验证
crates/saobing-core/src/novel/n23.rs：POWER_FILE="实力体系.json"；power_normalize 对 dimensions 做 id 补全（D1..）、name 去重唯一（重名并入首个 id）、dual 规范为布尔（字符串"true/是/1"视为真，缺省假）；单值维度（dual=false）把该维度 values[].hidden 剔除。无任何题材/维度名特例分支。验证：Rust 测试 实力体系normaliz维度与单值剔除 断言 hidden 剔除/重名并入/无特例表。

## REQ-002 实现与验证
chars[]/factions[] 以标准名（非空 trim）为键存名引用，不复制人物/势力档案；values[].dim 必须存在于 dimensions，否则该条丢弃并 act_log；hidden 仅 dual 保留。势力 values[].known[] 的 type 规范到枚举 人物|底蕴|关系|物品|持有者（不合规值丢弃该分量）；unrevealed 规范为 {exists:bool,note,confidence}，缺省 exists=false 结构仍在（未揭示与否由模型标注，代码不填总数、无求和臆造逻辑）。验证：Rust 测试 实力体系normaliz引用与势力结构。

## REQ-003 实现与验证
power_load/power_load_at/power_path/power_empty；power_save 先备份旧文件到 回收站/修改前/实力体系/<ts>.json（写拷贝不 rm 原文件），再 normalize 落盘并写 novel_meta power_sha=sha1_hex8(文件)；power_have=novel_chapters→novel_chapter_no max；power_view 读取时派生：changes lit⟺anchor<=have、locked=!lit、current=该实体该 dim anchor<=have 的最后一条 change；dims/known/unrevealed 原样透传；view 不写盘。验证：Rust 测试 实力体系保存备份与meta指纹、派生点亮与have。

## REQ-004 实现与验证
power_plan_fingerprint（计划行 no/title/events/mood/moods/hook，不含 written）＋power_plan_material（维度清单＋计划行材料）。power_extract(name,force,progress,stop)：幂等门——非 force 且文件存在且 meta power_plan_sha==当前指纹→跳过；force=true 重建。先校验 dimensions 非空（空→报错"先定义维度"）。模型 JSON→power_apply_model_json：抠 JSON→normalize→与现文件受控合并（dimensions 保留作者确认版；chars/factions 按名补丁、模型未提及实体保留；changes 里模型输出并入且现文件 source=plan 条目不被模型丢失）→save→写 power_plan_sha。power_dimensions(name,force,progress,stop,confirm)：模型按题材＋设定卡＋计划提议 dimensions→确认回调（作者弹窗）→落盘＋meta dimensions_sha；confirm=None 直接采用（兼容/测试）；非 force 且已有维度→跳过。提示词外置：prompts.rs 注册 power_extract/power_dimensions（category=实力,role=user,placeholders name+material）；默认模板 prompt_defaults/power_extract.md、power_dimensions.md 纯夹具脱敏（人物甲/乙/丙、势力甲、物品甲、测试书甲、庚城），只写通用判定规则，无真实书名/人名/剧情、无特例清单。验证：Rust 测试 实力提取幂等门与模型JSON落地、维度提议与确认落盘；prompts.rs 注册守卫测试。

## REQ-005 实现与验证
plan 行 schema 不改（n05/plan_rows.rs 字段原样）。计划生成/补齐提示词产出实力变化：plan_from_blueprint 与 plan_extend 各加可选占位 {{power_plan}}（n23::power_plan_rule：有 dimensions 时注入「把本章实力升降以（实力：实体｜维度｜升|降｜幅度｜原因｜表达）并入该章事件」规则＋维度清单；无维度→空串，模型自然不产）。该规则随事件文本走既有保存管道（事件是计划行自由文本，非新字段），power_extract 材料含事件原文，模型据此落 changes source=plan。power_arc_block(name,n)：每实体每 dim 取 anchor<=n 最后 change 为当前、anchor>n 第一 change 为锁定方向，附维度 expr 措辞规则；无维度/无变化→空串。n14.rs write_chapter_impl：emotion_blk 后加 power_blk=n23::power_arc_block(name,n)；optional_placeholders 追加 "power_arc"（emotion_arc 后）；正文 {{emotion_arc}} 后 {{power_arc}}；prompts.rs write_chapter optional_placeholders 同步＋placeholder_desc 加 power_plan/power_arc；n22 基线守卫测试同步两行插入口径，write_chapter.baseline.txt 保持 emotion 前基线不动。验证：Rust 测试 实力注入块三态；黄金守卫 写章模板加实力占位后其余字节不动（baseline＋emotion＋power 两行插入等价）。

## REQ-006 实现与验证
后端侧（本票）：novel_ui.rs novel_detail 聚合加 "power":novel::power_view(name)；novel_sync 白名单加 "power_get"，分支 power_get→power_view、power_save→novel::power_save(p["power"])；novel_job 分支 power_extract（args.force）、power_dimensions（args.force＋ask_power_dimensions 确认回调，镜像 ask_style）；lib.rs 零改动（n22:: 先例走 novel:: 重导出，novel.rs 在 n22 后加 pub mod n23; pub use n23::*;）。前端侧（T-007/008，串行于 QCK-308 后）：data-sub="power" 子页签＋#pw-* 语义变量＋维度配置＋表里双列表＋势力 known/unrevealed 视图＋变化时间线三态＋行编辑＋savePowerTab＋自动提取一次守卫＋applyNvArchiveLock data-nvpw＋localStorage＋BTN_META nvpw 图标化；node chg024-power-system.test.mjs 纯函数与源码守卫。验证：node 守卫断言 RPC/子页签/BTN_META 接线；回归 cargo test/node --test/cargo fmt 三套全绿。
