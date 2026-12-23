Change: QCK-280
Version: v0.1
Spec-Hash: a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-21T16:50:15+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0001-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-21T16:50:15+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0002-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-21T16:50:15+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0003-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-21T16:50:15+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0004-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-21T16:50:24+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0005-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-21T16:50:28+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0006-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0007-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:05+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0008-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:05+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0009-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:05+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0010-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:05+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0011-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:26:05+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0012-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:30+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck280-s2-ws.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=1；附件：evidence/0013-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:31+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0014-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:31+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0015-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:31+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0016-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:31+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0017-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T12:59:31+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0018-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:53+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0019-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0020-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:54+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0021-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:54+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0022-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:54+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0023-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T13:05:54+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0024-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:03+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0025-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:04+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0026-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:04+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0027-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:04+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0028-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:04+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0029-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:44:04+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0030-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0031-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:05+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0032-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:05+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0033-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:05+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0034-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:05+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0035-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T14:51:05+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0036-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:37+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0037-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:37+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0038-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:37+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0039-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:38+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0040-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:38+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0041-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T15:28:38+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0042-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:49:32+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0043-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:49:33+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=1；附件：evidence/0044-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:49:38+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=1；附件：evidence/0045-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:49:44+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=1；附件：evidence/0046-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:37+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0047-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:38+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0048-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:38+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0049-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:38+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0050-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:38+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0051-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-22T16:56:38+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0052-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:51+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0053-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0054-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:52+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0055-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:52+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0056-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:52+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0057-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T13:06:52+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0058-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:44+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0059-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:45+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0060-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:45+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0061-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:45+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0062-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:45+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0063-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:25:45+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0064-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:50+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0065-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:51+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0066-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:51+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0067-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:51+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0068-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:51+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0069-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T14:59:51+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0070-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:33+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0071-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:33+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0072-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:33+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0073-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:34+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0074-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:34+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0075-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:16:34+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0076-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:49+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0077-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:49+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0078-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:49+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0079-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:49+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0080-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:50+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0081-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:27:50+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0082-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:22+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck280-s2-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck280-s2-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck280-s2-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck280-s2-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK280_V001_OK"] exit=0；附件：evidence/0083-V-001.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:23+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK280_V002_OK"] exit=0；附件：evidence/0084-V-002.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:23+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK280_V003_OK"] exit=0；附件：evidence/0085-V-003.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:23+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; rg -Fq 'data-exp' \"$A\" || { echo MISS_EXP; exit 1; }; c=$(rg -c 'cast-addlayer' \"$A\"); [ \"$c\" = 1 ] || { echo ADDLAYER_COUNT_BAD:$c; exit 1; }; rg -Fq '给这一对补第二/第三关系' \"$A\" && { echo OLD_PRIMARY_TITLE_LEFT; exit 1; }; echo QCK280_V004_OK"] exit=0；附件：evidence/0086-V-004.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:23+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; C=crates/saobing-app/app/style.css; H=crates/saobing-app/app/index.html; for t in 'cast-addrow' '点击＋号添加一行第二层关系' '添加一行第二层关系' 'colspan=\"6\"'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; L=$(grep 'id=\"cast-edges\"' \"$H\"); n=$(printf '%s' \"$L\" | grep -o '<th>' | wc -l); [ \"$n\" = 6 ] || { echo COLS_BAD:$n; exit 1; }; printf '%s' \"$L\" | grep -Fq '<th>操作</th>' && { echo OP_COL_LEFT; exit 1; }; for t in 'cast-addhint' '#cast-edges .cast-exp-btn' 'cast-addrow'; do rg -Fq -- \"$t\" \"$C\" || { echo \"MISS_CSS:$t\"; exit 1; }; done; echo QCK280_V005_OK"] exit=0；附件：evidence/0087-V-005.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

- 2026-12-23T16:55:23+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add' 'data-addlayer'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK280_V006_OK"] exit=0；附件：evidence/0088-V-006.txt；Spec：a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa
