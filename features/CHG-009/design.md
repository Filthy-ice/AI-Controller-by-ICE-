Change: CHG-009
Version: v0.1
Spec-Hash: 87718b2628cc67da7e9fc6db23a29a2df3615755c73f86609ed2288ce5863950

# CHG-009 设计

## 存储层（隔离）
- base.rs：加 `pub const SUB_TECH: &str = "技法";`；技法卡文件＝`文笔库/技法/<ckpt_key>.json`（ckpt_key 口径 harvest.rs:84），结构 `{book,key,title,ts,cards:[{id,kind,scene,evidence:[{no,note}],desc}]}`，文件头带 `kind:"技法卡"` 类型标识（REQ-004）。
- entries.rs 加 `load_tech/save_tech`（缩进 1 保留中文，口径同 save_index :49）；「重新提取技法」先把旧文件挪 `回收站/<时间戳>/` 并写还原说明（口径同 entries.rs:616-673）再重建。
- index.json/条目/向量三处读写面零改动；老库无技法目录照常工作（load_tech 缺文件＝空集合）。

## 整书技法 pass
- 触发点：harvest()（harvest.rs:611）全书章级完成收口处（state 完成章数==总章数且本次运行推进到完成）自动跑一次 tech_pass；已有技法卡集合的书不自动重扫。
- tech_pass(root,path,port)：输入＝各章已产出条目「手法」标签聚合（tags.rs:25-33 字段，按章分组）＋章节结构（章号清单）；提示词让模型归纳技法卡（手法类型/适用场景/埋设回收章号证据/描述；引文只许短句，口径同摘录条目）；解析失败/无服务/取消＝不落盘只记日志，不阻断章级提取与写章（REQ-005）。
- 分批：章数>60 时按章批归纳、收齐再跑一次合并 pass（模型去重合并）；合并失败保留分批结果并记警告。
- 手动入口：文笔库页「重新提取技法」按钮（留底后重建）。

## UI 两标签
- index.html page-style（:375+）加子标签：细节文笔（默认，现有列表/搜索/详情/删除全不动）／全书文笔；全书文笔页＝技法卡列表（按卡渲染：类型/适用场景/描述/证据章号列）＋搜索作用于卡集合＋「重新提取技法」按钮；删除卡＝json 移除＋回收站留底。
- RPC 白名单（lib.rs）加 style_tech_list/style_tech_del/style_tech_rescan；UI 数据源按当前标签切换，互不串台（REQ-001）。

## 守卫与回归
- 脱敏单测：卡解析/落盘/回收站/隔离（老库读行为不变）/无服务失败不落半套。
- grep 守卫：提示词与代码无具体书名/人名/手法白名单。
- cargo test --offline --workspace、node --check；实机 pass＋目检另授权。
