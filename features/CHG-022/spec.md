# CHG-022 · 提示词外置机制扩展与自助面板骨架（伏笔清单试点）

## 原始意图与来源
- 用户开源硬要求原话：「我们这是开源项目，可调节性，可扩展性，模块化现在都要考虑的。」「不能让用户安装后，还要用 agent 去操作调试，有问题。」
- 主会话提出第一批口径（支柱 A：提示词外置机制扩展＋自助面板骨架＋伏笔类试点），用户原话「可以」批准。
- 实施单成稿：.qwen-progress/chg022-prompt-selfservice.md（设计成稿 A-F，权威）；架构总稿 docs/design-selfservice-architecture.md（PROPOSAL，本票只做第一批）。
- 试点收口：伏笔类先外置最自包含的一条 novel_ledger_cards（伏笔清单整理，crates/saobing-core/src/novel/n08/novel_ledger_cards.rs 现树 :8-24）；extract/foreshadow_update/复核/未回收节放后续伏笔子批。

## 目标与非目标
- 目标：
  1. PromptSpec 机制扩展：category / role / optional_placeholders 三字段；validate 必需/可选两档；render 替换循环并入可选占位符；list_files 输出带类别与角色；
  2. 新注册提示词 foreshadow_ledger（伏笔清单整理）＋出厂默认模板，占位符 genre_line / requirements_ref / name / material 全必填；
  3. novel_ledger_cards 调用点改走 prompts::render，默认模板与原 format! 字面量逐字节等价（黄金回归）；
  4. 新 RPC novel_prompt_preview（脱敏示例数据注入预览）/ novel_prompt_reset（出厂默认覆盖，先算账再覆盖，不删除文件）；
  5. 自助面板骨架：Skill/提示词表加「类别」列；提示词编辑器加「注入预览」「恢复默认」入口（弹框单实例架构下预览为编辑器内只读面板，恢复默认为二次点击算账确认）。
- 非目标：不改 write_chapter 条件块逻辑（只补字段保编译，sys 角色登记与条件块推广留后续批）；不碰其他伏笔链路（extract/update/复核/未回收节）；不碰关系图/模块化/回收站（支柱 B/C 另批）；不做真实数据预览与试跑（二期）；不部署、不重启。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 基线 HEAD=3529cd8；PromptSpec/validate_template/render/list_files/placeholder_desc 现树 prompts.rs :6/:311/:420/:362/:179 | 2026-12-26 实测 |
| FACT | novel_ledger_cards 原 format! 字面量现树 :8-24；genre_line_for→String（n08.rs:141）、novel_requirements_ref_block→String（n06/novel_archive_path.rs:365）、_novel_feed_material→String（n07.rs:1006）、novel_root→PathBuf（novel/rt.rs:58） | 现树 grep |
| FACT | crate::prompts::render 已有既有调用先例（n14.rs:698、n04.rs:472 等）；prompts 为 pub mod（lib.rs:15） | 现树 |
| FACT | novel_prompt_list/read/write 现树 novel_ui.rs :107-129、lib.rs dispatch :105-107；ok/fail/json! 已在 novel_ui.rs 作用域 | 现树 |
| FACT | 弹框为单实例架构：dialog_open 关闭旧弹框并复用唯一 DIALOG 槽（main.rs :25/:119-123）；dialog 页脚本无 app.js modal/confirmBox，既有窗内确认先例为二次点击式（dialog.js :345） | 现树 |
| FACT | 开放面板表 openNovelSkills 现树 app.js :2433-2469（空态 colspan=5，thead 五列）；openPromptEditor 现树 :2410-2431；prompt_edit 脚本现树 dialog.js :707-777 | 现树 |
| ASSUMPTION | 默认模板转录与原 format! 逐字节一致由黄金回归测试把关；不等以 oracle 为准修模板 | 实施单 E2 判定口径 |

## 行为与验收
### REQ-001: PromptSpec 机制扩展（category/role/optional_placeholders）
WHEN 代码读取任一 PROMPTS 条目 THEN 系统 SHALL 提供 category、role（本批全 "user"）、optional_placeholders（本批全空）三字段；现有 6 条按成稿补：plan_from_blueprint/plan_extend/plan_calibrate/detail_volume/detail_volume_confirmed category="规划"，write_chapter category="正文"。
WHEN validate_template 校验模板 THEN 必需占位符＝placeholders（缺席报「缺少必需占位符」）；允许集＝placeholders ∪ optional_placeholders（未定义检查对着允许集，可选占位符出现合法，缺席不报错）。
WHEN render 替换占位符 THEN 替换循环 SHALL 遍历 placeholders ∪ optional_placeholders（去重保序），可选占位符未喂值填空串；本批全必填行为与既有一致。
WHEN list_files 输出 THEN 每条 json SHALL 增 "category" 与 "role" 字段，其余字段不动。
验收：既有 defaults_validate_placeholders / every_placeholder_has_description 自动覆盖新条目；新增 optional_placeholder_rules 单测（必需缺席报错/可选缺席通过/未定义报错/可选出现合法）；cargo 全量回归绿。

### REQ-002: foreshadow_ledger 注册与默认模板逐字节等价
WHEN 用户打开软件级提示词列表 THEN 系统 SHALL 列出「伏笔清单整理」（id=foreshadow_ledger，file=foreshadow_ledger.md，类别=伏笔，role=user，占位符 genre_line/requirements_ref/name/material 全必填，note＝整坨逐章素材交给模型整理伏笔清单；占位符由程序插入，必须保留）。
WHEN ensure_defaults THEN 本地与远程两个文件均按 prompt_defaults/foreshadow_ledger.md 出厂内容写出。
WHEN 渲染 foreshadow_ledger（默认模板、同一组变量）THEN 输出 SHALL 与原 novel_ledger_cards.rs format! 字面量逐字节相等（黄金回归 oracle，req_ref 空/非空两组脱敏变量）。
WHEN 占位符查释义 THEN placeholder_desc SHALL 覆盖 genre_line/requirements_ref/material/name（name 沿用「书名」）。
验收：黄金逐字节回归测试（assert_eq，不等则修模板不改 oracle）；prompts tests 全绿。

### REQ-003: novel_ledger_cards 试点改走 prompts::render
WHEN novel_ledger_cards 构造伏笔清单提示词 THEN 系统 SHALL 调用 crate::prompts::render(novel_root, "foreshadow_ledger", [genre_line, requirements_ref, name, material])，其余（chat_semantic_auto/解析/写盘/meta 记录）逻辑与文案一字不动。
验收：源码守卫测试——调用点含 prompts::render 与 "foreshadow_ledger"、不含原 format! 主体；REQ-002 黄金回归证明行为等价；cargo 全量回归绿。

### REQ-004: 注入预览与恢复默认 RPC
WHEN 前端调 novel_prompt_preview {id} THEN 系统 SHALL 用脱敏示例数据（每占位符填「【示例数据·释义】」，不含真实书名/人名/情节，不碰书稿、不调模型）渲染当前模板并返回 {ok,text,name}；未注册 id 返回失败「未注册的提示词」。
WHEN 前端调 novel_prompt_reset {path} THEN 系统 SHALL 经 path_checked 校验后用出厂 default_text 覆盖该文件（先建目录后写入；不删除文件、不 rm），返回成功消息含路径与字数；越界路径/未注册文件返回失败。
验收：prompts.rs preview/reset_file 单测（脱敏变量渲染、reset 后文件＝default_text、越界拒绝）；cargo 全量回归绿。

### REQ-005: 自助面板骨架（类别列＋预览/恢复默认入口）
WHEN 用户打开 Skill/提示词面板 THEN 表格 SHALL 增「类别」列（类型后；技能行显示「技能」，功能提示词行显示后端 category；空态 colspan 5→6），顶部说明追加类别/预览/恢复默认指引一句。
WHEN 用户打开功能提示词编辑器 THEN 容器 SHALL 带 data-pid/data-ppath；占位符状态行右侧 SHALL 有「注入预览」「恢复默认」两个既有图标体系内的小按钮。
WHEN 点击注入预览 THEN 系统 SHALL 调 novel_prompt_preview 并在编辑器内只读面板展示返回 text（标题含「注入预览」与示例数据标注）；失败给提示。
WHEN 点击恢复默认 THEN 系统 SHALL 先算账（当前字数 → 出厂默认）并二次点击确认，确认后调 novel_prompt_reset，成功重读 novel_prompt_read 回填编辑框并提示；既有占位符 chip 插入/隐藏/校验逻辑（ph_status/prompt_err）不动。
验收：node 源码守卫单测（app.js 类别列/data-pid/data-ppreview/data-preset；dialog.js prompt_edit 含 novel_prompt_preview/novel_prompt_reset 调用与算账文案）全绿。

### REQ-006: 回归与门禁
WHEN 提交本票 THEN cargo test --offline --workspace SHALL 全绿（基线 563+12 passed 持平＋本票新增）、cargo fmt --check 零漂移、node --test（v24 glob）全绿、./sdd validate CHG-022 通过。
验收：三条命令实际输出落证据。

## 未决问题
无。弹框单实例架构（dialog_open 复用唯一槽并关闭旧窗）使编辑器之上再开嵌套只读 modal 不可行，预览改为编辑器内只读面板、恢复默认确认改为既有窗内二次点击算账式——交互形态最小适配，行为意图（脱敏预览、先算账再覆盖不删除）不变，记入实施偏差回报。

## 允许动作与停止条件
批准仅允许本地实现与验证（cargo --offline、node --test、本仓账本）。不部署、不重启服务、不碰 8083/8089 模型进程、不读真实书稿、不打印 key/env。只动 prompts.rs / prompt_defaults/foreshadow_ledger.md / novel_ledger_cards.rs / novel_ui.rs / lib.rs / app.js / dialog.js / 测试 / 本票账本；超出即停。设计成稿与现树冲突时做最小机械调整且语义不变，调整记入偏差回报；黄金回归以 oracle 为准修模板；外部契约推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 1 小时（prompts.rs 机制＋模板转录＋试点改线＋两 RPC＋前端两处）；验证 0.7 小时（黄金回归＋node＋cargo 全量约数分钟＋账本）。
