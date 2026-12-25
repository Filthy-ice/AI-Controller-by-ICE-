Change: CHG-015
Version: v0.1
Spec-Hash: e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:22:29+00:00 V-001 **passed** VERIFIED_CODE/local
  五面板头（人/关系/势力表/势力关系/重点器物）btn-ghost small 文字按钮残留 0；势力 pane 拆两区块各带头、物品 pane 单头双表各带 h3 小标题；全部 ibtn ibtn-sm＋24×24 stroke SVG＋title/data-tip＋data-iconized 防覆写；暗态/禁用逻辑（fgraph disabled、过滤禁增删）沿用；node --check 通过、cargo 561 测试全绿；附件：evidence/0001-V-001.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

- 2026-12-25T18:22:29+00:00 V-002 **passed** VERIFIED_CODE/local
  renderFedgeTable：行首 cast-exp-btn ▶/▼（castFedgeExpanded 新集合，换表/重载清空）、展开区 cast-subrow 逐条依据（空依据淡色「没有依据」）、行尾 ibtn 垃圾桶 data-fedel（fedgeRemoveRow 选中/展开集前移＋setFacDirty 走自动保存）；选中高亮与双击钻取绑定保留；空态 colspan=6；脱敏单测展开/删除 4 例全过；附件：evidence/0002-V-002.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

- 2026-12-25T18:22:29+00:00 V-003 **passed** VERIFIED_CODE/local
  归属格 affil-cell inline-flex 不换行、明细图标在前文字 ellipsis 在后、条件收紧 affilBtnShown=(affilTxt||hasEv)（八组合真值表单测过）；物品名字格账本图标前置常显、人物名字格「包」换背包 ibtn；openAffilModal/openItemModal 与跳转过滤零改动；附件：evidence/0003-V-003.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

- 2026-12-25T18:55:21+00:00 V-001 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 cast-ph 面板头文字按钮残留 0、chg015-logic 单测全绿；附件：evidence/0004-V-001.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

- 2026-12-25T18:55:21+00:00 V-002 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 renderFedgeTable cast-exp-btn▶/▼＋castFedgeExpanded＋cast-subrow 依据子行接线在位；附件：evidence/0005-V-002.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

- 2026-12-25T18:55:21+00:00 V-003 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 affilBtnShown 条件＋affil-cell inline-flex＋真值表单测全绿；附件：evidence/0006-V-003.txt；Spec：e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244
