Change: QCK-294
Version: v0.1
Spec-Hash: 6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T17:12:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-B", "tests/test_workflow.py"] exit=0；附件：evidence/0001-V-001.txt；Spec：6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

- 2026-12-23T17:12:20+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=0；附件：evidence/0002-V-002.txt；Spec：6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

- 2026-12-23T17:12:20+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["python3", "-B", "-c", "import pathlib,sys\nold = ('源码变动使旧证据过期', '测试后源码变动使证据过期', '检查后源码变化会使证据过期')\nfiles = ['docs/workflow.md', 'AGENTS.md', 'skills/sdd-feature-delivery/SKILL.md', 'docs/design-decisions.md', 'docs/verification.md']\nhits = [f for f in files for o in old if o in pathlib.Path(f).read_text()]\nprint('旧口径残留：' + ', '.join(hits) if hits else '五处现行文档旧口径已清零')\nsys.exit(1 if hits else 0)"] exit=0；附件：evidence/0003-V-004.txt；Spec：6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

- 2026-12-23T17:17:48+00:00 V-003 **passed** VERIFIED_CODE/static
  一次性 git 夹具 /tmp/qck294-mini 实测：A 基线绿；B 无关未跟踪文件不过期；C 改引用文件 docs/workflow.md 报过期且点出文件名；C2 删引用文件被引用失效闸拦截；D 历史无 files 映射事件（QCK-293）改动其引用文件仍豁免通过且不波及本票。真实仓库文件未动。；附件：evidence/0004-V-003.txt；Spec：6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e
