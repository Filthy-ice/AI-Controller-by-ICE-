Change: QCK-249
Version: v0.1
Spec-Hash: 9943635291f2686fb3d8c8b0dad885d7bf58fa372daf5230cf3aaecbcf089636

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 新增三个纯函数：needs_cast_build（port>0 && path.is_file() && cast::load(root,path).is_none()）、cast_build_target（=cast::cast_file(root,path)）、cast_phase_frac / harvest_phase_frac 进度映射 | controller | REQ-001, REQ-002, REQ-004, REQ-005, REQ-008
  Code/Test: crates/saobing-core/src/style/harvest.rs
- [x] T-002 harvest 内部开头加前置段：只以文笔库根调 cast::cast_scan（chunk_chars:0,resume:true,merge:true,genre:,known:None），并把 progress 包成映射层 | controller | REQ-001, REQ-002, REQ-005, REQ-007
  Code/Test: crates/saobing-core/src/style/harvest.rs
- [x] T-003 中断与失败降级：catch_unwind 包住建表，stop() 为真立即返回既有中断语义，失败只拼原因不阻断提取；成功把「文笔库人物表：N 人 / M 条关系」拼进报告开头 | controller | REQ-006, REQ-009
  Code/Test: crates/saobing-core/src/style/harvest.rs
- [x] T-004 按实际状态改写 harvest.rs:1063 那句「这一版还没搬人物表」退化说明（表已建 / 表没建两分支），不重写无关文案 | controller | REQ-006, REQ-009
  Code/Test: crates/saobing-core/src/style/harvest.rs
- [x] T-005 新增单测（临时目录、脱敏、中文测试名）：needs_cast_build 四条、建表目标只落文笔库、隔离两条、进度映射三条，≥6 个测试函数 | controller | REQ-001, REQ-002, REQ-003, REQ-005, REQ-010
  Code/Test: crates/saobing-core/src/style/harvest.rs, crates/saobing-core/src/style.rs
- [x] T-006 静态自检脚本 /tmp/qck249-assert.py：①前置只调 cast_scan/cast::load 且零 workshop:: ②4 个调用方与 CLI 零 diff ③无新增持久化标志位 ④工坊侧文件零改动 | controller | REQ-002, REQ-003, REQ-004, REQ-007, REQ-008, REQ-009, REQ-010
  Code/Test: crates/saobing-core/src/style/harvest.rs, crates/saobing-core/src/style.rs
