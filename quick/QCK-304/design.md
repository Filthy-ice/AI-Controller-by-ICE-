Change: QCK-304
Version: v0.1
Spec-Hash: b06213aaea2d366be43b3b74fdae2940042739e050e61b74a708dde398afc769

# QCK-304 · Design

## 实现方案
仓库 controller@main（基线 8a2f772）。只改 crates/saobing-app/app/app.js 五处 change 处理器；载荷构建已 trim，逐处核查缺漏。

## REQ-001 实现与验证
五表 input change 处理器（app.js:4512 人物 data-pf、:4676 人物关系 data-ef、:4863 势力 data-ff、:4901 势力关系 data-fef、:5038 物品 data-if）统一：文本格先 `const t=inp.value.trim(); if (t!==inp.value) inp.value=t;`（数字格 qty/rank 与勾选项 generic 不 trim，数字按 Number 取值不变）；取内存旧值比较，新值===旧值则直接 return，不 set*Dirty、不 renderCastEditors/renderItemsEditors；有实质改动才走原逻辑（含 name→castRelPerson 跟随）。验证：node --check＋人工核验点＋全量回归，V-001 静态证据。

## REQ-002 实现与验证
核查 saveCast 三个载荷构建：buildCastOut（:5248，people/edges 字符串字段已 .trim()/splitList）、buildFacOut（:5294，已 .trim()/splitList/splitCues）、buildItemsOut（:5160，已 .trim()/splitList/splitCues）。grep 全字段确认无缺 trim 者；若发现缺失即补齐。第二道守卫防绕过 change 的内存直改。验证：grep 证据记录入 V-001。

## 影响与回滚
影响文件：crates/saobing-app/app/app.js。兼容性：仅收紧"无实质改动不落脏"，实质编辑行为不变；回滚＝git revert 本票 commit。

## 验证层次
本地静态 node --check＋全量 cargo test --offline 回归；置脏行为为前端 DOM 事件语义，人工核验点记录于票，不需外部授权。
