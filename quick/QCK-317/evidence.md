Change: QCK-317
Version: v0.1
Spec-Hash: cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T08:41:59+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test 220/220 全绿（qck317 四守卫＋qck316/chg032 口径演进，老守卫零回归）；附件：evidence/0001-V-001.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T08:41:59+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo workspace 637 passed/0 failed/1 ignored；build --offline exit0 brotli 重嵌（二进制 mtime 16:41:34＞源）；附件：evidence/0002-V-002.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T08:41:59+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零漂移（exit0 输出 0 行）；附件：evidence/0003-V-003.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T09:31:19+00:00 V-004 **passed** VERIFIED_CODE/local
  联合装载（load318 单）：空闲门双槽 busy=false；build 17:24:15＞源；style.css brotli 嵌入 sha256 a9e23d31 字节级一致；controller 336350→475053 pong；GUI load318-gui pid=477374 lstart＞二进制；主窗 IsViewable；模型未动；真机目视待用户。引用 QCK-317@v0.1 spec cc350b9d… plan ed8b6ae6…；附件：evidence/0004-V-004.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T09:32:36+00:00 V-001 **passed** VERIFIED_CODE/local
  重验（联合装载预案）：node --test 232/232/0（含 qck317 四守卫零回归），HEAD ba7a883；/tmp/load318-revalidate-node.log；附件：evidence/0005-V-001.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T09:32:36+00:00 V-002 **passed** VERIFIED_CODE/local
  重验：cargo workspace 648 passed/0 failed/1 ignored；build exit0；二进制 mtime 17:24:15＞style.css 17:21:50；brotli 解压 sha256 a9e23d31 一致；附件：evidence/0006-V-002.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

- 2026-12-27T09:32:36+00:00 V-003 **passed** VERIFIED_CODE/local
  重验：cargo fmt --check exit0 零输出（全 workspace，HEAD ba7a883）；附件：evidence/0007-V-003.txt；Spec：cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54
