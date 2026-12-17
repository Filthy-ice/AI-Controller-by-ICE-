Change: QCK-019
Version: v0.1
Spec-Hash: c2a449c1479121b68d3aba3c592720191547d9d6543e347e71ae3b0376299787

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T17:11:58+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); a=s.index('data-val=\"plan\"'); b=s.index('data-val=\"outline\"'); c=s.index('data-val=\"cast\"'); assert 'data-nvplan=\"volume\"' not in s[a:b] and 'data-nvplan=\"volume\"' in s[b:c]"] exit=0；附件：evidence/0001-V-001.txt；Spec：c2a449c1479121b68d3aba3c592720191547d9d6543e347e71ae3b0376299787

- 2026-12-16T18:15:33+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["python3", "-c", "s=open('crates/saobing-app/app/index.html').read(); a=s.index('data-val=\"plan\"'); b=s.index('data-val=\"outline\"'); c=s.index('data-val=\"cast\"'); assert 'data-nvplan=\"volume\"' not in s[a:b] and 'data-nvplan=\"volume\"' in s[b:c]"] exit=0；附件：evidence/0002-V-001.txt；Spec：c2a449c1479121b68d3aba3c592720191547d9d6543e347e71ae3b0376299787
