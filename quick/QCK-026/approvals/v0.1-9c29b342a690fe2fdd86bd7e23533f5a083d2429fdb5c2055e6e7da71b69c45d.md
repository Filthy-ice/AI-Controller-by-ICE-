# QCK-026 · 人物表性别同步：写章提示词注入、写章更新前置补齐、导入持久化

## 原始意图与来源
- 2026-12-17 用户：“人物表性别加上了，现在这个东西导入/写章/注入提示词都同步了吗？还有照字面到底是干嘛的？”

## 目标与非目标
- 目标：性别字段在全链路同步：
  1. 写章/改章注入提示词的人物关系表块（cast_prompt_block）显示「性别：男/女」，且注入前用人物状态卡补空 sex（fill_sex）；
  2. 写章后人物表更新（novel_cast_update）在构建更新提示词前就先用人物状态卡补空 sex（旧表未落盘 sex 也能被模型看到并回写）；
  3. 导入建表（_with_cast_in_import）扫描成功后把人物状态卡里的性别补齐并持久化进人物表 JSON（原来只在 novel_cast_load 内存里补、没落盘）。
- 非目标：不改其它字段；不改「照字面」语义与 UI；不改模型提取规则。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cast_prompt_block` 当前只输出 年龄/身份 不输出性别，`novel_cast_block` 直接 load 未 fill_sex；`novel_cast_update` 的 base=load(…）未先补 sex（末尾才 fill 并保存）；`_with_cast_in_import` 的 style_cast_scan 成功后未把 fill_sex 结果落盘（`novel_cast_load` 只在内存补） | `cast.rs:2564-2576, 2636-2650, 3788-3793, 3818, 1121-1129`、`n08.rs:1049-1059`，2026-12-17 |
| VERIFIED_CODE | `fill_sex(cast,&state_txt)` 已有（按人物状态卡性别填表，内存）；`person` sex 已由 CHG-007 加入 schema；UI 已显示性别列 | `cast.rs:1091-1119`，2026-12-17 |

## 行为与验收
### REQ-001: 注入提示词带性别
WHEN 写章/改章构造人物关系表提示词块 THEN 使用人物状态卡补空 sex 后，每个被注入人物的行 SHALL 含「｜性别：男/女」（空则不写）。
### REQ-002: 写章更新前置补齐并回写
WHEN novel_cast_update 开始更新 THEN base 表 SHALL 先用人物状态卡补空 sex，再构建更新提示词；更新后保存（已含末尾 fill_sex_from_card）。
### REQ-003: 导入后性别落盘
WHEN 导入建表（style_cast_scan）成功 THEN 系统 SHALL 用人物状态卡补空 sex 并把表写回磁盘，导入后直接查看/下章注入都有性别。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（`node --check` + `cargo test` + 实机/单测）。
## 时间估算
- 约 0.4 小时。
