Change: QCK-023
Version: v0.1
Spec-Hash: 6334b551cb2e8633a8fb55b55895a6dddd10bf6a60a07c7988b33b91af9d12bb

# QCK-023 Design

## REQ-001 实现与验证
- `app/index.html`：`data-nvact="plan_extend"` 文案改「细化章节计划…」。
- `app/app.js`：BTN_META `nvact:plan_extend` → ['plan_extend','细化章节计划…','按【全书计划】（总章数/结局/分卷）让模型往下排章节计划行（每次排 10 章，接在已有行后面）']；空表提示改「章节计划还是空的（点「细化章节计划…」「写计划全文…」或「插一行」）」；校验 toast 改「先点「细化章节计划…」或「校准大纲…」」。
- `n05.rs novel_plan_full_save_at` 成功消息加「可点「细化章节计划…」让模型按它排后续章节计划」。
- 验证：python 断言无残留 UI「续排大纲」字样 + `node --check`。
