Change: QCK-032
Version: v0.1
Spec-Hash: a268b8a303b7892ea282bc2e58f996715ae37f62d40eac9b9db062c208afb490

# QCK-032 · Design

## REQ 实现与验证
## REQ-001 实现与验证
- `n02.rs`：`NOVEL_TASK_MOOD_CHARS` 14→100，新增 `NOVEL_MOOD_FORMAT_RULE/EXAMPLE`；`novel_task_parse`/`novel_mood_split`/`novel_task_line`/`novel_mood_join` 保留多人箭头文本；新增 `mood_transition_tests` 单测。

## REQ-002 实现与验证
- 提示词更新：`n01.rs` 开书格式、`n03.rs` 排任务单/novel_mood_ask、`n04.rs` 校准、`n05.rs` 细化本卷/补问/重写/校验阈值、`n06.rs` 导入续写与大纲格式、`n14.rs` 任务单错误格式、`n16.rs` 验收提示；`app.js` 计划表把情绪按编号拆行并用 `<br>` 展示。

## REQ-003 实现与验证
- `n11.rs`：`NOVEL_STORYBOARD_HEADER` 改为「人物情绪变化（谁：起→终）」；新增 `storyboard_emotions_norm/from_row/first_emotion`；两路分镜 prompt 输出 `emotions`；`_novel_storyboard_parse_table`/`_table`/`_check`/`_check_text`/`block` 读取兼容旧字段；`storyboard_json_array` 容错解析；`n14.rs` 写场优先取 `emotions`；`n12.rs`/`n17.rs` 场景检查/报告兼容；新增 `storyboard_emotion_tests`。

## REQ-004 实现与验证
- `cargo test --offline --workspace`（126 项）；真实测试书细化章节与第 6 章重算分镜检查新格式落地。

## 影响与回滚
- 涉及仓库：`controller`；改动集中在 `crates/saobing-core`、`crates/saobing-app` 与 SDD 记录。回滚方式：Git 回退本次提交即可；不改变外部服务配置与用户数据格式的向后兼容读取。
