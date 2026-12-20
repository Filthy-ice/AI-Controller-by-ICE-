//! 文笔库：把用户认可的原文段落＋标签存下来，写作时按标签检索出来当技法参考，并做重复率自检。
//! 口径照旧版 `llama-console.py:6890-` 的文笔库段与 `style-cli.py` 的子命令。
//!
//! 已搬：索引、条目 md、编号占用、队列、查重、按标签检索、参考块拼接、向量检索（8089 编码器）、
//! 让模型自动打标签（praise）、分块提取（harvest，含逐字闸门与断点续读）。
//! 还没搬：人物表（按身份／关系筛）、场景筛选、ST 世界书导出——调用方必须把这些说出来。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::novel;
use crate::paths::Paths;
use crate::srv;

mod base;
mod entries;
mod harvest;
mod incremental;
mod normalize;
mod pick;
mod queue;
mod search;
mod tags;
mod vector;
pub use base::*;
pub use entries::*;
pub use harvest::*;
pub use incremental::*;
pub use normalize::*;
pub use pick::*;
pub use queue::*;
pub use search::*;
pub use tags::*;
pub use vector::*;

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);

    fn uniq() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::SeqCst)
    }

    impl Tmp {
        fn new(tag: &str) -> Tmp {
            let p = std::env::temp_dir().join(format!(
                "sb-style-{tag}-{}-{}",
                std::process::id(),
                uniq()
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
        fn root(&self) -> PathBuf {
            self.0.join("文笔库")
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn para() -> String {
        "他伸手替她理了理领口，指节擦过锁骨那一下极轻，像怕碰碎什么。她没躲，只是把呼吸放缓，\
         眼睛盯着窗外的雨线，心里那点发烫被自己按下去，又慢慢浮上来，最后变成一句很平常的“吃饭吧”。"
            .to_string()
    }

    #[test]
    fn 截断遇到中文标点不panic且停在标点后() {
        let mut t = String::from("一");
        for _ in 0..59 {
            t.push('甲');
        }
        t.push('。');
        for _ in 0..80 {
            t.push('乙');
        }
        let got = snip(&t, 80);
        assert!(
            got.ends_with('。'),
            "应在句号处收尾：{}",
            got.chars().rev().take(5).collect::<String>()
        );
        assert_eq!(got.chars().count(), 61);
    }

    #[test]
    fn 归一化去掉标点与空白() {
        // 旧版 _PUNCT 不含直角引号「」，这里照旧保留
        assert_eq!(norm("他，说：「好」 吗？"), "他说「好」吗");
    }

    #[test]
    fn 十二字窗口按步长取样() {
        let s = "一二三四五六七八九十甲乙丙丁戊";
        let g = grams(s, 12, 1);
        assert_eq!(g.len(), 4); // 15 字 → 15-12+1=4 个窗口
        assert!(grams("太短了", 12, 1).is_empty());
    }

    #[test]
    fn 查重能认出整段照抄并还原原文片段() {
        let old = vec![para()];
        let (ov, _frags) = overlap(&para(), &old);
        // 跟自己比会被跳过，返回 0
        assert_eq!(ov, 0.0);
        let mut copied = "开头完全不同的一句话，用来把位置错开一下。".to_string();
        copied.push_str(&para());
        let (ov2, frags2) = overlap(&copied, &old);
        assert!(ov2 > 0.5, "照抄一大段，命中率该过半，实际 {ov2}");
        assert!(!frags2.is_empty());
    }

    #[test]
    fn 正常写作落在阈值内() {
        let old = vec![para()];
        let newbie = "城南的旧粮站在入冬前拆了一半，剩下的骨架立在场院里。会计把账本锁进铁皮柜，\
                     钥匙挂在腰上，走路时轻轻响。他想起父亲说过，账要一笔一笔对着灯看。";
        let (_, ov, _, _) = check(newbie, &old);
        assert!(ov <= MAX_OVERLAP, "不沾边的文字重复率该接近 0，实际 {ov}");
    }

    #[test]
    fn 存一条能读回来且格式对得上() {
        let t = Tmp::new("add");
        let root = t.root();
        let eid = add(
            &root,
            &para(),
            &["女生恋爱感情".into(), "感官递进".into()],
            "好在克制",
            "命令行传入",
            &[],
            "",
        )
        .unwrap();
        assert_eq!(eid, "S0001");
        let rows = index(&root);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].tags,
            vec!["女生恋爱感情".to_string(), "感官递进".to_string()]
        );
        let (_, text) = get(&root, "S0001").unwrap();
        assert!(text.contains("指节擦过锁骨"));
        let md = novel::read(&entries_dir(&root).join(&rows[0].file));
        assert!(md.contains("- 为什么好：好在克制"));
        assert!(md.contains("- 在场：（没认出表里的人）"));
        assert!(md.contains("- 存入："));
    }

    #[test]
    fn 太短和没标签都要原话拒() {
        let t = Tmp::new("rej");
        let root = t.root();
        assert!(
            add(&root, "太短", &["标签".into()], "", "", &[], "")
                .unwrap_err()
                .contains("不足 30 字")
        );
        assert!(
            add(&root, &para(), &["".into()], "", "", &[], "")
                .unwrap_err()
                .contains("至少要有一个标签")
        );
    }

    #[test]
    fn 重复段落会被认出来并说撞了谁() {
        let t = Tmp::new("dup");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let err = add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap_err();
        assert!(err.contains("S0001"), "该点名撞了哪条：{err}");
        assert_eq!(index(&root).len(), 1);
    }

    #[test]
    fn 编号跳过已占用的号() {
        let t = Tmp::new("ids");
        let root = t.root();
        std::fs::create_dir_all(&root).unwrap();
        save_busy(&root, &["S0002".to_string()]).unwrap();
        let a = add(&root, &para(), &["甲".into()], "", "", &[], "").unwrap();
        assert_eq!(a, "S0001");
        let other = "粮站的秤砣锈住了，他拿机油泡了半夜。第二天开门，来卖粮的人排在雨里，\
                     一个个把袋子放上磅，数字报出来，会计就往本子上记一行。";
        let b = add(&root, &other, &["乙".into()], "", "", &[], "").unwrap();
        assert_eq!(b, "S0003", "S0002 在占用表里，必须跳过");
    }

    #[test]
    fn 删除只挪进回收站并留还原说明() {
        let t = Tmp::new("del");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let msg = delete(&root, "S0001").unwrap();
        assert!(msg.contains("回收站"));
        assert!(index(&root).is_empty());
        let trash = root.join(SUB_TRASH);
        let mut files = Vec::new();
        for e in std::fs::read_dir(&trash).unwrap().flatten() {
            for f in std::fs::read_dir(e.path()).unwrap().flatten() {
                files.push(f.file_name().to_string_lossy().into_owned());
            }
        }
        assert!(
            files.iter().any(|f| f.ends_with(".md")),
            "条目要留着：{files:?}"
        );
        assert!(
            files.iter().any(|f| f == "还原说明.txt"),
            "要写还原说明：{files:?}"
        );
        assert!(delete(&root, "S0009").is_err());
    }

    #[test]
    fn 彻底删除文笔库条目不进回收站() {
        let t = Tmp::new("delhard");
        let root = t.root();
        add(&root, &para(), &["女生恋爱感情".into()], "", "", &[], "").unwrap();
        let f = index(&root)[0].file.clone();
        assert!(entries_dir(&root).join(&f).is_file());
        let msg = delete_hard(&root, "S0001").unwrap();
        assert!(msg.contains("彻底删除"));
        assert!(index(&root).is_empty());
        assert!(!entries_dir(&root).join(&f).is_file());
        assert!(!root.join(SUB_TRASH).exists());
        assert!(delete_hard(&root, "S0009").is_err());
    }

    #[test]
    fn 队列落盘能重读并丢掉空路径() {
        let t = Tmp::new("queue");
        let root = t.root();
        let items = vec![
            QueueItem {
                path: "/tmp/a.txt".into(),
                aspect: "雨夜氛围".into(),
                status: "pending".into(),
                max_entries: QUEUE_MAX_ENTRIES,
                vec: true,
                ts: now_ts(),
                ..Default::default()
            },
            QueueItem::default(),
        ];
        queue_save(&root, &items).unwrap();
        let back = queue_load(&root);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].aspect, "雨夜氛围");
        assert_eq!(queue_pending(&back).len(), 1);
        let (gone, left) = queue_drop(&root, &["/tmp/a.txt".into()]).unwrap();
        assert_eq!(gone.len(), 1);
        assert!(left.is_empty());
        assert!(queue_load(&root).is_empty());
    }

    #[test]
    fn 检索只认第一条标签且泛标签打折() {
        let t = Tmp::new("search");
        let root = t.root();
        add(
            &root,
            &para(),
            &["女生恋爱感情".into(), "感官递进".into()],
            "克制",
            "",
            &[],
            "",
        )
        .unwrap();
        let fight = "刀锋从左肩擦过去，衣料裂开一道口子。他没退，反手把椅子抡起来砸向那人的腕子，\
                     木腿断成两截，玻璃渣在脚下响。门口的人喊了一声，声音被雨压回去。";
        add(
            &root,
            fight,
            &["打斗场面".into(), "短句节奏".into()],
            "快",
            "",
            &[],
            "",
        )
        .unwrap();
        let (hits, mode) = search(&root, "女生恋爱感情", 3);
        assert_eq!(hits.len(), 1, "只有第一条标签对得上的那条能入选");
        assert_eq!(hits[0].row.id, "S0001");
        assert!(mode.contains("向量"));
        let (none, _) = search(&root, "雨夜氛围 感官递进", 3);
        assert!(none.is_empty(), "手法词不在第一条标签里，不许因此入选");
    }

    #[test]
    fn 向量文件能写能读且余弦对得上() {
        let t = Tmp::new("vec");
        let root = t.root();
        super::vec_put(&root, "S0001", &[1.0, 0.0, 0.0]).unwrap();
        super::vec_put(&root, "S0002", &[0.0, 1.0, 0.0]).unwrap();
        let m = super::vec_matrix(&root);
        assert_eq!(m.len(), 2);
        assert!((super::cosine(&m["S0001"], &[1.0, 0.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(super::cosine(&m["S0001"], &m["S0002"]).abs() < 1e-6);
        assert_eq!(super::vec_state(&root, "S0001", &[]), "向量已存");
        assert!(
            super::vec_state(&root, "S0003", &["S0003".to_string()]).contains("只能靠标签检索")
        );
        assert_eq!(super::vec_state(&root, "S0004", &[]), "没要向量");
        assert_eq!(super::vec_count(&root), 2);
    }

    #[test]
    fn 标签提示词能从风信封里抠出json() {
        let raw = "好的，结果如下：\n```json\n{\"tags\":[\"雨夜氛围\",\"短句节奏\"],\"why\":\"雨声切分节奏\"}\n```\n";
        let v = super::first_json_object(raw).unwrap();
        assert_eq!(v["tags"][0], "雨夜氛围");
        assert!(super::first_json_object("没有 JSON").is_none());
    }

    #[test]
    fn 参考块带上禁抄口径并且超长会截断() {
        let t = Tmp::new("block");
        let root = t.root();
        let long: String = para().repeat(30);
        add(&root, &long, &["女生恋爱感情".into()], "克制", "", &[], "").unwrap();
        let (blk, kept, _) = prompt_block(&root, "女生恋爱感情", 2, 1500);
        assert!(kept.len() == 1);
        assert!(blk.contains("只学手法，严禁照抄"));
        assert!(blk.contains("严禁照搬它们的**剧情**"));
        assert!(!blk.is_empty());
        let body: String = kept.iter().map(|r| entry_text(&root, r)).collect();
        assert!(body.chars().count() <= MAX_CHARS);
    }

    #[test]
    fn sha1对得上标准向量_口径号也认得旧版那份system() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        // 旧版 llama-console.py 用同一份 HARVEST_SYS 算出来的号；改一个字节这里就红
        assert_eq!(sys_ver(), "58fee23df0f5");
    }

    #[test]
    fn 每块字数和输出预算按ctx封顶() {
        assert_eq!(chunk_chars(8192), 1200);
        assert_eq!(chunk_chars(16384), 5589);
        assert_eq!(chunk_chars(32768), 12000);
        assert_eq!(chunk_chars(262144), 12000);
        assert_eq!(out_tokens(16384, 5589, 1), 4096);
        assert_eq!(out_tokens(16384, 12000, 1), 1024);
        assert_eq!(out_tokens(32768, 12000, 2), 8192);
    }

    #[test]
    fn 一次多类只按分号竖线换行拆_顿号逗号斜杠不拆() {
        let a = split_aspects("母亲的心理与身体反应；少女第一次的紧张\n父女和解|打斗场面");
        assert_eq!(
            a,
            vec![
                "母亲的心理与身体反应",
                "少女第一次的紧张",
                "父女和解",
                "打斗场面"
            ]
        );
        assert_eq!(
            split_aspects("心理与身体/反应，别拆"),
            vec!["心理与身体/反应，别拆"]
        );
    }

    #[test]
    fn 归属照抄整句写序号或写半句都认_对不上就记没归类() {
        let aspects = vec![
            "母亲被压在沙发上时的心理与身体反应".to_string(),
            "少女第一次的紧张".to_string(),
        ];
        assert_eq!(pick_aspect("少女第一次的紧张", &aspects), (Some(1), true));
        assert_eq!(pick_aspect("2", &aspects), (Some(1), false));
        assert_eq!(pick_aspect("少女第一次", &aspects), (Some(1), false));
        assert_eq!(pick_aspect("一段窗外雨景的描写", &aspects), (None, false));
    }

    #[test]
    fn 逐字闸门_原话整段存_跳段只救连续那段_编的拒掉() {
        let piece = format!("前情提要。{}她把手缩回来，没再说话。", para());
        let (keep, note) = verbatim_find(&piece, &para());
        assert_eq!(keep.as_deref(), Some(para().as_str()));
        assert!(note.is_empty());
        // 「……」把两处不相邻的原文接起来：只留最长的那一段连续原文
        let joined = "他伸手替她理了理领口，指节擦过锁骨那一下极轻，像怕碰碎什么。……\
眼睛盯着窗外的雨线，心里那点发烫被自己按下去，又慢慢浮上来，最后变成一句很平常的";
        let (keep, note) = verbatim_find(&piece, joined);
        let keep = keep.expect("应救回一段");
        assert!(piece.contains(&keep));
        assert!(keep.starts_with("眼睛盯着窗外的雨线"));
        assert!(note.contains("只存逐字对得上"));
        assert!(norm_chars(&keep) >= HARVEST_MIN_CHARS);
        // 整个编的：拒，并报出逐字能对上几个字
        let fake = "她撑着伞走进雨里，回头看了他一眼，嘴唇动了动，最后什么也没说出口，转身走了。";
        let (keep, note) = verbatim_find(&piece, fake);
        assert!(keep.is_none());
        assert!(note.contains("不是原话"), "{note}");
    }

    #[test]
    fn 模型交回的数组能去围栏也能抢救漏逗号的对象() {
        let t = "好的，这是摘录：\n```json\n[{\"text\":\"第一段原文\",\"tags\":[\"a\"]},\n{\"text\":\"第二段原文\"}]\n```";
        let v = json_items(t);
        assert_eq!(v.len(), 2);
        // 漏逗号的那个对象本身就不是合法 JSON，旧版也救不回来；能救的是它后面那些好的
        let broken = "[{\"text\":\"甲\" \"tags\":[\"a\"]},{\"text\":\"乙\"},{\"not_text\":1}]";
        let v = json_items(broken);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].get("text").and_then(Value::as_str), Some("乙"));
        assert_eq!(json_items("[]").len(), 0);
        assert_eq!(json_items("这不是 JSON").len(), 0);
    }

    #[test]
    fn 块边界往回找句号_不把句子切两半() {
        let text: String = "一二三四五六七八九十。".repeat(30);
        let chars: Vec<char> = text.chars().collect();
        let end = chunk_end(&chars, 0, 100);
        assert_eq!(chars[end - 1], '。');
        // 句号在 50 之前不往回找（只在后半块里找）
        let text2: String = format!("{}。{}", "甲".repeat(20), "乙".repeat(200));
        let c2: Vec<char> = text2.chars().collect();
        assert_eq!(chunk_end(&c2, 0, 100), 100);
    }

    #[test]
    fn 进度档按路径认_文件改了大小动过也能接着读() {
        let t = Tmp::new("ckpt");
        let root = t.root();
        let book = t.0.join("book.txt");
        std::fs::write(&book, "正文".repeat(300)).unwrap();
        let k1 = ckpt_key(&book);
        let mut st = HarvestState::default();
        st.offset = 400;
        st.chars = 600;
        st.aspect = "少女第一次的紧张".into();
        ckpt_save(&root, &book, &mut st);
        std::fs::write(&book, "正文".repeat(400)).unwrap();
        assert_eq!(ckpt_key(&book), k1);
        let back = ckpt_load(&root, &book, None);
        assert_eq!(back.offset, 400);
        assert_eq!(back.aspect, "少女第一次的紧张");
        assert!(back.ts > 0);
    }

    #[test]
    fn 旧版掺了指令的进度档能反算钥匙搬过来() {
        let t = Tmp::new("legacy");
        let root = t.root();
        let book = t.0.join("legacy.txt");
        std::fs::write(&book, "正文".repeat(300)).unwrap();
        queue_save(
            &root,
            &[QueueItem {
                path: book.display().to_string(),
                aspect: "母亲的心理与身体反应".into(),
                ..Default::default()
            }],
        )
        .unwrap();
        let md = std::fs::metadata(&book).unwrap();
        let mtime = md
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let k = sha1_hex(
            format!(
                "{}|{}|{}|{}",
                abspath(&book).to_string_lossy(),
                "母亲的心理与身体反应",
                md.len(),
                mtime
            )
            .as_bytes(),
        )[..12]
            .to_string();
        std::fs::create_dir_all(root.join(SUB_CKPT)).unwrap();
        std::fs::write(
            root.join(SUB_CKPT).join(format!("{k}.json")),
            r#"{"offset":900,"ids":["S0001"],"chunks":3}"#,
        )
        .unwrap();
        let st = ckpt_load(&root, &book, None);
        assert_eq!(st.offset, 900);
        assert_eq!(st.aspect, "母亲的心理与身体反应");
        // 搬过之后新键下也有一份
        assert!(ckpt_path(&root, &ckpt_key(&book)).is_file());
    }

    #[test]
    fn 提取的早退分支_缺文件太短没指令和读到末尾() {
        let t = Tmp::new("harvest-early");
        let root = t.root();
        let mut opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 60,
            resume: true,
            vec: false,
        };
        let mut none = |_: &str, _: f64| {};
        let no = || false;
        let r = harvest(
            &root,
            &t.0.join("没有.txt"),
            &opts,
            8080,
            "m",
            16384,
            &mut none,
            &no,
        );
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("找不到文件"));

        let short = t.0.join("short.txt");
        std::fs::write(&short, "太短了").unwrap();
        let r = harvest(&root, &short, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("文件太短"));

        let book = t.0.join("book.txt");
        std::fs::write(&book, "正文句。".repeat(100)).unwrap();
        opts.aspect = "";
        let r = harvest(&root, &book, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Failed);
        assert!(r.message.contains("没有指令"));

        opts.aspect = "少女第一次的紧张";
        let total = novel::read_text_file(&book, 40_000_000)
            .unwrap()
            .0
            .chars()
            .count();
        let mut st = HarvestState::default();
        st.offset = total as u64;
        st.chars = total as u64;
        st.aspect = opts.aspect.into();
        st.sysver = sys_ver();
        ckpt_save(&root, &book, &mut st);
        let r = harvest(&root, &book, &opts, 8080, "m", 16384, &mut none, &no);
        assert_eq!(r.outcome, HarvestOutcome::Added);
        assert!(r.message.contains("上次已经读到末尾"), "{}", r.message);
    }

    /// 一个只回一次话的假 llama-server：把 reply 当 /v1/chat/completions 的响应。
    fn fake_server(reply: String) -> (u16, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let Ok((mut s, _)) = l.accept() else { return };
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf: Vec<u8> = Vec::new();
            let mut tmp = [0u8; 8192];
            let body_at = |b: &[u8]| b.windows(4).position(|w| w == b"\r\n\r\n");
            loop {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(p) = body_at(&buf) {
                    let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                    let need: usize = head
                        .lines()
                        .find_map(|x| x.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buf.len() >= p + 4 + need {
                        break;
                    }
                }
            }
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                reply.len(),
                reply
            );
            let _ = s.write_all(resp.as_bytes());
        });
        (port, h)
    }

    /// 假 llama-server 只回一次话：提取前置（文笔库没表就先建表）会吃掉这一次，
    /// 所以专测提取本体的用例先把文笔库那份表摆上，让前置走「已有表 → 零副作用」那条路。
    fn cast_preseed(root: &Path, book: &Path) {
        crate::cast::save(
            root,
            book,
            &serde_json::json!({"people": [{"name": "人甲", "age": "不详", "sex": "不明"}], "edges": []}),
        )
        .unwrap();
        assert!(crate::cast::load(root, book).is_some());
    }

    fn book_text() -> String {
        let line = "她攥着衣角站在门口，听见里面传来翻书的沙沙声，脚底像粘在地上一样迈不动，心跳撞得耳膜发疼，最后深吸一口气才抬手敲门。";
        format!(
            "{}{}{}",
            "屋里灯还亮着。".repeat(40),
            line,
            "门开了一条缝。".repeat(20)
        )
    }

    fn reply_with(content: &str) -> String {
        serde_json::json!({
            "choices": [{"message": {"content": content}, "finish_reason": "stop"}],
            "usage": {"completion_tokens": 40}
        })
        .to_string()
    }

    #[test]
    fn 提取前置先给文笔库建表且只建在文笔库根() {
        let t = Tmp::new("harvest-cast-first");
        let root = t.root();
        let book = t.0.join("book.txt");
        std::fs::write(&book, book_text()).unwrap();
        assert!(
            crate::cast::load(&root, &book).is_none(),
            "起点：文笔库没表"
        );
        let (port, h) = fake_server(reply_with("[]"));
        let opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 10,
            resume: true,
            vec: false,
        };
        let mut logs: Vec<String> = Vec::new();
        let mut prog = |s: &str, _f: f64| logs.push(s.to_string());
        let r = harvest(&root, &book, &opts, port, "fake", 16384, &mut prog, &|| {
            false
        });
        h.join().unwrap();
        let f = crate::cast::cast_file(&root, &book);
        assert!(
            f.is_file(),
            "提取前置应把文笔库那份表建出来：{}",
            f.display()
        );
        assert!(f.starts_with(crate::cast::cast_dir(&root)));
        assert!(
            !t.0.join("小说").exists(),
            "前置绝不该在临时小说目录下留东西"
        );
        assert!(
            r.message.contains("文笔库人物表"),
            "报告要写明这一步的账：{}",
            r.message
        );
        assert!(
            logs.iter()
                .any(|x| x.contains("先给文笔库建这本书的人物表")),
            "进度要说清在给文笔库建表：{logs:?}"
        );
    }

    #[test]
    fn 提取一整块能存进库并推进进度() {
        let t = Tmp::new("harvest-run");
        let root = t.root();
        let book = t.0.join("book.txt");
        let text = book_text();
        std::fs::write(&book, &text).unwrap();
        let quote = "她攥着衣角站在门口，听见里面传来翻书的沙沙声，脚底像粘在地上一样迈不动，心跳撞得耳膜发疼，最后深吸一口气才抬手敲门。";
        let content = serde_json::to_string(&serde_json::json!([{
            "text": quote,
            "tags": ["少女第一次的紧张", "感官递进"],
            "why": "把紧张写在动作和听觉上"
        }]))
        .unwrap();
        let (port, h) = fake_server(reply_with(&content));
        cast_preseed(&root, &book);
        let opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 10,
            resume: true,
            vec: false,
        };
        let mut logs: Vec<String> = Vec::new();
        let mut prog = |s: &str, _f: f64| logs.push(s.to_string());
        let hit = harvest(&root, &book, &opts, port, "fake", 16384, &mut prog, &|| {
            false
        });
        h.join().unwrap();
        assert_eq!(hit.outcome, HarvestOutcome::Added, "{}", hit.message);
        let rows = index(&root);
        assert_eq!(rows.len(), 1, "{}", hit.message);
        assert_eq!(rows[0].tags[0], "少女第一次的紧张");
        assert_eq!(rows[0].book, abspath(&book).to_string_lossy());
        assert!(entry_text(&root, &rows[0]).contains(quote));
        assert!(rows[0].source.contains("第 0～"), "{}", rows[0].source);
        let st = ckpt_load(&root, &book, None);
        assert_eq!(st.offset, text.chars().count() as u64);
        assert_eq!(st.ids, vec!["S0001".to_string()]);
        assert_eq!(st.sysver, sys_ver());
        assert!(st.gate_chars > 0);
        // 占过的号要退回去，不留 .编号占用.json 里的僵尸号
        assert!(busy_ids(&root).is_empty());
    }

    #[test]
    fn 模型整块回字面空数组_报没有这种描写而不是失败() {
        let t = Tmp::new("harvest-blank");
        let root = t.root();
        let book = t.0.join("book.txt");
        std::fs::write(&book, book_text()).unwrap();
        let (port, h) = fake_server(reply_with("[]"));
        cast_preseed(&root, &book);
        let opts = HarvestOpts {
            aspect: "少女第一次的紧张",
            chunk_chars: 0,
            max_entries: 10,
            resume: true,
            vec: false,
        };
        let mut none = |_: &str, _: f64| {};
        let r = harvest(&root, &book, &opts, port, "fake", 16384, &mut none, &|| {
            false
        });
        h.join().unwrap();
        assert_eq!(r.outcome, HarvestOutcome::NothingFound, "{}", r.message);
        assert!(r.message.contains("字面 []"), "{}", r.message);
        assert!(index(&root).is_empty());
        // 白卷也照样把进度落盘：下次不会从头再读一遍
        let st = ckpt_load(&root, &book, None);
        assert!(st.offset > 0);
    }
}
