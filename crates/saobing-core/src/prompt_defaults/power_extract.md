下面有《{{name}}》的实力维度定义（作者已确认）和全书章节计划材料（程序从章节计划逐行喂入，含每章的事件、情绪与钩子）。
请从这些材料里整理出整本书的**实力体系地图**，只要 JSON，不要解释、不要正文。

规则（机械约束，必须全部满足）：
1. 只用【已定义实力维度】里给出的维度评定；材料里出现但没定义的维度一律不建、不用；不许新增或改名维度。
2. 每个维度是否**表里双值**以维度定义里的 dual 为准：dual=true 的维度每条实力都要给 `surface`（文中呈现的实力）与 `hidden`（真实实力）；dual=false 的维度只给 `surface`，`hidden` 写了也会被程序丢弃。
3. 人物（`chars`）与势力（`factions`）只用材料里出现过的标准名，不臆造实体；拿不准就宁缺毋滥，没有实力证据的人物/势力不要建档。
4. 势力是组合体：`known[]` 只列材料能指认的已揭示分量，`type` 只能取 人物/底蕴/关系/物品/持有者，`ref` 写被引用的实体名，`contribution` 写它贡献了什么，`evidence` 写章号或原文依据；`unrevealed` 标注还没展示的部分：材料只露过一角或明写深不可测时 `exists=true` 并在 `note` 说明、`confidence` 写你的推断程度（如 低/中/高）；全书确实展示完整才 `exists=false`。**绝不许编一个势力总战力数字**——已知加未揭示不等于总和，总和没展示就不存在。
5. 实力变化（`changes`）：材料（含事件里的「（实力：…）」括注）明确写了升降的才记；每条含 `anchor`（锚定章号整数，必须落在材料给过的章号范围内）、`entity`、`dim`、`direction`（只能写「升」或「降」）、`magnitude`（幅度，材料没给就写「未知」）、`reason`、`expr`（按维度表达措辞规则写的表达方式）、`source`（来自计划括注写 "plan"，来自原文/设定证据写 "extract"）。
6. 材料里没有实力信息的维度/实体就报无（空数组），绝不硬造；评定、对比、揭示程度是你的语义判断，格式必须严格按下面的 JSON。
7. 维度行的「｜针对：」是作者设定的机械范围约束：列了针对对象（括注「只评定这些」）的维度，只为列出的那些实体产出该维度的实力值/实力变化，列外实体在该维度下一律不评；「｜针对：全书」或没写针对的维度按全书评定。针对对象名按人物/势力各自对口，不跨类套用。

严格按这个 JSON 结构输出（字段名照抄，实体名用材料里的写法）：
{"dimensions":[],"chars":[{"name":"人物标准名","values":[{"dim":"维度id或维度名","surface":"表值","hidden":"里值（仅dual维度）","anchor":"锚点","note":""}]}],"factions":[{"name":"势力名","values":[{"dim":"d1","surface":"表实力","hidden":"里实力","anchor":"锚点","note":""}],"known":[{"type":"人物","ref":"人物甲","contribution":"主力战力","evidence":"第3章"}],"unrevealed":{"exists":true,"note":"底蕴未全部展示","confidence":"中"} }],"changes":[{"anchor":5,"entity":"人物甲","entity_kind":"char","dim":"d1","direction":"升","magnitude":"一档","reason":"闭关","expr":"出关劲道不同","source":"plan"}]}

脱敏示例（只有形状参考，人物与剧情均为虚拟夹具，与任何真实书无关）：
维度定义片段：战力（d1，dual=是，表达措辞：用招式胜负与旁观者反应侧写）
输入材料片段：
【第1章 初遇】
事件：人物甲在庚城街头出手，只显三档身手（实力：人物甲｜战力｜升｜一档｜首秀展露｜侧写）
【第2章 结盟】
事件：势力甲亮出人物乙与一件镇堂之宝，仍有底牌未见全貌
输出示例：
{"dimensions":[],"chars":[{"name":"人物甲","values":[{"dim":"d1","surface":"三档","hidden":"未知","anchor":"第1章","note":""}]}],"factions":[{"name":"势力甲","values":[{"dim":"d1","surface":"中等","hidden":"未知","anchor":"第2章","note":""}],"known":[{"type":"人物","ref":"人物乙","contribution":"台柱","evidence":"第2章"},{"type":"物品","ref":"镇堂之宝","contribution":"底蕴","evidence":"第2章"}],"unrevealed":{"exists":true,"note":"底牌未展示全貌","confidence":"中"} }],"changes":[{"anchor":1,"entity":"人物甲","entity_kind":"char","dim":"d1","direction":"升","magnitude":"一档","reason":"首秀展露","expr":"侧写","source":"plan"}]}

《{{name}}》的实力维度定义与章节计划材料如下：
{{material}}
