# QCK-245 · 导入缓存归属索引＋删书清缓存清账；删书/导入/设置三处可见清理入口（后端部分）

## 原始意图与来源
- 用户报告："我导入后删除掉，然后重新导入的时候……文笔和文风……突然间弹出来的。这块是不是有什么缓存什么的？你查查……彻底删除这本书之后……还有什么残留的？"——删掉一本书再导入同一本，「文笔和文风」瞬间弹出，是导入缓存命中；用户要查清缓存与残留。
- 同一条消息用户回复"行行行"，授权清理删书后的残留（导入缓存、回收站旧备份等）。
- 代码基线＝QCK-244 落地后的工作树（仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main，HEAD 9955967 ＋ QCK-244 未提交改动）。
- 本单后端先行：T-001 只做 Rust 侧（归属索引、删书清账、三个 novel_sync op）；前端三处可见入口（删书确认框、导入表单勾选、设置页导入缓存行）为 T-002 下一派。规格与测试全部使用 测试书甲/乙、第N章、X岁 一类占位符，不含任何真实书名、人物名、剧情。

## 目标与非目标
- 目标：让导入缓存有归属记录，删书时把归属这本书的切章/提料/文笔缓存一起清掉并在消息里报清账；提供只读清单、按范围清理、删前残留盘点三个后端入口，供前端三处可见入口使用。
- 非目标：不改文笔缓存命中即返回的逻辑（`crates/saobing-core/src/novel/n10.rs:472-487`）；不改 `novel_cast_on_delete` 的人物表口径；不改导入早退策略；不给缓存加 TTL 或容量上限（未要求）；本派不改前端；不重启服务、不碰 8083/8089。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cache_root()`（`crates/saobing-core/src/novel/n08/novel_import_cache.rs:16-18`）= `Paths::detect().cache_dir.join("novel-import")`；`read_cache`（:20-23）直接读 `<kind>/<key>.dat`，`write_cache`（:25-35）走 `.tmp`→rename。 | QCK-244 落地后工作树，2026-12-21 |
| VERIFIED_CODE | 三类缓存与键公式：`split` 键＝`SHA256("split-v1\|4000\|全文")`（`load_split_cache`:37 / `save_split_cache`:69）；`material` 键＝`SHA256(提料提示词)`（`material_cache_key`:90、`save_material_cache`:98-100）；`style` 键＝`SHA256("style-v1\|书名\|类型\|样本")`（`style_cache_key`:102、`save_style_cache`:119-124）。 | 同上 |
| VERIFIED_CODE | 该模块没有任何归属记录，也没有删除/失效/清单 API——只有读写两类操作，缓存写进去之后除覆盖外无法清理。 | 同上（全 124 行通读） |
| VERIFIED_CODE | 三个写缓存点都能拿到书名：`with_cast_in_import.rs:576`（`save_split_cache`，`novel_import` 自 :502，`path` 为原书 txt 入参，`name` 在 :531 解析）；`novel_extract_material.rs:64`（`save_material_cache`，闭包 `ask`:47-78，外层入参 `name:&str`）；`n10.rs:665`（`save_style_cache`，`name` 在作用域内）。 | 同上 |
| VERIFIED_CODE | 原书路径可从 `novel_meta(name)["src"].as_str()` 取（`novel/rt.rs:96`；用法见 `with_cast_in_import.rs:461`）。 | 同上 |
| VERIFIED_CODE | 文笔缓存命中即返回的那段在 `n10.rs:472-487`（"复用已缓存的文笔和文风…"），本单不改它，靠删书时清缓存解决重新导入瞬间弹出的问题。 | 同上 |
| VERIFIED_CODE | `novel_delete(name,hard)->(bool,String)`（`n01.rs:72-101`）：hard 分支 `remove_dir_all` ＋ `cleanup_book_trash(name)`（:34-68，按 `{name}.` 前缀＋时间戳形状匹配 `回收站` 与 `回收站/未完成` 两个根）；软删分支 `move_path` 到 `novel_root()/回收站/<name>.<stamp>/`，成功时返回消息即目标路径字符串；两分支失败都返回 `os_err`。 | 同上 |
| VERIFIED_CODE | 时间戳形状：`stamp()`＝`%Y%m%d-%H%M%S`（15 位，'-' 在第 9 字节）、`stamp_short()`＝`%m%d-%H%M%S`（11 位，'-' 在第 5 字节），`cleanup_book_trash` 只认这两种长度。 | `novel.rs:329`、`novel.rs:302`，同上 |
| VERIFIED_CODE | UI 删书入口 `delete_book`（`crates/saobing-app/src/novel_ui.rs:319-330`）已读 `p["drop_cast"].as_bool()`，先 `novel_cast_on_delete` 再 `novel_delete`，两段消息用换行拼接。 | 同上 |
| VERIFIED_CODE | `novel_sync` 的只读 op 名单在 `novel_ui.rs:212-224`（`plan_health`/`plan_audit`/`snap_list`/`chapter_read`/`export`/`storyboard_view`/`residue`/`style_profile_read`/`requirements_read`/`timeline_get`），归档守卫在 :225（不在只读名单且书已归档直接 fail）。 | 同上 |
| VERIFIED_CODE | 导出链是 glob：`n08.rs:168` `mod novel_import_cache;` ＋ `:185` `pub use novel_import_cache::*;`，`novel.rs` 再 `pub use n08::*;` / `pub use n01::*;`——新增公共函数自动经 `novel::` 暴露，无需逐个补导出。 | 同上 |
| ASSUMPTION | 本次改动之前写下的旧 `.dat` 没有任何归属记录，只能标为「未知归属」（book/src 空），不能从键或内容反推它属于哪本书。 | 索引为新加，历史记录不存在，2026-12-21 |

## 行为与验收
### REQ-001: 缓存归属索引
WHEN 任一类导入缓存写盘成功 THEN 软件 SHALL 在 `<cache_dir>/novel-import/index.json` 登记该 key 的归属（kind、key、book、src、ts、bytes）。WHEN 登记失败（目录不可建、序列化失败、写盘失败、`.dat` 已不在）THEN SHALL NOT 影响导入流程、SHALL NOT 让作业失败、SHALL NOT panic。WHEN 列清单 THEN 目录里存在但索引里没有的旧 `.dat` SHALL 标为「未知归属」（`known:false`，book/src 为空串），SHALL NOT 被归到任何一本书名下。索引与清单 SHALL 只含元数据，SHALL NOT 缓存或返回小说正文内容。

### REQ-002: 删书清缓存并报清账
WHEN `novel_delete` 成功（hard 真删或软删挪进回收站）THEN 软件 SHALL 清掉归属这本书的切章/提料/文笔缓存（按书名或原书 txt 路径匹配索引条目）并同步删除对应索引条目；hard 与软删 SHALL 同样清。WHEN 清理完成 THEN 返回消息 SHALL 追加清账（清了几条、多少字节）；WHEN 没有匹配条目 THEN SHALL NOT 报错、SHALL NOT 追加多余分隔符。软件 SHALL NOT 删除或改动别的书的缓存。归属未知的旧缓存 SHALL NOT 被删书顺带删掉，SHALL 在消息里提示可在设置页清。WHEN 删书本身失败（目录不存在、`remove_dir_all`/`move_path` 出错）THEN SHALL NOT 清任何缓存。

### REQ-003: 三个 novel_sync op
WHEN 前端调 `import_cache_info`（只读）THEN 软件 SHALL 返回 rows（key/kind/book/src/ts/bytes/known）、总条数、总字节、未知归属条数。WHEN 调 `import_cache_clear` THEN SHALL 支持 scope=`all`/`unknown`/`book`（`book` 时按传入 name 与其原书路径匹配），返回清账消息；SHALL NOT 删书目录、SHALL NOT 动人物表。WHEN 调 `delete_residue`（只读）THEN SHALL 返回这本书删前的账：导入缓存条数/字节、人物表人数/关系数（无表则 0）、根回收站里同名旧备份项数。`import_cache_info` 与 `delete_residue` SHALL 进 `novel_sync` 的 read_only 名单（归档书也能查）；`import_cache_clear` SHALL NOT 进只读名单。

### REQ-004: 前端三处可见入口（本单 T-002，下一派做）
WHEN 用户点删书 THEN 确认框 SHALL 先查 `delete_residue` 把这本书的残留账列进文案，并新增「连人物表一起删」勾选（`drop_cast`，默认不勾＝保持既有自动口径）；`delete_book` 调用 SHALL 传 `drop_cast`。WHEN 用户提交导入 THEN 导入表单 SHALL 提供「忽略缓存，重新提取」勾选，勾上 SHALL 在起导入作业前按书清缓存并提示清账。WHEN 用户打开设置页 THEN SHALL 新增「导入缓存」行，能刷新清单、清空全部、只清未知归属；清空 SHALL 二次确认（按钮二次点击式，不用原生 confirm）。本派 SHALL NOT 改前端（`crates/saobing-app/app/` 零改动）。

### REQ-005: 离线不回归且测试只打临时目录
WHEN 跑 `cargo test --offline --workspace` THEN SHALL 全绿（QCK-244 后基线之上只增不减），SHALL NOT 放宽既有断言。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。WHEN 跑 `cargo fmt --all -- --check` THEN SHALL 无差异。测试 SHALL 只打临时目录（内部函数带 `root` 参数、公共包装用 `cache_root()`），SHALL NOT 读写真实 `~/.cache/modelcontrollerrs`，SHALL NOT 读任何真实书内容，结束清理临时目录。

## 未决问题
- 旧缓存（本次改动之前写的 `.dat`）永远只能标「未知归属」，无法自动挂到书名下面；要不要提供"按内容反查"由用户观察后另议（本单按不反查处理）。
- 缓存是否需要 TTL/容量上限未获要求，暂不做；若日后长期堆积再立单。

## 允许动作与停止条件
- 允许：本地修改 Rust（`saobing-core`、`saobing-app/src`）、`cargo fmt`、离线测试、离线构建、SDD 记录到 IMPLEMENTING 与后续验证。
- 停止条件：不 kill 任何进程、不碰 8083/8089、不重启服务、不提交不推送；不读取或输出用户小说正文/章节计划/续写蓝图/时间线/人物状态卡/人物表内容；不输出任何 API Key；测试绝不读写真实 `~/.cache/modelcontrollerrs`。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 一律不读内容；本单不做真机测试。
- 若发现清缓存会牵连删书之外的业务状态（人物表、归档包、账本），停止并回报，不在本单里扩大删除范围。

## 时间估算
- REQ-001 索引读写与登记：30 分钟；REQ-002 删书清账＋回收站判据抽取：25 分钟；REQ-003 三个 op 与只读名单：25 分钟；REQ-005 单元测试 8 条：40 分钟；验证（test/build/fmt）：25 分钟；SDD 记录：10 分钟。合计约 2.5 小时（T-002 前端另计）。
