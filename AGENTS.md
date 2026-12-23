# inShocking SDD 工作区

这个仓库保存跨仓意图、批准基线、任务和证据，业务代码留在独立代码仓库。
先读 `project/STATE.md` 和当前 Feature，再读相关代码地图；按需加载设计、任务和证据。

规格目录平铺在本仓库根目录：`features/`、`quick/`、`incidents/`、`project/`、`codebase/`、`templates/`；不使用隐藏的 `.specs/`。`.sdd/` 只保存被忽略的本机路径、锁与备份，不存放需求规格。

仓库登记在 `codebase/repositories.json`，本机绝对路径在 `.sdd/repos.local.json`。模板初始为空登记；接入项目后由 `./sdd repo` 写入，代码地图按 `codebase/ARCHITECTURE.md` 的约定补齐。

## 工作边界

- 业务行为以批准的 spec.md + SHA-256 快照为准；change.json 是状态、版本和批准元数据源。
- INTAKE/CLARIFIED/SPEC_REVIEW 可调查、编辑规格，不改业务代码。仅在真实授权确认当前哈希后记录 approve；不得把草稿、沉默或旧版本批准当成新批准。
- 已批准行为可自主实施；新增业务判断交回用户；外部副作用按会话实际授权执行。批准 local-delivery 不授予部署、沙箱或生产写权限。
- APPROVED 可设计与拆任务；seal-plan 后 DESIGNED；进入 IMPLEMENTING 才实施映射任务。
- tasks.json、traceability.json、evidence.json 是机器可校验记录；tasks.md/evidence.md 是生成视图。
- 验证引用当前批准哈希和 plan_hash；证据绑定本票引用文件，只有这些文件变动才过期，无关提交不回刷历史票。VERIFIED 后记录实际业务验收才能 ACCEPTED。
- 外部契约推翻前提，记录 SPEC_DEVIATION 并退回 SPEC_REVIEW。修改 Spec 用 revise 递增版本；仅技术方案变化用 replan。
- 遵循业务仓库自己的 AGENTS.md，先确认路径、分支与 Git 状态，不覆盖用户未提交修改。
- 提交/PR 引用 `CHANGE-ID@version` 与 Spec SHA-256。提交、推送和外部写操作按用户授权处理。

## 快速入口

`./sdd --help` 查看工具；`./sdd status CHG-001` 恢复现场；`./sdd validate` 检查门禁；`./sdd index` 刷新导航。
工程位置由用户的 `--root` 或当前目录向上的 `project/config.json` 决定；在业务仓库中启动时显式传入本工程的实际路径。
技能源位于 `skills/`，安装由 `python3 tools/install_skills.py` 完成，不改其他技能或客户端配置。

流程与数据格式见 `docs/workflow.md`；首次接入见 `README.md`。
