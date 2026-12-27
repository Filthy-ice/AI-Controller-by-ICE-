Change: QCK-316
Version: v0.1
Spec-Hash: 9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T08:28:15+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test 216/216 全绿（新守卫四组断言＋老守卫零回归）；附件：evidence/0001-V-001.txt；Spec：9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

- 2026-12-27T08:28:15+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo workspace 637 passed/0 failed/1 ignored＋build exit0 前端重嵌（mtime 直证）；附件：evidence/0002-V-002.txt；Spec：9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

- 2026-12-27T08:28:15+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零漂移；附件：evidence/0003-V-003.txt；Spec：9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

- 2026-12-27T08:32:10+00:00 V-004 **passed** VERIFIED_CODE/local
  空闲门双槽busy=false后整机装载：controller 297516→336350＋pong；load315-gui 297731退净→load316-gui 336580（lstart 16:30:38＞二进制16:27:55＞源16:27:21 新嵌入运行体）；主窗IsViewable＋_NET_WM_PID核对；模型8083/8089 PID未动双健康；journal两unit panic=0；node 216/216含qck316四守卫；遮罩码点app.js:4906/5515/4836-4837/5457-5458＋style.css:1414直证。GUI目视留用户。；附件：evidence/0004-V-004.txt；Spec：9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f
