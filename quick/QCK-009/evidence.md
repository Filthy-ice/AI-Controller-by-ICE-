Change: QCK-009
Version: v0.1
Spec-Hash: 71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T16:46:49+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('id=\"nv-list-view\"'); t=s[i:s.index('id=\"nv-books\"', i)]; assert 'data-nv=\"export\"' not in t, 'toolbar export should be gone'"] exit=0；附件：evidence/0001-V-001.txt；Spec：71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18

- 2026-12-16T16:46:49+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0002-V-002.txt；Spec：71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18

- 2026-12-16T18:15:23+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); i=s.index('id=\"nv-list-view\"'); t=s[i:s.index('id=\"nv-books\"', i)]; assert 'data-nv=\"export\"' not in t, 'toolbar export should be gone'"] exit=0；附件：evidence/0003-V-001.txt；Spec：71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18

- 2026-12-16T18:15:23+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0004-V-002.txt；Spec：71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18
