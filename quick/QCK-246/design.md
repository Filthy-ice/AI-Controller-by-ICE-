Change: QCK-246
Version: v0.1
Spec-Hash: a3314a900e4a2de50a5582445e9b01e46c6285306434b029432849f92ddf4f37

# QCK-246 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 commit `918eba9`。
- 改动面（7 个文件，全部机械接线，无业务语义变化）：
  1. `crates/saobing-core/src/novel/n08/novel_import_cache.rs`——读盘口拆出带 root 的 `read_cache_in`、运行期读开关 `CACHE_READS_OFF`、RAII 守卫 `IgnoreCacheGuard`/`ignore_cache_guard()`、只读探针 `cache_reads_off()`、四条单测。
  2. `crates/saobing-core/src/novel/n08/with_cast_in_import.rs`——`novel_import` 末位加第 15 参 `no_cache: bool`；书名解析完成后、读文件之前创建守卫；split 命中分支补登记。
  3. `crates/saobing-core/src/novel/n08/novel_extract_material.rs`——material 命中分支补登记。
  4. `crates/saobing-core/src/novel/n10.rs`——取 `style_src`；style 命中分支补登记；`:479-486` 的返回文案与结构不动。
  5. `crates/saobing-app/src/novel_ui.rs`——唯一调用方补第 15 个实参 `a["nocache"].as_bool().unwrap_or(false)`。
  6. `crates/saobing-app/app/app.js`——args 补 `nocache: f.nocache`；勾选文案改「本次导入不读任何已有缓存」；toast 补一句。
- 可测性：沿用 QCK-245 的「内部函数带 `root`、公共入口用 `cache_root()` 套一层」约定。`read_cache_in(root,&kind,&key)` 是新增内部读盘口，公共 `read_cache` 只是 `read_cache_in(&cache_root(), kind, key)`。测试只打 `std::env::temp_dir()` 下的临时根，绝不读写真实 `~/.cache/modelcontrollerrs`。
- 为什么用运行期开关而不是逐层传参：三类缓存的读盘口（`load_split_cache`/`load_material_cache`/`load_style_cache`）都在 `novel_import` 的动态调用范围内，且分别埋在切章、逐章提料闭包、文笔提案函数里；逐层传 `no_cache` 要改一串公共签名并把参数塞进 `ask` 闭包捕获，改动面远大于收益。导入作业是单槽的（`novel_job` 同时只跑一个），守卫在 `novel_import` 栈内创建、函数退出（含 panic 展开）即恢复原值，因此进程级 `AtomicBool` 足以表达「本次导入内不读缓存」。
- 脱敏：注释、测试、SDD 一律用 测试书甲/乙、第N章、X岁、占位内容；不引用真实书名/人名/剧情/API Key。

## REQ-001 实现与验证
- `with_cast_in_import.rs:568` split 命中分支（`Some((p, st))`）内补 `note_cache_owner("split", &split_cache_key(&text, 4000), &name, path);`——键公式与写盘分支同一个（`split_cache_key(&text, 4000)`），书名用清洗后的 `name`，src 用入参 `path`（原书 txt 绝对路径），与 QCK-245 写盘登记口径完全一致，删书/按书清能命中。
- `novel_extract_material.rs:55-61` material 命中分支内补 `note_cache_owner("material", &ckey, name, &cache_src);`——`ckey` 即命中用的键，`cache_src` 已在 :47-51 从 `novel_meta(name)["src"]` 取好（与写盘分支同一个变量）。
- `n10.rs` style：在 :459-463 取 genre 的旁边取 `let style_src = novel_meta(name)["src"].as_str().unwrap_or("").trim().to_string();`，:473 命中分支内补 `note_cache_owner("style", &style_ckey, name, &style_src);`；:479-486 的 `(true, Some(data), "复用已缓存的文笔和文风…")` 文案与结构零改动。
- `note_owner_in` 本身已静默失败（先 stat `.dat` 拿字节，取不到直接返回；`save_index_in` 失败返回 false 被 `let _ =` 吞掉），因此登记失败既不影响导入也不 panic，无需新增防御。
- 验证：这三处属调用点接线，不造真模型测试。离线 `cargo test --offline --workspace` 保证编译与既有断言不回归；静态自检脚本逐条核对「三处命中分支各有一句 `note_cache_owner`」「`n10.rs:479-486` 与 HEAD 无 diff」，结果落 `/tmp/qck246-assert.txt`（V-001 佐证）。

## REQ-002 实现与验证
- `novel_import_cache.rs` 新增：
  - `static CACHE_READS_OFF: AtomicBool = AtomicBool::new(false);`
  - `pub fn cache_reads_off() -> bool`（测试与内部判断用）。
  - `pub struct IgnoreCacheGuard { prev: bool }`；`ignore_cache_guard()` 用 `swap(true, Ordering::SeqCst)` 置位并记下原值；`impl Drop` 用 `store(self.prev, Ordering::SeqCst)` 恢复——恢复的是原值而非 `false`，因此嵌套调用与「外层已置位」场景都不会把开关误清。
  - `read_cache_in(root,&kind,&key)` 开头 `if CACHE_READS_OFF.load(SeqCst) { return None; }`：三类读盘口共用同一函数，所以一处拦截即覆盖 split/material/style 全部读盘。
- `write_cache` 不受开关影响（只 `read_cache_in` 判开关），因此置位期间仍能写盘，新结果照常落盘＋登记归属，下次未勾选导入即可复用。
- `novel_import` 里 `let _ignore_cache = if no_cache { Some(ignore_cache_guard()) } else { None };`——放在书名解析完成（:531-538）之后、`read_text_file`（:554）之前，即早于 :568 的第一次缓存读；变量名带下划线前缀避免 unused 警告，且**不能**写成 `let _ = ...`（`_` 会立刻 Drop 掉守卫，开关等于没生效）。
- 验证：`novel_import_cache.rs` tests 模块新增 4 条（沿用 `tmp_root`/`put_dat`）：
  1. `守卫置位期间读不到已存在的缓存且drop后恢复`——`read_cache_in` 对已存在 `.dat` 先可读、守卫内 None、Drop 后恢复可读，且 `cache_reads_off()` 回落 false。
  2. `嵌套守卫与原值为真时恢复原值`——外层守卫下再取一层，内层 Drop 后仍为 true，外层 Drop 后为 false；并覆盖「进入时原值已为 true 的守卫 Drop 后仍为 true」。
  3. `读开关默认为假`——未置位时 `cache_reads_off()` 为 false 且能读到临时 `.dat`。
  4. `开关只挡读不挡写`——置位期间用带 root 的写盘口（`write_cache_in`，见下）仍能落盘，Drop 后立刻读得到；不调用公共 `save_*`，避免打真实目录。
- 为第 4 条可测，把 `write_cache` 同样拆成 `write_cache_in(root,kind,key,text)`＋公共 `write_cache` 包装（行为逐字节不变，`.tmp`→rename 时序不动）。
- 静态自检：核对 `read_cache_in` 开头有开关判断、`novel_import` 里守卫变量不是 `let _ =` 立即丢弃、`novel_import` 参数数＝15 且唯一调用方已补第 15 个实参。

## REQ-003 实现与验证
- `novel_ui.rs:1078-1093`：`novel::novel_import(...)` 末尾补 `a["nocache"].as_bool().unwrap_or(false)`（缺省 false＝与改动前行为一致）。
- `app.js:3129`：args 对象补 `nocache: f.nocache`。
- `app.js:3121` 文案改为：`忽略缓存，重新提取（本次导入不读任何已有缓存：切章/提料/文笔文风全部重新跑，并清掉归属这本书的旧缓存）`。
- `app.js:3125-3128` 保留按书清缓存（`import_cache_clear scope=book`），失败仍只 toast 不 return；勾选时 toast 文案追加「；本次导入不读任何旧缓存」。
- 验证：`node --check crates/saobing-app/app/app.js`（`/tmp/qck246-node.log`）＋静态自检核对 args 含 `nocache: f.nocache`；不做真机点选（会弹窗，本单禁止）。

## REQ-004 实现与验证
- 命令链：`cargo fmt --all` → `cargo test --offline --workspace`（全量日志 `/tmp/qck246-test.log`，V-001）→ `cargo build --offline`（`/tmp/qck246-build.log`）→ `cargo fmt --all -- --check`（`/tmp/qck246-fmt.log`，退出码 0，V-002）。
- 既有断言一律不放宽：缓存键公式、`.tmp`→rename 写盘时序、QCK-245 的归属索引/清理口径、`novel_delete` 文案、`n10.rs:479-486` 全部不动；`novel_import` 只在末位加参数，唯一调用方同步补实参。
- 测试条数：基线 268 passed，本单新增 4 条 ⇒ ≥272 passed，0 failed。
- 测试只打临时根：`tmp_root(tag)` 形式（`sb-impcache-<pid>-<tag>`），首尾 `remove_dir_all`。

## 影响与回滚
- 涉及仓库/文件：controller 六个文件（见「实现方案」）；无新增依赖、无数据库/共享配置/权限变更；`novel_import` 公共签名加 1 参，仓内唯一调用方已同步（`grep -rn "novel_import("` 复核）。
- 兼容性：未勾选「忽略缓存」时行为与改动前一致；勾选时本次导入不读缓存但仍写盘，历史无归属缓存被命中一次后即获得归属，后续删书/按书清可清掉。索引形状不变（QCK-245 的 `version:1`）。
- 并发边界：`CACHE_READS_OFF` 是进程级 `AtomicBool`（SeqCst）；同进程其它线程在导入作业期间读缓存也会被挡，属已声明的残留风险（导入作业单槽，且手动文笔按钮与导入不能同时进行）。
- 回滚：`git revert <本单提交>` 或 `git checkout 918eba9 -- <六个文件>` 即回到改动前行为；开关与守卫是纯内存态，索引多出的登记条目残留无害（只是让缓存多了归属信息，可被按书清清掉）。

## 验证层次
- 本地离线：`cargo test --offline --workspace`（V-001）＋ `cargo build --offline`／`cargo fmt --all -- --check`／`node --check`（V-002）＋ 静态自检脚本与真机只读冒烟日志。
- 无 Mock 服务、无跨仓契约、无沙箱/生产写操作；不做真导入、不跑写章、不调 `dialog_open`、不点真按钮；真机点选验收留给用户。
