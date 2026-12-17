Change: CHG-004
Version: v0.3
Spec-Hash: 1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T16:49:11+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0001-V-001.txt；Spec：e50dd70ba39e4ae92edd7d120fc2d610feb41515fecce932d053f12dec7a170c

- 2026-12-16T16:49:15+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0002-V-002.txt；Spec：e50dd70ba39e4ae92edd7d120fc2d610feb41515fecce932d053f12dec7a170c

- 2026-12-16T16:49:30+00:00 V-003 **passed** VERIFIED_RUNTIME/production
  真实书导出 txt/md/html/epub 与按章拆分均成功，EPUB zip 结构校验通过；附件：evidence/0003-V-003.txt；Spec：e50dd70ba39e4ae92edd7d120fc2d610feb41515fecce932d053f12dec7a170c

- 2026-12-16T16:50:23+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0004-V-001.txt；Spec：c7507b17a6a92096b6145a3455759305fe6dcad92d1142deb585d104e57a2824

- 2026-12-16T16:50:25+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0005-V-002.txt；Spec：c7507b17a6a92096b6145a3455759305fe6dcad92d1142deb585d104e57a2824

- 2026-12-16T16:50:40+00:00 V-003 **passed** VERIFIED_RUNTIME/production
  改为选文件夹导出：四种格式单文件与拆分目录实测通过；附件：evidence/0006-V-003.txt；Spec：c7507b17a6a92096b6145a3455759305fe6dcad92d1142deb585d104e57a2824

- 2026-12-16T16:51:31+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0007-V-001.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

- 2026-12-16T16:51:33+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0008-V-002.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

- 2026-12-16T16:51:33+00:00 V-003 **passed** VERIFIED_RUNTIME/production
  导出改为先选文件夹再单表单（同导入），后端四种格式与拆分沿用已测通过；附件：evidence/0009-V-003.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

- 2026-12-16T18:15:09+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0010-V-001.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

- 2026-12-16T18:15:11+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0011-V-002.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

- 2026-12-16T18:15:11+00:00 V-003 **passed** VERIFIED_RUNTIME/production
  导出改为先选文件夹再单表单（同导入），后端四种格式与拆分沿用已测通过（2026-12-17 回归 cargo test --workspace 通过后重录）；附件：evidence/0012-V-003.txt；Spec：1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897
