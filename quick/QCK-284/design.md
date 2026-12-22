Change: QCK-284
Version: v0.1
Spec-Hash: 22a574bc1411803a935bb5e959a9d17b6b3a8e3dc22fd6a3f48104e3c2931446

# QCK-284 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit f03a4b2）。
- 改动文件（共 7 个）：
  1. `crates/saobing-core/src/novel/n08/novel_model_reread.rs`：`novel_model_reread` 签名在 `titles` 之后、`author_idea` 之前加 `cont: bool`，转发给 `_novel_model_reread` 时按位传下去。
  2. `crates/saobing-core/src/novel/n08/novel_model_reread_2.rs`：`_novel_model_reread` 同样加 `cont: bool`；调用 `_novel_import_memory` 处第 5 个实参由硬编码 `true` 改为 `cont`。伏笔清单／台账／真实章名／分镜段不动（本来就不受 cont 门控）。
  3. `crates/saobing-core/src/novel/n08/with_cast_in_import.rs`：reread 分支调用 `novel_model_reread` 时在 `Some(&titles)` 之后插入 `cont`。
  4. `crates/saobing-app/src/novel_ui.rs`：手动「重读全书」`"reread"` 分支显式传 `true`。
  5. `crates/saobing-app/app/app.js`：导入表单 `cont` 勾选框标签重写；「续写想法」「必须遵守的要求」各补一句「不勾续写开关时本次不用，但会保存，之后续写仍可用」。key 仍 `cont`、默认仍 true、`reread: f.memory` 耦合不动。
  6. `crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs`：`if !cont` 分支写进 大纲.md 的待补模板补上指向真实按钮的引导，保留「总章数：／结局：／分卷：」三行结构与「不续写」字样。
  7. 测试：`crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs` 与 `crates/saobing-core/src/novel/n08/with_cast_in_import.rs` 的 `#[cfg(test)]` 内新增脱敏单测（临时目录＋假 llama-server）。
- 门控点复查（不新增逻辑）：续写蓝图/审查/确认/落盘/生成计划/回退分批续排 在 `cont && !blueprint_raw.is_empty()` 内；legacy 续写计划在 `cont && !plan_txt.is_empty()` 内；记忆提示词续写段与蓝图格式在 `if cont {}` 内、`n_sections = if cont {5} else {4}`；四张记忆卡写盘与 `!cont` 的大纲模板写盘在 cont 门控之外。因此 cont 一旦真实传到 `_novel_import_memory`／`_novel_memory_prompt`，REQ-002 的跳过清单即整体生效，无需改各步骤内部。
- 新增标志位：无。导入后所有续写入口的可用性均由当前文件内容实时推导（既有 `unwrap_or_default`／空态提示路径不变）。
- 边界：不改 tools/sdd.py；不改已批准旧单 spec/design 字节；不重启服务与界面；不读写真实书稿（测试用 `std::env::temp_dir()` 唯一目录）；不动 8083/8089 模型进程。

## 测试手法与局限
- 假模型：沿用 `style.rs:568 fake_server` 与 `cast/scan_core.rs:1523` 的做法——`TcpListener::bind("127.0.0.1:0")` 起一个只回固定 JSON 的假 llama-server（`{"choices":[{"message":{"content":…},"finish_reason":"stop"}]}`，`Connection: close`，循环 accept），再用 `crate::novel::set_env(Env{ port, novel_root: 临时, style_root: 临时, … })` 把运行环境指过去。
- ①②为纯函数／浅层函数驱动，可直接断言。
- ③reread 链驱动方式：从公共入口 `novel_model_reread`（持锁 wrapper）进，1 章、stop 恒 false。逐章提料拿到的是记忆卡文本、解析不出分组 → `groups` 为空 → `miss.len()=1` 不大于 `thresh=2`，继续往下；`_novel_import_memory` 拿到同一段回复解析出四张卡。可观测证据：`大纲.md` 出现不续写待补模板（该写盘只在 `if !cont` 分支发生）且蓝图文件不存在。对照趟 `cont=true` 时 `大纲.md` 不出现该模板。
- 局限（如实记录）：③ 证明的是「cont 经 reread 链到达 `_novel_import_memory` 并改变了落盘结果」，逐章提料/台账/分镜等步骤在本测试里全部走模型解析失败的短路边，不证明它们的内容质量；假服务对所有请求回同一段文本，无法模拟模型真写出蓝图段的分支（该分支由门控源码静态核对，见 V-004）。本单不做真机导入验收（未重启服务，归后续单）。

## REQ-001 实现与验证
- novel_model_reread.rs:7-29 与 novel_model_reread_2.rs:7-15 各加 `cont: bool`（`titles` 后、`author_idea` 前，与 `_novel_import_memory` 参数顺序一致），wrapper 转发按位传下去；with_cast_in_import.rs:937 reread 分支传 `cont`；novel_model_reread_2.rs:137 硬编码 `true` → `cont`。`app.js:3129` 的 `reread: f.memory` 不改。
- 验证：V-001 单测 T3（cont=false 经 `novel_model_reread` 落到大纲待补模板）＋V-003 静态守卫（三处签名/传参在位、`novel_model_reread_2.rs` 内无 `_novel_import_memory(…, true,` 残留、全仓 `novel_model_reread` 调用点全部带 cont 实参）。

## REQ-002 实现与验证
- 跳过清单靠 cont 真正抵达门控点生效：`import_plan_judged_finished.rs:98`/`:169` 两个 `cont &&` 分支整段不执行；`novel_memory_prompt.rs:67` 续写段与 `:117` 蓝图格式段不注入。本单不改这些门控本身。
- 验证：V-001 单测 T1（提示词段数 4 且无蓝图/计划段）＋T2（`_novel_import_memory(cont=false)` 后蓝图文件不存在）＋V-004 静态核对（两处 `cont &&` 与 `if cont` 门控点在位、四张卡写盘在门控外）。

## REQ-003 实现与验证
- 保留清单核对：`import_plan_judged_finished.rs:56-76` 四张卡在 cont 门控外；`novel_model_reread_2.rs:148-169` 伏笔清单/台账/真实章名/分镜无 cont 条件；切章、元信息、风格档案、人物表/关系表、时间线都在 `novel_import` 主流程与 `_with_cast_in_import`／`_timeline_import_tail` 内，本单不触碰。
- 验证：V-001 单测 T2（cont=false 后四张卡文件仍在且有内容）＋V-004 静态核对（上述段落无 cont 门控）。

## REQ-004 实现与验证
- 不新增任何 meta 字段／书级标志位（diff 内无 `novel.json` 新键写入）。`import_plan_judged_finished.rs:236` 待补模板在原有「按上面格式手动补」基础上补引导：想让模型来排就点「续写蓝图…」生成蓝图并确认，或点「全书计划…」「细化章节计划…」；「总章数：／结局：／分卷：」三行原文不动。
- 验证：V-001 单测 T2 断言大纲含引导句与三行结构＋V-005 静态核对（模板引用的按钮原文与 index.html/app.js 标签逐字一致；无硬编码书名人名）。

## REQ-005 实现与验证
- `novel_ui.rs:1079` 手动「重读全书」调用补显式 `true` 实参（放在 `Some(&titles)` 位之后即新增的 cont 位），行为与本单改动前一致。
- 验证：V-003 静态守卫（该调用点第 6 个实参为 `true`）＋V-002 全量回归（既有 reread 相关测试不破）。

## REQ-006 实现与验证
- 「续写想法」「必须遵守的要求」的保存路径本单不改（`author_idea` 仍照常传入并落盘、`requirements` 仍走 `novel_requirements_block` 注入）；仅在表单文案各补一句「不勾续写开关时本次不用，但会保存，之后续写仍可用」。
- 验证：V-006 `node --check`＋V-005 静态核对（两句文案在位、字段 key 未变）。

## REQ-007 实现与验证
- 新增脱敏单测 T1（`_novel_memory_prompt` 段数与续写段有无）、T2（`_novel_import_memory(cont=false)` 的落盘面）、T3（`novel_model_reread(cont=false)` 传到位）；测试书名用「测试书甲」、人物用「人物甲/人物乙」、事件用「事件A」，全走临时目录。
- 验证：V-001 `cargo test --offline -p saobing-core cont_switch` 全绿＋V-002 `cargo test --offline --workspace` 全绿（含 build 与 fmt 收尾）。

## REQ-008 实现与验证
- `app.js:3118` 标签重写为以「续写开关」开头，勾/不勾各跑什么、导入后随时可补、不影响以后续写；key `cont`、默认 true、其余字段与提交映射不动。
- 验证：V-006 `node --check crates/saobing-app/app/app.js` 语法通过＋V-005 静态核对（标签起词、引用按钮名与界面原文一致、无书名人名的具体例子）。

## 风险与回退
- 签名加参会漏改调用点：已全仓 rg 确认只有 3 处（with_cast_in_import.rs:937、novel_ui.rs:1079、wrapper→正体转发），编译期即暴露，不存在静默漏改。
- reread 链此前恒等于「续写」，改成跟表单走之后，勾了逐章读又不勾续写的用户会第一次遇到「没有蓝图没有计划」的书：下游空态提示与写章守卫已存在，本单另在大纲模板里补了按钮引导；之后随时可手动补，不影响续写能力。
- 大纲模板文字变化会让引用该模板旧字面的测试失效：本次一并同步；已批准旧单证据按 tree_hash 变化重录锚点，语义不变。
- 回退＝revert 本 commit（无数据迁移、无标志位残留）。
