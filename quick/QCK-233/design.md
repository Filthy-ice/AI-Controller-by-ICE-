Change: QCK-233
Version: v0.1
Spec-Hash: 9ad8b247504ccaa86f03d8055c199c1ab3844fd4ab4eda7d9413c900cc68a049

# QCK-233 · Design

## REQ-001 实现与验证
- `app.js`：k==='draft' 弹窗 round>=1 分支（原 2634-2635）由单颗「让模型按最优解写正文」（collectKind: draft_revise_opt）改为两颗按钮，与 round0 无问题分支同构：`{label:'取消本章',value:'cancel',cls:'btn-ghost'}` + `{label:'按改后的草稿写正文',cls:'btn-primary',collectKind:'draft_use'}`；round>=1 tip（原 2621-2622）改为不再提"唯一按钮/最优解"，说明左边可直接改草稿、点「按改后的草稿写正文」直接写正文、不想写点「取消本章」，保持 esc(tip) 与模板字符串结构。round0 的 tip/按钮/标题逻辑与 2649-2654 cancel 处理一律不动。
- `dialog.js`：collect 的 draft_revise_opt 已无入口，条件收为 `kind === 'draft_use' || kind === 'draft_revise'`，删除 96-99 特例分支（直接返回 action=revise、answers=[]）；action 映射（draft_use→use，其余→revise）与后续 answers 收集逻辑不变。
- 后端不改：`n14.rs:1448-1500` 第 2 轮 action2=="use" 时直接确认草稿（含作者手改 edited2）写正文，"revise" 分支保留但前端 round>=1 不再触发；cancel 路径既有。
- 验证：`node --check` 两文件通过；全仓库 grep 确认 crates/ 下无 draft_revise_opt 残留（quick/ 历史文档提及属记录不改）；`cargo test --offline --workspace` 198 通过 0 失败；`cargo build --offline --workspace` 通过（前端资源编译期嵌入）；空闲（novel_job_status busy:false）重启控制器与界面，不动 8083/8089 模型进程。

## 影响与回滚
- 仅仓库 controller（main）两个前端文件：crates/saobing-app/app/app.js、crates/saobing-app/app/dialog.js；不改 Rust 业务逻辑、不改落盘格式、不改书数据。
- 回滚条件：draft_use 在第 2 轮被后端误判或剩余问题必须强制最优解重写；回滚方法 revert 本提交。

## 验证层次
- 本地静态：node 语法检查 + 离线单测 + 构建；按钮行为依赖弹窗 DOM 与后端既有分支，不在测试中调用真实模型。
