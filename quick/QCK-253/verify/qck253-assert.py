#!/usr/bin/env python3
"""QCK-253 结构断言（只读源码文本，不读任何用户书稿/人物表内容，不落网络）。

A1 开册不再迁移：migrate 与它的专用辅助已从 workshop.rs 消失，ensure_report 纯读＋给引导文案
A2 挪旧表：stash_for_rebuild 用 rename 把主表与保存点整树落进历史目录并写还原说明
A3 导入链路：no_cache 走 stash_for_rebuild，未勾仍是 import 历史拷贝；扫建参数恒定 (true, true)
A4 原书 txt 不在：预扫有显式提示；建表/重扫两处走同一个拒绝守卫
A5 前端文案：勾选项 label 与空表状态行按新口径
A6 引导文案通道：novel_detail 带回 cast_guide，前端优先显示它
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WS = ROOT / "crates/saobing-core/src/cast/workshop.rs"
IMP = ROOT / "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"
UI = ROOT / "crates/saobing-app/src/novel_ui.rs"
JS = ROOT / "crates/saobing-app/app/app.js"

fails: list[str] = []


def read(p: Path) -> str:
    return p.read_text(encoding="utf-8")


def check(name: str, cond: bool, detail: str = "") -> None:
    print(f"{'PASS' if cond else 'FAIL'} {name}{(' :: ' + detail) if detail and not cond else ''}")
    if not cond:
        fails.append(name)


ws = read(WS)
imp = read(IMP)
ui = read(UI)
js = read(JS)

# --- A1
check("A1a workshop.rs 不再有 migrate 函数", "fn migrate(" not in ws)
check("A1b 不再有 copy_dir_tree/copy_file_atomic", "copy_dir_tree" not in ws and "copy_file_atomic" not in ws)
body = ws[ws.index("pub fn ensure_report("):]
body = body[: body.index("\n}\n")]
check("A1c ensure_report 不读文笔库（只剩 _style_root 形参）", "style_root" not in body.replace("_style_root", ""))
check("A1d ensure_report 无表时返回引导文案", "guide_no_cast(name)" in body)
check("A1e 引导文案三要素齐备", all(
    x in ws for x in ("给这本书建人物表", "原书 txt 不在", "不会拿文笔库旧表顶替")))
check("A1f 不再迁移守卫（`.人物/` 在＝没表也不复制）用例仍在", "人物目录已存在但表不在时不再迁移" in ws)

# --- A2
sblk = ws[ws.index("pub fn stash_for_rebuild("):]
sblk = sblk[: sblk.index("\n}\n")]
check("A2a stash_for_rebuild 主表 rename 成 重扫前主表.<ts>.json", '重扫前主表.{ts}.json' in sblk)
check("A2b 保存点整树 rename 成 保存点.<ts>", '保存点.{ts}' in sblk and "snap_root(&fp)" in sblk)
check("A2c 两处都走 move_path（rename，只挪不删）", sblk.count("move_path(") == 2 and "remove" not in sblk)
check("A2d 说明落进 hist_root 同目录", "hist_root(store, anchor)" in sblk and "stash_note(" in sblk)
check("A2e 还原说明含原位置/原书/条数/两条 mv", all(
    x in sblk for x in ("原位置", "原书", "个人、", 'mv \\"')))
check("A2f 无主表时不给结果也不建目录", "if !fp.is_file() {\n        return None;" in sblk)

# --- A3
head = imp[: imp.index("if people_n > 0 && !no_cache")]
check("A3a no_cache 分支调 stash_for_rebuild", "stash_for_rebuild(&store, ap, name)" in head)
check("A3b 未勾仍是 import 历史拷贝", 'cast_hist_save(name, h, "import")' in head)
check("A3c 挪移说明进最终消息", "stash_say" in imp and "cmsg = format!(\"{stash_say}；{cmsg}\")" in imp)
check("A3d 扫建参数恒定续扫", re.search(r"let \(resume, merge\) = \(true, true\);", imp) is not None)
check("A3e rescanned 口径未变", "let rescanned = no_cache && people_n > 0;" in imp)

# --- A4
pre = imp[imp.index("fn ensure_import_cast_for_blueprint("):]
pre = pre[: pre.index("\n}\n")]
check("A4a 预扫 src 不在给显式提示（原句不再静默 return）",
      "原书 txt 不在" in pre and "没有人物事实注入" in pre and "不会拿旧表顶替" in pre)
check("A4b 有表且 no_cache 的跳过守卫仍在", "忽略缓存：跳过旧表复核" in pre)
check("A4c 建表与重扫共用拒绝守卫", ui.count("src_txt_guard(") >= 3)
guard = ui[ui.index("pub(super) fn missing_src_txt("):]
guard = guard[: guard.index("\n}\n")]
check("A4d 拒绝文案分空路径与文件不在两种", "没登记原书 txt" in guard and "原书 txt 不在" in guard)

# --- A5
lab = [ln for ln in js.splitlines() if "key: 'nocache'" in ln]
check("A5a 勾选项 label 补了挪表说明", len(lab) == 1 and "把这本书现有人物表挪进历史（可还原）" in lab[0]
      and "重扫完成前人物表页显示无表" in lab[0] and "清掉归属这本书的旧缓存" in lab[0])
check("A5b 空表状态行按新口径",
      "工坊还没有自己的人物表：点『给这本书建人物表…』" in js and "不拿文笔库旧表顶替" in js)
check("A5c 旧空表文案不再出现", "还没建人物表：点「给这本书建人物表…」" not in js)

# --- A6
det = ui[ui.index("pub(super) fn novel_detail("):]
det = det[: det.index("\n}\n")]
check("A6a novel_detail 用 ensure_report 并带回 cast_guide",
      "ensure_report(&root, &style_root, name)" in det and '"cast_guide": cast_guide' in det)
check("A6b 前端优先用后端引导文案", "cg = d.cast_guide || cg;" in js and "textContent = cg ||" in js)
check("A6c 建表与重扫两处都直接返回拒绝",
      "break 'build (false, no);" in ui and "break 're (false, no);" in ui)

# --- A7 补口 A：no_cache 挪表提前到 novel_import 开头（拒绝重导之后、读原文之前）
imp_fn = imp[imp.index("pub fn novel_import("):]
i_reject = imp_fn.index("已经有")
i_stash = imp_fn.index("stash_for_rebuild(&store, &anchor, &name)")
i_read = imp_fn.index("正在读《")
check("A7a 提前挪表在拒绝重导 return 之后", -1 < i_reject < i_stash)
check("A7b 提前挪表在读原文/切章之前", i_stash < i_read)
check("A7c 只由 no_cache 触发", "if no_cache {" in imp_fn[:i_stash] and
      "novel_cast_store_local(&name)" in imp_fn[i_reject:i_read])
check("A7d 进度说明一句（无表口径）",
      "忽略缓存：旧人物表已挪进历史（可还原），重扫完成前人物表页显示无表" in imp_fn)
check("A7e 人物表步兜底调用仍在", "stash_for_rebuild(&store, ap, name)" in imp[:i_reject + imp.index("pub fn novel_import(")])

# --- A8 补口 B：no_cache 轮扫后不留 0 人 0 关系空档（成功/失败两出口共用）
b_blk = imp[imp.index("let (cok, mut cmsg) = match"): imp.index("    if cok {")]
check("A8a 清空逻辑在 scan 返回之后、两出口之前", "空表已清掉" in b_blk)
check("A8b 只限 no_cache", "if no_cache {" in b_blk)
check("A8c 条件是 0 人 0 关系", "people_n == 0 && edges_n == 0" in b_blk)
check("A8d 只删本轮产生的主表位空文件", "std::fs::remove_file(&fp)" in b_blk and
      "cast_file(&store, &anchor)" in b_blk)
check("A8e 消息含历史还原指引（仅确有挪表时）", "重扫前主表" in b_blk and "if rescanned" in b_blk)
check("A8f !no_cache 路径不触发清空", b_blk.count("if no_cache") == 1)

print(f"\n断言 {len(fails)} 条失败")
sys.exit(1 if fails else 0)
