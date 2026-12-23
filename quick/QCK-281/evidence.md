Change: QCK-281
Version: v0.1
Spec-Hash: c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-22T12:16:54+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0001-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:16:54+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0002-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:16:54+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0003-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:16:55+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0004-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:16:57+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck281-ws.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck281-ws.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0005-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:59:36+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck281-ws.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck281-ws.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=1；附件：evidence/0006-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:59:37+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0007-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:59:37+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0008-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:59:37+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0009-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T12:59:37+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0010-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T13:06:06+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0011-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T13:06:07+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0012-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T13:06:07+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0013-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T13:06:07+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0014-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T13:06:07+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0015-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:44:12+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=1；附件：evidence/0016-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:44:12+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0017-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:44:12+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0018-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:44:13+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0019-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:44:13+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0020-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:45:27+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0021-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:51:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0022-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:51:15+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0023-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:51:15+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0024-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:51:15+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0025-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T14:51:15+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0026-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T15:28:46+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0027-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T15:28:47+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0028-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T15:28:47+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0029-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T15:28:47+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0030-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T15:28:47+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0031-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:49:49+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0032-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:49:50+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=1；附件：evidence/0033-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:49:56+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=1；附件：evidence/0034-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:50:02+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=1；附件：evidence/0035-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:56:44+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0036-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:56:45+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0037-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:56:45+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0038-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:56:45+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0039-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-22T16:56:45+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0040-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T13:07:02+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0041-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T13:07:02+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0042-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T13:07:02+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0043-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T13:07:03+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0044-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T13:07:03+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0045-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T14:25:55+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0046-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T14:25:56+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0047-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T14:25:56+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0048-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T14:25:56+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0049-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T14:25:56+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0050-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T15:00:05+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0051-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T15:00:06+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0052-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T15:00:06+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0053-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T15:00:06+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0054-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T15:00:06+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0055-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:16:47+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0056-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:16:48+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0057-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:16:48+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0058-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:16:48+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0059-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:16:48+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0060-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:28:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0061-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:28:04+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0062-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:28:05+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0063-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:28:05+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0064-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:28:05+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0065-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:55:38+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck281-ws.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck281-ws.log >/dev/null; then echo WS_FAILED; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck281-ws.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck281-ws.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK281_V001_OK"] exit=0；附件：evidence/0066-V-001.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:55:39+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK281_V002_OK"] exit=0；附件：evidence/0067-V-002.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:55:39+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK281_V003_OK"] exit=0；附件：evidence/0068-V-003.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:55:39+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "A=crates/saobing-app/app/app.js; for t in 'data-gsrc=\"mermaid_all\"' 'data-gsrc=\"mermaid\"' 'svgAll' 'g-src'; do rg -Fq -- \"$t\" \"$A\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V004_OK"] exit=0；附件：evidence/0069-V-004.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

- 2026-12-23T16:55:39+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "D=crates/saobing-app/app/dialog.js; rg -Fq 'castGraphSvg' \"$D\" && { echo DEAD_REF_LEFT; exit 1; }; rg -Fq 'window._castGraph' \"$D\" && { echo DEAD_SRC_LEFT; exit 1; }; for t in 'data-gsrc' 'mermaid_all' 'g-src' 'glayer_btn' 'aria-pressed' 'old.innerHTML'; do rg -Fq -- \"$t\" \"$D\" || { echo \"MISS:$t\"; exit 1; }; done; echo QCK281_V005_OK"] exit=0；附件：evidence/0070-V-005.txt；Spec：c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f
