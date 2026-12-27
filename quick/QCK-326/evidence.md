Change: QCK-326
Version: v0.1
Spec-Hash: e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T18:16:44+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd crates/saobing-app/app，node v24）：tests 254 / pass 254 / fail 0，前端零回归（QCK-326 无前端改动）；附件：evidence/0001-V-001.txt；Spec：e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

- 2026-12-27T18:16:44+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：660 passed / 0 failed / 1 ignored（基线 651＋QCK-326 新增 9 项：items_dedup 8＋挂点次序源码守卫 1），含幂等跳过不重去重既有测试通过；附件：evidence/0002-V-002.txt；Spec：e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

- 2026-12-27T18:16:44+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出（/tmp/qck326-fmt.log 空）＋cargo build --offline exit 0；faction_dedup.rs 本体 git diff 为 0 行；附件：evidence/0003-V-003.txt；Spec：e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

- 2026-12-27T18:19:55+00:00 V-004 **passed** VERIFIED_CODE/local
  装载收口：空闲门双槽busy:false；build --offline exit0（bin=HEAD代码）；二进制嵌入grep'同一件物品'=3；controller restart MainPID=291079 pong；GUI saobing-gui-qck326 PID=291318 窗IsViewable _NET_WM_PID核对；8083/8089未动；重启后双槽仍空闲；journal panic=0；附件：evidence/0004-V-004.txt；Spec：e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db
