# QCK-296 · 关系表称呼栏叙述身份词守卫挂满写盘入口＋存量脏值合并自清

## 原始意图与来源
用户实测（2026-12-24 主会话）：某女身份（kinds）含「妻子」，书中无人当面这么喊她，但补全称呼流程跑完后，她丈夫那条关系边的称呼栏（aa/ba）出现了「妻子」。用户原话：

> "这个女的身份里面有妻子。书里的别称，他没有妻子这个称呼。但是她丈夫就是在补全称呼的时候，称呼里面包含妻子。身份这个东西不能当做称呼…我如果喊我老婆妻子会很别扭"
> "这个改完先不要重启。我在跑任务。"

硬口径：喊不出口的词（叙述身份词）不进称呼栏；例外只在原文对白逐字有人这么喊。守卫必须挂在 aa/ba 的每一个写盘/合并入口；存量脏值在后续合并时自动清掉。本票不重启服务、不做运行时冒烟。

## 目标与非目标
- 目标：新增一个共用机械守卫（词表常量＋逐边过滤函数），挂满全部 aa/ba 写盘/合并入口；入口合并时对该边已有 aa/ba 同过守卫（无背书摘掉＋报告），实现存量脏值自清；把涉及产出称呼的提示词统一成通用口径句（复用同一常量措辞）。
- 非目标：不改 `is_narration_role_word` 既有语义与其现有两个无条件调用点（calls.rs 补称呼解析、refine.rs infer 解析——它们比本守卫更严，维持不变）；不动 ar/br/rel 角色栏（身份词写在角色栏是正确用法）；不改服务运行态、不重启、不碰任何书目录文件。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | aa/ba 写盘/合并入口盘点（HEAD=2e56887）：①calls.rs novel_cast_fill_calls 解析路径（:187）有 is_narration_role_word 无条件拦截；②同函数存量保留环（:420-449）无守卫，且 `t_has` 把目标 kinds 也算背书——身份含「妻子」时脏值被保留；③refine.rs novel_cast_infer_calls（:794）解析有守卫、落盘前（:891）无整表守卫；④scan_core.rs cast_scan 章扫「aa」合并（:685-707）仅有 piece.contains（叙述句也含身份词）无守卫；⑤merge.rs union（:115-165）carry＋push 两路径均无守卫；⑥update.rs apply_cast_patch 新增关系「甲叫乙」（:325-337）仅 text.contains 无守卫；⑦prompt_graph.rs card_reconcile 判修正（:907/:931）与补边 mk（:849）仅 clean_aa 无守卫；⑧style/incremental.rs backfill_calls（:1165-1223）仅 ctx.contains 无守卫；⑨relation_audit.rs apply_audit_results 不产出称呼但翻边会搬运脏值 | 逐文件 grep＋Read，2026-12-24 |
| FACT | 用户漏网根因：章后更新入口⑥与章扫入口④只要求词在正文逐字出现——叙述句「他的妻子…」即通过；union⑤与 fill 保留环②使脏值留存并扩散 | 同上 |
| HYPOTHESIS | 守卫挂载＋单测可离线证明生效；运行时消脏需用户下次跑补称呼/章后更新触发合并自清 | 代码路径推导 |

### 词表增减（以 is_narration_role_word 24 词为基线）
- 保留 18 词：妻子 丈夫 父亲 母亲 儿子 女儿 岳父 岳母 公公 婆婆 老伴 儿媳 女婿 媳妇 侄子 侄女 孙子 孙女。
- 移出 6 词：哥哥 姐姐 弟弟 妹妹 兄弟 姐妹——当面喊得出（"姐，等等我"），属合法称呼；按用户口径「喊不出口的词不进栏」，这些词不该被机械摘除。既有两处无条件调用点维持原行为，不受本票影响。
- 不进表：夫人 老爷 太太 老公 老婆 先生——当面可喊；「妻子/丈夫」才是要拦的叙述词。

## 行为与验收
### REQ-001: 共用机械守卫
WHEN 称呼串命中叙述身份词表 THEN 系统 SHALL 检查该边背书文本（cues/why 拼接）是否逐字包含该词；无背书 THEN 从 aa/ba 摘除并产出一行说明（含 甲→乙 上下文）；有背书 THEN 保留。非表内词不受影响。守卫函数与词表常量集中一处（relations.rs），全模块共用。

### REQ-002: 守卫挂满写盘/合并入口
以下每一入口在写盘/合并处 SHALL 调用 REQ-001 守卫，说明行 SHALL 进各入口既有报告通道（notes/skipped/dropped/say）：
- merge.rs union（含存量 carry 与 push 两路径，出口处整表守卫）
- update.rs apply_cast_patch（新增关系「甲叫乙」入边前过滤＋出口整表守卫）
- scan_core.rs cast_scan（合并出口整表守卫）
- prompt_graph.rs card_reconcile（判修正 aa 赋值与补边 mk 之后整表守卫，说明进 skipped）
- style/incremental.rs backfill_calls（写回后保存前整表守卫，说明进 body 报告）
- calls.rs novel_cast_fill_calls（存量保留环对叙述身份词加无背书摘除，进 dropped_aa）
- refine.rs novel_cast_infer_calls（落盘前整表守卫，摘除也算改动触发保存）
- relation_audit.rs apply_audit_results（清洗后整表守卫，说明进 notes）

### REQ-003: 存量脏值合并自清
WHEN 任一上述入口对某边做合并/保存 THEN 对该边已有 aa/ba 同过守卫：无逐字背书的叙述身份词 SHALL 被摘除并报告；有背书（该边 cues/why 逐字含词）SHALL 保留。用户下次跑补称呼/章后更新时旧脏值自动消失，无需手动清表。

### REQ-004: 提示词通用口径统一
涉及产出称呼的提示词（CALL_INFER_Q / CALL_FILL_Q / RECONCILE_Q / CAST_UPDATE_PROMPT / cast_scan schema aa 字段 / backfill 提问）SHALL 含同一通用口径句（复用同一常量）：叙述身份词（描述关系身份、当面喊不出口的名词）不进称呼栏，除非原文对白里逐字有人这么喊；现有词表只作括号示例，不再作为规则主句。CALL_INFER_Q 原第 4 条特例句改写为该通用句。

### REQ-005: 测试与回归
- 守卫单测：身份词无背书摘除＋报告、cues 逐字背书保留、非身份词不动、存量脏值经 union 合并被摘。
- 入口覆盖守卫测试：include_str! 断言 REQ-002 每个入口文件都调用了守卫函数（仿 merge.rs QCK-291/292 口径注入测试写法）。
- `cargo test --offline` 全绿（core/app 测试数在报告里给新数字）；`cargo fmt --check` 零漂移；debug build 成功；`./sdd validate` 离线＋全量 green。
- 边界：本票禁重启 saobing-controller.service、禁碰 socket 任务、禁写任何书目录文件——运行时生效待用户任务结束后的重启窗口，本票证据为离线回归＋守卫单测。票收在 VERIFIED，ACCEPTED 留给用户重启后实测确认。

## 未决问题
无阻塞项。

## 允许动作与停止条件
批准仅允许本地设计、实现与离线验证（cargo test/build/fmt、sdd validate）、commit＋push。禁止：重启/停止/启动 saobing-controller.service、向 /run/user/1000/saobing-controller.sock 发任务类命令、修改任何书籍目录文件、调用 8083/8089 模型口。证据与回报不得出现书里人名/剧情（测试固定用假名）。事实推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 1.5-2h；离线测试回归 0.5h（cargo test/build 缓存后）；无外部等待。
