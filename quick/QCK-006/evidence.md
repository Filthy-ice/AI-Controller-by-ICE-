Change: QCK-006
Version: v0.1
Spec-Hash: e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T16:39:03+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/style.css').read(); a=s.index('table td, table td:not(:first-child)'); b=s.index('table td.num, table td.ctr'); assert b>a, 'override rule must be after alignment fix'"] exit=1；附件：evidence/0001-V-001.txt；Spec：e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c

- 2026-12-16T16:39:03+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0002-V-002.txt；Spec：e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c

- 2026-12-16T16:39:13+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/style.css').read(); a=s.index('table td, table td:not(:first-child)'); b=s.index('table td.num, table td.ctr'); assert b>a, 'override rule must be after alignment fix'"] exit=0；附件：evidence/0003-V-001.txt；Spec：e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c

- 2026-12-16T16:39:13+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0004-V-002.txt；Spec：e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c
