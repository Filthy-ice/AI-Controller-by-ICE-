Change: QCK-315
Version: v0.1
Spec-Hash: e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T08:06:41+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test 212/212 全过（含 qck315 新守卫 4 断言，老守卫零回归）；附件：evidence/0001-V-001.txt；Spec：e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

- 2026-12-27T08:06:41+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline 637 passed/0 failed/1 ignored；cargo build --offline exit0（前端重嵌）；附件：evidence/0002-V-002.txt；Spec：e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

- 2026-12-27T08:06:41+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零漂移（exit0 空输出）；附件：evidence/0003-V-003.txt；Spec：e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

- 2026-12-27T08:11:01+00:00 V-004 **passed** VERIFIED_CODE/local
  装载机械直证：空闲门双槽busy=false→build mtime链(源16:05:47<二进制16:06:19<GUI lstart16:10:05)→controller新MainPID 297516 pong→GUI换载load315-gui 297731主窗IsViewable PID核对→模型11700/11514未动双健康→journal panic=0→node守卫212/212；GUI目视留用户；附件：evidence/0004-V-004.txt；Spec：e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776
