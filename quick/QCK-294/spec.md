# QCK-294 · 证据过期判定改为按票内引用文件逐文件哈希（历史旧证据豁免）

## 原始意图与来源
用户原话：「怎么每次都要重算之前的提交？没必要啊？…sdd的作用是记录和规范，不是限制」「改吧，按你说的来」（2026-12-24，主会话确认）。现状缺陷：tools/sdd.py 的 verified() 用整仓 tree_hash 比对判定证据过期（:252-254），仓库里任何无关新提交都会使全部历史 VERIFIED 票证据"过期"，每次收口都要 replan→重录二十几张票，纯浪费且与 SDD 记录规范的本意相悖。

## 目标与非目标
目标一：check/record 写证据事件 repo_state 时，除 tree_hash 外新增本票 tasks.json 全部 code_refs 引用文件的逐文件 SHA-256 映射（files 字段）；tree_hash 字段保留照写，仅作审计留存。
目标二：verified() 过期判定改为：事件带 files 映射时只重算这些引用文件的当前哈希逐一比对，全部一致即有效，任一不一致即过期且报错文案点明变了的文件；事件不带 files 映射（历史旧格式）时豁免树比对，视为已封存历史记录，其余判定（最后结果 passed、基线/计划匹配、元数据一致、附件哈希在）照旧。
目标三：现行文档（docs/workflow.md、AGENTS.md、skills/sdd-feature-delivery/SKILL.md、docs/design-decisions.md、docs/verification.md）同步新语义。
非目标：不改批准快照哈希、plan_hash、check 前后防自改守卫、敏感信息扫描等其它 tree_hash/fingerprint 用途；不回刷任何历史票文件；不改状态机。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | verified() 以整仓 tree_hash 比对判过期，位于 tools/sdd.py:252-254 | 本机源码 0c06d2e9，static，2026-12-24 |
| VERIFIED_CODE | fingerprint 的 tree_hash 已排除同仓 SDD 目录（tools/docs/quick 等），但业务源码任何变动仍使全部历史票过期 | tools/sdd.py:160-184 |
| VERIFIED_CODE | tests/test_workflow.py 为 sdd.py 现成测试（unittest，沙箱临时目录），其中 test_untracked_code_invalidates_evidence 断言旧语义 | tests/test_workflow.py:148-151 |
| VERIFIED_CODE | 历史票 evidence.json 事件均无 files 字段，新判定下按豁免分支通过 | quick/QCK-293/evidence.json 抽样 |

## 行为与验收
### REQ-001: 证据事件记录逐文件哈希
WHEN 在 IMPLEMENTING 执行 check 或 record 写入证据事件 THEN 系统 SHALL 在该事件 repo_state 中写入 files 映射（本票 tasks.json 中属于该验证仓库的全部 code_refs 相对路径 → 当前内容 SHA-256），并保留原 tree_hash、head、dirty 字段不变。
边界：task 尚无 code_refs 时 files 为空映射，仍属新格式；引用文件缺失时该路径记为缺失（判定时按不一致处理）。

### REQ-002: 过期判定只比对本票引用文件
WHEN verified() 校验 VERIFIED/ACCEPTED 之外的必需证据 THEN 事件 repo_state 含 files 映射时 SHALL 只重算映射内文件的当前哈希逐一比对：全部一致＝有效；任一不一致＝过期，错误信息 SHALL 列出变化的文件路径；整仓 tree_hash SHALL NOT 参与该判定。事件不含 files 映射时 SHALL 豁免内容比对（封存历史），其余判定不变。ACCEPTED 历史票与 --offline 行为照旧不比对。
异常路径：引用文件被删除或改名视为变化并报错。

### REQ-003: 现行文档同步新语义
WHEN 本票收口 THEN docs/workflow.md、AGENTS.md、skills/sdd-feature-delivery/SKILL.md、docs/design-decisions.md、docs/verification.md 中"源码变动使旧证据过期"口径 SHALL 改为"证据绑定本票引用文件，只有这些文件变动才过期；无关提交不回刷历史票"；quick/*/change.json 等历史记录不改。

### REQ-004: 历史票零刷新与回归
WHEN 改动 tools/sdd.py 后不刷新任何历史票 THEN `./sdd validate`（离线与全量）SHALL 直接通过。tests/test_workflow.py SHALL 更新旧语义用例并新增：新格式引用文件变化判过期、引用文件删除判过期、无 files 映射历史事件豁免、事件含逐文件哈希。临时副本实测：改动本票引用文件后 validate 必报过期并点出文件名，改动无关文件不误报。

## 未决问题
无阻塞问题。技术方案（files 映射字段名、豁免策略）由用户确认"按你说的来"授权。

## 允许动作与停止条件
批准仅允许本地设计、实现与验证（本机仓库文件编辑、测试运行、临时副本实验、commit+push origin main 由用户指示）。不重启服务进程、不碰 8083/8089 模型、不 force push。实验全部在 /tmp 副本内进行，不改动仓库历史票。

## 时间估算
开发约 0.5 小时（改判定 + 测试用例 + 五处文档），验证约 0.5 小时（单测、全量 validate、副本实验），无外部等待。
