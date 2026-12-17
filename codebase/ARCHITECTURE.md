# 代码地图

仓库 ID、责任和目标分支见 `repositories.json`；本机绝对路径写在不提交的 `.sdd/repos.local.json`，换机器后重新绑定。
代码地图只用于导航，批准行为以各 Feature 的 `spec.md` 与批准快照为准。

## 已接入项目

- **controller** — Ai Controller BY ICE（Rust/Tauri 桌面控制器，`master`）：
  - [ARCHITECTURE.md](controller/ARCHITECTURE.md)：全景架构图、框架/进程分工、模块入口、命令契约、页面映射、数据布局、关键流程、测试基线与已知风险
  - [ONBOARDING.md](controller/ONBOARDING.md)：接入授权范围、Git 基线、本机环境限制与首次接管清单
  - 小说工坊/文笔库交互依赖图：`docs/qgraphflow/novel-style-deps-architecture/index.html`

## 地图约定

每个已登记仓库建议建一个同名子目录，保存两份文档：

- `ARCHITECTURE.md`：职责边界、源码入口、模块划分、对外契约、状态与数据流、配置来源、测试基线和已知风险。
- `ONBOARDING.md`：接入时的授权范围、原始 Git 状态（分支、HEAD、未提交修改）和本机环境限制。

每条事实附代码位置、commit 或运行来源；未核对的写为 HYPOTHESIS，不当作既有规则。多仓协作时说明仓库之间的调用方向与契约归属，跨仓需求共用一份 Spec，任务分别绑定实际受影响的仓库。
