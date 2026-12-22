//! n18::memory_ckpt
use super::*;

// ---------------------------------------------------------------- 记忆更新（旧版 15589–15917）

/// 旧版 `_memory_ckpt`：这一章的记忆更新进度。按正文指纹存。
pub fn _memory_ckpt(d: &Path, chapter_path: &Path, body: &str) -> (PathBuf, Value) {
    let p = d.join(NOVEL_CKPT);
    let fp = sha1_hex12(body.as_bytes());
    let raw = _read(&p);
    let mut old: Value = if raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    };
    if !old.is_object() {
        old = json!({});
    }
    let chap_s = chapter_path.to_string_lossy().to_string();
    let same_chapter = old.get("chapter").and_then(Value::as_str) == Some(chap_s.as_str());
    let same_fp = old.get("fp").and_then(Value::as_str) == Some(fp.as_str());
    if !same_chapter || !same_fp {
        old = json!({"chapter": chap_s, "fp": fp, "cards": {}});
    }
    (p, old)
}

/// 旧版 `NOVEL_TWIN_ASK`：双胞胎对账提示词。
macro_rules! NOVEL_TWIN_ASK {
    () => {
        "下面是一本连载小说的人物状态卡，和它{}。只核一件事：怀孕／生产那一胎跟卡对不对得上。看两处：\n\
① 多胞：材料里那一胎是不是被写成多胞（双胞胎、双胎、两胞胎、两个都要剖这类），\
而卡上写的是两个人及以上各自怀着一名（各怀一个、单胎、腹中一名、肚子里是一个这类写法都算）。\n\
② 挂在谁身上：卡上写谁怀，材料里就是谁的肚子隆起／蠕动／怀孕；写到别的任何人身上都算对不上\
——最典型是写到男人身上，男人不该有那一胎的肚子。材料是计划行时还要留神「自己」指谁：\
让某人把手放在自己下腹上，那个「自己」指的是被叫的那个，不是下命令的；正文写歪了算这一处对不上。\n\
任一处对不上：回一句话，点名是哪几个人、材料里哪一句跟卡对不上，再说这一章该按哪边的口径写\
（要改就顺带提一句：选中这一章点「让模型改…」并点名这一条）。\n\
只照这两份材料里的字面判，别自己补设定、别顺手改人物、别改写材料；拿不准就算「无」，别硬报。\n\
两处都对得上、材料压根没提怀孕／生产、材料跟怀孕无关，一律算「无」。\n\
\n\
回话格式（照做，别加别的前缀、别写分析过程）：**第一个字符就得是「有」或「无」**。\n\
  有 → 「有」字后面换行，写报给作者的那一句话：点名是哪几个人、材料里哪一句跟卡对不上，\
再说这一章该按哪边的口径写（要改就顺带提一句：选中这一章点「让模型改…」并点名这一条）。\n\
  无 → 就写一个「无」字，后面什么都不写。别在「无」后面补交代话——\
写给核的人看的话（核过了／对得上／材料没提这类）写出来就成了报给作者的假冲突。\n\n\
【人物状态卡】\n{}\n\n【材料】\n{}\n"
    };
}

pub(super) fn twin_wrap_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[\s*#>_~`\-–—·•「」『』【】\[\]()（）:：、。，,]+").unwrap())
}

/// 旧版 `novel_twin_clash`：材料跟人物状态卡对不上 → 回一句报给作者的话；对得上回空串。
pub fn novel_twin_clash(name: &str, body: &str, label: &str) -> String {
    if body.trim().is_empty() || cur_port() == 0 {
        return String::new();
    }
    let card = novel_state_fmt(&_read(&_novel_dir(name).join("人物状态.md")));
    let prompt = format!(NOVEL_TWIN_ASK!(), label, card, body);
    let r = match chat_auto(&prompt, SYS_PROMPT, 2048, 0.2) {
        Ok(r) => r,
        Err(_) => return String::new(),
    };
    let raw = if !r.think_only {
        r.text.trim().to_string()
    } else {
        String::new()
    };
    let t = twin_wrap_re().replace(&raw, "").into_owned();
    let v = if t.starts_with("无") {
        "无"
    } else if t.starts_with("有") {
        "有"
    } else {
        "第三类"
    };
    let raw_desc = if raw.is_empty() {
        "回话被 think_only 吞成空串".to_string()
    } else {
        let first = raw
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_default();
        format!("首字符 '{}'", first)
    };
    let v_note = match v {
        "无" => "（不报）",
        "有" => "（报给作者）",
        _ => "（原样交回，不替它决定）",
    };
    act_log(
        "小说工坊",
        &format!(
            "‖ 双胞胎对账（{}，材料 {} 字）：模型{}，判「{}」{}",
            label,
            body.chars().count(),
            raw_desc,
            v,
            v_note
        ),
    );
    if t.starts_with("无") {
        return String::new();
    }
    if let Some(rest) = t.strip_prefix("有") {
        return twin_wrap_re().replace(rest, "").into_owned();
    }
    raw
}

/// 旧版 `novel_update_memory`：写章途中会重入进来（同一线程已持锁，直接放行）。
pub fn novel_update_memory(
    name: &str,
    chapter_path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(msg) => {
            act_log("小说工坊", &format!("✗ {}", msg));
            return (false, msg);
        }
    };
    let out = _novel_update_memory(name, chapter_path, progress);
    drop(guard);
    out
}

pub(super) fn set_done(prog: &mut Value, key: &str, v: Value) {
    if !prog.get("cards").map(|x| x.is_object()).unwrap_or(false) {
        prog["cards"] = json!({});
    }
    if let Some(cards) = prog.get_mut("cards").and_then(Value::as_object_mut) {
        cards.insert(key.to_string(), v);
    }
}

/// 旧版 `_novel_update_memory`：写完一章就更新长期记忆。
pub fn _novel_update_memory(
    name: &str,
    chapter_path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let d = _novel_dir(name);
    let body = _read(chapter_path);
    if body.trim().is_empty() {
        return (false, "章节文件是空的，没什么可更新的".to_string());
    }
    // 上一次更新记忆依据的那一章现在已经不在了 → 作者删过章……要在覆盖进度档之前读。
    let prev_raw = _read(&d.join(NOVEL_CKPT));
    let prev: Value = if prev_raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&prev_raw).unwrap_or_else(|_| json!({}))
    };
    let gone = prev
        .get("chapter")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let chap_s = chapter_path.to_string_lossy().to_string();
    let mut stale = String::new();
    if !gone.is_empty() && gone != chap_s && !Path::new(&gone).exists() {
        let gone_base = Path::new(&gone)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let no = _chapter_no(Path::new(&gone));
        stale = format!(
            "\n⚠ 上一次的记忆是按《{}》算的，那个文件现在不在了（删过章？）。\
故事线的「已发生」和前情摘要里可能还记着第 {} 章的事，\
下一章会跟一个已经不存在的章节打架。要清掉就选中那两张卡点「让模型改…」，\
要求写「第 {} 章已经删了，把它从已发生和前情摘要里去掉，别的不要动」",
            gone_base, no, no
        );
    }
    let (ckpt, mut prog) = _memory_ckpt(&d, chapter_path, &body);
    if !prog.get("cards").map(|x| x.is_object()).unwrap_or(false) {
        prog["cards"] = json!({});
    }
    let mut notes: Vec<String> = Vec::new();
    let mut fails: Vec<String> = Vec::new();
    let mut secs = 0.0f64;
    let mut step = 0usize;

    fn card_run(
        key: &str,
        tip: &str,
        prompt: &str,
        max_tokens: u64,
        progress: &mut dyn FnMut(&str, f64),
        prog: &mut Value,
        notes: &mut Vec<String>,
        fails: &mut Vec<String>,
        secs: &mut f64,
        step: &mut usize,
        ckpt: &Path,
        apply_fn: &mut dyn FnMut(&str, &Chat) -> String,
    ) {
        *step += 1;
        let last_ok = prog
            .get("cards")
            .and_then(|c| c.get(key))
            .and_then(|d| d.get("ok"))
            .map(py_truthy)
            .unwrap_or(false);
        if last_ok {
            let note = prog
                .get("cards")
                .and_then(|c| c.get(key))
                .and_then(|d| d.get("note"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{}：上次已更新", key));
            notes.push(note);
            return;
        }
        progress(&format!("正在更新{}…", tip), 0.15 + 0.2 * (*step as f64));
        let r = match chat_semantic_auto(prompt, SYS_PROMPT, max_tokens, 0.4) {
            Ok(r) => r,
            Err(e) => Chat {
                finish: e,
                ..Default::default()
            },
        };
        *secs += r.secs;
        let txt = r.text.trim().to_string();
        if r.think_only || txt.is_empty() {
            fails.push(format!(
                "{}：模型没返回内容（finish={}），再点一次「只更新记忆」补上",
                key, r.finish
            ));
            set_done(prog, key, json!({"ok": false}));
            let _ = _write(ckpt, &json_indent1(prog));
            return;
        }
        let first_line = txt.split('\n').next().unwrap_or("");
        let h = first_line.trim().trim_matches(|c| "。！ ".contains(c));
        if NO_CHANGE.iter().any(|x| *x == h) {
            let note = format!("{}：这一章没动到，保持原样", key);
            set_done(prog, key, json!({"ok": true, "note": note}));
            notes.push(note);
            let _ = _write(ckpt, &json_indent1(prog));
            return;
        }
        let note = apply_fn(&txt, &r);
        set_done(prog, key, json!({"ok": true, "note": note}));
        notes.push(note);
        let _ = _write(ckpt, &json_indent1(prog));
    }

    let head = format!(
        // QCK-285：四张卡都从这一章正文提取/合并，本书写作要求只作参照，不得据此新增正文里没有的事实。
        "《{}》刚写完新的一章。\n\n{}\n【新写的这一章全文】\n{}\n\n",
        name,
        novel_requirements_ref_block(name),
        body
    );
    let tail = "\n这一章没有让这张卡发生任何变化时，只输出「（不变）」，不要输出别的。\
不要重复卡里已有的内容，不要抄正文原文。";
    let mut n = _chapter_no(chapter_path);
    if n == 0 {
        n = novel_chapters(name).len() as i64;
    }

    // ① 先拿这一章的一句话：故事线的「已发生」要靠它重建
    let mut apply_oneline = |txt: &str, _r: &Chat| -> String {
        // 模型有时不听"只输出一行"，把四段全交回来；那就先按标题把这一段抠出来，
        // 免得挑到【前情摘要】里出现的"第N章"。
        let sec_map = sections(txt, &["本章一句话"]);
        let extracted = sec_map.get("本章一句话").cloned().unwrap_or_default();
        let txt_src = if !extracted.is_empty() {
            extracted
        } else {
            txt.to_string()
        };
        let lines: Vec<String> = txt_src
            .split('\n')
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| x.to_string())
            .collect();
        let mut one = String::new();
        let re_ch = Regex::new(r"第\s*\d+\s*章").unwrap();
        for x in &lines {
            // 模型常常还是把【本章一句话】这个标题带上
            if re_ch.is_match(x) {
                one = x.clone();
                break;
            }
        }
        let base = if !one.is_empty() {
            one
        } else if let Some(l) = lines.first() {
            l.clone()
        } else {
            String::new()
        };
        let re_pref = Regex::new(r"^【[^】]*】\s*").unwrap();
        let one = re_pref.replace(&base, "").trim().to_string();
        let re_line = Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.*?)[：:]\s*(.+)$").unwrap();
        if let Some(c) = re_line.captures(&one) {
            let no = c
                .get(1)
                .and_then(|m| m.as_str().parse::<i64>().ok())
                .unwrap_or(0);
            let title = c.get(2).map(|m| m.as_str().trim()).unwrap_or("");
            let oneline = c.get(3).map(|m| m.as_str()).unwrap_or("");
            novel_outline_mark_written(name, no, title, oneline);
        } else {
            novel_outline_mark_written(name, n, "", &one);
        }
        "本章一句话：已写进大纲【已写章节】".to_string()
    };
    let prompt1 = format!(
        "{}{}{}",
        head,
        format!(
            "请给这一章写一行内容摘要，格式「第{}章 章名：这一章发生了什么」，\
不超过 40 个字，章名照正文第一行抄。只输出这一行。",
            n
        ),
        tail
    );
    card_run(
        "本章一句话",
        "大纲【已写章节】",
        &prompt1,
        192,
        &mut *progress,
        &mut prog,
        &mut notes,
        &mut fails,
        &mut secs,
        &mut step,
        &ckpt,
        &mut apply_oneline,
    );

    // ② 人物状态：按姓名合并，这一章没出场的人原样保留
    let old_cast = novel_state_fmt(&_read(&d.join("人物状态.md")));
    let old_cast_show = if old_cast.is_empty() {
        "（空的）".to_string()
    } else {
        old_cast.clone()
    };
    let prompt2 = format!(
        "{}【旧的人物状态卡】\n{}\n\n只输出这一章里状态发生变化的人物，以及这一章新出场的人物。每人一块：\n\
旧卡里已经有的人，块标题照抄【旧的人物状态卡】里那个写法，一个字都别改\
（别加括号、别加身份、别换昵称）；只有旧卡里没有、这一章才新出场的才用新标题。\n\
## 姓名\n\
- 性别：…\n\
- 年龄：…（截至第N章；原文明确写了几岁就照抄精确值，本章写出了时间过了多久就把年龄换算成新的值）\n\
- 身份：…\n\
- 位置：…\n\
- 状态：[进行中] 具体事实（第N章）\n\
- 状态：[未开始] 计划/约定（第N章）\n\
- 状态：[不可逆] 具体事实（第N章）\n\
- 目标：…\n\
- 关系：…\n\
状态事实只写已经写出来的章节里能核对的事，每条带章号；涉及人数/数量的要写明具体数量；\
按生命周期标[进行中]/[未开始]/[已终结]/[不可逆]：还没发生的计划只能标[未开始]，\
不许写成已经发生；旧卡里不可逆/已终结的事实必须原样保留；\
**可变属性（如穿着、携带/持有物、位置、情绪、身体状况这类）这一章有新值的，整行换成最新那一条：\
同一条属性只留当前值，不要把旧章那条一起抄下来，也不要为它累积多行「（第N章）」；\
这一章没改变的持续/恒定状态照旧一行写清，程序不会替你拼接新旧值；**\
年龄跟时间流逝走：这一章写出了时间过了多久（几个月/一年后/三年后），出场人的年龄就按经过的整年换成新值，\
不许上一章 20 岁下一章还是 20 岁；本章没出场的人程序会按时间线自己推算，你不用替他们编。\n\
标着 [作者确认] 的那几条是作者写章前问答里当面答过的口径，也原样保留，标记别改。\n\
这一章没出场、状态没变的人不要写，程序会原样保留他们。{}",
        head, old_cast_show, tail
    );
    {
        let mut apply_cast = |txt: &str, _r: &Chat| -> String {
            let (merged, changed, added, kept) = cast_merge(&old_cast, txt);
            if merged.trim().is_empty() {
                return "人物状态：模型给的内容认不出人名，这张卡没动".to_string();
            }
            let p = d.join("人物状态.md");
            if !old_cast.is_empty() {
                let _ = _write(&bak_path(&p), &old_cast);
            }
            let _ = _write(&p, &format!("# 人物状态\n\n{}\n", merged));
            format!(
                "人物状态：改 {} 人 / 新增 {} 人 / {} 人原样保留",
                changed, added, kept
            )
        };
        card_run(
            "人物状态",
            "人物状态",
            &prompt2,
            1536,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_cast,
        );
    }

    // ③ 故事线：线索按主键合并，「已发生」照大纲重建，不让模型自己维护
    let old_story = _read(&d.join("故事线.md"));
    let old_other = _read(&d.join("其他.md"));
    let old_plot = if !old_other.trim().is_empty() {
        format!("{}\n\n{}", old_story, old_other)
    } else {
        old_story.clone()
    };
    let old_plot_show = if old_plot.is_empty() {
        "（空的）".to_string()
    } else {
        old_plot.clone()
    };
    let prompt3 = format!(
        "{}【旧的故事线卡】\n{}\n\n只输出下面五节，标题各占一行：\n\
在跑的线索：每条一行，格式「[未回收] 或 [已回收] 线索内容（第N章埋 / 第N章收）」。\
只写这一章新埋的、或者状态变了的线索；旧线索不要整份重抄，程序按线索内容合并。\
每条前面必须写[未回收]或[已回收]；没写的按[未回收]算。\
**新埋的线索必须在本章正文里有明确依据**（写出来的人/事/物），程序会问模型核对，\
正文里找不到的不收。\
只有这一章正文里**明确写出揭晓或解决**的线索才能标[已回收]，一章最多标 2 条；\
只是又提了一嘴、或者更扑朔迷离的，一律保持[未回收]。\n\
下一章接点：这一章**最后停在哪一刻**——什么场景、谁在场、最后一个动作或最后一句话，\
下一章顺着哪个动作往下写。不超过 120 个字，别写成小作文。\n\
这一节必须写，而且必须按上面这一章的**结尾**写：不许留空，也不许照抄旧卡里那条\
（旧卡那条指的是上一章之前那一刻，照抄就等于让下一章把已经写过的情节再演一遍）。\n\
物品与资源：只写这一章新出现或有变化的物品、钱款、证件、信物、武器、药物等，\
每条一行，格式「持有者｜物品｜状态（第N章）」；丢失、用掉、送人、转手、找回、\
消耗数量都要写清。旧卡里没变化的不要重抄，程序按内容合并。\n\
时间线：只写这一章能定住时间顺序的事，每条一行，格式「第N章｜时间/地点｜发生了什么」；\
旧的不重抄，程序按内容合并。\n\
其他：不属于其他记忆卡的杂项（模型自己觉得该记住的约定、称呼习惯、伏笔外的细节），\
每条一行，最多 10 条；没有就写「（没有）」。旧卡的「其他」不整份重抄，程序按内容合并。\n\
「主线」和「已发生」不用你写，程序自己维护。{}",
        head, old_plot_show, tail
    );
    {
        let mut apply_plot = |txt: &str, _r: &Chat| -> String {
            let (built, other_built, added, upd, dedup, reverted, src) =
                plot_build(name, &old_plot, txt, Some(&body));
            let p = d.join("故事线.md");
            let po = d.join("其他.md");
            if !old_story.is_empty() {
                let _ = _write(&bak_path(&p), &old_story);
            }
            if !old_other.is_empty() {
                let _ = _write(&bak_path(&po), &old_other);
            }
            let _ = _write(&p, &format!("# 故事线\n\n{}\n", built));
            let _ = _write(&po, &format!("# 其他\n\n{}\n", other_built));
            let rev_txt = if reverted > 0 {
                format!(
                    "；⚠ 模型一口气把 {} 条线索标成[已回收]，超过一章 {} 条的上限，\
多出来的已打回[未回收]",
                    reverted + NOVEL_LEAD_MAX_CLOSE,
                    NOVEL_LEAD_MAX_CLOSE
                )
            } else {
                String::new()
            };
            let src_txt = match src.as_str() {
                "模型" => String::new(),
                "章节结尾" => format!(
                    "；⚠ 模型这次没交「下一章接点」，程序拿第 {} 章的结尾原文\
兜了底。不兜的话卡里会留着上一章的接点，下一章照着写就会\
把已经写过的情节再演一遍",
                    n
                ),
                "章节结尾（接点对不上）" => format!(
                    "；⚠ 模型交的「下一章接点」和本章结尾对不上，\
已改用第 {} 章的结尾原文",
                    n
                ),
                "旧卡沿用" => format!(
                    "；⚠ 模型这次没交「下一章接点」，卡里还是旧的那一条\
（指的是第 {} 章之前那一刻），下一章可能重复剧情。\
再点一次「只更新记忆」试试",
                    n - 1
                ),
                _ => String::new(),
            };
            let count = _lead_items(&plot_section(&other_built, "在跑的线索")).len();
            format!(
                "故事线：线索新增 {} / 更新 {} / 合并掉重复 {}，现在共 {} 条{}{}",
                added, upd, dedup, count, rev_txt, src_txt
            )
        };
        card_run(
            "故事线",
            "故事线",
            &prompt3,
            1536,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_plot,
        );
    }

    // ④ 前情摘要：这张是滚动摘要，必须整份重写，但只重写它自己
    let old_sum = _read(&d.join("前情摘要.md"));
    let old_sum_show = if old_sum.is_empty() {
        "（空的）".to_string()
    } else {
        old_sum.clone()
    };
    let prompt4 = format!(
        "{}【旧的前情摘要】\n{}\n\n把旧摘要和这一章合并成一份完整摘要：按时间顺序讲清楚到目前为止发生过什么，\
人物尽量写姓名，不要只用「妻子/母亲/父亲」这类身份词指代，避免下一章把它们当成新人物；\
保留所有还没揭晓的伏笔、约定、悬念和人物动机；已经过时的细节可以压缩，\
但不要超过 1500 个汉字。只输出摘要正文，不要标题。{}",
        head, old_sum_show, tail
    );
    {
        let mut apply_sum = |txt: &str, r: &Chat| -> String {
            let p = d.join("前情摘要.md");
            // 提示词说了「不要标题」，它还是会把「# 前情摘要」带回来；再套一层就成了两个标题
            let _t = Regex::new(r"^\s*#*\s*前情摘要\s*\n?")
                .unwrap()
                .replace(txt.trim(), "")
                .trim()
                .to_string();
            if !old_sum.is_empty() {
                let _ = _write(&bak_path(&p), &old_sum);
            }
            let _ = _write(&p, &format!("# 前情摘要\n\n{}\n", _t));
            let cut_txt = if r.finish == "length" {
                format!(
                    "，⚠ 写到 {} token 被截断，可能不完整，再点一次「只更新记忆」补上",
                    r.tokens
                )
            } else {
                String::new()
            };
            format!(
                "前情摘要：{} 字{}",
                _style_norm(&_t).chars().count(),
                cut_txt
            )
        };
        card_run(
            "前情摘要",
            "前情摘要",
            &prompt4,
            2048,
            &mut *progress,
            &mut prog,
            &mut notes,
            &mut fails,
            &mut secs,
            &mut step,
            &ckpt,
            &mut apply_sum,
        );
    }

    // ⑤ 伏笔清单（12-05）：这一章回收了哪几条，核证据后改标记；手改版只改标记不加新伏笔
    notes.push(novel_foreshadow_update(name, n, &body, &mut *progress));
    // ⑥ 双胞胎对账（12-12）：正文跟人物状态卡对不上就报一句，不拦。
    let _tw = novel_twin_clash(name, &body, "这一章的正文");
    if !_tw.is_empty() {
        notes.push(_tw);
    }
    // ⑦ 性别错位对账（12-12）：正文那一道只在生成后跑……这里再扫一遍四张卡，扫到就改。
    let _sx = _novel_sex_of(name);
    for _cf in ["人物状态.md", "故事线.md", "其他.md", "前情摘要.md"] {
        let _cp = d.join(_cf);
        if !_cp.is_file() {
            continue;
        }
        let _ct = _read(&_cp);
        let (_new, _sm) = novel_fix_sex_slip(&_ct, Some(&_sx));
        if _sm.is_empty() {
            continue;
        }
        if _new != _ct {
            let _ = _write(&_cp, &_new);
        }
        notes.push(format!("{}{}", _cf.replace(".md", ""), _sm));
    }
    // 本章时间线节点：只替换本章的节点，旧章节点与作者锁定节点不动。
    let _tl_no = _chapter_no(chapter_path);
    if _tl_no > 0 {
        progress("时间线：正在提取本章重要节点…", 0.97);
        let (_tl_ok, _tl_msg) = timeline_apply_chapter(name, _tl_no, &body);
        if !_tl_msg.is_empty() {
            notes.push(_tl_msg);
        }
        // 时间线走完就机械推年龄：只写派生的推算年龄，时间线没有节点时不推。
        let (_ag, _agc) = novel_cast_age_sync(name, _tl_no, None);
        if !_ag.is_empty() {
            notes.push(format!(
                "年龄推进：{} 人（{}）",
                _ag.len(),
                _ag.iter().take(4).cloned().collect::<Vec<_>>().join("；")
            ));
        }
        if !_agc.is_empty() {
            notes.push(format!(
                "状态卡年龄：{} 人（{}）",
                _agc.len(),
                _agc.iter().take(4).cloned().collect::<Vec<_>>().join("；")
            ));
        }
        let _ar_msg = novel_archive_maybe(name, _tl_no, progress);
        if !_ar_msg.is_empty() {
            notes.push(_ar_msg);
        }
    }
    if !fails.is_empty() && notes.is_empty() {
        return (false, format!("{}{}", fails.join("；"), stale));
    }
    let joined = notes
        .into_iter()
        .chain(fails.into_iter())
        .collect::<Vec<_>>()
        .join("；");
    (true, format!("{}；用时 {:.0} 秒{}", joined, secs, stale))
}

#[cfg(test)]
mod book_req_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    const REQ_TEXT: &str = "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓";

    /// 记录型假 llama-server：收每个请求原文，回一段不会命中「（不变）」哨兵的正文。
    fn recording_server(content: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
        let rec: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let payload =
            json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let sink = rec.clone();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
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
                sink.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).to_string());
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        (port, rec)
    }

    /// 跑一趟章后记忆更新：返回模型实际收到的请求体（多张卡各一趟）。
    fn memory_run(tag: &str, write_req: bool) -> Vec<String> {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285c-{}-{}-{:?}",
            tag,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("小说").join(name);
        std::fs::create_dir_all(&book).unwrap();
        std::fs::write(
            book.join("第011章 测试章.md"),
            "第11章 测试章\n人物甲在测试城撞上了事件A，人物乙说了半句话就走了。\n",
        )
        .unwrap();
        if write_req {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), REQ_TEXT).unwrap();
        }
        let (port, rec) = recording_server("（无）");
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let chap = book.join("第011章 测试章.md");
        for i in 0..5 {
            let mut prog = |_: &str, _: f64| {};
            let _ = novel_update_memory(name, &chap, &mut prog);
            let bodies = rec.lock().unwrap().clone();
            if !bodies.is_empty() {
                let _ = std::fs::remove_dir_all(&root);
                return bodies;
            }
            std::thread::sleep(std::time::Duration::from_millis(120 * (i + 1)));
        }
        let bodies = rec.lock().unwrap().clone();
        let _ = std::fs::remove_dir_all(&root);
        bodies
    }

    /// QCK-285 REQ-006：章后四张卡都从本章正文提取/合并，要求只能以参照形态进提示词。
    #[test]
    fn book_requirements_ref_block_in_chapter_memory_prompt() {
        let bodies = memory_run("mem", true);
        assert!(
            !bodies.is_empty(),
            "章后记忆更新应向模型发请求（假服务未收到）"
        );
        let joined = bodies.join("\n");
        assert!(
            joined.contains("人物甲之后不得黑化"),
            "章后记忆提示词应含要求原文"
        );
        assert!(
            joined.contains("仅供参照"),
            "章后记忆提示词应以参照形态注入"
        );
        assert!(
            joined.contains("《测试书甲》刚写完新的一章"),
            "书名占位必须仍是书名（插入参照块后实参顺序不能错位）"
        );
        assert!(
            !joined.contains("【本书必须遵守的硬性要求"),
            "章后记忆是提取趟，不得吃硬约束块"
        );
    }

    /// 要求文件不存在时，章后记忆提示词里不得出现任何要求块字样（空块＝与改前逐字一致）。
    #[test]
    fn book_requirements_empty_file_keeps_chapter_memory_prompt_unchanged() {
        let bodies = memory_run("mem0", false);
        assert!(!bodies.is_empty(), "章后记忆更新应向模型发请求");
        let joined = bodies.join("\n");
        assert!(
            !joined.contains("本书写作要求"),
            "空要求时不应出现要求块字样"
        );
    }
}
