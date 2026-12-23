//! cast::relation_audit
//! 按完整人物表、人物状态卡和原文上下文逐条复核关系边：去掉无依据/重复多出的关系，修正写反或写错的关系。
use super::*;

const REL_AUDIT_SYS: &str = "你是小说人物关系事实核对员。逐条判断关系是否有原文或人物状态卡依据，只输出保留/修正/删除的 JSON；不写解释、不写正文。";

fn char_window(text: &str, cue: &str, radius: usize) -> String {
    let cue = cue.trim();
    if cue.is_empty() {
        return String::new();
    }
    let Some(pos) = text.find(cue) else {
        return String::new();
    };
    let cs: Vec<char> = text.chars().collect();
    let start_char = text[..pos].chars().count();
    let cue_chars = cue.chars().count();
    let end_char = start_char + cue_chars;
    let a = start_char.saturating_sub(radius);
    let b = (end_char + radius).min(cs.len());
    cs[a..b].iter().collect::<String>().replace('\n', " ")
}

fn flip_edge_values(e: &mut Value) {
    let a = e.get("a").cloned().unwrap_or(Value::Null);
    let b = e.get("b").cloned().unwrap_or(Value::Null);
    e["a"] = b;
    e["b"] = a;
    let ar = e.get("ar").cloned().unwrap_or(Value::Null);
    let br = e.get("br").cloned().unwrap_or(Value::Null);
    e["ar"] = br;
    e["br"] = ar;
    let aa = e.get("aa").cloned().unwrap_or(json!([]));
    let ba = e.get("ba").cloned().unwrap_or(json!([]));
    e["aa"] = ba;
    e["ba"] = aa;
}

fn apply_audit_results(cast: &Value, reply: &Value) -> (Vec<String>, Value) {
    let mut edges = arr(cast, "edges").to_vec();
    let mut remove: HashSet<usize> = HashSet::new();
    let mut notes: Vec<String> = Vec::new();
    let items = reply
        .get("结果")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut seen: HashSet<usize> = HashSet::new();
    for it in items {
        if !it.is_object() {
            continue;
        }
        let no = it
            .get("号")
            .and_then(|v| {
                v.as_i64()
                    .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
            })
            .unwrap_or(0);
        if no < 1 || no as usize > edges.len() {
            continue;
        }
        let idx = (no - 1) as usize;
        if !seen.insert(idx) {
            continue;
        }
        let concl = it.get("结论").and_then(Value::as_str).unwrap_or("");
        if concl.contains("删") {
            remove.insert(idx);
            notes.push(format!(
                "删除关系 {}-{}-{}",
                s(&edges[idx], "a"),
                s(&edges[idx], "rel"),
                s(&edges[idx], "b")
            ));
            continue;
        }
        if concl.contains("修") {
            let swap = it.get("对调").and_then(Value::as_bool).unwrap_or(false);
            if swap {
                flip_edge_values(&mut edges[idx]);
            }
            let fresh_rel: String = it
                .get("关系")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .chars()
                .take(6)
                .collect();
            if !fresh_rel.is_empty() {
                edges[idx]["rel"] = json!(fresh_rel);
            }
            let a_nm = s(&edges[idx], "a");
            let b_nm = s(&edges[idx], "b");
            let fresh_ar = it.get("甲是").and_then(Value::as_str).unwrap_or("").trim();
            if !fresh_ar.is_empty() {
                let role = super::card_relations::clean_role_label(fresh_ar, &a_nm);
                if !role.is_empty() {
                    edges[idx]["ar"] = json!(role);
                }
            }
            let fresh_br = it.get("乙是").and_then(Value::as_str).unwrap_or("").trim();
            if !fresh_br.is_empty() {
                let role = super::card_relations::clean_role_label(fresh_br, &b_nm);
                if !role.is_empty() {
                    edges[idx]["br"] = json!(role);
                }
            }
            // 层级回填：模型给了合法 layer 才机械覆盖，没给保持原值。
            if let Some(l) = it.get("layer")
                && (l.as_i64().is_some()
                    || l.as_str()
                        .and_then(|x| x.trim().parse::<i64>().ok())
                        .is_some())
            {
                edges[idx]["layer"] = json!(norm_layer(Some(l)));
            }
            notes.push(format!(
                "修正关系 {} → {}-{}-{}",
                no,
                s(&edges[idx], "a"),
                s(&edges[idx], "rel"),
                s(&edges[idx], "b")
            ));
        }
    }
    let mut out: Vec<Value> = edges
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !remove.contains(i))
        .map(|(_, e)| e)
        .collect();
    let mut next = cast.clone();
    if let Some(o) = next.as_object_mut() {
        o.insert("edges".into(), Value::Array(std::mem::take(&mut out)));
    }
    // QCK-296：审核修正入口守卫——翻边/修正后 aa/ba 里的无背书叙述身份词摘掉，说明进 notes
    notes.extend(guard_cast_role_calls(&mut next));
    let (more, cleaned) = sanitize_relation_gender(&next);
    notes.extend(more);
    (notes, cleaned)
}

/// 用完整人物表 + 状态卡 + 原文线索逐条复核现有关系边，删掉无依据/多出来的关系，修正方向或关系词。
pub fn novel_cast_audit_relations(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    cast = fill_sex_from_card(
        &cast,
        &novel::read(&novel::book_dir(novel_root, name).join("人物状态.md")),
    );
    let (pre_notes, cleaned) = sanitize_relation_gender(&cast);
    cast = cleaned;
    let pre_note = if pre_notes.is_empty() {
        String::new()
    } else {
        format!(
            "保存前机械修正：{}；",
            pre_notes
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        )
    };
    let mut edges = arr(&cast, "edges").to_vec();
    if edges.is_empty() {
        return (true, pre_note.trim_end_matches('；').to_string());
    }
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let book_text = novel_body_text(novel_root, name);
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name");
        if nm.trim().is_empty() {
            continue;
        }
        let sex = s(p, "sex");
        let age = s(p, "age");
        let kinds = str_arr(p, "kinds").join("、");
        let aliases = str_arr(p, "aliases").join("、");
        people_desc.push(format!(
            "{}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            nm,
            if sex.is_empty() { "不明" } else { &sex },
            if age.is_empty() { "不明" } else { &age },
            if kinds.is_empty() { "不明" } else { &kinds },
            if aliases.is_empty() { "无" } else { &aliases },
        ));
    }
    let mut edge_lines: Vec<String> = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        let ea = s(e, "a");
        let eb = s(e, "b");
        let cues = str_arr(e, "cues");
        let mut ctxs: Vec<String> = Vec::new();
        for c in &cues {
            let w = char_window(&book_text, c, 140);
            if !w.is_empty() && !ctxs.iter().any(|x| x == &w) {
                ctxs.push(w);
            }
        }
        edge_lines.push(format!(
            "{}. {}({})-{}-{}({})（第 {} 层）\n   原文线索：{}\n   原文上下文：{}",
            i + 1,
            ea,
            s(e, "ar"),
            s(e, "rel"),
            eb,
            s(e, "br"),
            norm_layer(e.get("layer")),
            if cues.is_empty() {
                "（无）".to_string()
            } else {
                cues.join("｜")
            },
            if ctxs.is_empty() {
                "（找不到线索原文）".to_string()
            } else {
                ctxs.join("｜")
            }
        ));
    }
    let card_cut: String = card_txt.chars().take(12000).collect();
    let mut prompt = format!(
        "你是《{}》的人物关系核对员。请对照【人物表】【人物状态卡】【原文线索与上下文】逐条检查【现有关系】是否真实成立、方向/角色是否写错。\n\
规则：\n\
1. 每条关系必须有原文或人物状态卡的事实支持；对白、称谓、昵称、比喻或代词都可以作为线索，但必须结合上下文确认称谓所指的具体人物：甲对乙说「你X」通常指乙的X；甲对乙转述第三人的称谓时，该称谓指向被谈论的第三人，不能算作说话人与听话人之间的关系，也不能把第三人身份安到说话人或听话人头上；提到第三人时按上下文确定第三人是谁，不能把话里提到的第三人称谓安到说话人自己或关系另一端；只有上下文能确定该称谓说的是这条关系两端之间的事实，才算依据；每一层关系只要有原文/人物状态卡的依据就保留，只删除原文无依据或原文明确否定的那条；原文后续揭示新身份/亲缘关系时可以更新或补齐；同一对人物最终保留哪几层按末尾的统一口径执行。\n\
2. 不能仅因为人物状态卡没提就删除原文明确支持的关系。\n\
3. 关系词按甲左乙右读，并与两端性别、角色称谓一致；写反了用「对调」true 并给出正确关系/甲是/乙是，关系词写错就给出正确关系词；性别/角色与事实冲突且改不对的判「删除」。\n\
4. 必须逐条列出每个编号，不能漏；保留只写号和结论，不要改无关关系。\n\
5. 每条边已标「第 N 层」；同一对人物若有多层关系，保留/修正时给该条写 layer：第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，按原文能坐实才建）=2，第三层=3；玩笑昵称不算关系成立、不建第二层；层级判错了就给出正确的 layer，不改层级照抄原值。\n\
只输出 JSON，第一个字符就得是 {{：{{\"结果\":[{{\"号\":1,\"结论\":\"保留|修正|删除\",\"关系\":\"\",\"甲是\":\"\",\"乙是\":\"\",\"layer\":1,\"对调\":false,\"理由\":\"\"}}]}}；不要写分析过程或 JSON 外文字。\n\n\
【人物表】\n{}\n\n【人物状态卡】\n{}\n\n【现有关系】\n{}\n\n【原文线索与上下文】\n{}",
        name,
        people_desc.join("\n"),
        card_cut,
        edge_lines.join("\n"),
        if book_text.chars().count() <= 60000 {
            book_text.clone()
        } else {
            book_text.chars().take(60000).collect::<String>()
        }
    );
    prompt.push_str(&format!("\n{REL_PRIMARY_RULES}"));
    let opts = novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    };
    let mut last_err = String::new();
    for _ in 0..2 {
        let r = match novel::chat_opt(
            port,
            &prompt,
            REL_AUDIT_SYS,
            16384,
            0.1,
            model,
            opts.clone(),
        ) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{e}");
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        let d = parse_loose_json_obj(r.text.trim());
        if !d.is_object() {
            last_err = "模型没吐出 JSON".to_string();
            continue;
        }
        let got = d
            .get("结果")
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        if got == 0 {
            last_err = "模型结果为空列表".to_string();
            continue;
        }
        let (notes, mut cleaned) = apply_audit_results(&cast, &d);
        canon_edge_endpoints(&mut cleaned);
        let _ = save(style_root, &a, &cleaned);
        let msg = if notes.is_empty() {
            format!("{pre_note}关系复核：{} 条核对完成，无需调整", edges.len())
        } else {
            format!(
                "{pre_note}关系复核：{} 条核对完成（{}）",
                edges.len(),
                notes.iter().take(6).cloned().collect::<Vec<_>>().join("；")
            )
        };
        return (true, msg);
    }
    (
        false,
        format!(
            "关系证据复核未生效，保留关系表：{}",
            if last_err.is_empty() {
                "模型没有返回可用结果"
            } else {
                &last_err
            }
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_results_delete_extra_edge_and_fix_direction() {
        let cast = json!({
            "people": [
                {"name": "甲", "sex": "男", "aliases": [], "kinds": []},
                {"name": "乙", "sex": "女", "aliases": [], "kinds": []}
            ],
            "edges": [
                {"a": "甲", "ar": "丈夫", "rel": "夫妻", "b": "乙", "br": "妻子", "aa": [], "ba": []},
                {"a": "甲", "ar": "父亲", "rel": "父子", "b": "乙", "br": "女儿", "aa": [], "ba": []},
                {"a": "乙", "ar": "女儿", "rel": "父女", "b": "甲", "br": "父亲", "aa": [], "ba": []}
            ]
        });
        let reply = json!({"结果": [
            {"号": 1, "结论": "保留"},
            {"号": 2, "结论": "删除", "理由": "原文只支持夫妻"},
            {"号": 3, "结论": "删除", "理由": "同一对多出的父女关系无依据"}
        ]});
        let (_notes, out) = apply_audit_results(&cast, &reply);
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 1);
        assert_eq!(s(&es[0], "rel"), "夫妻");
    }
}
