#!/usr/bin/env python3
# QCK-252 结构断言：人物表状态行与工具按钮同排 + 竖分隔线（只读文件，不跑 GUI）
import re, subprocess, sys, os

ROOT = "/home/zhanghaobing/骚冰控制器-rs"
HTML = os.path.join(ROOT, "crates/saobing-app/app/index.html")
CSS = os.path.join(ROOT, "crates/saobing-app/app/style.css")

results = []
def check(name, ok, detail=""):
    results.append((name, ok, detail))
    print(f"[{'PASS' if ok else 'FAIL'}] {name}" + (f" :: {detail}" if detail and not ok else ""))

html = open(HTML, encoding="utf-8").read()
css = open(CSS, encoding="utf-8").read()

# 1) 含 cast-state-row
check("A1 index.html 含 class=\"cast-state-row\"", 'class="cast-state-row"' in html)

# 定位 cast-state-row 块（从该行到其配平闭合）
m = re.search(r'<div class="cast-state-row">(.*?)</div>\s*\n\s*<div class="col-stack">', html, re.S)
block = m.group(1) if m else ""

# 2) #cast-state 内部不含 <button
ms = re.search(r'<div id="cast-state"[^>]*>(.*?)</div>', block if block else html, re.S)
inner = ms.group(1) if ms else ""
check("A2 #cast-state 内部无 <button", ms is not None and "<button" not in inner)

# 3) cast-table-tools 直接子 button 恰 2 颗，顺序 recheck/reextract，class 含 btn-ghost small
mt = re.search(r'<div class="btn-row" id="cast-table-tools">(.*?)</div>', block if block else html, re.S)
bt = re.findall(r'<button class="([^"]*)" data-castrow="(\w+)"', mt.group(1)) if mt else []
ok3 = (len(bt) == 2
       and bt[0][1] == "recheck" and bt[1][1] == "reextract"
       and all("btn-ghost" in c and "small" in c for c, _ in bt))
check("A3 tools 容器直接子按钮=2 且顺序/class 不变", ok3, str(bt))

# 4) 分隔线用已有 class tb-sep
check("A4 分隔线复用 .tb-sep", 'class="tb-sep"' in block)

# 5) CSS 规则
check("A5 style.css 含 .cast-state-row > #cast-table-tools { margin-top: 0",
      re.search(r'\.cast-state-row\s*>\s*#cast-table-tools\s*\{\s*margin-top:\s*0', css) is not None)

# 6) git diff --stat 只涉及 index.html 与 style.css（quick/ SDD 记录与导航文件除外）
diff = subprocess.run(["git", "-C", ROOT, "diff", "--name-only"], capture_output=True, text=True).stdout.splitlines()
allow = re.compile(r'(crates/saobing-app/app/(index\.html|style\.css)|^(quick|project|features|templates|docs)/|^(README\.md|\.sdd/)|index\.)')
extra = [f for f in diff if not allow.search(f)]
check("A6 改动仅限 index.html/style.css（SDD 记录除外）", not extra, str(extra))

n = len(results); p = sum(1 for _, ok, _ in results if ok)
print(f"RESULT: {p}/{n} 通过")
sys.exit(0 if p == n else 1)
