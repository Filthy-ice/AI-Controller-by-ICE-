Change: QCK-312
Version: v0.1
Spec-Hash: 24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 feasibility.rs basalt 分支改自适应口径：ok 恒 true、vram_mib=13800 仅作上界参考、why 含「自适应/实际由引擎判定」、free<700 追加低空闲提示、basis 不动；lifecycle.rs basalt 硬闸核实零改动（fe.ok 恒真自然放行，force 语义保留） | controller | REQ-001
  Code/Test: crates/saobing-core/src/srv/feasibility.rs
- [x] T-002 models_ui.rs autostart_launch 三口径对 basalt 豁免：已在跑分支不扣上界、预算跳过判定豁免、启动成功重读 srv::gpu_free_mib()；其余引擎路径一字不动 | controller | REQ-002
  Code/Test: crates/saobing-app/src/models_ui.rs
- [x] T-003 lib.rs autostart_planned 与 models_ui.rs autostart_reserved_vram 排除 basalt 条目不计固定预留（reserved_others 随之自动排除）；前端/Cargo.toml 零改动 | controller | REQ-003
  Code/Test: crates/saobing-app/src/models_ui.rs
- [x] T-004 守卫测试两支（Rust 脱敏）：core 运行时 ok=true/why/basis＋feasibility/lifecycle 源码锁；app launch/reserved/planned 排除＋非 basalt fit/预留/force 公式回归断言；cargo build/test/fmt 全绿落 /tmp/qck312-*.log | controller | REQ-004
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-core/src/srv.rs
- [x] T-005 补全三入口静态上界硬闸（裁决偏离②）：models_ui.rs 新增共享判定 reserved_fit_ok（basalt 跳过 need<=free_eff-700 直跟 fe.ok，非 basalt 公式逐字不变）；snapshot reserved_others 块／model_feasible reserved>0 分支／autostart_fit 改走该判定，basalt 预留>0 时 why 追加自适应 advisory 绝不置 false；is_basalt 判定与 feasibility.rs 同口径；守卫更新（三入口切片断言＋函数级断言＋非 basalt 回归逐串原样） | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-app/src/models_ui.rs
