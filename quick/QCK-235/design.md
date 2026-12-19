Change: QCK-235
Version: v0.1
Spec-Hash: 6d7a869e8c52ff9919e98a0a2325f7d1910f8a6af71fe896fc74b6a6422b31b9

# QCK-235 · Design

Change: QCK-235 · Version: v0.1 · Spec-Hash: 6d7a869e8c52ff9919e98a0a2325f7d1910f8a6af71fe896fc74b6a6422b31b9

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，分支 main，提交基线 5192a6c）。
- `crates/saobing-core/src/novel/n15.rs`：`fact_audit_split` 改为返回 `(Vec<Value>, Vec<Value>)`——非重复矛盾逐条、重复逐条，每条是 `{"why":清洗后一句话,"quote":清洗后正文引用}`；`why` 空白时用兜底文案（矛盾「本章与人物状态卡有矛盾」／重复「本章有重复内容」），`quote` 沿用 `n15_tchars(_,40)` 截断；`type=="duplicate"` 仍从「矛盾」移入「重复」。`novel_fact_audit` 同步返回两个数组，早退/调用失败/非 JSON 一律 `(vec![], vec![])`。新增 `pub fn fact_item_text(item:&Value) -> String` 渲染 `why（正文：quote）`，供拼接静默 hint 与进度文案。
- `crates/saobing-core/src/novel/n16/novel_revise_problems.rs`：`novel_revise_problems(hard:&[Value], fact_items:&[Value])` 去掉 `fact_bad` 布尔，逐条 push `{src:"事实矛盾", text:item.why, why:"正文：quote"|「事实一致性复核」}`。`novel_revise_options` 加两轮重试（第二轮把上一次输出与「组数不足/口径不够」的反馈拼进 prompt）、`clean_revise_opts` 清洗（去空白、去重、丢空串/纯标点/<4 字，每条上限 3），最后对仍不足 2 条的问题用 `REVISE_FALLBACK_OPTS` 补齐。
- `crates/saobing-core/src/novel/n14.rs`：以 `_fact_items/_repeat_items` 存条目，派生 `_fact_bad = !_fact_items.is_empty()`、`_fact_why`/`_repeat_why` 用 `fact_item_text` 以「；」拼接，静默重写、进度文案、`novel_repeat_fix_hint` 追加、递归参数与自动重写分支逻辑不变；清单构造改为 `novel_revise_problems(&hard, &_fact_items)`。
- UI（`app.js` revise 弹窗）不动：已按 `src/text/why/opts` 渲染，后端给逐条问题与 opts 即可。

## REQ-001 实现与验证
- 调用链：`write_chapter_impl` → `novel_fact_audit`（模型语义判断）→ `fact_audit_split`（结构拆分）→ `novel_revise_problems`（逐条成问）→ `novel_revise_options`（两轮＋清洗＋兜底）→ `revise` 回调弹窗 → `novel_revise_hint`/`novel_revise_qa_records` → 整章重写递归。
- 状态流：本改动不落盘、不写书数据；只影响一次校验内的清单组装与提示词。幂等：同一批条目重复走 `fact_item_text`/`clean_revise_opts` 结果稳定（截断与去重幂等）。
- 异常传播：模型不可用 → 空条目数组（不进问答）／空 opts（走兜底补齐），不 panic、不阻断写章。
- 复用点：两轮反馈的做法来自 `n14/draft.rs:draft_issue_objects`，但本函数保持原有 `{"口径":[[…]]}` JSON 协议不变。
- 验证：`cargo test --offline --workspace`（`fact_audit_split_tests` 覆盖逐条/混合/旧 duplicate/空对象/空白 why/条目文本渲染；`revise_tests` 覆盖逐条成问、多矛盾拆条、离线兜底、已有口径保留与补齐）＋ `cargo build --offline --workspace`。

## 影响与回滚
- 涉及文件：`crates/saobing-core/src/novel/n15.rs`、`crates/saobing-core/src/novel/n16/novel_revise_problems.rs`、`crates/saobing-core/src/novel/n14.rs`。
- 兼容性：`novel_fact_audit` 与 `novel_revise_problems` 是 crate 内部 API，调用点只有 `n14.rs`（已核对全仓 grep），无跨仓/外部契约影响；配置文件、书数据、数据库、Redis 均未触碰。
- 回滚：`git revert` 本次提交即可；无数据迁移、无状态残留。重启控制器与界面服务后回退生效。

## 验证层次
- 本地：离线单测＋构建（V-001，required）。
- 业务验收：真实写章弹窗由作者在实际书稿里观察（本次仅由用户口头验收口径，不代读正文）。
- 外部授权：空闲重启 `saobing-controller.service`/`saobing-gui.service` 与提交推送，按本快线允许动作执行；不 kill 8083/8089 模型进程。
