# 路线图

已接入项目：Ai Controller BY ICE（`codebase/repositories.json` → `controller`，master）。
存量功能已作为历史基线归档：`history/HIST-001`（ACCEPTED，v1.0）；全景代码地图见 `codebase/controller/ARCHITECTURE.md`，运行时依赖见 `history/HIST-001/RUNTIME-DEPENDENCIES.md`。

## 下一步

以后新需求一律走 SDD：核对目标仓库/分支/当前 Feature → 用 sdd-feature-intake 在 `features/` 新建 CHANGE-ID（极低风险单仓小修才用 `quick/`，线上事件先建 `incidents/`）→ 评审批准 → 设计/任务/实现/验证/验收；不修改历史基线记录。
