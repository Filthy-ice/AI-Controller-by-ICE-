Change: CHG-010
Version: v0.1
Spec-Hash: 60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T18:40:47+00:00 V-001 **passed** VERIFIED_CODE/local
  意图解析/夹取/回退、硬匹配入围（含手法标签）、cosine排序与无向量回退、平局稳定、技法cap与无卡跳过：单测14项全绿（/tmp/chg010-test.log 512 passed）；附件：evidence/0001-V-001.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T18:40:47+00:00 V-002 **passed** VERIFIED_CODE/local
  查空两源皆空改写重试一次（规则改写，至多一次）→仍空安静放弃+eprintln日志；重试命中/池空卡不空照常注入：单测覆盖通过；附件：evidence/0002-V-002.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T18:40:47+00:00 V-003 **passed** VERIFIED_CODE/static
  三路不回退（空库/无卡/无模型早退分支保留）；提示词与代码无书名/人名/情节/类目白名单硬编码；真库对照取样5组 随机vs混合 交集2/40（/tmp/chg010-sample.log）；附件：evidence/0003-V-003.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T18:43:45+00:00 V-001 **passed** VERIFIED_CODE/local
  意图解析/夹取0..=60/坏包回退、类目+手法标签硬匹配入围、cosine排序与无向量退标签重合度、平局seed稳定、技法cap=ceil(N/2)与无卡跳过：style::pick 14 单测全绿（/tmp/chg010-test.log：512+11 passed 0 failed）；附件：evidence/0004-V-001.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T18:43:45+00:00 V-002 **passed** VERIFIED_CODE/local
  查空（候选池与技法卡皆空）→改写查询重试一次→仍空安静放弃+eprintln日志；零意图不注入；重试命中/池空卡不空照常注入：单测覆盖通过（全量回归绿）；附件：evidence/0005-V-002.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T18:43:45+00:00 V-003 **passed** VERIFIED_CODE/static
  三路不回退（空库/无模型早退分支原样保留，无卡走纯摘录）；提示词与代码无书名/人名/情节/类目白名单硬编码；真库对照取样5组同池：随机vs混合选条交集1/40（重合度0.03），混合top条cos均值0.780（/tmp/chg010-sample.log，只读结构与标签/向量元数据，未读正文）；附件：evidence/0006-V-003.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T19:42:55+00:00 V-001 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0007-V-001.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T19:42:55+00:00 V-002 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0008-V-002.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

- 2026-12-24T19:42:55+00:00 V-003 **passed** VERIFIED_CODE/static
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0009-V-003.txt；Spec：60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb
