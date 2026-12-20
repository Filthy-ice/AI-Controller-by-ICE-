Change: QCK-263
Version: v0.1
Spec-Hash: 2dba27babce2fe98af443d1f3ca260784eb3bcb9730d5f1b9dfab514d29e5c10

# QCK-263 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 66f86d9＋未提交工作树）。
- 链路：阶段切片（`novel/n06/blueprint_stage.rs`）→ 首批计划 prompt（`novel/n06/novel_archive_path.rs`）→ 续排本批（`novel/n06/novel_extend_outline.rs`）→ 细化本卷（`novel/n05/volume.rs`）→ 计划核查（`novel/n06/novel_archive_path.rs::audit_plan_against_blueprint`）。
- 上轮已落 A–D 实现＋7 用例；本单第 1 步修既定事实块的卷行混入缺陷（`prior_plan_facts` 加章节行过滤）并补 2 例，其余为干净全量回归确认合并态＋本记录。

## REQ-001 实现与验证（A 阶段→章号映射表）
- 位置：`novel/n06/blueprint_stage.rs:386-401` 构造 `map_lines`（命中阶段 `st.ranges` 全文区间＋与批窗交集 `inter`，`fmt_spans` 交叠合并），`:406-412` 非空时把「\n【阶段章号映射】\n{行集}\n{硬规则}」追加到 `hard_head`，位于阶段原文（`hard_txt`）之前。
- 边界：soft 阶段与未命中阶段不进表（只遍历 `hits`）；区间与批窗部分相交时本批内区间折算为 `a.max(from_ch)`–`b.min(to_ch)`；`from_ch<=0`/`to_ch<from_ch`/蓝图空/无编号阶段仍在函数开头早退，不产表。
- 验证：用例 `blueprint_stage.rs:886`（两阶段同行序、映射行数字、表在原文之前）、`:905`（单阶段只一行、soft 与未命中不进表、`:6-10` 与 `:8-12` 部分相交折算）；V-004、V-002。

## REQ-002 实现与验证（A 区间硬规则固定文案）
- 位置：常量 `BLUEPRINT_STAGE_RANGE_RULE`（`novel/n06/blueprint_stage.rs:278`），随映射表在 `:406-412` 注入，测试按字面 `contains` 断言（`:896/:918`）。
- 语义：事件只落本阶段章号区间；同批多阶段时后阶段不得复述/重演前阶段已完成事件；批末章只收束本批最后一个阶段。
- 验证：用例 `:886/:905`；V-002。

## REQ-003 实现与验证（B 三入口引用句）
- 位置：首批计划 `novel/n06/novel_archive_path.rs:901`（`bp_override` 常量前缀第二段）、续排本批 `novel/n06/novel_extend_outline.rs:652`（连续性硬规则段内一行）、细化本卷 `novel/n05/volume.rs:285`（硬规则数组一条）。三处同一句串。
- 验证：守卫用例 `blueprint_stage.rs:928` 用 `include_str!` 对三个源文件逐一断言引用句存在（不改运行行为，静态源串断言）；V-005 对三文件 grep 计数；V-002。

## REQ-004 实现与验证（C 既定事实块＋本单第 1 步卷行修正）
- 位置：`prior_plan_facts`（`novel/n06/novel_archive_path.rs:510-552`）：`win_from<=0` 固定句（`:513-515`）；块头固定串；抽行循环 `:519-526`；升序 `:530`；按 cap 从后往前保留最近若干行 `:532-541`；截断注记/总行数注记 `:543-550`。
- 本单修正（lead_num 卷行缺陷）：`novel_outline_read` 返回大纲＋章节计划合并文本，`lead_num`（`novel/n06.rs:73-79`）正则为 `^第\s*(\d+)`，会把卷行「第1卷（第1-25章）：…」抠成 1 并当章号入块，且与真章号撞号后被 `seen` 去重误吞。修正方式：函数内局部 `static CH_RE: OnceLock<Regex>` = `^第\s*\d+\s*章`（`:511-512`），循环里 `!ch_re.is_match(t)` 即跳过（`:522`），过滤在 `seen.insert` 之前生效；不改 `lead_num`（其它调用点依赖它同时认卷行与章行）。块头与截断注记口径不变。
- 验证：新增用例 `novel_archive_path.rs:1481`（卷行不进块、只留第2章行、行数注记「（共 1 行）」）、`:1495`（第2卷与第2章同号不被去重吞掉）；既有用例 `:1412/:1433/:1461/:1474` 覆盖升序/截断/固定句/空窗；V-006 grep 过滤串；V-002。

## REQ-005 实现与验证（C 核查接线＋判定条 5）
- 位置：`audit_plan_against_blueprint`（`novel/n06/novel_archive_path.rs:556` 起）在窗口文案之后算 `prior_blk`（`:581-586`：`win_from>0` 传 `novel_outline_read(name)`，否则传空文本走固定句），并作为第 4 个 `{}` 注入核查 prompt（`:598`）；判定条第 5 条在偏差清单末尾（`:590`），硬性要求段把「漏掉/窗口外阶段」指向第 5 条（`:591`）。
- 语义：跨阶段复述＝错置、必须改写移除；窗口外阶段事件已在【已排计划】落实则不算漏、不得补写进本批。
- 验证：守卫用例 `blueprint_stage.rs:928` 断言「复述/重演前面阶段已完成的事件＝错置」与块头固定串、以及压掉空白后源码含 `prior_plan_facts(&novel_outline_read(name),win_from,3000)`；V-007 grep；V-002。

## REQ-006 实现与验证（D 守卫测试与回归）
- 9 条脱敏用例：`blueprint_stage.rs:886/:905/:928`、`novel_archive_path.rs:1412/:1433/:1461/:1474/:1481/:1495`（后两条为本单新增）。
- 测试数据仅 测试书甲／人物甲乙／阶段A-C／地点A-C／第N章，无真实书名人物剧情；`./sdd scan` 与 `tools/check_staged.py` 见验证层次。
- 合并态干净回归 341 passed／0 failed（上轮 339＋2），fmt check 通过，`cargo build -p saobing-app` Finished。
- 验证：V-001 fmt、V-002 全量测试、V-003 build。

## 影响与回滚
- 涉及：`novel/n06/blueprint_stage.rs`、`novel/n06/novel_archive_path.rs`、`novel/n06/novel_extend_outline.rs`、`novel/n05/volume.rs`（本单增量仅 `prior_plan_facts` 过滤一处＋文档注＋2 用例）。
- 兼容性：映射表与硬规则只加在蓝图阶段块抬头，命中阶段原文与软失败回退口径不变；核查 prompt 多一段【已排计划】块（cap 3000 字上限，`win_from<=0` 时只多一句固定句）；无磁盘 schema、RPC、前端改动。
- 回滚：`git checkout -- <4 文件>` 回 66f86d9；本单过滤单独回滚即恢复「卷行混入」缺陷态。

## 验证层次
- 本地静态：`cargo fmt --all -- --check`、`cargo test --workspace`、`cargo build -p saobing-app`、grep 接线守卫（V-001..V-007）。
- 记录：`/tmp/qck264-diff.patch`、`/tmp/qck264-test.log`、`/tmp/qck264-build.log`、`/tmp/qck264-report.txt`。
- 运行态：重启 `saobing-controller.service` 后只读冒烟 `novel_job_status`/`style_job_status`；忙碌 `busy=true` 则不重启不提交。
- 业务验收：真机多阶段同批续排/细化观察映射表与判定条 5 效果（E）——本单未做，停在 VERIFIED，不 accept。
