Change: QCK-323
Version: v0.1
Spec-Hash: 53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T12:55:30+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob，node v24）：254 pass/0 fail（基线 254；老守卫零回归零例外）；附件：evidence/0001-V-001.txt；Spec：53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b

- 2026-12-27T12:55:30+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline（仓库根）：648 passed/0 failed/1 ignored（与基线一致；update.rs qck260／n25.rs 导入收口尾巴守卫／本文件 chg018 守卫全绿，零口径演进例外）；附件：evidence/0002-V-002.txt；Spec：53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b

- 2026-12-27T12:55:30+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0；cargo build --offline exit0（saobing-app 二进制 mtime 20:55:14＞源 20:54:54 重嵌）；附件：evidence/0003-V-003.txt；Spec：53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b

- 2026-12-27T13:33:09+00:00 V-004 **passed** VERIFIED_CODE/local
  三单联合装载 V-004（VERIFIED_CODE/local）：空闲门双槽 busy:false→build exit0→embed 五键全中→controller 751703→911015 pong→GUI load324-gui 911969 IsViewable lstart>mtime→双槽仍 idle、8083/8089 未动；真机目视待用户（引用批准哈希＋plan_hash 见 --source 文件头）；附件：evidence/0004-V-004.txt；Spec：53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b
