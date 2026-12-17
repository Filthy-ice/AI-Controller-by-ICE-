# QCK-100 · 导入完成后自动刷新作品列表

## 原始意图与来源
- 2026-12-18 用户：导入小说之后要切到别的模块再切回来才能看到导入的书；要求先改代码、先别重启。

## 目标与非目标
- 目标：导入/新建小说任务启动后立即标记任务开始，并启动独立监视循环；任务结束后自动重新加载作品列表并选中新书，不再依赖全局轮询恰好观察到 busy 从 true→false 或手动切模块刷新。
- 目标：`checkNovelJob` 完成分支使用调用开始时的忙碌快照判断，并等待 `loadNovel()` 完成后再刷新人物表页；`startNovelJob` 启动成功后也立即设置忙碌标记避免漏刷新。
- 非目标：不改导入/新建后端流程；不改任务进度与取消逻辑；本次不重启服务或界面。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 新增 `nvJobWatchSeq` 与 `watchNovelJobBook(nm)`，导入/新建成功后调用，轮询到任务结束后设置选中书名并 `await loadNovel()`；`onNvNewImport` 启动成功后即设 `nvJobWasBusy=true`；`checkNovelJob` 使用进入时的 `prevBusy` 判断完成并 `await loadNovel()`。 | app.js，2026-12-18 |
| VERIFIED_CODE | `node --check crates/saobing-app/app/app.js` 通过；`cargo test --offline --workspace` 140 passed；OCR 1 个改动文件已审；已编译但按用户要求未重启服务与界面。 | 本地验证，2026-12-18 |

## 行为与验收
### REQ-001: 导入完成自动显示
WHEN 导入或新建小说任务结束 THEN SHALL 自动刷新作品列表并选中新书，不需要切换其他模块再回来。
### REQ-002: 刷新不依赖单一状态边沿
WHEN 快速任务或轮询状态未命中 busy 边沿 THEN 独立监视循环 SHALL 仍能检测任务结束并刷新列表；任务完成状态提示保持原有逻辑。
### REQ-003: 回归与交付
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace` SHALL 通过，OCR 通过；按要求只改代码并编译，不重启服务/界面。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改、验证、编译并推送；不重启服务/界面；不调用模型。
## 时间估算
- 约 10 分钟。
