# CHG-004 · 小说导出支持多格式（TXT/MD/HTML/EPUB）与按章拆分

## 原始意图与来源
- 2026-12-17 用户：“导出能不能是多种格式选择？”→ 列出 TXT / Markdown / HTML / EPUB + 按章拆分；“可以。”

## 目标与非目标
- 目标：导出弹框提供格式选择（TXT 纯文本 / Markdown (.md) / HTML 单文件带目录 / EPUB 电子书）与「按章拆分」选项；不填路径，确认后弹系统文件夹选择框选目标文件夹，文件名自动取 `<书名>.<ext>`；后端按格式生成并落盘；所有导出入口（行内、右键、详情顶栏）共用同一弹框。
- 非目标：不改章节数据与导出后的阅读软件兼容其它功能；EPUB 只做基础 EPUB3（nav）；按章拆分仅对 txt/md/html，EPUB 忽略拆分。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 现有 `novel_export(name, out)` 只输出单个 txt（书名行 + 各章 `第N章 标题` + 正文）；前端 `exportBook` 只弹「导出路径」 | `crates/saobing-core/src/novel/n08.rs:1351-1416`、`app/app.js` exportBook，2026-12-17 |
| VERIFIED_CODE | core 依赖无 zip 库（直接手写最小 store zip）；`novel_sync export` 只传 `out` | `crates/saobing-core/Cargo.toml`、`crates/saobing-app/src/lib.rs:1756`，2026-12-17 |

## 行为与验收
### REQ-001: 导出弹框支持格式与拆分选择并选文件夹
WHEN 用户点任一导出入口 THEN 流程 SHALL 与导入一致、只出一个确认表单：先弹系统文件夹选择框（zenity 目录选择），取消则中止；选中后弹一个「导出」表单（「已选文件夹」预填所选路径 + 「格式」下拉 TXT / Markdown / HTML / EPUB + 「按章拆分」复选），点确定即导出，不再要求先点确定再选文件夹。
### REQ-002: 单文件各格式输出正确
WHEN 选择非拆分导出 THEN 文件 SHALL 写到所选文件夹下的 `<书名>.<ext>`（ext 由格式决定）；后端按所选格式写盘：TXT 保持原拼接口径；MD 以 `# 《书名》` 与 `## 第N章 标题` 分章；HTML 为带目录的单文件网页且正文已 HTML 转义；EPUB 为合法 EPUB3（mimetype 首项 store、container.xml、content.opf、nav.xhtml、各章 xhtml）；后端保留既有路径归一条款（扩展名不符自动改、目录则拼书名）。
### REQ-003: 按章拆分
WHEN 勾选按章拆分且格式为 txt/md/html THEN 导出 SHALL 写到 `<所选文件夹>/<书名>/` 目录下 `NNN-章标题.<ext>` 每章一个文件；EPUB 勾选拆分时按单文件导出。
### REQ-004: 其它不变
WHEN 回归 THEN 原 `novel_export(name,out)` 调用方行为不变（等于 txt 单文件）；`cargo test --offline --workspace` 全绿。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（`node --check`、`cargo test --offline --workspace`、本机用真实书导出各格式到 /tmp 检查并 python zipfile 验 EPUB）。
## 时间估算
- 约 3–4 小时（后端格式与 zip 2h、前端弹框 0.5h、验证 1h）。
