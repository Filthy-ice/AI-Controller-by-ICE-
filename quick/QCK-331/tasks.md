Change: QCK-331
Version: v0.1
Spec-Hash: a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core 字段与推理回填：people 行 nrole/nrole_manual、factions 行 important 全链透传（store/merge/sanitize，词表校验）＋refine.rs 新增 novel_cast_infer_roles（照 infer_calls 骨架，材料 people_desc＋正文[超60000字首40000＋尾20000采样]/蓝图退化，逐行竖线输出解析，别称归一、越界丢弃、manual 跳过、important 只填空缺）＋挂点（导入链势力闸过闸后一轮跑齐 nrole＋important 失败不阻断、开书链尾探测工坊表已存在才跑、reconcile 不挂）＋RPC cast_infer_roles（novel_ui.rs novel_job kind 通用分发，lib.rs 零改动） | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n06/novel_create.rs, crates/saobing-app/src/novel_ui.rs
- [x] T-002 注入声明：prompt_graph.rs cast_block_from_value 最终文本非空时最前拼「本书叙事角色：甲（男主）、乙（女主）；主要势力：A、B」，机械生成（表序、顿号连、某段空省略、两段全空不加行），写章/续排/改章/排章同函数一处生效零额外改动 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-003 前端展现：castPeople/ensureMapCast/保存 payload 接 nrole/nrole_manual/important；人物表「叙事角色」内联 select 列＋行底色＋徽标；castrow:nrole 重推按钮（confirmBox→call→toast→重载）；castGraphSvg 节点 nr-* 分级配色＋图例＋中心优先主角系；势力表星标＋势力图金色加粗；感情线主角线徽标＋底色；sortPeopleByRole/rankPerson/pwSortEntities/emSortLines 改 nrole 优先口径；CSS --nr-* 变量族深浅主题零硬编码 | controller | REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/style.css
- [x] T-004 守卫测试与回归：Rust round-trip/推理解析（竖线行、越界丢弃、manual 跳过、势力段）/注入三态测试；node 新建 tests/qck331-nrole.test.mjs＋chg013-logic/chg032-map-enhance 断言改新口径（数量只增不减）；回归四件套 cargo 669/0/1 只增、fmt 零、node 263 只增、build exit0，日志 /tmp/qck331-*.log | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/tests/qck331-nrole.test.mjs, crates/saobing-app/app/tests/chg013-logic.test.mjs, crates/saobing-app/app/tests/chg032-map-enhance.test.mjs, crates/saobing-app/app/tests/chg021-graph-drag.test.mjs
