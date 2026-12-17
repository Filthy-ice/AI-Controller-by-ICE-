Change: QCK-005
Version: v0.2
Spec-Hash: 64190e85c0d756a80b9ddede535d219b6532640a0d95f53851e24e80486864d2

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T16:22:24+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('data-subs=\"nv\"'); t=s[i:i+700]; ks=['write','plan','outline','cards','chapters','cast']; pos=[t.index('data-sub=\"'+k+'\"') for k in ks]; assert pos==sorted(pos), pos"] exit=0；附件：evidence/0001-V-001.txt；Spec：a9294ffdd063df23c5518cacc1ff738a3ab6dfc9e9108ca546b228bc94eb59c7

- 2026-12-16T16:29:31+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('data-subs=\"nv\"'); t=s[i:i+700]; ks=['write','outline','cards','cast','plan','chapters']; pos=[t.index('data-sub=\"'+k+'\"') for k in ks]; assert pos==sorted(pos), pos"] exit=0；附件：evidence/0002-V-001.txt；Spec：64190e85c0d756a80b9ddede535d219b6532640a0d95f53851e24e80486864d2

- 2026-12-16T16:41:12+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('data-subs=\"nv\"'); t=s[i:i+700]; ks=['write','outline','cards','cast','plan','chapters']; pos=[t.index('data-sub=\"'+k+'\"') for k in ks]; assert pos==sorted(pos), pos"] exit=0；附件：evidence/0003-V-001.txt；Spec：64190e85c0d756a80b9ddede535d219b6532640a0d95f53851e24e80486864d2
