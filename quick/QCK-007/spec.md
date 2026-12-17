# QCK-007 · 作品目录弹框回显当前根目录

## 原始意图与来源
- 2026-12-17 用户：“作品根目录选择后再次打开还是空的咋回事？”

## 目标与非目标
- 目标：点「作品目录…」弹框时，「作品根目录」输入框预填当前生效的根目录（novel_view 返回的 root），不再为空。
- 非目标：不改 novel_root_set 保存逻辑与根目录切换行为。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `act === 'root'` 的 formBox 用 `(nvDetail && nvDetail.meta && nvDetail.meta.root) || ''` 作初值，而 `novel_detail` 的 meta 没有 root 字段、列表页 nvDetail 为 null → 永远为空；当前根目录实际来自 `novel_view.root`（loadNovel 里已读到并显示在 `#nv-root`） | `app/app.js:1780-1781, 1436`、`lib.rs:1629-1637`，2026-12-17 |
| VERIFIED_RUNTIME | 本机 prefs `novel_root=/home/zhanghaobing/小说`，novel_view root 同值、books 2 本 | 本机 socket 调 novel_view，2026-12-17 |

## 行为与验收
### REQ-001: 弹框预填当前作品根目录
WHEN 用户点「作品目录…」THEN 弹框的「作品根目录」输入框 SHALL 预填当前生效的根目录（最近一次 novel_view 返回的 root）；保存新目录后再次打开 SHALL 预填新目录。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（`node --check` + 实机目检）。
## 时间估算
- 约 0.3 小时。
