Change: CHG-030
Version: v0.1
Spec-Hash: d6f75abf7db13e11acaecb98d078d1258147c0922d37b68374d0187a1e1a9e1c

# CHG-030 设计（实施镜像 .qwen-progress/chg030-power-in-import.md 已确认方案）

导入收口段（分段续跑 finish_segmented_import）在已写章任务单反推之后、时间线尾巴之前自动跑实力维度提议（弹窗确认）＋实力提取，guarded 不阻断；势力扫描提示词家庭口径从「可以」改「一律」。只动 saobing-core 与 saobing-app 接线，前端零改动。
实施偏差注记（源码核定）：finish_segmented_import 实际只由 novel_import_resume 到达（分段收口/续跑路径）；不勾分段的「一口气」整本导入本就不经过该函数、也不跑已写章任务单反推（CHG-026 基线同款），故实力步随收口段一并只挂分段收口路径；穿参链＝novel_ui.rs import_resume job → novel_import_resume → finish_segmented_import（novel_import 不在链上，未加死参）。

## REQ-001 实现与验证
E1 crates/saobing-core/src/novel/n08/with_cast_in_import.rs:1994 新增 pub type PowerDimsCb<'a> = &'a dyn Fn(&Value) -> Option<Value>;（与 StyleCb 同款）；
E2 :1741-1746 novel_import_resume 签名尾加 power_dims_cb: Option<PowerDimsCb<'_>>，:1972 处透传给 finish_segmented_import（:1999-2010 签名同步加参）；
E3 :2043-2070 finish_segmented_import 内、已写章任务单块之后新增 guarded 块：cur_port()!=0 && !stop() 时 guarded_cast_step("实力体系提取", ||{ power_dimensions(name,false,pd,stop,power_dims_cb) →（失败早返只记说明）盘上 power_load dimensions 非空 → power_extract(name,false,pd,stop)；两步消息「{}；{}」合并；pd 只映射 pct＝0.97+0.01*f（已写计划 0.96-0.97 之后、时间线 0.985-0.995 之前，不重叠），文案透传 power_dimensions/power_extract 内部既有「实力体系：…」口径；消息并入 out 前缀「实力体系：」（镜像「已写章任务单：」）；
E4 crates/saobing-app/src/novel_ui.rs:1312-1319 import_resume job 镜像 blueprint 接线：pd_cb = ask_power_dimensions 闭包，Some(&pd_cb) 传入；测试路径传 None。
验证：V-001（cargo workspace 全绿＋收口链集成夹具）＋V-004（装载#7 真书尾巴弹窗实测，本票不 record）。

## REQ-002 实现与验证
guarded_cast_step 包裹＝panic/内部异常只出说明（镜像 :2019 已写章任务单先例）；power_dimensions 取消/判无/模型失败返回 ok=false→早返不调提取，仅记说明；断点 .导入进度.json 与 .导入中 照删、收口照返回 (true,out)——块失败路径不动其后的 _timeline_import_tail 与删断点语句；两步 force=false：已有维度跳过提议、体系与 power_plan_sha 一致跳过提取，不覆盖用户手改；手动入口 novel_ui.rs power_extract/power_dimensions job 分支（:1162/:1170）零改动。
验证：V-001 夹具 收口实力步无服务只记说明不阻断（port=1：消息含说明、弹窗回调 0 次、实力文件不落盘、断点删）＋实力步内部异常被捕获只记说明。

## REQ-003 实现与验证
with_cast_in_import.rs:228 faction_scan_prompt 中「家庭题材的书里家族可以作为最小势力单元」逐字改「家庭题材的书里，只要存在共同生活的家庭或家族，就一律计为最小势力单元并报「有」」；前后句（"正式组织算，临时结伴不算""确实没有就报「无」，绝不硬造"）一字不动。全树 grep 复核旧措辞仅 .qwen-progress 文档引述残留（非代码）。
验证：V-002 夹具 势力家庭口径一律措辞且旧措辞零命中（含本 crate 全 src/ .rs 扫描 0 命中，旧措辞字面量拆分书写防自引用，faction.rs 专名守卫同款手法）。

## REQ-004 实现与验证
单测三支落 with_cast_in_import.rs guard_tests（:2091/:2101/:2136）；novel_ui.rs 守卫「续跑分支必须把蓝图回调传给 novel_import_resume」同步为双回调断言（:1690-1698）；回归 cargo test --offline --workspace（/tmp/chg030-test.log）＋cargo fmt --check --all（/tmp/chg030-fmt.log）；node 不跑（无前端改动）。
验证：V-001＋V-003（fmt 零漂移）＋单票 validate。

## 影响与回滚
涉及 controller 仓两文件：crates/saobing-core/src/novel/n08/with_cast_in_import.rs、crates/saobing-app/src/novel_ui.rs。回滚＝git revert 本票改动即可（无数据迁移、无配置变更；断点格式不变）。

## 验证层次
V-001..003 本地 cargo/fmt；V-004 装载#7 真机（本票停 IMPLEMENTING，不 record）。
