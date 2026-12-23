Change: QCK-294
Version: v0.1
Spec-Hash: 6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

# QCK-294 · Design

## 实现方案
入口：tools/sdd.py（仓库 controller，main 分支，基线 0c06d2e9）。新增 ref_hashes() 助手在 check/record 写事件时生成 files 映射；verified() 的过期分支改为 files 优先、缺失豁免。整仓 fingerprint() 与其余调用点（check 防自改守卫 :506、status 展示）不动。文档同步五处现行口径。

## REQ-001 实现与验证
tools/sdd.py 新增 ref_hashes(root, p, repo, repo_id)：遍历 tasks.json 中 repo 匹配的 task 的 code_refs，对仓库内实际存在文件逐个 digest(read_bytes())，返回 {相对路径: SHA-256}。execute() 的 check/record 分支在 state = fingerprint(repo) 后写 state['files'] = ref_hashes(...)。tree_hash/head/dirty 字段照写不删。验证：单测断言事件 repo_state 含 files 且哈希与盘上一致（tests/test_workflow.py 新增用例，V-001 运行）。

## REQ-002 实现与验证
verified() 中原 :252-254 整仓 tree_hash 比对替换为：files = e['repo_state'].get('files')；files is not None 时 mapped_repo 后逐引用文件重算哈希（越界/缺失记 None），不一致集合非空即 require 失败，文案 "V-XXX 检查后本票引用文件已改变（a, b），证据过期"；files is None 时不做内容比对（历史封存豁免）。其余判定（relevant 事件最后一条 passed、基线/plan_hash、元数据、附件哈希）与 offline/ACCEPTED 行为照旧。验证：单测覆盖引用文件变化、删除、历史豁免三条路径（V-001）；/tmp 副本以真实票实测改引用文件必报过期、改无关文件不误报（V-003 record）。

## REQ-003 实现与验证
docs/workflow.md 证据段落、AGENTS.md 工作边界条目、skills/sdd-feature-delivery/SKILL.md 第 5 步、docs/design-decisions.md 口径句、docs/verification.md 覆盖列表统一为"证据绑定本票引用文件，只有这些文件变动才过期；无关提交不回刷历史票"。验证：V-004 命令 grep 式断言旧口径字符串在五个现行文档中不存在。

## REQ-004 实现与验证
零刷新验收：改动 sdd.py 后直接跑 `./sdd validate` 全量与 `--offline`，历史 VERIFIED 票（无 files 映射）全部经豁免分支通过，不触碰其文件。回归：tests/test_workflow.py 将 test_untracked_code_invalidates_evidence 改为新语义（无关未跟踪文件不过期），并新增引用文件变化过期、引用删除过期、历史豁免、files 映射落盘四个用例。验证：V-001 跑单测、V-002 跑全量 validate、V-003 记录副本实验输出。

## 影响与回滚
涉及文件：tools/sdd.py、tests/test_workflow.py、docs/workflow.md、docs/design-decisions.md、docs/verification.md、AGENTS.md、skills/sdd-feature-delivery/SKILL.md、quick/QCK-294/。evidence.json 事件新增可选字段，旧读取路径兼容；无数据库/配置/运行时影响。回滚：git revert 本票提交即恢复旧判定；历史票从未被改动。

## 验证层次
本地静态检查与 unittest 沙箱（V-001/V-004）、全量 validate 命令（V-002）、/tmp 一次性副本真实实验（V-003 人工导入脱敏输出）。无沙箱/生产/业务验收需求；本票为工具自身规则修订，业务验收即 validate 绿与过期实验报错文案。
