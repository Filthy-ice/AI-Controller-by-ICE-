Change: QCK-285
Version: v0.3
Spec-Hash: 0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-22T16:10:29+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-005 硬约束块注入完成：新增 24 处（n03 补任务单/按原话拆、n04 拆节拍/卷交界、plan_audit 六道、plan_volume 分卷规范化(req_text)、blueprint_regex 蓝图锚点(req_text)、volume 修卷子 10 子趟、extend 单章顶补、revise_options(req_text)、draft 候选(req_text)/回写计划行、n14 补收尾补钩子、n13 分场润色趟）＋新增共享 helper novel_requirements_ref_block 与 novel_requirements_block_text；复查为已有 8 处（未重复拼）；判为不适用 5 处（n14 查重定点重写＝机械换说法、n19 重新分段、run_fix_audit 回喂、缓存命中零调用、draft_issue_prompt 纯拼装）；脱敏静态守卫 2 条测试；覆盖表逐入口列文件:行；附件：evidence/0001-V-005.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:10:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0002-V-001.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:10:39+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0003-V-006.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:11:01+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0004-V-001.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:12:45+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-005 计划/任务单/审查/修候选类硬约束块注入完成：本片新增 24 处注入（n03 补任务单/按原话拆、n04 拆节拍/校计划卷交界、plan_audit 六道、plan_volume 分卷规范化、blueprint_regex 蓝图锚点、volume 修卷子 10 子趟、extend 单章顶补、novel_revise_options、draft 候选/回写计划行、n14 补收尾补钩子、n13 分场润色趟）；新增共享 helper novel_requirements_ref_block 与 novel_requirements_block_text；复查判定已有 8 处不重复拼；不适用 5 处（n14 查重定点重写/n19 分段/run_fix_audit 回喂/正则缓存命中/draft_issue_prompt 纯拼装）；脱敏守卫测试 2 条；注意：修订候选三入口（novel_revise_problems.rs、draft.rs:540/771）本片按主会话简报以硬块注入，spec REQ-006 写的是参照形态，冲突已上报待裁定；附件：evidence/0005-V-005.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:12:46+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0006-V-001.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:12:47+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0007-V-006.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:13:08+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-005 计划/任务单/审查/修候选类硬约束块注入完成：本片新增注入 28 处（n03 补任务单/按原话拆 2、n04 拆节拍/校计划卷交界 2、plan_audit 六道 6、plan_volume 分卷规范化 1、blueprint_regex 蓝图锚点 1、volume 修卷子子趟 10、novel_extend_outline 单章顶补 1、novel_revise_problems 修订候选 1、draft 候选/回写计划行 2、n14 补收尾补钩子 1、n13 整章润色分场趟 1）；新增共享 helper novel_requirements_ref_block 与 novel_requirements_block_text；复查判定已有 10 处不重复拼；不适用 5 处（n14 查重定点重写/n19 分段/run_fix_audit 回喂/正则缓存命中/draft_issue_prompt 纯拼装）；脱敏测试新增 5 条；更正上一条记录里「24 处」的笔误为 28 处；注意：修订候选三入口本片按主会话简报以硬块注入，spec REQ-006 写的是参照形态，冲突已上报待裁定；附件：evidence/0008-V-005.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:13:08+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0009-V-001.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:13:08+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0010-V-006.txt；Spec：c9096a521e2b5e27ac72ee5b1e6526f75c43d13ddf17244aa120babb2d95984b

- 2026-12-22T16:29:41+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0011-V-001.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:29:41+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0012-V-006.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:29:46+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0013-V-002.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:29:53+00:00 V-003 **passed** VERIFIED_CODE/static
  REQ-001 静态核对：app.js 右键菜单/弹框标题/读失败提示/表单标签均为「本书写作要求」说法，novel_archive_path 保存与清空回执同步；数据文件名 必须遵守.md、op 名 requirements_read/write、模型硬约束措辞【本书必须遵守的硬性要求…】三项未改（第三片按新基线重录）；附件：evidence/0014-V-003.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:29:53+00:00 V-004 **passed** VERIFIED_CODE/static
  REQ-002/003/007 静态锚点：改章/追加/扩写/清理点名趟的共享块注入行在位；n15 写前事实与常识核对走 req_text 形参、n14.rs:224 调用点读盘传入；REQ-007 两处机械操作负向核对＝n19.rs novel_requirements 计数 0、n14 查重定点重写段计数 0（n14 仅 :92 写章主稿与 :2008 补钩子两处硬块）；附件：evidence/0015-V-004.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:29:58+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-004/005/006 全入口覆盖表收口（v0.2 口径）：novel 管线送模型入口逐条列「函数｜文件:行｜硬块/参照/已有/不注入/不适用｜理由」。第三片新增参照块注入 13 处覆盖 17 个提取/总结/记录趟（分镜、章后四卡共用 head 一处、记忆压缩、改卡两处、伏笔、计划临时卡两处、文笔提取、状态卡整理、档案摘要、时间线两处）；锚点改判硬块 4 处（优化文风规范、锚点规划、锚点审查、计划时间线节点）；二值/机械/无自有提示词判不适用 13 处；REQ-007 两处不注入；spec 未列的候选缺口 6 处（n07 导入摘要、n08 提取四趟、n11 粘贴拆镜、draft_check_prompt）列明不动待裁定；已有注入复查 25 处不重复拼；附件：evidence/0016-V-005.txt；Spec：b76c983efd3eec6231d1bc28a719be869c84139968a81b26fce50900a51611c4

- 2026-12-22T16:41:38+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0017-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:38+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0018-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:42+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0019-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:45+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0020-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:51+00:00 V-003 **passed** VERIFIED_CODE/static
  REQ-001 静态核对（v0.3 重录）：app.js 右键菜单/弹框标题/读失败提示/导入表单标签与 novel_archive_path 保存清空回执均为「本书写作要求」说法；数据文件名必须遵守.md 与 op 名未动；本片未改前端，锚点与 v0.2 一致；附件：evidence/0021-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:51+00:00 V-004 **passed** VERIFIED_CODE/static
  REQ-002/003/007 静态锚点（v0.3 重录）：改章/追加/清理点名与 n13 写前问答硬块在位；n15 写前事实/常识核对走 req_text 形参；n19 重新分段零 novel_requirements 引用、n14 查重定点重写段负向守卫在位；附件：evidence/0022-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:41:51+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-004/005/006 覆盖表收口（v0.3）：送模型入口逐条列函数/文件:行/形态/理由；v0.3 把覆盖表清出的 7 处缺口全部并入（6 处参照＋draft_check_prompt 硬块），无残留待裁定项；计数汇总同步参照 19 处/23 趟、硬块新增 4＋1、脱敏测试 14 条、core 416 passed；附件：evidence/0023-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:07+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0024-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0025-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-003 **passed** VERIFIED_CODE/static
  REQ-001 静态核对（v0.3 重录）：app.js 右键菜单/弹框标题/读失败提示/导入表单标签与 novel_archive_path 保存清空回执均为「本书写作要求」说法；数据文件名必须遵守.md 与 op 名未动；本片未改前端，锚点与 v0.2 一致；附件：evidence/0026-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-004 **passed** VERIFIED_CODE/static
  REQ-002/003/007 静态锚点（v0.3 重录）：改章/追加/清理点名与 n13 写前问答硬块在位；n15 写前事实/常识核对走 req_text 形参；n19 重新分段零 novel_requirements 引用、n14 查重定点重写段负向守卫在位；附件：evidence/0027-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-005 **passed** VERIFIED_CODE/static
  REQ-004/005/006 覆盖表收口（v0.3）：送模型入口逐条列函数/文件:行/形态/理由；v0.3 把覆盖表清出的 7 处缺口全部并入（6 处参照＋draft_check_prompt 硬块），无残留待裁定项；计数汇总同步参照 19 处/23 趟、硬块新增 4＋1、脱敏测试 14 条、core 416 passed；附件：evidence/0028-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0029-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-22T16:55:10+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0030-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:27+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0031-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:29+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0032-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:29+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0033-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:29+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0034-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:30+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0035-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:30+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0036-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T13:07:30+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0037-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:22+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0038-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0039-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0040-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0041-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0042-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0043-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T14:26:24+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0044-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:41+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0045-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0046-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0047-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0048-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0049-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0050-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T15:00:44+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0051-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:41+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0052-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0053-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0054-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0055-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0056-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0057-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:10:43+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0058-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0059-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:41+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0060-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:41+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0061-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:41+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0062-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:41+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0063-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:41+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0064-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:28:42+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0065-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:15+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0066-V-001.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:17+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0067-V-002.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:17+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0068-V-003.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:18+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0069-V-004.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:18+00:00 V-005 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0070-V-005.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:18+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0071-V-006.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4

- 2026-12-23T16:56:18+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "book_requirements"] exit=0；附件：evidence/0072-V-007.txt；Spec：0b86f4de02359720fb64740dda1a6f9b533d0a5f19aaeda2fb563531630a2bb4
