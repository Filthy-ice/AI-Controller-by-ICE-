Change: CHG-023
Version: v0.1
Spec-Hash: cb2fd29bbae4dc648e0dbd4893bac2ea69b1c15ffa30fc62adc23e898aafb977

# CHG-023 · Design

## 实现方案
仓库 controller，分支 main，提交基线 579f998。照设计成稿 `.qwen-progress/chg023-emotion-map.md` A-E 执行：
- A：新建 `crates/saobing-core/src/novel/n22.rs`（镜像 n21 时间线），`novel.rs` 挂 `pub mod n22`+re-export；
  EMOTION_FILE=情感线.json；path/empty/normalize/load/load_at/save/view/meta_sha/extract/arc_block。
- B：`prompts.rs` PROMPTS 增 emotion_extract（category=情感, role=user, placeholders=[name,material]）；
  新建 `prompt_defaults/emotion_extract.md`；write_chapter optional_placeholders 增 emotion_arc、
  模板 {{foreshadow}} 后加 {{emotion_arc}} 行。机制本体不动（CHG-022 已支持）。
- C：`crates/saobing-app/src/novel_ui.rs`：novel_detail 附 emotion 派生视图；novel_sync 增 emotion_get（进
  读类白名单）/emotion_save；novel_job 增 emotion_extract（args.force）。lib.rs 既有 novel_sync/novel_job
  分发即可达（lib.rs:111-116），无需新臂。
- D：`crates/saobing-core/src/novel/n14.rs` fores_blk 旁建 emotion_blk=n22::emotion_arc_block(name,n)，
  render vars 增 ("emotion_arc", emotion_blk)。
- E：Rust 测试（normalize/点亮派生/备份/幂等门/arc_block/golden 字节等价/提示词守卫），夹具脱敏。
技术方案差异（不改业务行为）：成稿「emotion_sha==当前计划 sha」与「emotion_sha=sha1_hex8(文件)」两口径冲突，
落地为 meta 双键：emotion_sha（文件指纹，镜像 n08 foreshadow_sha）＋ emotion_plan_sha（提取成功后写入的
计划指纹）；幂等门比 emotion_plan_sha。计划指纹＝计划行 (no,title,events,mood,moods,hook) 机械序列化
sha1_hex8（不含 written 标志，避免写到哪都指纹漂移）。

## REQ-001 实现与验证
调用链：前端/novel_sync → n22::emotion_view → emotion_load(normalize) → have=novel_chapters∑novel_chapter_no max
（n05/plan_rows.rs:19-24 同法）→ 每 stage 派生 lit/locked/current。save→normalize→旧文件非空先备份
回收站/修改前/情感线/<ts>.json→pretty 写+尾换行→meta emotion_sha。并发沿用 store 写锁；幂等：save 前 normalize
稳定重排。验证：cargo 测试（tempdir 书目录夹具）。

## REQ-002 实现与验证
n22::emotion_extract(name, force, progress, stop)：计划行组装材料→prompts::render(novel_root, "emotion_extract",
[name,material])→rt::chat_semantic_auto(prompt, SYS_PROMPT, MAX_OUT, 0.3)（镜像 n08/novel_ledger_cards.rs:20）→
抠 {..} JSON→normalize→save→meta emotion_plan_sha。门：!force 且 emotion_plan_sha==当前计划指纹→跳过返回说明。
无服务（cur_port==0）→报错不动盘。模型桩：测试直接喂 JSON 文本走 apply 路径，不打真实模型。

## REQ-003 实现与验证
novel_ui.rs 三处镜像 timeline：detail（:247 旁）、sync op（:302-305 旁＋:284 白名单）、job（:1110 旁）。
归档书：emotion_get 在读类白名单可查；写类照既有 is_archived 拦截。

## REQ-004 实现与验证
n14.rs :648-656 fores_blk 旁：let emotion_blk = crate::novel::n22::emotion_arc_block(name, n);
vars :713 后加 ("emotion_arc", emotion_blk)。arc_block：anchor<=n 的最后阶段＝当前，其后第一个 anchor>n＝方向；
无线或无 anchor<=n 阶段→空串。旧渲染调用点不传 emotion_arc→render 以空串替换 optional 占位（prompts.rs:489-496）。

## REQ-005 实现与验证
cargo test --offline --workspace（/tmp/chg023-test.log）＋cargo fmt --check --all（/tmp/chg023-fmt.log）。
golden：emotion_extract.md 与 default_text 逐字节；write_chapter 模板新文本＝基线文本在 {{foreshadow}} 行后
仅插 "{{emotion_arc}}" 行（oracle 内嵌基线字面量）；render 空值输出与基线模板逐字节等价。

## 影响与回滚
涉及仓库 controller；文件：n22.rs(新)/novel.rs/prompts.rs/prompt_defaults/emotion_extract.md(新)/
prompt_defaults/write_chapter.md/n14.rs/novel_ui.rs/tests(账本内)。无 schema 迁移：情感线.json 为新增文件，
缺失即 empty；写章 prompt 仅增可选段。回滚：revert 本票提交即回到 579f998 行为（旧书无该文件不受影响）。

## 验证层次
本地：cargo test/fmt（本票全部判定依据）；前端 node 守卫＋真机点亮/拖动由同票前端段与用户验收。
不需要沙箱/生产；模型调用在测试中以 JSON 桩替代，不依赖外部服务授权。
