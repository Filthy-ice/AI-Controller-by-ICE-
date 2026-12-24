Change: CHG-012
Version: v0.1
Spec-Hash: a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T19:10:50+00:00 V-001 **passed** VERIFIED_CODE/local
  物品账存储层脱敏单测 18 项（建账往返/kind拒读/词表四类落回/折叠消耗补充/负数夹取/借还不动归属/身体部位推导/owner校验/建表补序/无结构留空/补丁不覆盖历史/守卫静态/保存点kind分流）全过；cargo test --workspace 542 passed / 0 failed；附件：evidence/0001-V-001.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:10:50+00:00 V-002 **passed** VERIFIED_CODE/local
  导入 item_scan_run 逐批累积＋写章后物品受控补丁＋plan_state 物品临时副本（只读不写盘）单测过；守卫静态断言 extract_items 入口数＝extract_factions 入口数（5 处落闸全挂）；附件：evidence/0002-V-002.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:10:50+00:00 V-003 **passed** VERIFIED_CODE/local
  写章注入物品段定位加权三路（贯穿/重要整行按排名升序、普通短行、可有可无不注入、空账整段省略）＋不覆盖人物/势力既有段；n06 卡再生提示词含物品名引用瘦身口径（现存卡不批量改）；附件：evidence/0003-V-003.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:25:52+00:00 V-004 **passed** VERIFIED_CODE/local
  node --check app.js/dialog.js 过；cast 子标签物品面板（双表/过滤条/保存按钮 data-castsave=items）、行内编辑受控词下拉、明弹框记一笔、包按钮跳转过滤、保存走 cast_save 整套原子＋保存后折叠回填（级联 RPC 单测过）；附件：evidence/0004-V-004.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:25:56+00:00 V-005 **passed** VERIFIED_CODE/local
  守卫级联每入口单测过：cast_save 删人/删势力/归名物品账级联（RPC 级）、delete_file_in 软删随挪＋hard 清账（含保存点树）、载荷单存不碰人物表、没账空转不建表、硬编码脱敏 grep 守卫扩物品六源文件；cargo test --offline --workspace 561 passed / 0 failed；附件：evidence/0005-V-005.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:42:55+00:00 V-001 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0006-V-001.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:42:55+00:00 V-002 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0007-V-002.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:42:55+00:00 V-003 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0008-V-003.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:42:55+00:00 V-004 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0009-V-004.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

- 2026-12-24T19:42:55+00:00 V-005 **passed** VERIFIED_CODE/local
  收口重绑：现树（4bdf4cd＋cargo fmt 零行为收口）无业务改动，本票证据内容为 12-24 原录、按现树文件哈希重绑；收口全量 cargo test --offline --workspace 全绿 core 549/app 12/cli 0，0 failed；附件：evidence/0010-V-005.txt；Spec：a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732
