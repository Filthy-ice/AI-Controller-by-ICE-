//! n08::novel_ledger_cards
use super::*;

// ---------------------------------------------------------------- 8228

/// 旧版 `novel_ledger_cards`：伏笔清单：整坨素材交给模型，它自己判哪条收回了。
pub fn novel_ledger_cards(name: &str, material: &str) -> (bool, String) {
    let prompt = format!(
        "{}{}下面有《{}》全书的逐章素材（多线程一本一本问回来的，没整理过，\
重复、漏项、前后矛盾都在里面）。\n\
请整理成一块，严格按这个标题分段，标题占一行：\n\
【伏笔清单】\n每条一行，两种写法二选一：\n\
「[未回收] 线索内容（第X章埋）」——还没揭开的就在后面写「未收」，\
别把素材里最后的章号当成收章的章号；\n\
「[已回收] 线索内容（第X章埋 / 第Y章收）」——素材里写了「收=」的照标；没写「收=」但后文明确把这条线索揭晓、兑现或解决了的，也标[已回收]并写明收章；拿不准的保持[未回收]。\n\
同一条反复提到的合并成一行；只收刻意埋下、后文有明确兑现或揭晓安排的未决悬念（悬念、约定、信物、身份秘密等），一笔带过没有后续安排的、情绪宣泄或条件式狠话（条件后文没触发也没兑现安排）、普通事件场景不算；\
收回的也留着别删。\n\
只输出这一段，不要解释、不要正文、不要别的段落标题。\n\n{}",
        genre_line_for(name),
        // QCK-285 v0.3 REQ-006：伏笔清单只整理已有素材，本书写作要求在此只作参照。
        novel_requirements_ref_block(name),
        name,
        _novel_feed_material(material)
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("伏笔清单没生成（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "伏笔清单没生成（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let sec = sections(&r.text, &NOVEL_LEDGER_CARDS);
    let d = _novel_dir(name);
    let ts = stamp_short();
    let mut got: Vec<String> = Vec::new();
    for key in NOVEL_LEDGER_CARDS {
        let val = sec.get(key).cloned().unwrap_or_default();
        if val.trim().is_empty() {
            continue;
        }
        let key_md = format!("{}.md", key);
        _novel_bak(&d, &key_md, &ts);
        let _ = _write(&d.join(&key_md), &format!("# {}\n\n{}\n", key, val.trim()));
        if key == "伏笔清单" {
            // 程序写的清单记下 sha：没记过的新书会被当成"手改版"（只许改回收标记）。
            let mut meta = novel_meta(name);
            meta["foreshadow_sha"] = json!(sha1_hex8(_read(&d.join(&key_md)).as_bytes()));
            let nos: Vec<i64> = novel_chapters(name)
                .iter()
                .filter_map(|p| novel_chapter_no(p))
                .filter(|x| *x != 0)
                .collect();
            meta["foreshadow_done"] = json!(nos.iter().copied().max().unwrap_or(0));
            let _ = _novel_save_meta(name, &meta);
        }
        got.push(format!("{} {} 字", key, ch_len(&val)));
    }
    if got.is_empty() {
        return (
            false,
            format!(
                "模型没按【伏笔清单】这个标题分段，清单没解析出来（finish={}）",
                r.finish
            ),
        );
    }
    (true, got.join("；"))
}
