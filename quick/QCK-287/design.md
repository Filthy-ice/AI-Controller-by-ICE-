Change: QCK-287
Version: v0.1
Spec-Hash: f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

# QCK-287 设计与实现要点

## 总览
- 改动文件仅 2 个：crates/saobing-app/src/lib.rs（新增 `side_stats` op ＋ 把 snapshot 尾部 cpu/gpu 两块构造抽成共用私有函数）、crates/saobing-app/app/app.js（新增 `refreshSideStats()` ＋ 顶层全局 3s 定时器 ＋ 初始化立即调一次）。
- 缺陷本质是「刷新触发器随页签消失」：paintSidebar 唯一入口挂在 service 页的 timers 上，showPage 切页即 clearInterval；侧栏 DOM 全局常驻，于是显示过期值。修法是给侧栏一条**与页签生命周期无关**的独立刷新链，而不是把 snapshot 塞进每一页。
- 全程不改任何计算口径：`(MemTotal − MemAvailable)/MemTotal`（lib.rs:736-750）、`probe.ram_total_mib`、`cpu_stats()` 差分、显存 used/total 比值原样复用。saobing-core 零改动（只调用其现成 `gpu::probe_quick()`）。

## 为什么新增 op 而不是复用 snapshot
snapshot 每次要做 scan_home 目录扫描、逐模型 engine_feasible、server_status、profiles、remote 列表、prefs/state 读盘（lib.rs:752-963），把它每 3 秒在全页面跑一遍代价与风险都远高于需求；侧栏只需要 cpu 与 gpu 两个小块。故新 op 只组装这两块，形状与 snapshot 逐字段一致，避免为侧栏付全书扫描的成本。

## REQ-001 实现与验证
- lib.rs dispatch 在 `"snapshot" => snapshot(),` 紧邻处加 `"side_stats" => side_stats(),`（无 op 白名单需登记；`is_desktop_local` 未列入即走常驻服务 IPC，与 snapshot 同路由，同机探测口径一致，故不改 main.rs）。
- 新增 `fn side_stats() -> Value`：只调 `gpu::probe_quick()`、`cpu_stats()`、`ram_used_mib()`，返回 `{"ok":true,"cpu":…,"gpu":…}`。不调 scan/store/srv/ctx_profiles_view/remote。
- 验证：V-003 静态 grep（dispatch 分支与函数体存在）；V-001 cargo test 编译＋既有派发测试绿。

## REQ-002 实现与验证
- 把 snapshot 末尾 json! 里的 `"cpu"` 与 `"gpu"` 两段构造提出为私有函数（`fn cpu_block() -> Value`、`fn gpu_block(probe: &gpu::Probe) -> Value`），snapshot 与 side_stats 共用同一份代码；这样「形状完全一致」由编译器与代码复用保证，而不是靠两处手抄对齐。
- snapshot 的其余键（models/quants/services/remote_models/prefs/profiles/notes/root）一字不动；`cpu_pct…` 原本在 :769 解构、:977 使用，改为在 :977 处由 `cpu_block()` 单点产生（cpu_stats 内部只读 /proc/stat ＋ 缓存拓扑，无副作用与输出差异）。
- 验证：V-001（既有 `每个页面的首个读取命令都能跑通不崩` 测试断言 snapshot 含 gpu 键，仍在）；diff 核对 snapshot 输出的键集合未变。

## REQ-003 实现与验证
- app.js 在 paintSidebar 之后新增 `async function refreshSideStats()`：`const d = await call('side_stats', {})`，成功且结构齐备则 `paintSidebar(d)`。
- 注册点选在全局初始化块（app.js:5341 起，与既有 `setInterval(checkNovelJob, 1000)`、`setInterval(checkStyleJob, 1000)` 同级）：`refreshSideStats(); setInterval(refreshSideStats, 3000);`——返回值不接入 `timers`（`timers` 仅在 loadPage 内 push、只在 showPage:717 被清），因此切页不影响它。
- 初始化立即调一次，避免首屏最长 3s 空窗；service 页仍保留 refreshService 里的 paintSidebar（不动）。
- 验证：V-002 node --check；V-003 grep 全局 `setInterval(refreshSideStats, 3000)` 存在。

## REQ-004 实现与验证
- 守卫：`try { const d = await call(...); if (d && d.ok && d.gpu && d.cpu) paintSidebar(d); } catch (e) { /* 单次失败跳过本轮 */ }`。后端 fail() 返回 `{ok:false,msg}` 时不绘制、不抛错；`call` 自身失败会 toast 一次并被 catch 吞掉，定时器继续跑。
- 不动 `timers` 语义、不动其它页面的 loadPage 分支。
- 验证：V-003 机械断言 `refreshSideStats` 相关行里不出现 `timers`（防止被误纳入页签级清理）。

## REQ-005 实现与验证
- 算法零改动：本单不触碰 ram_used_mib / ram_used_total_mib / cpu_stats / probe 的字段计算；`ram_total_mib` 仍取 `probe.ram_total_mib`、`ram_used_mib` 仍取 lib.rs:736 的 ram_used_mib()。
- 收起态环形（setRing）、展开态进度条（side-*-fill）、标题栏 top-vram/top-ram/top-cpu 全在 paintSidebar 内（app.js:763-808），故一条链同时生效。
- 验证：diff 中不含任何公式行改动（V-003 附带 grep 公式仍在原处）。

## REQ-006 实现与验证
- V-001 `cargo test --offline -p saobing-app`（基线 8 过 0 败）；V-002 `node --check crates/saobing-app/app/app.js`；V-003 静态断言（op 存在＋全局定时器不在 timers 里）；V-004 `cargo fmt -p saobing-app -- --check`。输出落 /tmp/qck287-tests.log 与 /tmp/qck287-diff.txt。
- 不跑全 workspace 测试/构建（由收口单做）；不 commit/push；不重启服务与 GUI；不碰 8083/8089；不读写书稿与人物表内容。
- 局限（如实声明）：静态与单元测试只能证明 op 存在、返回形状与页签清理无关，不能证明真机跨页读数跳变的观感；跨页实时性由用户界面验收。cargo 构建锁可能与并行的 core 改动执行器互斥，属正常等待，不因此改跑法。
