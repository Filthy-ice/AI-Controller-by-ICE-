Change: CHG-010
Version: v0.1
Spec-Hash: 60ad208ac9140dfeeb56f2fe5fb01072814f3702e96186559be3137ee8a509bb

# Tasks（由 tasks.json 生成，勿直接修改）
- [ ] T-001 意图输出 {类目词,条数}＋夹取 0~60＋解析失败回退现行为 | controller | REQ-001
  Code/Test: crates/saobing-core/src/style/pick.rs:6, crates/saobing-core/src/style/pick.rs:143
- [ ] T-002 top-N 打分排序（硬匹配入围＋cosine 排序＋平局稳定）＋技法卡联查与注入类型区分 | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/style/pick.rs:249, crates/saobing-core/src/style/search.rs:16, crates/saobing-core/src/style/vector.rs:123
- [ ] T-003 查空规则改写重试一次＋仍空安静放弃＋日志 | controller | REQ-004
  Code/Test: crates/saobing-core/src/style/pick.rs:143
- [ ] T-004 回归三路＋真库对照取样（随机基线 vs 混合）＋提交推送（trailer：CHANGE-ID CHG-010@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
