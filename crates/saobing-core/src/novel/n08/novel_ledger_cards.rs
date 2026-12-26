//! n08::novel_ledger_cards
use super::*;

// ---------------------------------------------------------------- 8228

/// 旧版 `novel_ledger_cards`：伏笔清单：整坨素材交给模型，它自己判哪条收回了。
pub fn novel_ledger_cards(name: &str, material: &str) -> (bool, String) {
    // CHG-022：提示词外置试点——模板走 prompts::render（foreshadow_ledger，默认模板与原 format! 逐字节等价，
    // 黄金回归见 prompts.rs tests；QCK-285 v0.3 REQ-006：伏笔清单只整理已有素材，本书写作要求在此只作参照）。
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "foreshadow_ledger",
        &[
            ("genre_line", genre_line_for(name)),
            ("requirements_ref", novel_requirements_ref_block(name)),
            ("name", name.to_string()),
            ("material", _novel_feed_material(material)),
        ],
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
