Change: QCK-234
Version: v0.1
Spec-Hash: e94bce7c7a9a35476622f03e38d1a29cde799b80936c952c0e72f294a8801465

# QCK-234 · Design

## REQ-001 实现与验证
- `draft.rs` 新增私有 `strip_md_marks(line) -> String`（现 171 行）：逐字符扫描，`*` 与反引号一律丢弃；`_` 仅在连续 2 个及以上、或该串位于行首/行尾时丢弃，正文中间的单个下划线原样保留，最后 trim。
- `draft.rs:200` `parse_draft_issues` 重写循环：行首列表符由一次 `re.replace` 改为「剥到不动为止」的循环（处理 `**第1场：**` 先被当列表符剥掉一个 `*`、第二个仍是强调符的情况）；随后调用 `strip_md_marks`；清洗后为空、或不含任何字母数字（只剩标点/场号）的行直接跳过。
- 同函数新增两条正则：`only_scene`（`^第\s*(\d+)\s*场\s*[：:]?$`）识别仅有场号的标题行，命中则把规范化场号 `第N场` 记入 `pending_scene` 并跳过不当问题；`scene_head`（`^第\s*(\d+)\s*场\s*[：:]`）识别自带场号的问题行，命中则用自身场号刷新 `pending_scene`；两者都不命中且 `pending_scene` 非空时前置 `pending_scene：`。
- 「无/无问题/没有问题/暂无/暂无问题/没有发现明显问题/未发现明显问题」跳过逻辑位置后移到清洗之后，且不清空 `pending_scene`；空行同样不清空；去重在补完前缀的最终文本上做；上限 8 条与 break 条件不变。
- 不改 `check_chapter_draft` 的 prompt（仍要求每条一行「第X场：具体问题」）、不改 `issue_looks_names_only` 过滤、不改 `draft_issue_objects` 的候选口径兜底、不改后端修订/写正文流程。
- `n14.rs` 既有 `draft_tests` 模块内、紧随 `草稿问题逐行解析`（2751）新增两条脱敏单测：`草稿问题解析跳过markdown场号标题并补前缀`（2764，覆盖星号标题+正文分行→2 条带前缀、单星标题无正文→空、行内强调同行、标题下多条共用同一场号）与 `草稿问题解析剥反引号下划线不误伤正文下划线`（2785，覆盖反引号场号、`__` 包裹场号、正文 `scene_2` 单个下划线保留）；原 `草稿问题逐行解析` 断言不改。
- 验证：`cargo fmt --all`；`cargo test --offline --workspace` 200 通过 0 失败（既有 198 无回归）；`cargo build --offline --workspace` 通过；`/tmp/qck234-test.txt`、`/tmp/qck234-build.txt`、`/tmp/qck234-diff.txt` 落盘；空闲（`novel_job_status` busy:false）重启控制器与界面，不动 8083/8089 模型进程。

## 影响与回滚
- 仅仓库 controller（main）两个文件：crates/saobing-core/src/novel/n14/draft.rs（解析函数 + 新增私有辅助）、crates/saobing-core/src/novel/n14.rs（新增两条单测）；不改 prompt、不改候选口径兜底、不改落盘格式、不改书数据。
- 回滚条件：场号沿用把不同场的问题错并到同一场号，或 `pending_scene` 前缀污染 `issue_looks_names_only` 判定导致误过滤；回滚方法 revert 本提交。

## 验证层次
- 本地静态：离线单测用合成脱敏数据（人物甲/剧情要点A/第1场/第2场）直接断言 `parse_draft_issues` 的输入输出；弹窗展示与候选口径具体化依赖真实模型，不在测试中调用模型进程。
