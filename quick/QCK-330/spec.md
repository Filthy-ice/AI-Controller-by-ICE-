# QCK-330 · 文本模型服务页每行「移除」按钮＋后端 model_remove（回收站/彻底删除双口径）

## 原始意图与来源
用户 2026-12-28 晚对话：文本模型服务页「加上之后怎么移除呢？这个模型怎么移除呢？还有，能不能加一个同时移除本地模型文件的按钮」。leader 核查确认现状：页面只有「添加模型」入口（app.js:8948 formBox → call model_add → models_ui.rs:4-36 复制 GGUF 进 ~/llama.cpp/models），无任何移除入口，添加后只能手动进目录删文件；引擎页有 engine_remove（models_ui.rs:532-605，挪 data_dir/回收站/引擎 可还原）但模型没对齐该能力。用户模型目录实况：含分片模型（qwen4-gguf/UD-IQ4_XS/…-00001-of-00002.gguf ×2，两文件是一个模型）与共用 tokenizer/ 目录（qwen4-abliterated/ 下两个 .strata 共用），故移除必须分片成套、目录不碰。方案逐条向用户确认（每行红色移除按钮、confirmDeleteBox 弹框默认挪回收站、勾「彻底删除」真删释放磁盘、在跑硬拦先停再删、只允许删模型目录内文件、顺手清 prefs 三处残留），用户批准原话：「可以，软件操作界面调整整可以开票派单」＝全链授权。回收站与模型目录同盘（~/.local/share/ModelControllerRs 与 ~/llama.cpp 同在 /home），挪回收站不释放磁盘空间，弹框与返回文案均写明，要腾空间勾彻底删除。权威设计＝.qwen-progress/model-remove.md（成稿 A/B/C 以该文件为准，逐字落盘）。

## 目标与非目标
目标：①后端新命令 model_remove（models_ui.rs 新增函数＋lib.rs 分发一行）：入参 path/hard；守卫顺序＝模型目录内（canonicalize 前缀校验）→文件存在→分片展开成组（-<数字>-of-<数字> 尾缀同前缀同目录成套）→在跑服务硬拦（state servers 命中组内路径即 fail，绝不自动停服务）；动作＝hard 真删（先累计字节、逐个 remove_file）/默认 rename 挪 data_dir/回收站/模型/<unix秒>-<文件名>；只动文件绝不删目录；成功后清 prefs 三处残留（model_engine、autostart_models、model_locks，候选键含 clean_model_id/stem/family/rel_key）；返回文案按成稿 A-1 第 5 条逐字。②前端每行 ops 追加红色「移除」按钮（ICONS.del，data-row-remove），处理器用既有 confirmDeleteBox（QCK-266 已修 footerCheck 透传，返回 false 或 {hard}），在跑行前端先 toast 拦一道，成功后 refreshService。③守卫测试：Rust 纯函数（model_remove_group 分片展开、候选键生成）＋node 新测试文件断言关键串。④回归四件套基线只增不减。
非目标：弹框新增字段（用既有 confirmDeleteBox）；表格加列（colspan=9 不动）；自动停服务再删（永不）；mmproj 配件联动删除（不在本票）；回收站清空/还原 UI（手动进目录还原，同引擎口径）；引擎删除、model_add、远程模型区、其他页面零改动；小说侧/文笔库/saobing-core 零改动。
仓库范围：controller（crates/saobing-app：models_ui.rs、lib.rs、app/app.js、app/tests/）。行号为快照（HEAD=6a9b526），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 页面无模型移除入口；添加走 model_add 复制进 ~/llama.cpp/models | app.js:8948-8954、models_ui.rs:4-36（HEAD=6a9b526） |
| FACT | confirmDeleteBox 既有，footerCheck「彻底删除」透传 QCK-266 已修，返回 {hard} | app.js:785-791、调用样例 :3472/:4150/:7905 |
| FACT | 引擎删除口径＝rename 挪 data_dir/回收站/引擎/<ts>-<name>，可还原 | models_ui.rs:586-604 |
| FACT | 模型目录含分片（-00001-of-00002 ×2）与共用 tokenizer/ 目录 | /home/zhanghaobing/llama.cpp/models 实盘 Glob（2026-12-28） |
| FACT | data_dir=~/.local/share/ModelControllerRs，与模型目录同盘，挪回收站不释放空间 | paths.rs:5-6、:43-46 |
| FACT | 前端资源编译期 brotli 嵌入，build.rs 不监视 app/，改前端须强制重建 saobing-app 并解包比对 sha256 验证重嵌；对二进制明文 grep 前端串是假阴性 | 项目记忆「前端资源编译期brotli嵌入与重嵌验证」（12-27 实测） |
| FACT | 服务与 GUI 跑 target/debug/saobing-app（非 release） | QCK-328/329 装载实测 |
| ASSUMPTION | 纯增命令与按钮不改既有行为，cargo 665/0/1、node 260 基线只增不减 | V-001..V-004 验证 |

## 行为与验收
### REQ-001: 后端 model_remove
WHEN 前端以 {path, hard} 调 model_remove THEN 守卫 SHALL 按序执行：路径 canonicalize 后不在 ~/llama.cpp/models 下→fail「只允许移除模型目录（~/llama.cpp/models）内的文件」；非文件→fail「找不到这个文件」；分片（stem 带 -<数字>-of-<数字>）SHALL 展开为同目录同前缀同模式全部文件成套处理，非分片为单文件；组内任一文件被在跑服务（state servers rec.path）占用→fail「还有服务在用它（:<port>），先停掉再移除」，绝不自动停服务。动作：hard=true 逐个 fs::remove_file（先累计字节，中途失败 fail 并报已删/未删清单）；hard=false 逐个 rename 到 data_dir/回收站/模型/<unix秒>-<文件名>（建目录失败或 rename 失败均 fail 并报已挪/未挪清单，不回滚）；任何目录不进组、不删。文件操作全成功后 SHALL 清 prefs：model_engine/autostart_models（model_id 候选键：clean_model_id(stem)、stem、clean_model_id(family)）与 model_locks（rel_key 与 model_id 候选键），有移除才回写，返回文案按成稿逐字（含组后缀与配置残留处数分句）。lib.rs 分发 SHALL 新增 "model_remove" 一行，风格对齐 "model_add"。
边界：model_add/engine_remove/其余命令零改动；不新增依赖（分片尾缀手写解析）。

### REQ-002: 前端行按钮与弹框
WHEN 渲染文本模型服务页本地模型表 THEN 每行 ops SHALL 追加 ibtn-danger「移除」按钮（data-row-remove，ICONS.del，tooltip 说明回收站/彻底删除/分片成套/目录不碰/在跑先停）；点击时：在跑行 SHALL toast「它还在跑（:<port>），先点停止再移除」并 return；否则 confirmDeleteBox('移除模型', 含文件名、GiB、回收站同盘不释放空间与彻底删除后果的文案) → 取消 return → call('model_remove',{path,hard:!!d.hard}) → toast → ok 时 refreshService。表格列结构与空行 colspan SHALL 不动；不新增弹框字段。

### REQ-003: 守卫测试
WHEN 本票落地 THEN Rust 侧 SHALL 有 model_remove_group 纯函数测试（tempdir 构造两分片＋单文件＋tokenizer/ 子目录：分片成套只列两分片、不含单文件与目录；单文件只列自己）与候选键生成测试；node 侧 SHALL 新建 tests/qck330-model-remove.test.mjs 断言 app.js 含 data-row-remove、confirmDeleteBox('移除模型'、call('model_remove'，models_ui.rs 含「只允许移除模型目录」「还有服务在用它」「回收站与模型目录同盘」。

### REQ-004: 回归
WHEN 实施完成 THEN cargo test --workspace --offline SHALL 665 passed/0 failed/1 ignored 之上只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）260 之上只增不减；cargo build --offline exit0。

## 未决问题
无阻塞问题。mmproj 配件是否随主模型联动删除、回收站还原/清空 UI，留待用户后续裁定，不在本票。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户全链授权原话在案）。装载受 QCK-311 空闲门约束：socket 双槽 busy:false 才可重启 controller/GUI；8083/8089 模型进程全程不碰。停止条件：需要改动 confirmDeleteBox/modal 透传链（说明既有能力不够）、需要在表格加列、分片或共用目录语义与实盘不符、cargo/node 基线回归 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
后端函数与分发约 30 分钟；前端按钮与处理器约 15 分钟；守卫测试约 25 分钟；回归四件套约 25 分钟（前端改动需强制重建 saobing-app，构建时间略长）；票面收口约 15 分钟。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 665/0/1 只增不减），日志 /tmp/qck330-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 基线 260 只增不减，日志 /tmp/qck330-fmt.log、/tmp/qck330-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck330-build.log。
V-004 真机装载核验（空闲门双槽 busy:false 过门；cargo clean -p saobing-app 强制重建后 brotli 重嵌验证＝解包 tauri-codegen-assets 与源 app.js sha256 比对一致；debug 二进制裸 grep 后端串「model_remove」「只允许移除模型目录」≥1；restart controller＋GUI 惯例流程；ping/pong、双槽复查、journal panic=0）——required:true，装载收口另起单。
