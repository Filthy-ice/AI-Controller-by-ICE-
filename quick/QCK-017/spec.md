# QCK-017 · 看关系图渲染为 SVG 图形而非 Mermaid 源码文本

## 原始意图与来源
- 2026-12-17 用户：“现在关系图怎么是graphTD，不是渲染后的图？”

## 目标与非目标
- 目标：点「看关系图」后在人物表下方显示渲染好的关系图（SVG：人物节点框 + 带箭头的连线 + 关系标签），不再直接吐 `graph TD` 源码文本；离线自绘解析（无外部库/CDN）。
- 非目标：不改后端 mermaid/dot 生成；不改布局其它部分。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cast_view` 返回 mermaid 形如 `graph TD` + `n0["名字<br/>身份词"]` + `n1 -->|"夫妻"| n2`（实测某书 3 节点 4 边）；前端 `graph` 分支把 graph_note+mermaid+dot 全套 textContent 写进 `#cast-detail`（pre） | `app/app.js` onCastRowAct('graph')、`cast.rs` mermaid 生成，本机 socket 实测，2026-12-17 |

## 行为与验收
### REQ-001: 渲染图形
WHEN 点「看关系图」THEN `#cast-detail` SHALL 渲染 SVG 关系图：每个节点一个圆角框（第一行名字、第二行身份词截断）、按层从上到下排布；每条边为带箭头的曲线并在中点显示关系标签；空关系也至少显示节点。不再只显示 `graph TD` 文本。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（`node --check` + 实机点看关系图目检）。
## 时间估算
- 约 0.8 小时。
