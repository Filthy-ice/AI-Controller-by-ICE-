Change: QCK-324
Version: v0.1
Spec-Hash: 56673ccf550aa78c32814225dbea30313a9f273b40f984b56f41209acf5d1a59

# QCK-324 · Design

## 实现方案
单仓（controller，main，基线 e4249ae）源码删除：crates/saobing-core（cast/novel/style/prompt 相关）＋crates/saobing-app（lib.rs/novel_ui.rs 局部）＋app/app.js 一处注释。全部为编译器确认零调用/never-read/unreachable 项或过期注释；先逐条现场 re-grep（全仓 .rs＋app/tests/*.mjs＋include_str! 源级守卫）再落盘删除。不改变任何业务行为；被守卫钉住即停。

## REQ-001 实现与验证
调用链核查：complete_relations_via_paths/repair_relations_from_text/infer_relation_for_call/drop_last_n/re_split/dir_size/count_files/style_md/chars_slice/PLAN_ROWS_MAX/EDGE_CALL_Q/CALL_REL_Q/REL_REPAIR_Q/RE_SPLIT grep 全仓仅定义处或死链内部；逐条删定义体＋仅内部用的常量/静态＋随体注释。验证：V-002 cargo 全绿即证明无遗漏引用；警告中 dead_code 计数收敛。

## REQ-002 实现与验证
以 cargo check --workspace --offline 的 unused_imports 警告清单为准逐行删符号；删除后再跑 check，确认该批警告消失且无新增 error。样板 import（cast_mod/style_mod/Path/PathBuf）在 n03–n15 重复出现，同口径批量清。

## REQ-003 实现与验证
unused_variables 警告逐条处理：纯绑定直接删 let；累加器 asecs 连 `+=` 一起删；解构模式改 `_okt` 保留函数调用副作用。last_engine（lib.rs:847）不属本票动作，保留原样。

## REQ-004 实现与验证
unnecessary_mut 警告逐条去 mut；若去 mut 后编译报 needs mutable（现场与快照漂移）则该条停并报口径差异。

## REQ-005 实现与验证
C1 relations.rs 重复 match 臂删第二处（保留首现，编译器 unreachable_pattern 消失为证）；C2 prompt_graph.rs 性别表 7 词删第二处列表项；C3 draft.rs matches! 重复 '、' 删一遍；C4 app.js:6486 行尾 eslint-disable 注释删（affilBtnShown 在 :6685 在用，node 套件验证不回归）；C6 n05.rs `pub use tools::*;` 删（glob 无有效再导出）。

## 影响与回滚
影响文件＝清单命中的 .rs 与 app.js 一处；无 RPC/数据/Cargo.toml/进度头部变更；二进制重嵌随 build 自然发生但不装载。回滚＝git revert 本提交即可（纯删除，无迁移）。

## 验证层次
本地：node --test（254 基线）＋cargo test --workspace（648/0/1）＋fmt --check 零＋build --offline exit0＋check 警告计数（112→下降）。真机装载目视＝V-004，本票无授权，留三单联合装载单。
