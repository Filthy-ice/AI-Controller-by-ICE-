Change: HIST-001
Version: v1.0
Spec-Hash: c16fcb86a05306d39808bc161fb73d497b8832bf4a7a5bbfce67ef0d0ddc2e8f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 基线登记：桌面壳/常驻服务/弹框/托盘/主题运行时 | controller | REQ-001
  Code/Test: crates/saobing-app/src/main.rs, crates/saobing-app/app/app.js
- [x] T-002 基线登记：文本模型服务四引擎/显存闸门/自启/ctx 实测 | controller | REQ-002
  Code/Test: crates/saobing-core/src/srv.rs, crates/saobing-core/src/bench.rs
- [x] T-003 基线登记：小说工坊写作/记忆/计划/章节/回退全套 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n14.rs, crates/saobing-app/src/lib.rs
- [x] T-004 基线登记：文笔库索引/检索/提取/复核/参考/ST 导出 | controller | REQ-004
  Code/Test: crates/saobing-core/src/style.rs
- [x] T-005 基线登记：人物表扫描/合并/编辑/快照/回退与小说同步 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast.rs
- [x] T-006 基线登记：ComfyUI/opencode/SillyTavern 集成 | controller | REQ-006
  Code/Test: crates/saobing-core/src/comfy.rs, crates/saobing-core/src/opencode.rs, crates/saobing-core/src/st.rs
- [x] T-007 基线登记：日志页与安装向导 | controller | REQ-007
  Code/Test: crates/saobing-core/src/logs.rs, crates/saobing-core/src/install.rs
- [x] T-008 基线登记：CLI 与配置/数据路径布局 | controller | REQ-008
  Code/Test: crates/saobing-cli/src/main.rs, crates/saobing-core/src/paths.rs
