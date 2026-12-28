Change: QCK-330
Version: v0.1
Spec-Hash: ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

# QCK-330 · Design

## 实现方案
文本模型服务页补「移除模型」能力，改动集中在 crates/saobing-app 四处：models_ui.rs 新增 model_remove 函数（对齐 engine_remove 的回收站口径）、lib.rs 命令分发加一行、app/app.js 行按钮＋处理器（用既有 confirmDeleteBox，零新增弹框字段）、app/tests/ 新增守卫测试文件。权威设计＝.qwen-progress/model-remove.md（成稿 A/B/C 逐字落盘）。行号为快照（HEAD=6a9b526），落盘前现场 re-grep。核心口径：默认 rename 挪 data_dir/回收站/模型/<unix秒>-<文件名>（可还原，同盘不释放空间）；hard=true 真删释放磁盘；分片模型（stem 带 -<数字>-of-<数字>）同目录同前缀成套处理；只动文件绝不删目录（tokenizer/ 共用）；在跑服务硬拦（state servers 命中即 fail，绝不自动停服务，8083/8089 红线）；canonicalize 前缀校验只允许删 ~/llama.cpp/models 内文件；文件操作成功后清 prefs 三处残留（model_engine/autostart_models/model_locks）。分片展开与候选键生成抽成纯函数便于单测；分片尾缀手写解析，不引入 regex 等新依赖。前端改动涉及 brotli 重嵌：build.rs 不监视 app/，装载前须 cargo clean -p saobing-app 强制重建并解包 tauri-codegen-assets 与源 app.js 做 sha256 比对验证（明文 grep 前端串是假阴性，不得当判据）。

## REQ-001 实现与验证
models_ui.rs 新增 `pub(super) fn model_remove(p: &Value) -> Value`：入参 path/hard；守卫顺序＝canonicalize 前缀（fail「只允许移除模型目录（~/llama.cpp/models）内的文件」）→ is_file（fail「找不到这个文件」）→ 分片展开（纯函数 model_remove_group：stem 带 -<数字>-of-<数字> 尾缀时组＝同目录同前缀同模式全部文件排序，否则单文件）→ 在跑守卫（store::load_state servers 任一 rec.path 命中组内文件即 fail「还有服务在用它（:<port>），先停掉再移除」）。动作：hard 先累计字节再逐个 remove_file（中途失败 fail 报已删/未删）；默认 create_dir_all 回收站后逐个 rename（失败 fail 报已挪/未挪，不回滚）；目录永不进组。成功后 prefs 清理：候选键＝clean_model_id(主stem)/主stem/clean_model_id(model_quant family)/model_rel_key，从 model_engine、autostart_models（model_id 键）、model_locks（rel_key 与 model_id 键）移除，有移除才 store::write_json 回写并计 N。返回文案成稿逐字（soft/hard 两版＋分片组后缀＋「已清理配置残留 N 处」/「（无配置残留）」）。lib.rs 在 "model_add" 分发旁加 "model_remove" 一行，风格对齐现场。验证：Rust 纯函数单测＋cargo 全绿＋装载后真机点按。

## REQ-002 实现与验证
app.js 行渲染 ops 数组（约 :1774-1788）随软件启动按钮后追加 ibtn-danger「移除」按钮（data-row-remove="${i}"、ICONS.del、tooltip 写明回收站/彻底删除/分片成套/目录不碰/在跑先停）；bindModelRowHandlers（约 :1934，参照 data-row-stop 处理器 :2024-2030）新增 click 处理器：m.running 时 toast「它还在跑（:port），先点停止再移除」return；否则 confirmDeleteBox('移除模型', 文件名＋GiB＋同盘不释放空间与彻底删除后果文案) → d 为假 return → call('model_remove',{path:m.path,hard:!!d.hard}) → toast → ok 时刷新服务页（函数名现场 re-grep，参照 :8953 refreshService()）。表格列结构、空行 colspan=9、confirmDeleteBox/modal 透传链零改动。验证：node 守卫测试断言关键串＋前端重嵌 sha256 比对＋真机点按。

## REQ-003 实现与验证
Rust：model_remove_group tempdir 测试（两分片＋同前缀单文件＋tokenizer/ 子目录：分片成套只列两分片、不含单文件与目录；单文件只列自己）；候选键生成测试（键集含 clean_model_id/stem/family/rel_key）。Node：新建 app/tests/qck330-model-remove.test.mjs（参照 qck308-nv-icon-buttons.test.mjs 读源码断言模式），断言 app.js 含 data-row-remove、confirmDeleteBox('移除模型'、call('model_remove'；models_ui.rs 含「只允许移除模型目录」「还有服务在用它」「回收站与模型目录同盘」。禁改既有测试意图。

## REQ-004 实现与验证
回归四件套：cargo test --workspace --offline 基线 665 passed/0 failed/1 ignored 只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）基线 260 只增不减；cargo build --offline exit0。日志 /tmp/qck330-*.log。

## 影响与回滚
新增命令与行内按钮，既有命令、弹框链、表格结构、远程模型区、其他页面与 saobing-core 零改动；手改模板/占位符机制不涉及。删除动作本身不可逆（hard）或半可逆（回收站手动还原），故守卫双保险（前端在跑 toast＋后端在跑 fail、路径前缀校验、目录不碰）。回滚：revert 本票提交即恢复现状（页面回到无移除入口）。

## 验证层次
本地：V-001 cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（空闲门授权后：cargo clean -p saobing-app 强制重建→brotli 解包 sha256 比对重嵌→debug 二进制裸 grep 后端串「model_remove」「只允许移除模型目录」→restart controller＋GUI 惯例流程→ping/pong、双槽 busy:false 复查、journal panic=0）——required，另单。无沙箱/生产/跨仓契约，environment local。
