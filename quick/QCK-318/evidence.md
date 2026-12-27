Change: QCK-318
Version: v0.1
Spec-Hash: db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T09:24:54+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test 232/232 全绿（基线224＋qck318 新守卫8），老守卫零回归，来源 /tmp/qck318-node.log；附件：evidence/0001-V-001.txt；Spec：db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

- 2026-12-27T09:24:54+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo workspace 648 passed/0 failed/1 ignored；build exit0 重嵌（二进制 mtime＞源），来源 /tmp/qck318-test.log /tmp/qck318-build.log；附件：evidence/0002-V-002.txt；Spec：db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

- 2026-12-27T09:24:55+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零漂移，来源 /tmp/qck318-fmt.log；附件：evidence/0003-V-003.txt；Spec：db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

- 2026-12-27T09:31:41+00:00 V-004 **passed** VERIFIED_CODE/local
  联合装载（load318 单）：空闲门双槽 busy=false；dialog.js/app.js/style.css brotli 解压字节级一致、两 HTML 归一一致；controller 475053 pong；GUI 477374 KillMode=process lstart 17:30:40＞二进制 17:24:15；IsViewable；模型未动；真机目视待用户。引用 QCK-318@v0.1 spec db1e9bd4… plan 896b0c76…；附件：evidence/0004-V-004.txt；Spec：db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444
