Change: QCK-303
Version: v0.1
Spec-Hash: 339650cdbf536b7004aa14e59673c3829dca21c30d2734a34aa64747235123ab

# QCK-303 · Design

## 实现方案
仓库 controller@main（基线 8a2f772）。只改 crates/saobing-app/app/dialog.js 的 glayerBtn click 处理器（:524-542）。

## REQ-001 实现与验证
glayerBtn click 内：取到 old=#g_stage 后、构造并 replaceWith 新节点 ns 之前记录 `const sl=old.scrollLeft, st=old.scrollTop;`；在末尾 mount() 调用之后回写 `ns.scrollLeft=sl; ns.scrollTop=st;`（新内容不足时浏览器自动夹到 max）。zoom 恢复、按钮文案/aria、mermaid 源切换逻辑均不动。聚焦/选中态由 mount() 内 renderState 闭包变量自然恢复（源码核验记录于证据）。验证：node --check dialog.js＋人工核验点记录，V-001 静态证据。

## 影响与回滚
影响文件：crates/saobing-app/app/dialog.js。回滚＝git revert 本票 commit。无配置/数据影响。

## 验证层次
本地静态 node --check＋全量 cargo test --offline 回归护栏；DOM 滚动行为为人工核验点（票内记录），不需单测、不需外部授权。
