Change: CHG-017
Version: v0.1
Spec-Hash: 3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:41:36+00:00 V-001 **passed** VERIFIED_CODE/local
  三段核对闸：cargo test --offline --workspace 全绿（core 553 passed/app 12 passed/0 failed）；分段导入人物闸无记忆续跑走满三闸收口、记忆路断点续跑停记忆闸再收口（port=1 全败模型走满 gate_cast→gate_faction→gate_items→gate_memory→收尾）、闸标签与进度分段（0.62/0.66/0.70）单测通过；附件：evidence/0001-V-001.txt；Spec：3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013

- 2026-12-25T18:41:36+00:00 V-002 **passed** VERIFIED_CODE/local
  旧断点兼容：旧人物闸断点表已建两跳跳过不重扫（extract 返回含已建过没再整本扫，势力/物品文件字节不变）、旧版人物闸断点缺记忆字段走满三闸收口、旧版关系闸/记忆闸断点续跑测试保持绿；附件：evidence/0002-V-002.txt；Spec：3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013

- 2026-12-25T18:41:36+00:00 V-003 **passed** VERIFIED_CODE/local
  物品入册事件：行构建_入册事件带与不带首现章日、归并_同名各带入册只留最早且非入册保序、折叠_入册事件恒等不变 三支新增单测通过；既有 items 全部测试与守卫测试绿；附件：evidence/0003-V-003.txt；Spec：3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013
