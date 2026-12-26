Change: QCK-306
Version: v0.1
Spec-Hash: d79aa898e3eef2ab18edeb86e099648d0b201eea2d5773997825e8385061e030

# QCK-306 · Design

## 实现方案
单仓 controller（本仓库），branch main，提交基线 1635b58（CHG-020）。唯一改动文件：crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs。实施单 .qwen-progress/qck306-sb-event-multidigit.md A/B 节为成稿口径。

## REQ-001 实现与验证
novel_storyboard_summaries 内「事件（原话）」拆场 while 循环（基线树 :265-273）：现判「空白串终点 m 处 cs[m] 为单数字且 cs[m+1]=='.'」。改为从 m 起先吃完整个 ASCII 数字串得 d，再判 `d > m && d < cs.len() && cs[d].1 == '.'` 才切；pieces.push 与 seg_start=cs[m].0、k=m 均不动。恢复 `\s+(?=\d+\.)` 等价语义：多位数编号（10.）可切；数字后非 '.'（如「2024年」）不切；数字串在串尾（无后续字符）不切。上方两行注释同步为实施单成稿文案。验证：既有 chg020 两支行为测试不变仍绿＋新测试（REQ-002）锁语义；cargo test --offline --workspace。

## REQ-002 实现与验证
同文件 chg020_tests 模块（基线树 :1930-2034）追加 fn chg020_事件多位数编号拆场：thread-id tag tempdir 夹具（复用 chg020_root/chg020_env_at），写 测试书甲/分镜/第001章·第一章.md，仅事件行「1.事一 2024年 2.事二 3.事三 4.事四 5.事五 6.事六 7.事七 8.事八 9.事九 10.事十 11.事十一」＋钩子行「钩子甲」（无 7 列表，验证表缺失不影响事件/钩子路）。断言 events.len()==11、events[0]=="事一 2024年"、events[9]=="事十"、events[10]=="事十一"、hook=="钩子甲"。验证：该测试在修复前必红（10./11. 不切）、修复后绿。

## 影响与回滚
仅影响 novel_storyboard_summaries 的事件拆场显示（前端已写章节表事件列）；RPC 签名、返回结构、其余字段不变。回滚：git revert 本票提交即可，无数据/配置迁移。

## 验证层次
本地：V-001 cargo test --offline --workspace 全绿（含既有 chg020 回归与新测试）；V-002 ./sdd validate QCK-306 通过。无 Mock/沙箱/生产观察需求；运行时装载验证留待重启窗口（非本票判定项）。
