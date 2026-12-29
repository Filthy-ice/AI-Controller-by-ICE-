Change: QCK-336
Version: v0.1
Spec-Hash: b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-29T14:03:15+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test workspace offline: 703 passed 0 failed 1 ignored (baseline 701 only-increase, +2 new QCK-336 tests)；附件：evidence/0001-V-001.txt；Spec：b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

- 2026-12-29T14:03:15+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check zero output; node --test 286 pass 0 fail flat (frontend zero-change)；附件：evidence/0002-V-002.txt；Spec：b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

- 2026-12-29T14:03:15+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit 0；附件：evidence/0003-V-003.txt；Spec：b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

- 2026-12-29T14:04:25+00:00 V-004 **passed** VERIFIED_CODE/local
  binary grep bp_done=1 提取装备槽位=1 旧串第七步=0; idle gate novel/style busy=false both; controller restart (old pid 2406 -> new 179157); __ping__ reply {ok:true,msg:pong}; GUI already running (pid 6433, frontend zero-change, not touched); journalctl panic count 0；附件：evidence/0004-V-004.txt；Spec：b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905
