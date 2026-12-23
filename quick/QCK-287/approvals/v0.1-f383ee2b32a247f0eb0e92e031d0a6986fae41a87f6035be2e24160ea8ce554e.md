# QCK-287 · 侧栏资源读数全局实时刷新

## 原始意图与来源
- 2026-12-22 用户确认的缺陷与改法（主会话裁定）：左侧栏的内存 / 显存 / CPU 读数只在「模型服务」页才会刷新，切到小说工坊、文笔库等其它页后数字冻在旧值上（实测界面显示 35%，真实占用 85%）。
- 根因（已核源码，基线 cff0baf）：
  - paintSidebar 全仓唯一调用点是 refreshService（crates/saobing-app/app/app.js:1328，函数体 :1325 起）。
  - refreshService 的 3s 定时器只在 service 页挂（app.js:727 `timers.push(setInterval(refreshService, 3000))`）。
  - showPage 切页时把 timers 全部 clearInterval 并清空（app.js:717-718），因此离开 service 页后再无人调用 paintSidebar。
  - 侧栏是全局常驻 DOM（收起态环形仪表 + 展开态进度条 + 标题栏 top-* 三处都在 paintSidebar 里写，app.js:763-808），读数不刷新＝跨页显示过期值。
- 算法本身正确、不改：`(MemTotal − MemAvailable)/MemTotal`（crates/saobing-app/src/lib.rs:736-750 ram_used_mib，与 :720-734 ram_used_total_mib 同式，Vitals 同口径）。本单只补「刷新触发」与一条轻量后端 op。

## 目标与非目标
- 目标：后端新增轻量 op `side_stats`，只组装侧栏需要的 cpu / gpu 两块，字段形状与 snapshot 对应部分逐字段一致；不做 scan / store / services / profiles / remote 等重活。
- 目标：前端加一个**不进 timers 数组**的全局 3s 定时器调用 side_stats 并 paintSidebar，初始化时先立即调一次；由此任一页面下侧栏读数都实时。
- 目标：refreshService 里原有 paintSidebar 调用与 snapshot 链保持不动（service 页仍由 snapshot 顺带刷一次，两路都走同一 paintSidebar，收起态环形与展开态进度条一起生效）。
- 非目标：不改内存/显存/CPU 任何计算口径与公式；不改 Vitals 显示逻辑；不动其它页面的定时器与刷新逻辑；不改 saobing-core 任何文件（只调用其现成 `gpu::probe_quick()`）；本单不提交、不推送、不重启服务与界面、不跑全 workspace 回归、不读写任何真实书稿内容。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | paintSidebar 唯一调用点为 refreshService:1328，其定时器仅 service 页挂（loadPage:727），showPage:717-718 清空 timers | app.js:717-748、:763-808、:1325-1328，基线 cff0baf，2026-12-22 |
| VERIFIED_CODE | snapshot 的侧栏字段为 `gpu:{gpus[],note,ram_total_mib,ram_used_mib}` 与 `cpu:{percent,cores,threads,model}`（lib.rs:976-977），paintSidebar 恰读这些键 | lib.rs:752-1002、app.js:763-808，基线 cff0baf |
| VERIFIED_CODE | cpu_stats()（lib.rs:496-543）非阻塞：读 /proc/stat 差分，两次采样间隔 <600ms 时复用上次百分比；gpu::probe_quick()（saobing-core/src/gpu.rs:106）有 2s 结果缓存 | 源码直读，基线 cff0baf |
| VERIFIED_CODE | dispatch 为扁平 match（lib.rs:39-41 起），无 op 白名单；run_dispatch 未列入桌面本地表时走常驻服务 IPC（main.rs:336-359），CPU/显存探测在同机任一进程口径一致，故无需改路由表 | main.rs:336-360，基线 cff0baf |
| ASSUMPTION | 3s 全局轮询一次 /proc/meminfo + /proc/stat + probe_quick（缓存内为内存拷贝）的开销可忽略，不影响界面流畅 | 推断，2026-12-22；真机观感交用户验收 |

## 行为与验收
### REQ-001: 后端新增 side_stats 轻量 op
lib.rs SHALL 在 dispatch 的 `"snapshot"` 分支紧邻处新增 `"side_stats" => side_stats()`。`fn side_stats()` SHALL 只调用 `gpu::probe_quick()` 与 `cpu_stats()` 与 `ram_used_mib()`，SHALL NOT 调用 scan::scan_home / store::load_state / store::load_prefs / srv::server_status / ctx_profiles_view / remote::list_ui 等 snapshot 重活。返回 SHALL 为 `{"ok":true,"cpu":{"percent","cores","threads","model"},"gpu":{"gpus":[{"index","name","total_mib","used_mib","free_mib","backend"}],"note","ram_total_mib","ram_used_mib"}}`，其中 cpu / gpu 两块 SHALL 与 snapshot 里对应部分逐字段一致（同一构造代码，避免形状漂移）。

### REQ-002: snapshot 侧栏字段形状不变
snapshot 返回的 `cpu` 与 `gpu` 两个键的字段名、取值来源、计算函数 SHALL 与本单开工前完全一致（同式同口径）；允许把构造逻辑抽成 side_stats 与 snapshot 共用的私有函数（纯重构，不改输出）。其余 snapshot 键（models/services/prefs/…）SHALL NOT 受本单影响。

### REQ-003: 前端全局定时器不受切页清理
app.js SHALL 新增全局刷新函数（调用 `call('side_stats', {})` 成功后 paintSidebar）与一个**直接由顶层 setInterval 持有、绝不 push 进 timers 数组**的 3000ms 定时器；SHALL 在初始化时先立即调一次，避免首屏最长 3s 空窗。因 timers 仅由 showPage 清理（app.js:717），本定时器 SHALL 在任一页面下持续运行。

### REQ-004: 失败单次不炸界面
全局刷新 SHALL 对 `ok:false`、缺 cpu/gpu 键、或调用异常做守卫（跳过本次绘制，等下一轮）；SHALL NOT 因单次后端失败中断定时器或抛未捕获异常。原 `timers` 语义、`refreshService` 内 paintSidebar 调用、其它页面刷新逻辑 SHALL NOT 改动。

### REQ-005: 不改算法与口径
内存 SHALL 继续取 `(MemTotal − MemAvailable)/MemTotal`（缺 MemAvailable 退回 MemFree）；显存/内存总量继续取 probe 的 `ram_total_mib`；CPU 继续用 cpu_stats 差分。收起态环形仪表（setRing）与展开态进度条、标题栏 top-vram/top-ram/top-cpu 均由同一 paintSidebar 写入，SHALL 一起变为实时。

### REQ-006: 验证与脱敏
V-001 `cargo test -p saobing-app` SHALL 全绿（基线 8 过 0 败）；V-002 `node --check crates/saobing-app/app/app.js` SHALL 通过；V-003 静态断言：`side_stats` 分支存在于 dispatch，且全局定时器所在语句未被 push 进 timers（grep 证据落文件）；V-004 `cargo fmt -p saobing-app -- --check` SHALL 通过。全部证据 SHALL 只含代码结构与脱敏数字，不含真实书名、人物名、章节正文、书稿计划。真机跨页读数实时性由用户界面验收，本单不重启服务与界面。

## 未决问题
无阻塞问题。service 页上 snapshot 定时器与新的全局定时器并存（同为 3s 周期），paintSidebar 会被两条路径先后写入同一 DOM，值同源同口径，属可接受的重复绘制（一次 DOM 写约 12 个节点）。

## 允许动作与停止条件
批准仅允许本地后端 op 与前端定时器的设计、实现与验证（local-delivery）。不部署、不推送、不重启服务、不动用户书数据、不改 saobing-core。若发现 side_stats 与 snapshot 侧栏字段无法共用同一构造（形状漂移），记录 SPEC_DEVIATION 退回评审。

## 时间估算
后端 op + 共用构造抽取约 20 分钟；前端全局定时器约 10 分钟；验证与单据门禁约 20 分钟；无外部等待。真机跨页观感验收为用户时间，不计入开发。
