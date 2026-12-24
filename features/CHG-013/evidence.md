Change: CHG-013
Version: v0.1
Spec-Hash: 825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T19:34:46+00:00 V-001 **passed** VERIFIED_CODE/local
  势力关系图：castrow:fgraph 图标按钮（悬停提示）＋syncFacGraphBtn 0势力暗态；facGraphMermaid 生成节点/上级链虚线/关系实线带关系词，复用 castGraphSvg 渲染弹 graph_view 窗（势力图模式 data-facdrill，双击节点 emit facdrill 钻取）；node --check app.js/dialog.js 过，mermaid 行格式由脱敏单测核验（势力甲/乙夹具）；附件：evidence/0001-V-001.txt；Spec：825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc

- 2026-12-24T19:34:46+00:00 V-002 **passed** VERIFIED_CODE/local
  双击钻取：势力行/势力关系行双击与图节点双击设 castAffilFilter→切人物子标签；renderCastEditors 按 castFacDerived 含该势力过滤行（data-i 保持全局下标），过滤条显示势力名＋清除按钮，过滤中 padd/pdel 禁用悬停提示，空结果 empty 行，换表/删表清过滤；peopleAffilMatch 脱敏单测 5/5 过；附件：evidence/0002-V-002.txt；Spec：825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc

- 2026-12-24T19:34:46+00:00 V-003 **passed** VERIFIED_CODE/local
  身份排序：castrow:psort 图标按钮，sortPeopleByRole 稳定排序（主角/男主/女主/领衔词表序块前置，其余 n 降序，n 缺失=0），setPeopleDirty 置脏走既有保存链不自动落盘；脱敏单测覆盖 有主角/无主角/n缺失 三支全过；附件：evidence/0003-V-003.txt；Spec：825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc
