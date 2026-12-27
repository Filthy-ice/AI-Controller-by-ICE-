Change: QCK-325
Version: v0.1
Spec-Hash: 21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 模型步A关键人物与类型识别：faction_keyperson.md 提示词＋注册＋keyperson_call 壳＋逐行机械解析（关键人物名＋类型 tag 血缘型/组织型/混合）＋失败/空降级（关键人物选取与类型判定全归模型，组织泛指任何组织，家族式组织归混合） | controller | REQ-001
  Code/Test: crates/saobing-core/src/prompt_defaults/faction_keyperson.md, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/cast/faction_dedup.rs
- [x] T-002 代码机械过滤 helper（按模型 tag 分流）：血缘型取关键人物跨势力亲属/同宅边（1-hop）；组织型按势力名收集成员名册（affil_events，关键成员优先，不带家庭关系边）；混合型两者都用；硬限幅＋截断标注；零语义判定，纯函数脱敏夹具可测 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/faction_dedup.rs
- [x] T-003 步B去重增强：dedup_call 签名收关系证据＋faction_dedup.md 加 {{relations}} 与类型感知规则（非绝对：血缘型亲属证据/组织型成员重叠判异名同组织不据亲属/混合型两者可用，组织泛指任何组织）＋材料拼装＋两调用点透传（导入 new_people+cur edges；手动 load cast）＋注册表守卫同步 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/faction_dedup.rs, crates/saobing-core/src/prompt_defaults/faction_dedup.md, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 保守闸不变与降级零回归：apply_dedup/parse_groups/确认闸不动；势力表全量喂；步A失败/空/超限或关系材料空→退回纯名字去重 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/faction_dedup.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-005 测试与守卫：脱敏夹具单测（血缘型同家判出/组织型成员重叠判出/组织型不据亲属误并/混合型两者可用/限幅截断/降级）＋prompts 注册表守卫同步＋node/cargo/fmt 基线不回归 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast/faction_dedup.rs, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/novel/n24.rs
