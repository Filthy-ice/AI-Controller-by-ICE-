Change: QCK-333
Version: v0.1
Spec-Hash: e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-28T16:42:04+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：687 passed/0 failed/1 ignored（基线 683 只增不减，新增 4 测）exit0；附件：evidence/0001-V-001.txt；Spec：e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

- 2026-12-28T16:42:04+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零 diff exit0＋node --test tests/*.test.mjs 276 pass/0 fail（基线持平）；附件：evidence/0002-V-002.txt；Spec：e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

- 2026-12-28T16:42:04+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit0；debug 二进制裸 grep 推理主要势力/导入收尾串各 1 处；附件：evidence/0003-V-003.txt；Spec：e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

- 2026-12-28T16:53:05+00:00 V-004 **passed** VERIFIED_CODE/local
  真机装载核验：build exit0；裸grep推理主要势力=1/导入收尾串=1；空闲门首过；controller pid561178 restart ok；GUI unit saobing-gui-qck333 pid561191 IsViewable、lstart>mtime、ping pong、双槽busy false、journal panic=0（controller=0 gui=0）；8083/8089未碰；附件：evidence/0004-V-004.txt；Spec：e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4
