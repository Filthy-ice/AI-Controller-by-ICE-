Change: QCK-008
Version: v0.1
Spec-Hash: 1c6dc2770804c6325cab7ee8054d5d1174c685b640902a0b9d2231427bb1a72e

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T16:46:11+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('id=\"nv-list-view\"'); t=s[i:s.index('id=\"nv-books\"', i)]; assert t.index('data-nv=\"root\"') < t.index('data-nv=\"new\"') < t.index('data-nv=\"import\"')"] exit=0；附件：evidence/0001-V-001.txt；Spec：1c6dc2770804c6325cab7ee8054d5d1174c685b640902a0b9d2231427bb1a72e

- 2026-12-16T18:15:22+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('id=\"nv-list-view\"'); t=s[i:s.index('id=\"nv-books\"', i)]; assert t.index('data-nv=\"root\"') < t.index('data-nv=\"new\"') < t.index('data-nv=\"import\"')"] exit=0；附件：evidence/0002-V-001.txt；Spec：1c6dc2770804c6325cab7ee8054d5d1174c685b640902a0b9d2231427bb1a72e
