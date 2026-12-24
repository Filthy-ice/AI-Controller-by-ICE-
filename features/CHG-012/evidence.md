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
