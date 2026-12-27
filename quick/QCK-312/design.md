Change: QCK-312
Version: v0.1
Spec-Hash: 24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

# QCK-312 · Design

## 实现方案
单仓 controller（本仓库），branch main。机械规则：Basalt 是自适应引擎（专家可放内存、fit-max-tokens、vram-reserve-mib 700；自启 ram-reserve=0），控制器不得用静态上界 13800 硬拦，也不得把上界当固定预留扣给别的模型。改动业务文件四个：crates/saobing-core/src/srv/feasibility.rs、crates/saobing-app/src/models_ui.rs、crates/saobing-app/src/lib.rs，另两文件加守卫测试（crates/saobing-core/src/srv.rs、crates/saobing-app/src/lib.rs 测试模块）。lifecycle.rs 零改动（fe.ok 恒真后 basalt 硬闸自然放行，代码与 force 语义保留）。前端、Cargo.toml 零改动。

## REQ-001 实现与验证
feasibility.rs basalt 分支：删 `let ok = vram_mib <= free_mib - 700.0;`，改 `ok: true`；`let low_free = free_mib < 700.0;`，why 改「Basalt 自适应占用（专家可放内存、fit-max-tokens）：上界参考 13800 MiB / 空闲 X MiB，实际由引擎判定」，low_free 时追加「；空闲极低，可能启动失败」（仍 ok=true）；vram_mib=13800 上界参考保留，basis 文案一字不动。lifecycle.rs:209-216 basalt 硬闸 `!fe.ok && !spec.force` 代码保留。验证：core 守卫测试对本机 .basalt 断言 ok=true/why 含「自适应」/vram_mib==13800/basis 不变；源码守卫锁死 basalt 分支禁现 `<= free_mib - 700.0`、低空闲提示在位、lifecycle 三处其余闸门符号与 `!fe.ok && !spec.force` 在位。

## REQ-002 实现与验证
models_ui.rs autostart_launch 三口径：①已在跑分支取 eng_running=autostart_cfg_engine 后 `if eng_running != "basalt"` 才扣 vram_mib（在跑 Basalt 实际占用已含于 gpu_free_mib，不双重预留）；②预算跳过条件加 `eng_for_fit != "basalt"`（自适应引擎不按上界做预算跳过）；③启动成功 Ok 分支 `engine == "basalt" || eng_for_fit == "basalt"` 时 `free_rem = srv::gpu_free_mib()` 重读实际空闲，否则仍 `free_rem.saturating_sub(fe.vram_mib)`。其余引擎路径一字不动。验证：app 源码守卫断言三个条件串在位＋`free_rem.saturating_sub(fe.vram_mib)` 回归断言保留。

## REQ-003 实现与验证
lib.rs snapshot 的 autostart_planned 闭包算出 engine 后 `if engine == "basalt" { return None; }`——basalt 条目不进计划预留，reserved_others 随之自动排除；models_ui.rs autostart_reserved_vram 循环 `if engine == "basalt" { continue; }`。验证：app 源码守卫断言两处排除在位＋reserved_others/model_feasible/autostart_fit 静态判定公式逐串回归。前端零改动：app.js fit_ok 消费链随后端口径自然通。
补全（T-005，裁决偏离②）：上段「reserved_others/model_feasible/autostart_fit 静态判定公式原样」仅对非 basalt 目标成立——三处对 basalt 目标自身的 `<= free_eff-700` 直连比较已改走共享判定 `reserved_fit_ok`（basalt 跳过上界比较、fit_ok 跟随 fe.ok；非 basalt 公式逐字不变），snapshot 行 embed（need_mib=374）判定不受影响。

## REQ-004 实现与验证
两支 Rust 守卫（脱敏，tmp 临时文件，不涉真实书名/人名）：srv.rs `qck312_basalt可行性自适应不硬拦且其余引擎闸门原样`（运行时 ok=true×{basalt,llama}引擎名、非 .basalt 后缀同口径、源码锁 basalt 分支/尾闸/q4gguf 闸/lifecycle 符号）；lib.rs `qck312_app层消费入口对basalt排除上界预留与预算跳过`（launch/reserved/planned 切片断言＋非 basalt 公式回归；T-005 后追加三入口切片断言 reserved_fit_ok 路由/advisory/禁直连比较＋函数级 `qck312_reserved_fit_ok_basalt不硬拦且非basalt按静态判定`）。cargo build/test --offline --workspace 全绿＋fmt --check 零漂移，日志落 /tmp/qck312-{build,test,fmt}.log 与 /tmp/qck312b-*.log。

## 影响与回滚
影响面＝basalt 预检/自启/预留三口径，其余引擎逐项不变（守卫回归断言锁死）。残留口径缺口（主会话裁决 2026-12-27 偏离②已补全）：model_feasible／snapshot reserved_others／autostart_fit 对 basalt 目标模型自身的 `fe.vram_mib <= free_eff-700` 静态比较已收进共享判定 models_ui.rs `reserved_fit_ok(is_basalt, fe_ok, need_mib, free_eff)`——basalt 分支不做上界比较、直接跟随 fe.ok（绝不置 false），reserved>0 时三处 why 追加 advisory「；其他随软件启动预留 X MiB（自适应引擎不按上界硬拦，实际由引擎判定）」；非 basalt 公式（fe_ok && need<=free_eff-700）与 fits/why 文案逐串原样。is_basalt 判定与 feasibility.rs 同口径（engine=="basalt" || 路径 .basalt 后缀；snapshot 行 use_eng/low 且 embed 行不受影响）。守卫更新：三处源码断言锁「basalt 分支不做静态上界比较」＋非 basalt 回归断言＋函数级断言 qck312_reserved_fit_ok（reserved>0 场景 basalt true、同条件非 basalt 按静态判定）。回滚＝git revert 两测试文件＋三业务文件片段。

## 验证层次
本地层：cargo build/test/fmt＋守卫（V-001..003，VERIFIED_CODE/local）。整机层：V-004 装载验证**冻结**——用户导入任务在跑，禁 restart/stop/kill；待空闲门另录（restart 前经 socket 复查 novel_job_status＋style_job_status 脱敏落 /tmp/qck312-baseline.txt）。票收口留 IMPLEMENTING，不记 VERIFIED_RUNTIME。
