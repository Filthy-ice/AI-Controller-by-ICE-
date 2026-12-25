# QCK-304 · 人物五表输入格尾随空格 trim 防误置脏

## 原始意图与来源
用户 2026-12-26 会话报告：人物表等表格里输入格不小心多打了个尾随空格（或打完空格没改内容），表格就进入"有未保存改动"状态。主会话确诊根因并给出修法，用户同日原话授权："开始吧，我睡觉去了。和昨天一样完成后跑回归，最后全部完成后，执行一次性关机。你设计好再派活。"

## 目标与非目标
目标：人物/人物关系/势力/势力关系/物品五张表的输入格 change 时先 trim，无实质改动不置脏；落盘值永远为 trim 后。
非目标：不改保存链 RPC、不改数字格与下拉格的取值语义、不改表格重渲染时机（有实质改动时行为不变）。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | 五表 change 处理器：人物 app.js:4512-4520（data-pf）、人物关系 :4676-4686（data-ef）、势力 :4863-4869（data-ff）、势力关系 :4901-4905（data-fef）、物品 :5038-5047（data-if），现均原样 inp.value 赋内存并无条件 set*Dirty | 当前源码 grep |
| FACT | 落盘载荷 buildCastOut(:5248)/buildFacOut(:5294)/buildItemsOut(:5160) 字符串字段已统一 .trim()/splitList/splitCues | 当前源码 |
| FACT | 数字格（qty/rank type=number）按 Number 取值，不涉及尾随空格 | 当前源码 |
| ASSUMPTION | change 事件在失焦时触发，trim 回写输入框不打断输入 | 设计推断，回归覆盖 |

## 行为与验收
### REQ-001: change 时 trim 回写＋无实质改动不置脏
WHEN 五类输入格（data-pf/data-ef/data-ff/data-fef/data-if，数字/勾选项除外）触发 change THEN 系统 SHALL 先 `const t=inp.value.trim()`，t≠原值则回写输入框；WHEN trim 后值与内存现值相同 THEN SHALL 不调用 setPeopleDirty/setEdgesDirty/setFacDirty/setItemsDirty、不重渲染（势力表 ff 改动后的 renderCastEditors 联动仅在有实质改动时执行）。
- 边界：name 改动牵动 castRelPerson 跟随的逻辑仅在实质改动时生效；整行未变（重焦退出）不落脏。
### REQ-002: 落盘 trim 兜底核查
saveCast 三个载荷构建（buildCastOut/buildFacOut/buildItemsOut）中字符串字段 SHALL 全部为 trim 后落盘（splitList/splitCues 已含逐段 trim）；缺失者补齐。此路径防绕过 change 事件的粘贴直改内存场景。
- 回归：正常改一格一个字符仍置脏、保存、脏标清除流程不变；cargo 侧校验不受影响。

## 未决问题
无。

## 允许动作与停止条件
仅本地实现与验证（node --check、node --test、cargo test --offline）；不重启服务。停止条件：回归红→停下回报。

## 时间估算
开发 0.3h；验证约 10min。
