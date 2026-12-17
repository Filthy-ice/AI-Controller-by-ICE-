Change: CHG-001
Version: v0.1
Spec-Hash: c5c4ad45f900e0c62df2debf0fd3329eeabde15d770bf48676e44b422b436abd

# CHG-001 Design

批准基线：`CHG-001@v0.1`，Spec SHA-256 `c5c4ad45…c436abd`（`approvals/v0.1-c5c4ad45….md`）。

## 总览

在 `_novel_write_chapter` 的验收段之后、落盘之前插入一个“修订循环”：把硬缺口与事实矛盾汇成问题清单 → 模型为每条问题现给候选口径 → 经 `ask_ui` 新种类 `revise` 弹问答式修改框 → 用户回答拼成修改要求 → 整章递归重写 → 重新验收与事实复核 → 再判断。校验通过才走既有落盘序列。循环无次数上限，取消/关闭即丢弃本章。

不新增程序判据：问题是否成立仍由现有 `novel_req_audit` / `novel_fact_audit` 判定；候选口径由模型生成；程序只装配提示词、切批、解析 JSON 与接线。

## REQ-001 实现与验证

- 问题汇合（`crates/saobing-core/src/novel/n16.rs` 新增 `novel_revise_problems`）：入参为 `hard`（`novel_req_hard` 结果）与 `_fact_bad/_fact_why`，输出 `Vec<Value>`，每条含 `src`（`硬缺口`/`事实矛盾`）、`text`、`why`。硬缺口逐条、事实矛盾单条汇总，顺序稳定（硬缺口在前）。
- 候选口径（同文件新增 `novel_revise_options`）：对问题清单调一次模型（`chat_auto`，低温度、JSON 输出），为每条问题给 2–3 个候选修改口径；解析失败或条数不齐时该条 `opts` 为空（界面仍允许自写）。不替用户选择。
- 阻断点（`crates/saobing-core/src/novel/n14.rs` `_novel_write_chapter`）：在 `hard` 计算之后、旧 confirm 块之前插入：
  - 若 `problems` 非空且 `revise` 回调存在：`revise(problems_with_opts)`；返回 `None` → `(false, "已取消，本章没有保存")`；返回 `Some(answers)` → 拼 `novel_revise_hint` 后递归 `_novel_write_chapter(..., hint, ..., revise)` 整章重写。
  - 若 `revise` 为 `None`（改章/双书等无界面问答的调用方）：保持现有行为（事实/缺口静默重写一次 + 硬缺口 confirm），不进入循环。
- 移除交互路径上的两次静默重写：事实矛盾带 hint 重写与 `score < 0.95` 缺口重写仅在 `revise` 为 `None` 时保留（即非交互调用方），交互写章一律走问答循环。
- 验证：`novel_revise_problems` 与 `novel_revise_hint` 的单元测试（条数、顺序、取消不落盘分支由集成夹具覆盖）。

## REQ-002 实现与验证

- 递归即循环：递归调用沿用同一 `revise` 回调与同一校验段；每轮重新跑事实复核与条目验收，问题非空即再次弹框。`hint.is_empty()` 不再作为修订路径的终止条件（仅保留于非交互旧路径）。
- `novel_revise_hint(problems, opts, answers)`（n16.rs）：把每条问题的来源、条目、判词与用户所选/自写口径拼成一段“上一版这些问题必须改”的清单注进提示词；整章重写（不按场/按段）。
- 验证：单元测试覆盖 hint 拼装包含每条答案；离线夹具以假回调模拟“第二轮通过”确认递归终止。

## REQ-003 实现与验证

- 落盘序列不变（章节文件→分镜→meta→记忆→报告；人物表在任务层），但因修订路径在问题非空时总是 `return`（递归或取消），落盘只发生在校验通过的一轮。
- 无“不通过也写入”旁路：交互路径删除旧 confirm 的「写入正文」落盘分支（confirm 仅保留给非交互调用方）。
- 验证：离线夹具断言问题非空且回答后未写章节文件；通过轮写入。

## REQ-004 实现与验证

- 取消语义复用 `ask_ui`：`JOB_CANCEL` 或界面关闭时返回 `None` → 修订路径返回 `(false, "已取消，本章没有保存")`，任务层据此不跑 `novel_cast_update`（既有 `okw=false` 分支）。
- 前端 `revise` 弹框关闭/取消时先 `novel_job_cancel` 再回 `{cancel:true}`，与现有 `ask` 弹框口径一致。
- 验证：单元测试（回调返回 None → 无落盘）+ 实机一章中途取消。

## REQ-005 实现与验证

- 软缺口（`novel_req_soft`）与实现度分数不进入 `problems`；非交互调用方（`lib.rs:2075-2080`）传 `revise=None`，行为逐字不变。
- 验证：既有 `cargo test --offline --workspace` 全绿；单元测试断言仅软缺口时 `problems` 为空。

## 接口与数据

- `ask_ui` 新种类 `revise`，payload：`{"no": N, "problems": [{"src","text","why","opts":[...]}]}`；回答：`{"answers":[{"pick":i,"text":"..."}]}` 或 `{"cancel":true}`。
- `novel_write_chapter` / `_novel_write_chapter` 新增末位参数 `revise: Option<&dyn Fn(&[Value]) -> Option<Vec<Value>>>`；`n12.rs` 透传；`lib.rs` 写章任务传 `revise_cb`，双书路径传 `None`。
- 前端 `app.js` `handleNovelAsk` 增加 `k === 'revise'` 分支，复用 `qa-item` 单选 + 「其他（自己写）」+ 自由输入组件。

## 已知边界

- 模型选项生成失败时 `opts` 为空，界面仍可用自写口径；不视为校验失败。
- 校验调用失败/解析失败按既有口径不阻断（与现有一致）。
- 循环上限交给用户：每轮都是一次整章重写，模型不通过时会持续占用任务槽，直至通过或取消。
