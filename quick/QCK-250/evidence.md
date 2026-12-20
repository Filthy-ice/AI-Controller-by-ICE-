Change: QCK-250
Version: v0.1
Spec-Hash: 311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-20T11:09:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

- 2026-12-20T11:09:49+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "build"] exit=0；附件：evidence/0002-V-002.txt；Spec：311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

- 2026-12-20T11:09:58+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0003-V-003.txt；Spec：311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

- 2026-12-20T11:10:01+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["python3", "/tmp/qck250-assert.py"] exit=0；附件：evidence/0004-V-004.txt；Spec：311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

- 2026-12-20T11:10:46+00:00 V-005 **passed** VERIFIED_CODE/static
  真机只读冒烟（重启后新二进制）：delete_residue 计数字段齐（cast_trash 已上报），缓存清单 total/bytes/unknown 只含计数，无正文无书名；附件：evidence/0005-V-005.txt；Spec：311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f
