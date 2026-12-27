Change: QCK-325
Version: v0.1
Spec-Hash: 21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748

# QCK-325 · Design

## 实现方案
入口：CHG-033 势力语义去重链增强。仓库 controller，分支 main，基线 HEAD＝origin/main（05af4e5）。源码位置：cast/faction_dedup.rs（dedup_call:217 / dedup_material:192 / parse_groups:94 / apply_dedup:337）、prompt_defaults/faction_dedup.md、prompts.rs:231-241、novel/n08/with_cast_in_import.rs:384/:389/:525、cast/faction.rs:183 affil_events。新增 prompt_defaults/faction_keyperson.md。每个需求对应下方设计小节。不改变已批准业务行为（合并闸/解析不变）；新增证据注入与类型感知规则属判断输入增强。类型 tag（血缘型/组织型/混合）与关键人物全由模型步A给出，代码只按 tag＋名字机械过滤；组织型泛指任何组织（宗门/门派/帮会、国家/朝廷、集团/公司等），不硬编码类型清单。

## REQ-001 实现与验证
调用链：去重扫描（导入 faction_scan_run / 手动 novel_faction_dedup_scan）→ 新 keyperson_call(port, facs, people_names, root) → 模型步A。提示词 faction_keyperson.md（注册 role user，placeholders name/material/roster，逐行机械格式输出每势力关键人物名＋类型 tag「血缘型/组织型/混合」）。类型由模型按实际构成判：血缘共同体归血缘型；任何组织（宗门/门派/帮会、国家/朝廷、集团/公司…）归组织型；家族式组织（一家子都在组织内）归混合。壳复用 dedup_call 的 chat_opt 口径（temperature 0.1、max_tokens 按 ctx 钳制、think None）；失败/think-only/空 → 返回空＋降级标记。解析逐行机械校验（势力名须在表、关键人物名须在名册、tag 须三值之一），坏行跳过记警告。关键人物选取/类型判定全在模型，代码不做子串/类型判断、不据 type 字段自行分类。验证：脱敏夹具单测（合法行解析/坏行跳过/失败降级/三 tag 识别）＋注册表守卫。

## REQ-002 实现与验证
纯函数 dedup_relation_material(people, edges, keypersons, tags, facs, budget) -> (String, warns)，按模型 tag 分流机械过滤：
- 血缘型：按 keypersons 名字匹配 edges 端点（a/b），取两端均关键人物且分属不同势力（affil 映射）的亲属/同宅边，1-hop；
- 组织型：按势力名机械收集成员名册——遍历 people，affil_events(p)（faction.rs:183）含该势力 f 者入选，关键人物（掌门/长老/首领等，由步A关键人物名标识）优先，限幅；**不取家庭关系边**；
- 混合型：成员名册 ＋ 关键人物亲属/同宅边。
rel 亲属/同宅优先排序；行数/令牌硬上限截断＋「关系材料已截断」标注。零语义判定（不选关键人物/不判类型/不判同家同组织）。复用 all_edges（model.rs:288）取含派生边。验证：脱敏夹具（人物甲属势力甲、人物乙属势力乙、甲—乙父女 → 血缘型材料含该跨势力边；组织型材料含成员名册不含亲属边；同势力内部边剔除；超限截断；空边/空成员 → 空材料）。

## REQ-003 实现与验证
dedup_call 签名增强收关系材料（或 people+edges+keypersons+tags 内部构建）；dedup_material 旁拼 relations 段；faction_dedup.md 加 {{relations}} 占位符＋类型感知规则段（非绝对）：两势力皆血缘型＋核心人物互为亲属/同宅→倾向同一家；组织型（宗门/门派/帮会、国家/朝廷、集团/公司等任何组织）据成员/leadership 重叠判异名同组织、不据成员家庭关系合并；混合型（家族式组织）亲属证据与成员重叠皆可、模型按实际判；拿不准宁漏勿错。保留原宁漏勿错/分支不并/输出格式。prompts.rs faction_dedup placeholders 加 relations；新注册 faction_keyperson。两调用点透传：导入 :389 传 new_people＋cur["edges"]；手动 :525 load_file(cast_fn) 取 people＋edges。验证：注册表守卫（placeholders 含 relations、faction_keyperson 已注册）＋材料拼装单测＋调用点编译。

## REQ-004 实现与验证
apply_dedup:337 / parse_groups:94 / 确认闸（app.js fdedup/openFactionDedupModal）不动；势力表本体全量喂；步A失败/空/超限或关系材料空 → dedup_call 退化为现状纯名字去重（零组兜底口径沿用）。验证：node 254＋cargo 648/0/1＋fmt 零不回归；降级路径单测（步A失败 → 纯名字去重不阻断）。

## 影响与回滚
涉及 controller：faction_dedup.rs / faction_dedup.md / faction_keyperson.md(新) / prompts.rs / with_cast_in_import.rs＋测试。兼容性：dedup_call 签名变更需同步两调用点（编译期保证）；提示词运行时覆盖回退内置（prompts.render 缺占位符回退）。配置/数据影响：无新增持久化字段；pending/apply 不变。回滚：revert 本票提交即恢复纯名字去重（步A降级路径已保证现状行为）。

## 验证层次
本地：V-001 node 套件、V-002 cargo workspace（含新脱敏单测）、V-003 fmt+build。装载目视 V-004（真机导入去重，required，另需空闲门授权）。无沙箱/生产/跨仓契约。模型步A/B 测试用脱敏夹具＋失败兜底单测（不碰真模型，port=1 失败路径），environment local。