Change: QCK-300
Version: v0.1
Spec-Hash: 20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T17:58:56+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

- 2026-12-24T17:58:56+00:00 V-002 **passed** VERIFIED_CODE/static
  静态核验：node --check app.js 通过；index.html 删除 :199 全局保存、:329/:337/:356 三 h2 后插入 data-castsave 按钮；app.js castDirty=true 直接置位全清零（仅剩 setter 内并置），castPeopleDirty/castEdgesDirty 在 4159/4795 带/4861 带/4901 带/3474 带同步清零；style.css 补 .btn-ghost:disabled 暗态；附件：evidence/0002-V-002.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

- 2026-12-24T17:59:36+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0003-V-001.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

- 2026-12-24T17:59:36+00:00 V-002 **passed** VERIFIED_CODE/static
  静态核验：node --check app.js 通过；index.html 删全局保存(:199)、三 h2 后插 data-castsave 按钮(:329/:337/:356)；app.js castDirty=true 直接置位仅剩三个 setter 内并置（grep 复核），castPeopleDirty/castEdgesDirty 在载入(:4159)/保存成功(:4795带)/放弃(:4861带)/删表(:4901带)/空态(:3476带)同步清零；style.css 补 .btn-ghost:disabled 统一暗态(opacity:.45;cursor:not-allowed)；附件：evidence/0004-V-002.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

- 2026-12-24T18:00:15+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0005-V-001.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

- 2026-12-24T18:00:15+00:00 V-002 **passed** VERIFIED_CODE/static
  静态核验：node --check app.js 通过；index.html 删全局保存(:199)、三 h2 后插 data-castsave 按钮(:329/:337/:356)；app.js castDirty=true 直接置位仅剩三个 setter 内并置（grep 复核），castPeopleDirty/castEdgesDirty 在载入/保存成功/放弃/删表/空态五处同步清零；style.css 补 .btn-ghost:disabled 统一暗态；附件：evidence/0006-V-002.txt；Spec：20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65
