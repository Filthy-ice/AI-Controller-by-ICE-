# QCK-249 · 文笔库提取前自建自己那份人物表

## 原始意图与来源
- 用户 2026-12-20 本会话要求（原话）：「文笔库也要有自己的……他在提取东西的时候，先建人物表。以及年龄、性别什么的」，并强调「两边完全脱离」——即 QCK-248 之后工坊与文笔库各持一份人物表，本单补的是文笔库这一侧的缺口。
- 现状问题：QCK-248 把工坊导入链路改成只写书目录那份（`crates/saobing-core/src/cast/workshop.rs`），不再往文笔库写表。于是一本只在小说工坊里出现过的书，文笔库 `文笔库/.人物/` 下没有它的表；文笔库提取段落时（`style/incremental.rs:217` 按段落 book 路径 `cast::load(root, …)`）「按人筛」「补在场人物(who)」「称呼回填」只能退化成按标签走（`style/harvest.rs` 报告里那句「这一版还没搬人物表」即此口径）。
- 基线＝HEAD `6e05d45`（QCK-248 已 ACCEPTED 并推送，工作树干净，origin 已同步），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 规格、设计与测试全部使用 书甲/书乙、`sb-style-*` 临时目录一类占位，不含任何真实书名、人物名、年龄、剧情，不含 API Key。

## 目标与非目标
- 目标一：文笔库提取流程加一道**前置**——这本书在文笔库还没有人物表时，先自动建一份**文笔库自己**的表（含人物、年龄、性别、关系），然后再提段落。
- 目标二：前置挂在唯一的提取实现 `style::harvest` 内部开头，使 4 个调用入口（`saobing-app/src/style_ui.rs:200`、`:313`、`:453` 排队提取 arm 与 `:446` 的 HarvestOpts 组装）与 `saobing-cli/src/main.rs:586` 全部自动生效，不逐个改调用方。
- 目标三：只写文笔库根（harvest 收到的那个 `root`）下的 `文笔库/.人物/`；绝不写任何书目录、绝不调用 `cast::workshop::*` 的任何写口。
- 目标四：已有表（含部分扫过、带 `scan.offset` 的表）零副作用——不重扫、不碰模型；续扫仍由文笔库既有「重新提取/建表」按钮（`style_ui.rs:487 "cast_scan"` arm）负责。
- 目标五：进度分段——建表占 0.00→0.15，提取本体占 0.15→1.0，且沿用该文件既有「保存完成前不许到 100%」口径；进度文案写清「在给文笔库建这本书的人物表（人物/年龄/性别）」。
- 目标六：中断与失败口径——`stop()` 为真立即停止且不继续提取；建表失败（模型不可用/返回不合格/内部 panic）**不阻断提取**，降级为「没有表，照旧按标签给参考」，原因写进 harvest 报告消息；建表成功在报告开头拼一句只含计数的「文笔库人物表：N 人 / M 条关系」。
- 目标七：不新增任何持久化标志位记录「这本书建过表」，一律按当前文件是否存在实时推导。
- 非目标：不改文笔库既有建表入口 `style_ui.rs:487` 的 arm；不改文笔库消费表的逻辑（`style/incremental.rs:217/:226/:306/:744/:795/:995-1246/:1265/:1313`）；不改 `cast/scan_core.rs`、`cast/store.rs`、`cast/workshop.rs` 的内部逻辑与签名；不改任何提示词（不硬编码关系组合/人名/剧情例子）、不新增语义正则猜剧情；不改前端（`app.js`/`dialog.js`）、不新增界面入口、不改按钮位置与分组；不改工坊侧任何文件；不重启控制器与模型服务（8083 python3 / 8089 llama-server 不动）；不做真机点选验收，不跑真提取。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `harvest` 是唯一提取实现，签名为 `harvest(root, path, opts, port, model, ctx, progress: &mut dyn FnMut(&str,f64), stop: &dyn Fn()->bool) -> HarvestReport`（`crates/saobing-core/src/style/harvest.rs:514`），`HarvestOpts` 在 `:503`。调用方共 4 处：`style_ui.rs:200`、`:313`、`:453`、`saobing-cli/src/main.rs:586`。挂在函数内部开头即可让 4 处同时生效。 | HEAD 6e05d45，2026-12-20 |
| VERIFIED_CODE | `cast::cast_scan(style_root, path, port, model, ctx, &CastScanOpts, progress, stop) -> (bool,String,Option<Value>)`（`cast/scan_core.rs:167`），`CastScanOpts{chunk_chars,resume,merge,genre,known}`（`:145`，`Default`＝resume:true,merge:true,genre:"",known:None）。内部所有落盘都是 `save(style_root, path, …)`（`:313`、`:617`、`:673`），即写进 `cast_dir(style_root)/<style::ckpt_key(path)>.json`。返回的 Value 带 `people`、`edges` 两个数组。 | 同上 |
| VERIFIED_CODE | 文笔库表存储口：`cast::cast_file(root,path)=cast_dir(root)/<ckpt_key>.json`（`cast/store.rs:6`）、`cast::load(root,path)`（`:11`，文件不在＝None）、`cast::save(root,path,cast)`（`:20`）、`cast_dir(root)=root/.人物`（`cast.rs:106`）。root 传文笔库根即「文笔库自己那份」。 | 同上 |
| VERIFIED_CODE | 文笔库消费表的地方全部以文笔库根为 root：`style/incremental.rs:217 crate::cast::load(root, Path::new(&bk))`（bk＝段落的 book 路径）、`:226 crate::cast::cast_dir(root)`、`:306` 按人筛、`:995-1246` 称呼回填、`:1265 backfill_who` 补 who。故前置把表建在文笔库根下天然被这些路径读到，无需改消费逻辑。 | 同上 |
| VERIFIED_CODE | harvest 本体进度只在 3 处上报（`:701` 起 0.0、`:731` 与 `:946` 均为 `0.05 + 0.9*(end-off0)/(total-off0)`，最大 0.95），全文没有 1.0，符合「保存完成前不到 100%」既有口径。 | 同上 |
| VERIFIED_CODE | `cast_scan` 的进度上报在 `scan_core.rs:278`，形如「正在给《X》建人物表：…已认出 N 个人、M 条关系…」，f 为 `0.05+0.9*(end-off)/(total-off)`，`total<=off` 时为 1.0。 | 同上 |
| VERIFIED_CODE | 容错写法参考：`novel/n08/with_cast_in_import.rs:256` 用 `std::panic::catch_unwind(AssertUnwindSafe(|| novel_cast_scan(...)))`，panic 分支只拼一句「⚠ …内部异常，软件已自动容错继续」而不中断外层。`panic_text` 同类实现见 `saobing-app/src/lib.rs:360`。 | 同上 |
| VERIFIED_CODE | `harvest` 入口已在 `:526` 检查 `path.is_file()`、`:539` 检查全书字数 `< 200` 直接失败；前置放在这两道校验之后，避免对短到没意义的文件白烧一次模型调用。 | 同上 |
| VERIFIED_CODE | 工坊那份表落在书目录 `<小说根>/<书名>/.人物/`（QCK-248），文笔库那份落 `文笔库/.人物/`，两份的键分别是 anchor 哈希与原书 txt 路径哈希，互不覆盖。`style/harvest.rs` 全文无 `who` 字段、无 `entries::` 调用，段落的 who 由 `backfill_who` 后置补。 | 同上 |
| ASSUMPTION | 用户机器上文笔库根的 `port`（文本模型服务端口）由调用方传入；`port == 0` 表示没有可用模型服务，此时前置必须整体跳过（不建表、不报错、行为与改动前逐路径一致）。 | 2026-12-20，待真机验收 |
| ASSUMPTION | 建表是一次真实模型调用（整本扫＋并组），耗时与提取本体同量级；因此 15% 的分段只是可视比例，不代表耗时准确。 | 同上 |

## 行为与验收
### REQ-001: 提取前置只在文笔库无表且模型可用时触发
WHEN `style::harvest` 被任一入口调用且这本书在文笔库还没有人物表 THEN 软件 SHALL 在提取本体开始前先建文笔库自己那份表。WHEN 满足以下任一条件 THEN 前置 SHALL NOT 触发、SHALL NOT 产生任何副作用（不建目录、不写文件、不调模型）：文笔库已有这本书的表（含带 `scan.offset` 的部分扫过的表）、`port == 0`、`path` 不是文件。判据 SHALL 抽成纯函数 `needs_cast_build(root, path, port) = port > 0 && path.is_file() && cast::load(root, path).is_none()`，SHALL NOT 读写任何标志位或缓存。单测 SHALL 覆盖四条：无表＋port>0＋文件在 → true；已有表 → false；port==0 → false；文件不在 → false。

### REQ-002: 建表目标只落文笔库根
WHEN 前置要建表 THEN 软件 SHALL 以 harvest 收到的 `root`（＝文笔库根）调用 `cast::cast_scan(root, path, …)`，SHALL NOT 传任何书目录、SHALL NOT 调用 `cast::workshop::*` 的任何函数（含 `ensure`/`ensure_local`/`load_book`/`save_book`/`delete_book`）。目标表路径 SHALL 由纯函数 `cast_build_target(root, path) = cast::cast_file(root, path)` 给出，且 SHALL 位于 `cast_dir(root)` 之下。单测 SHALL 在临时目录里同时摆出「假文笔库根」与「假小说根/书乙/.人物/」两套结构，断言 `cast_build_target` 的落点在文笔库根下、不以任何书目录为前缀。

### REQ-003: 双向隔离不被破坏
WHEN 前置建表完成 THEN 任何书目录下的 `.人物/` 文件 SHALL 逐字节不变（本单新增逻辑不产生一次写书目录的调用）。WHEN 文笔库已有表且工坊侧随后写自己那份 THEN 文笔库那份 SHALL 不受影响（QCK-248 的隔离用例继续成立）。WHEN 前置往文笔库根 `cast::save` 一张表 THEN 书目录里那份不同内容的表 SHALL 字节不变。单测 SHALL 用「建表目标路径不在书目录」＋「save 后书目录文件字节不变」两条断言覆盖本单新增面（工坊侧写入的隔离由 QCK-248 既有用例负责，不重复）。

### REQ-004: 已有表零副作用与续扫边界
WHEN `needs_cast_build` 为假 THEN 前置 SHALL 完全跳过：模型一次都不调、表文件 mtime 与字节均不变、提取行为与改动前一致。WHEN 表是部分扫过的（有 `scan.offset`、`scan.done != true`）THEN 本单 SHALL NOT 续扫（续扫仍归文笔库既有 `cast_scan` 按钮），SHALL 按「已有表」跳过。

### REQ-005: 进度分段且保存前不到 100%
WHEN 前置建表 THEN 传给 `cast_scan` 的 progress SHALL 把它的 f 映射进 `0.00→0.15` 区间，SHALL 在文案里写清在给文笔库建这本书的人物表（人物/年龄/性别）。WHEN 提取本体上报进度 THEN SHALL 经映射层把原本的 f 落到 `0.15→1.0` 区间（纯函数 `harvest_phase_frac`），映射后既有的最大上报值 SHALL 仍 `< 1.0`（照该文件「保存完成前不到 100%」口径断言，不写死与实现不符的期望）。单测 SHALL 断言建表段端点映射（0.0→0.0、1.0→0.15）、提取段端点映射（0.0→0.15）、本体既有最大上报值 0.95 映射后仍 `< 1.0`，且单调不减。

### REQ-006: 中断与失败降级不阻断提取
WHEN 建表期间或建表后 `stop()` 为真 THEN 软件 SHALL 立即停止、SHALL NOT 继续提取，并返回与本文件既有中断语义一致的可诊断消息。WHEN 建表返回失败（模型不可用/连续解析不出/扫不动）或内部 panic THEN 提取本体 SHALL 照常执行，SHALL NOT 因建表失败而失败；原因 SHALL 拼进 harvest 报告消息（panic 分支 SHALL 用 `std::panic::catch_unwind` 容错，照 `with_cast_in_import.rs:256` 写法）。WHEN 建表成功 THEN 报告消息 SHALL 含一句只含计数与文件名的「文笔库人物表：N 人 / M 条关系」。WHEN 前置跳过或失败 THEN `harvest` 的 `HarvestOutcome` 取值口径 SHALL 与改动前一致。

### REQ-007: 4 个入口与 CLI 自动生效且调用方零改动
WHEN 本单实施 THEN `style_ui.rs:200`、`:313`、`:453` 与 `saobing-cli/src/main.rs:586` 四处调用 SHALL 与基线零 diff（`git diff --name-only` 里 SHALL NOT 出现 `crates/saobing-app/src/style_ui.rs` 与 `crates/saobing-cli/src/main.rs`，若确有必要改动须逐条说明并要求同样落在文笔库根）。WHEN 经 `style_ui.rs:487 "cast_scan"` arm 手工建表 THEN 该 arm 行为 SHALL 与基线一致（本单不改）。

### REQ-008: 不新增持久化标志位
WHEN 本单实施 THEN `style/harvest.rs` 的新增代码 SHALL NOT 引入任何新的持久化字段（保存点 json、表 json、`novel.json`、`*.state` 之类都不许出现「建过表」标志位），判定 SHALL 每次按 `cast_file` 是否存在实时推导。验证：静态自检脚本在新增代码里搜标志位命名（built/has_cast/cast_done 之类写入）并给出命中行，要求零命中。

### REQ-009: 工坊侧零改动与文案一致性
WHEN 本单实施 THEN `crates/saobing-core/src/cast/workshop.rs`、`crates/saobing-core/src/novel/**`、`crates/saobing-app/src/novel_ui.rs`、`crates/saobing-app/app/app.js` SHALL 与基线零 diff。WHEN `harvest` 报告里那句「这一版还没搬人物表（建不了表、也 grep 不出谁在场）」与新行为矛盾 THEN 措辞 SHALL 只改成反映真实状态（表已建／表没建成两种），SHALL NOT 顺手重写无关文案。

### REQ-010: 离线回归与门禁
WHEN 跑 `cargo test --offline --workspace` THEN SHALL 全绿：基线 289 passed 之上新增不少于 6 条测试函数（临时目录、脱敏、中文测试名，照仓库既有 `style.rs`/`cast.rs` tests 写法），预期 ≥295。WHEN 跑 `cargo build --offline --workspace` THEN 退出码 SHALL 为 0。WHEN 跑 `cargo fmt --all -- --check` THEN 退出码 SHALL 为 0。WHEN 跑静态自检脚本 THEN ①新增前置只调 `cast::cast_scan`/`cast::load` 且零 `workshop::` 命中；②4 个调用方与 CLI 未被逐个改写；③无新增持久化标志位；④工坊侧文件零改动——SHALL 逐条给出 PASS/FAIL 与命中行。测试 SHALL 只打临时目录或 `/home/zhanghaobing/小说/测试专用书`（只读推导路径，不写内容），SHALL NOT 读写用户真实书稿/文笔库段落，SHALL NOT 触发弹窗、真导入、真模型调用、真提取。

## 未决问题
- 建表用度的 `genre` 取空串（`CastScanOpts::default()` 口径），不猜类型；若后续要求按书的类型微调建表提示词，属独立单。
- 前置只保证「这本书有表」，不负责给历史段落补 who——`backfill_who` 仍由文笔库既有入口触发（`style/incremental.rs:1265`）。本单不改消费逻辑。
- 提取中途 `stop` 后再次点提取：表已存在 → 前置跳过，只走续读；不会因为中断而产生第二次建表。

## 允许动作与停止条件
- 允许：本地修改 `crates/saobing-core/src/style/harvest.rs` 与其单测；离线跑 `cargo test/build --offline`、`cargo fmt --check`、静态自检脚本；SDD 立单—批准—计划封存—实施—验证—接受；提交与推送本仓（main）；空闲时重启界面并做只读冒烟。
- 不允许（本单）：改 `cast/**`、`style/incremental.rs`、`style_ui.rs`、`cast_ui.rs`、`novel/**`、`novel_ui.rs`、`app.js`、`dialog.js`、`saobing-cli/**`；起停或杀任何模型进程（尤其 8083 python3 与 8089 llama-server）；跑真提取/真导入；新增 README 或说明文档；reset/checkout/stash/amend/强推；改 QCK-248 已 ACCEPTED 的规格与证据。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 的真实内容一律不读、不输出（含任何人物名、年龄、正文、章节计划）；真书路径只用 `/home/zhanghaobing/小说/测试专用书` 且不得手改；不输出任何 API Key；报告/日志/注释/测试只用占位书名。
- 停止条件：若发现「挂 harvest 内部」在现实中拿不到文笔库根、或必须改 `cast/scan_core.rs` 才能只写文笔库根，停止并回报，不自行改架构；若源码现实推翻本单事实表（行号、条件、签名不符），以源码为准并在回报里说明推翻哪一条。

## 时间估算
- 代码（`needs_cast_build`/`cast_build_target`/进度映射纯函数＋harvest 前置段＋失败降级＋报告措辞）：约 30 分钟。
- 单测（≥6 条，临时目录＋隔离＋进度映射）：约 30 分钟。
- 验证（全量 test 一轮 2～4 分钟、build、fmt、静态自检脚本编写与跑）：约 30 分钟。
- SDD 立单、批准、计划封存、逐条 check、接受与 validate/index：约 20 分钟。
- 交付（提交/推送/空闲重启/只读冒烟）：约 15 分钟。无外部等待。
