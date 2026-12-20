Change: QCK-249
Version: v0.1
Spec-Hash: 9943635291f2686fb3d8c8b0dad885d7bf58fa372daf5230cf3aaecbcf089636

# QCK-249 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 commit `6e05d45`。
- 唯一改动文件：`crates/saobing-core/src/style/harvest.rs`（新增 3 个纯函数＋1 个私有前置函数＋`harvest` 内部一小段前置与其进度包装层），以及同文件/同 crate 的单测（新增 `style/harvest.rs` 末尾的 `#[cfg(test)] mod tests`，或并入 `style.rs` 现有 tests；照既有写法取前者）。
- 为什么挂在 `harvest` 内部开头而不是 UI arm：`style_ui.rs:200`（单本提取）、`:313`（批量）、`:453`（排队提取）与 `saobing-cli/src/main.rs:586` 全都经同一个 `style::harvest`，挂内部一处即 4 个入口＋CLI 自动生效，调用方零 diff（REQ-007）。
- root 的来源：harvest 的第一个参数 `root` 在 4 个调用点上传的都是文笔库根（`style_ui.rs` 的 `root`、CLI 的 `root`），因此前置直接用 `root`，天然不可能落到书目录；不引入 `novel_root()`、不引入 `cast::workshop::*`。
- 前置位置：插在 `path.is_file()`（:526）与「全书字数 < 200」（:539）两道既有校验之后、`let step = …` 之前——短到 harvest 自己都会拒的文件不去白烧一次模型。
- 关键复用：`cast::cast_scan(root, path, port, model, ctx, &CastScanOpts{chunk_chars:0,resume:true,merge:true,genre:"",known:None}, &mut adapt, stop)`。它内部落盘只走 `save(style_root, path, …)`（`scan_core.rs:313/:617/:673`）＝`cast::cast_file(root,path)`，即 `文笔库/.人物/<原书txt路径哈希>.json`——本单不需要为「只写文笔库」新增任何写口。
- 三个纯函数（便于单测，无副作用）：
  1. `pub fn needs_cast_build(root: &Path, path: &Path, port: u16) -> bool`
  2. `pub fn cast_build_target(root: &Path, path: &Path) -> PathBuf`（＝`crate::cast::cast_file(root, path)`）
  3. `pub fn cast_phase_frac(f: f64) -> f64`（0..1 → 0..0.15）与 `pub fn harvest_phase_frac(f: f64) -> f64`（0..1 → 0.15..1.0）
- 失败/panic 容错：照 `novel/n08/with_cast_in_import.rs:256` 的 `std::panic::catch_unwind(AssertUnwindSafe(...))` 写法，把 `cast_scan` 包起来；`Ok((false, msg, _))` 与 `Err(_)` 两条都只拼一句原因进报告，不返回 `Failed`，提取本体继续跑。
- 中断：`cast_scan` 自身在 `scan_core.rs:244` 见 `stop()` 即 `break` 并存表（返回 `(false, "…中途停了，表已存着…")`）；前置随后 `if stop() { return fail(…本文件既有中断措辞口径…) }`，不进提取循环。
- 报告措辞（REQ-009）：`harvest.rs:1063` 那句「这一版还没搬人物表（建不了表、也 grep 不出谁在场）」改为按实际状态分支——表建成了说「文笔库这份这次建好了（N 人 / M 条关系），段落仍按标签存，在场人物由补 who 那一步按这张表逐字对」；表没成保留原退化说明。只动这一句的条件与措辞，不重写其他文案。
- 可测性：全部用 `std::env::temp_dir()` 下 `sb-style-*` 前缀的临时目录（照 `style.rs:44` 的 `Tmp` 手法），构造「假文笔库根＋假小说根/书乙/.人物/」两套结构；不启模型服务、不打真实书路径、不读真实表内容。
- 回滚：`git revert` 本单提交即可——前置是纯增量的「有表就跳过」，回滚后文笔库回到「没表就按标签走」的旧行为，已建出来的表文件留着不影响任何既有读取。

## REQ-001 实现与验证
- `needs_cast_build(root, path, port) = port > 0 && path.is_file() && crate::cast::load(root, path).is_none()`。三项全是实时推导（端口、文件在不在、表文件在不在），没有任何缓存或标志位参与。
- `cast::load` 对「文件不存在」「json 解析失败」都返回 `None`（`store.rs:11` 先 `is_file()` 再 `load_file()`），即坏表会被重建覆盖，属既有 `cast_scan` 的 `merge` 语义，不额外处理。
- 验证：单测四条断言（无表＋port>0＋文件在 → true；已有表 → false；port==0 → false；文件不在 → false）＋静态自检确认无标志位。

## REQ-002 实现与验证
- 前置只以 `root` 调用 `cast::cast_scan`，目标路径由 `cast_build_target(root, path)` 给出＝`cast_file(root, path)`，父目录必是 `cast_dir(root)`。
- 新增代码里 SHALL 出现零个 `workshop::` 标识符（静态自检 grep 命中数＝0）。
- 验证：单测在临时目录同时建「文笔库根/.人物」与「小说根/书乙/.人物」两套结构，断言 `cast_build_target` 以 `cast_dir(style_root)` 为前缀、且 `!starts_with(book_dir)`。

## REQ-003 实现与验证
- 前置写口的唯一性由「只调 `cast::cast_scan(root, …)`」保证；书目录那份表由 `cast/workshop.rs` 独立存储，键不同、目录不同。
- 验证：单测①`cast::save(style_root, …)` 之后书目录表字节不变；②`cast_build_target` 不在书目录下（等价于「本单新增前置不会调工坊写口」的路径级证明）。工坊侧 `workshop::save_book` 不碰文笔库的隔离已由 QCK-248 用例覆盖，本单不重复。

## REQ-004 实现与验证
- 已有表 → `needs_cast_build` 为假 → 前置整段跳过，模型零调用；`cast_scan` 一次都不会进（它才会碰 `novel::chat_opt`）。
- 部分扫过的表同样算「已有表」（`load` 返回 `Some`），本单不续扫；续扫仍是 `style_ui.rs:487` 那个 arm 的职责（`resume` 由 args 给）。
- 验证：单测断言已有表时 `needs_cast_build` 为假；静态自检确认前置块里除 `cast_scan` 外无其他模型入口。

## REQ-005 实现与验证
- `cast_phase_frac(f) = 0.15 * f.clamp(0.0, 1.0)`；`harvest_phase_frac(f) = 0.15 + 0.85 * f.clamp(0.0, 1.0)`。
- 建表时传给 `cast_scan` 的闭包做 `{ &format!("先给文笔库建这本书的人物表（人物/年龄/性别）：{s}"), cast_phase_frac(f) }`；提取本体经同一层映射（把 `progress` 就地包成映射后的 `&mut dyn FnMut`），本体内建表前上报的 0.0 落到 0.15、循环里的 0.95 落到 0.9575 < 1.0，保持「保存完成前不到 100%」。
- 前置跳过（已有表/无模型）时 SHALL 直接把原始 `progress` 交给本体，映射层不介入，进度曲线与改动前逐点一致。
- 验证：单测断言映射端点、0.95 映射后 `< 1.0`、以及单调不减。

## REQ-006 实现与验证
- `stop()` 为真：建表段自己会停在半路并把已扫部分存表（`scan_core.rs:612-621`）；前置随后返回 `HarvestOutcome::Failed` 的「已中断」消息（沿用本文件既有中断消息口径，说明中断发生在建表这一步、段落一条都没动）。
- 建表失败/panic：`catch_unwind` 与 `Ok((false,…))` 两支都只生成一句原因，`cast_note` 带「没建成（降级：照旧按标签给参考）」，随后照常提取；`HarvestOutcome` 的判定完全由本体决定，与改动前一致。
- 建表成功：`cast_note = 文笔库人物表：N 人 / M 条关系。`（N/M 只取 `people`/`edges` 数组长度，绝不含人名），拼进 `msg` 开头。
- 验证：单测覆盖映射与路径；失败/中断分支不启真模型，改由静态自检核对分支存在（`catch_unwind`、`stop()`、降级文案）＋`cargo test` 全绿。

## REQ-007 实现与验证
- 4 个调用点（`style_ui.rs:200/:313/:453`、`saobing-cli/src/main.rs:586`）与 `style_ui.rs:487` arm 一律不改；`HarvestOpts` 字段不动（不新增 skip_cast 之类开关，避免把业务判断推给调用方）。
- 验证：`git diff --name-only` 静态自检里断言这些路径零出现。

## REQ-008 实现与验证
- 新增代码不新增任何 struct 字段、不写任何 json 键；判定只用 `path.is_file()` 与 `cast::load(...).is_none()`。
- 验证：静态自检在新增块里搜 `built|has_cast|cast_done|skip_cast` 之类的写入（含 `insert(`、`json!` 新键）要求零命中。

## REQ-009 实现与验证
- 工坊侧文件（`cast/workshop.rs`、`novel/**`、`novel_ui.rs`、`app.js`）零改动，由静态自检逐条列出并核对。
- `harvest.rs` 那句退化说明改为两分支措辞（见实现方案），只替换该 `if n_now > 0 { … }` 块内的一条 `push_str`。

## REQ-010 实现与验证
- `cargo test --offline --workspace`（基线 289 → ≥295）、`cargo build --offline --workspace`、`cargo fmt --all -- --check`、静态自检脚本 `python3 /tmp/qck249-assert.py` 四条命令各跑一次、输出落 `/tmp/qck249-*.log`。
- 真机冒烟只做只读项（`novel_job_status` busy=false、`import_cache_info` 条数/字节、`novel_view` books 数与书目录 `cast_file` 存在性），不点提取、不跑导入。

## 影响与回滚
- 影响面：只有文笔库提取流程的入口行为（多一次前置建表）＋`文笔库/.人物/` 多出的表文件（本就是既有 `cast_scan` 的产物形态）。工坊侧、前端、CLI 参数、既有按钮全部零改动。
- 兼容性：已导入过但没表的书，下次提取会自动补表；已有表的书完全不受影响。
- 回滚：`git revert` 本单提交；多余表文件无需清理（`incremental.rs` 的按人筛只会因此而更可用来不会误判）。
