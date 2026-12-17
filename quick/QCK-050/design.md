Change: QCK-050
Version: v0.1
Spec-Hash: cfc82fe1a4119127340cd90b99bce4669bee73608454f3d828c1d7df5cf7e856

# QCK-050 Design

## REQ-001/002 实现与验证
- `crates/saobing-app/app/index.html`：`m` 模块子标签新增「远程模型」（`data-sub="remote"`），新增独立 `data-pane="m" data-val="remote"` 面板；表格 `#remote-models-table` 列头与本地模型表一致；提供「＋ 添加远程模型」按钮和说明提示。移除本地模型页原有 `#remote-models` 小列表。
- `crates/saobing-app/app/app.js`：恢复本地模型表只渲染本地行；`renderRemoteModels` 负责渲染独立远程表（模型 ID+远程徽章、GiB/预估显存/实测为 —、ctx、虚拟端口、厂商、判定已配置/无 Key、删除按钮）；每次 `refreshService` 刷新远程表；删除确认后调用 `remote_remove`。提取 `openAddModel(kind)`，本地页按钮仍可选来源，远程页「＋ 添加远程模型」直接进入厂商表单。
- `crates/saobing-app/app/style.css`：删除不再使用的独立远程列表样式。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`（129 项）；本机 socket 添加/列出/删除临时远程模型冒烟后清理；模型进程 PID 1036589 未重启。
