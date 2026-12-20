# QCK-246 · 忽略缓存真生效（本次导入不读缓存）＋缓存命中即登记归属

## 原始意图与来源
- 用户实测报告（2026-12-20，本会话）：「导入时把『忽略缓存，重新提取』勾上之后点了导入，文笔和文风还是瞬间弹出来了。」——勾选后导入仍秒弹「复用已缓存的文笔和文风…」，说明「忽略缓存」没有真正生效。
- 根因（leader 定位，本单按代码核实）：`import_cache_clear(scope="book")` 只删归属索引里书名或原书路径命中的条目（QCK-245 口径），而 QCK-245 之前写下的历史 `.dat` 没有任何归属记录，按书清一条都清不掉，导入时 `crates/saobing-core/src/novel/n10.rs:473` 的文笔缓存照样命中。
- 用户同意的两条修法（来自 leader 上一轮提议）：① 缓存命中即登记归属；② 勾选「忽略缓存」＝本次导入完全不读缓存（运行期开关），对没有归属的历史缓存同样生效。
- 基线＝HEAD `918eba9`（QCK-243/244/245 已合入，工作树干净），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 规格与测试全部使用 测试书甲/乙、第N章、X岁 一类占位符，不含任何真实书名、人物名、剧情，不含 API Key。

## 目标与非目标
- 目标一：任一导入缓存**命中**时也登记归属（不只写盘成功那一刻），历史缓存只要被某本书用到一次就挂到那本书名下，之后删书/按书清能自动清掉。
- 目标二：导入作业带 `nocache:true` 时，本次导入内三类缓存（切章/提料/文笔文风）的读取一律视为未命中，全部重新跑；照常写盘并登记归属；作业结束（含提前返回、出错、panic 展开）恢复原值，不影响其它入口的缓存复用。
- 目标三：前端勾选把 `nocache` 传进 `novel_job` 的 args，并把勾选文案改成「本次导入不读任何已有缓存」的明确语义。
- 非目标：不改文笔缓存命中即返回的那段文案与结构（`n10.rs:479-486`）；不改 `novel_cast_on_delete` 口径；不改导入早退策略；不给缓存加 TTL 或容量上限；不做「按内容反查归属」；不清未知归属的历史缓存（设置页已有入口）；不做真机点选验收。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `read_cache(kind,key)`（`crates/saobing-core/src/novel/n08/novel_import_cache.rs:46-49`）是三类缓存的唯一读盘口：`cache_root().join(kind).join("{key}.dat")` → `read_to_string`；`load_split_cache`:409、`load_material_cache`:457、`load_style_cache`:475 都经它。 | HEAD 918eba9，2026-12-20 |
| VERIFIED_CODE | 三处命中点：`crates/saobing-core/src/novel/n08/with_cast_in_import.rs:568`（split，`novel_import` 作用域内有 `name`（:531 清洗后）与入参 `path`）；`crates/saobing-core/src/novel/n08/novel_extract_material.rs:55`（material，有 `name` 入参，`cache_src` 已在 :47-51 取好）；`crates/saobing-core/src/novel/n10.rs:473`（style，有 `name`，genre 取自 :459-463 的 `novel_meta(name)`，同法可取 `src`）。 | 同上 |
| VERIFIED_CODE | `note_cache_owner(kind,key,book,src)` 已存在（`novel_import_cache.rs:186`，内部 `note_owner_in`:164 先 stat `.dat` 取字节，取不到即空操作；任何 IO 失败静默返回）；QCK-245 已在三处**写盘成功**分支调用它（`with_cast_in_import.rs:576`、`novel_extract_material.rs:70`、`n10.rs` 文笔写盘点）。 | 同上 |
| VERIFIED_CODE | `novel_import`（`with_cast_in_import.rs:502-517`）现有 14 个参数，已带 `#[allow(clippy::too_many_arguments)]`（:501）；函数体内第一次缓存读在 :568，读文件在 :554，书名解析完成在 :531-538。 | 同上 |
| VERIFIED_CODE | `novel_import` 的唯一调用方是 `crates/saobing-app/src/novel_ui.rs:1078-1093`（`novel_job` 的 `kind=="import"` 分支），全仓 `grep -rn "novel_import("` 无其它调用点。 | 同上 |
| VERIFIED_CODE | 文笔缓存读取在 `novel_style_profile_propose`（`n10.rs:403`）内，该函数被 `novel_style_profile_confirm`（`n10.rs:731`）调用，后者由 `novel_import` 在 `with_cast_in_import.rs:714` 调用——即 style 读盘落在 `novel_import` 的动态范围内；material 读盘同样落在导入的逐章提料内。 | 同上 |
| VERIFIED_CODE | 前端导入表单勾选字段 `nocache` 在 `crates/saobing-app/app/app.js:3121`（默认 `value:false`）；:3125-3128 起作业前按书清缓存（`novel_sync {op:"import_cache_clear",scope:"book"}`）；:3129 的 `novel_job` args 对象目前**没有**把 `nocache` 传进作业。 | 同上 |
| VERIFIED_CODE | 该模块已有「内部函数一律带 `root`、公共入口用 `cache_root()` 套一层」的可测性约定（:68 起注释与 `*_in` 系列）；`write_cache`:52、`save_split_cache`:432、`save_material_cache`:460、`save_style_cache`:483 均无 root 参数（测试未使用）。 | 同上 |
| VERIFIED_CODE | 离线测试基线：`cargo test --offline --workspace` 在 HEAD 918eba9 为 268 passed（本单 V-001 复测）。 | 同上 |
| ASSUMPTION | 运行期全局读开关对本次导入之外的入口无影响：导入作业是单槽的（`novel_job` 一次只跑一个作业，`novel_job_status` 提供 busy），守卫在 `novel_import` 栈内创建、退出即恢复；残留风险是同线程其它入口并发读缓存，实际不存在该并发。 | 2026-12-20，待离线测试与静态自检佐证 |

## 行为与验收
### REQ-001: 缓存命中即登记归属
WHEN 任一导入缓存读取**命中**（split / material / style 三处 `read_cache` 命中分支）THEN 软件 SHALL 用该时刻已知的书名与原书路径调用归属登记（索引条目含 kind、key、book、src、ts、bytes），使 QCK-245 之前写下的无归属 `.dat` 在被某本书用到一次后即可被「按书清」清掉。WHEN 登记失败（索引不可写、`.dat` 已不在、JSON 失败）THEN SHALL NOT 影响导入流程、SHALL NOT 让作业失败、SHALL NOT panic。WHEN 命中登记 THEN SHALL NOT 改动缓存键公式、缓存正文、命中即返回的文案逻辑。

### REQ-002: 勾选「忽略缓存」＝本次导入完全不读缓存
WHEN 导入作业参数带 `nocache:true` THEN 本次导入内三类缓存的读取 SHALL 一律视为未命中（切章重新切、逐章提料重新问模型、文笔文风重新生成），SHALL 照常写盘并按 REQ-001/既有写盘点登记归属。WHEN 本次导入结束（正常返回、提前返回、出错返回、panic 展开）THEN 读开关 SHALL 恢复为进入前的原值（原值为真时恢复为真，不得无脑置假），SHALL NOT 影响其它入口（手动文笔按钮、其它书导入）的缓存复用。WHEN `nocache:false` 或未提供 THEN 行为 SHALL 与改动前逐路径一致（缓存照常命中复用）。测试 SHALL 只打临时目录并覆盖：开关置位时已存在的 `.dat` 读不到、Drop 后恢复可读、嵌套/原值为真时恢复为真、`cache_reads_off()` 默认 false、开关只影响读不影响写。

### REQ-003: 前端勾选透传与文案
WHEN 用户勾选「忽略缓存，重新提取」并提交导入 THEN `app.js` SHALL 把 `nocache` 放进 `novel_job` 的 args，`novel_ui.rs` SHALL 把 `a["nocache"].as_bool().unwrap_or(false)` 作为 `novel_import` 第 15 个实参传入。WHEN 展示该勾选 THEN 文案 SHALL 说明「本次导入不读任何已有缓存」（切章/提料/文笔文风全部重新跑，并清掉归属这本书的旧缓存）。WHEN 起作业前按书清缓存 THEN 既有行为 SHALL 保留，清缓存失败 SHALL NOT 阻断导入，勾选时的 toast SHALL 补一句「本次导入不读任何旧缓存」。

### REQ-004: 离线回归与门禁
WHEN 跑 `cargo test --offline --workspace` THEN SHALL 全绿（基线 268 passed 之上只增不减、不放宽既有断言，本单新增用例后应 ≥272）。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。WHEN 跑 `cargo fmt --all -- --check` THEN SHALL 无差异（退出码 0）。WHEN 跑 `node --check crates/saobing-app/app/app.js` THEN SHALL 通过。测试 SHALL 只打临时目录，SHALL NOT 读写真实 `~/.cache/modelcontrollerrs`，SHALL NOT 读取任何真实小说内容。

## 未决问题
- 历史「未知归属」缓存仍需用户在设置页手动清（`import_cache_clear scope=unknown`），本单不做「按内容反查归属」；勾选「忽略缓存」后这类缓存虽被绕过不读，但仍会在本次导入里重新生成并登记归属，属预期结果。
- 运行期开关是进程级全局：若将来允许并发导入作业，需改为按作业上下文传参。本单不处理（导入作业单槽）。

## 允许动作与停止条件
- 允许：本地修改 Rust（`saobing-core`、`saobing-app/src`）与前端 `app.js`、`cargo fmt/test/build --offline`、`node --check`、静态自检、SDD 记录到 IMPLEMENTING/VERIFIED/ACCEPTED、按用户授权提交并推送 main、空闲时（`novel_job_status` busy:false）重启控制器与 GUI。
- 停止条件：不 kill 8083（basalt python3）/8089（llama-server bge-m3）；忙时不重启；不做任何会弹窗的测试（不跑真导入、不跑写章、不调 `dialog_open`、不点真按钮）；不 force push、不 amend、不 `--no-verify`、不改 git config。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 一律不读内容；不输出任何 API Key；报告/日志/注释/测试只用占位书名。
- 若发现守卫会影响导入之外入口的实际行为（例如手动文笔按钮在同一线程被牵连），停止并回报，不在本单里扩大改动面。

## 时间估算
- 单测 4 条＋缓存模块改造（`read_cache_in`/开关/守卫）：35 分钟；三处命中登记＋`novel_import` 参数与 novel_ui 透传：20 分钟；前端 args 与文案：10 分钟；验证（node --check/静态自检/test/build/fmt）：30 分钟（全量 test 约 2～4 分钟一轮）；SDD 立单与收口：20 分钟；提交推送＋空闲重启与只读冒烟：25 分钟。合计约 2 小时，无外部等待。
