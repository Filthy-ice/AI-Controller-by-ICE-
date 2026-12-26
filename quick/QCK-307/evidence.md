Change: QCK-307
Version: v0.1
Spec-Hash: 409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T12:48:33+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test 62/62 全绿（基线 50＋本票 qck307 12：cgGrow 九支含不缩/四向扩/并集/pad=40/空盒，源码守卫三支 onNMM-growToFit／offs.size 块后无条件 growToFit＋vb0 解析＋旧 cgBounds 扩张块移除断言／growToFit 含 setSize(zoom)）；附件：evidence/0001-V-001.txt；Spec：409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a

- 2026-12-26T12:48:33+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --offline --workspace 全绿 567+12 passed／0 failed／1 ignored（基线持平，本票无 Rust 改动）；cargo fmt --check --all 零漂移（rc=0，/tmp/qck307-fmt.log 空）；附件：evidence/0002-V-002.txt；Spec：409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a

- 2026-12-26T12:48:33+00:00 V-003 **passed** VERIFIED_CODE/local
  ./sdd validate QCK-307 通过（终验，见本票 validate 输出与 git 提交记录）；附件：evidence/0003-V-003.txt；Spec：409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a
