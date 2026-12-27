# QCK-312 Basalt 显存预检误报：静态 13800 硬闸改自适应口径

## 背景
事故（2026-12-24 在案）：启动 8083（.basalt）接口回 ok=false「Basalt 口径装不下：显存 13800 MiB / 空闲 1148 MiB」，但进程实际起来且健康＝预检与实际矛盾。根因：crates/saobing-core/src/srv/feasibility.rs basalt 分支写死 `vram_mib=13800.0`、`ok = 13800 <= free-700`。而 Basalt 引擎自适应（专家可放内存、fit-max-tokens、vram-reserve-mib 700，见 basalt_run_config_with；自启更给 ram-reserve=0），实际显存占用远低于 13800 上界；engines_view 注记早已写明「启动占用按当前模型与显卡实测判定」。静态上界当硬闸＝误报。误报消费入口七处：srv/lifecycle.rs start() basalt 硬闸；models_ui.rs autostart_launch 预算跳过／已在跑分支再扣 13800（双重预留）／自启成功后虚扣；lib.rs snapshot autostart_planned 与 reserved_others 按 13800 预留；models_ui.rs autostart_reserved_vram 同上；前端 app.js 按后端 fit_ok 禁按钮（根因修好即通）。

## 需求
### REQ-001: feasibility basalt 分支改自适应口径
engine==basalt 或 .basalt 后缀路径：`ok` 恒 true；vram_mib 保留 13800 仅作上界参考；why 改「Basalt 自适应占用（专家可放内存、fit-max-tokens）：上界参考 13800 MiB / 空闲 X MiB，实际由引擎判定」；free<700 时追加「空闲极低，可能启动失败」提示（仍 ok=true，真失败由引擎自身报错 surfaced）；basis 文案不变。lifecycle.rs basalt 硬闸代码保留不动，fe.ok 恒真后自然放行；「强行启动」对其余引擎语义不变。
### REQ-002: autostart_launch 三口径对 basalt 豁免
已在跑分支：basalt 不再扣 fe.vram_mib（实际占用已含在 gpu_free_mib）；预算跳过判定：basalt 跳过；启动成功后：basalt 用 srv::gpu_free_mib() 重读实际空闲，其余引擎仍扣估计数。其余引擎行为一字不动。
### REQ-003: basalt 计划条目不计入固定预留
lib.rs snapshot autostart_planned（reserved_others 随之自动排除）与 models_ui.rs autostart_reserved_vram：生效引擎为 basalt 的条目 continue/return None 不计入。其余引擎预留逻辑一字不动。前端零改动；Cargo.toml 零改动。
### REQ-004: 守卫测试与回归边界
Rust 守卫（脱敏，不涉真实书名/人名）：engine_feasible 对 .basalt 路径返回 ok=true、why 含「自适应」、vram_mib=13800 上界保留、basis 不变；源码守卫锁死 autostart_launch 三口径豁免、autostart_planned 与 autostart_reserved_vram 排除 basalt、lifecycle 其余闸门与 force 语义符号在位；非 basalt 引擎（llama/strata/kobold/q4gguf）fit 判定/预留/force 语义与改前逐项一致（回归断言）。防后续编辑拆闸。

## 验收
V-001 cargo build --offline 通过＋cargo test --offline --workspace 全绿（含新守卫）＋cargo fmt --all 后 --check 零漂移，输出落 /tmp/qck312-build.log、/tmp/qck312-test.log、/tmp/qck312-fmt.log。
V-002 新守卫两支（core qck312_basalt可行性自适应＋app qck312_app层消费入口排除）本机实跑通过，basalt 预检不再硬拦、自启与预留不再按 13800 虚扣。
V-003 git diff 范围仅 feasibility.rs／srv.rs／models_ui.rs／lib.rs＋账本；前端 app.js/index.html/Cargo.toml 零改动；非 basalt 引擎口径逐符号回归直证。
V-004 整机装载验证（8083 basalt 自启、snapshot basalt 行 fit_ok=true、model_feasible fit_ok=true、8089 不受影响）——**冻结**：用户导入任务在跑，禁 restart/stop/kill 任何进程；待空闲门另录，本票收口时留 IMPLEMENTING。

## 风险
risk_assessment: 全部 false（单仓、预检口径放宽为自适应＋上界仅展示、可逆、无外部副作用、不改业务写路径；V-004 装载冻结不做）。残留口径缺口如实记录：model_feasible／snapshot reserved_others／autostart_fit 对 basalt 目标模型自身的 `fe.vram_mib <= free_eff-700` 静态比较成稿未列（存在其他计划预留>0 时 basalt 行仍按上界拦的场景），留主会话裁决是否另票。
