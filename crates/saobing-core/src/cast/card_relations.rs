//! cast::card_relations
use super::*;

/// 导入建表后用人物状态卡对账：补人/补别名、核对/补关系、摆正称呼方向、补性别并保存。
/// 人物表里身份/关系词跟性别对不上的（男角色挂「奶奶」这类），按规则直接摘掉。
/// 导入建表后用人物状态卡对账：补人/补别名、核对/补关系、摆正称呼方向、补性别并保存。
/// 人物表里身份/关系词跟性别对不上的（男角色挂「奶奶」这类），按规则直接摘掉。
/// 模型有时把人名写进角色（如「李姨(婆婆)」），清成纯角色词。
/// 容错 JSON 对象解析：模型常把原文引号原样塞进 JSON 字符串（未转义），先尝试标准解析，
/// 失败则把字符串内部不成结构的双引号补成 \" 再解析。
/// 名字在文本里真正独立出现（不把“小周”算进“周伯”里）。
/// 把人物状态卡「关系」行里明确写到的关系交给模型整理，补进人物表；必须卡内成对出现 + 有卡内依据。
pub fn fix_kinds_gender(cast: &Value) -> (Vec<String>, Value) {
    let mut notes: Vec<String> = Vec::new();
    let mut next = cast.clone();
    let Some(ppl) = next.get_mut("people").and_then(Value::as_array_mut) else {
        return (notes, cast.clone());
    };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let nm = s(p, "name");
        let sx = s(p, "sex").trim().to_string();
        if sx != "男" && sx != "女" {
            continue;
        }
        let mut removed: Vec<String> = Vec::new();
        if let Some(ks) = p.get_mut("kinds").and_then(Value::as_array_mut) {
            ks.retain(|k| {
                let kd = k.as_str().unwrap_or("").trim();
                let bad = !kd.is_empty() && role_gender(kd).map(|g| g != sx).unwrap_or(false);
                if bad {
                    removed.push(kd.to_string());
                }
                !bad
            });
        }
        if !removed.is_empty() {
            let first = p
                .get("kinds")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .cloned();
            p["kind"] = first.unwrap_or(json!(""));
            notes.push(format!(
                "{} 的身份里跟性别（{sx}）对不上的「{}」摘掉了",
                nm,
                removed.join("、")
            ));
        }
    }
    (notes, next)
}

pub(super) fn clean_role_label(raw: &str, nm: &str) -> String {
    let mut x = raw.trim().to_string();
    if x.is_empty() || x == nm {
        return String::new();
    }
    if let Some(cut) = x
        .char_indices()
        .find(|(_, c)| *c == '(' || *c == '（')
        .map(|(i, c)| i + c.len_utf8())
    {
        let rest = &x[cut..];
        let inner = rest.trim_end_matches([')', '）']).trim().to_string();
        if !inner.is_empty() {
            x = inner;
        }
    }
    let pref1 = format!("{}·", nm);
    let pref2 = format!("{}-", nm);
    if let Some(z) = x.strip_prefix(&pref1).or_else(|| x.strip_prefix(&pref2)) {
        x = z.trim().to_string();
    }
    if x == nm {
        return String::new();
    }
    norm_cast_role(&x)
}

pub(super) fn norm_sex(raw: &str) -> &'static str {
    match raw.trim().to_lowercase().as_str() {
        "男" | "男性" | "male" => "男",
        "女" | "女性" | "female" => "女",
        _ => "",
    }
}

pub(super) fn norm_cast_role(r: &str) -> String {
    match r.trim() {
        "父" => "父亲".to_string(),
        "母" => "母亲".to_string(),
        "子" => "儿子".to_string(),
        "女" => "女儿".to_string(),
        "兄" => "哥哥".to_string(),
        "弟" => "弟弟".to_string(),
        "姐" => "姐姐".to_string(),
        "妹" => "妹妹".to_string(),
        "夫" => "丈夫".to_string(),
        "妻" => "妻子".to_string(),
        "叔" => "叔叔".to_string(),
        "伯" => "伯父".to_string(),
        "舅" => "舅舅".to_string(),
        "姑" => "姑姑".to_string(),
        "姨" => "姨妈".to_string(),
        "嫂" => "嫂子".to_string(),
        "婶" => "婶婶".to_string(),
        "侄" => "侄子".to_string(),
        "甥" => "外甥".to_string(),
        x => x.to_string(),
    }
}

pub(super) fn parse_loose_json_obj(t: &str) -> Value {
    let t0 = t.trim();
    let Some(i) = t0.find('{') else {
        return json!({});
    };
    let Some(j) = t0.rfind('}') else {
        return json!({});
    };
    if j <= i {
        return json!({});
    }
    let raw = &t0[i..=j];
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if v.is_object() {
            return v;
        }
    }
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len() + 32);
    let mut in_str = false;
    let mut esc = false;
    for idx in 0..chars.len() {
        let c = chars[idx];
        if in_str {
            if esc {
                out.push(c);
                esc = false;
                continue;
            }
            if c == '\\' {
                out.push(c);
                esc = true;
                continue;
            }
            if c == '"' {
                let mut k = idx + 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                let next = if k < chars.len() { chars[k] } else { '\0' };
                if matches!(next, ',' | ':' | '}' | ']' | '\0') {
                    in_str = false;
                    out.push('"');
                } else {
                    out.push_str("\\\"");
                }
                continue;
            }
            if c == '\n' {
                out.push_str("\\n");
                continue;
            }
            if c == '\r' {
                continue;
            }
            out.push(c);
        } else {
            if c == '"' {
                in_str = true;
            }
            out.push(c);
        }
    }
    serde_json::from_str::<Value>(&out)
        .ok()
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}))
}

pub(super) fn name_hits(
    text: &str,
    nm: &str,
    names_of: &HashMap<String, Vec<String>>,
    canon: &[String],
) -> bool {
    let Some(terms) = names_of.get(nm) else {
        return false;
    };
    for term in terms {
        if term.is_empty() {
            continue;
        }
        let total = text.matches(term.as_str()).count();
        if total == 0 {
            continue;
        }
        let mut shadow = 0usize;
        for other in canon {
            if other == nm {
                continue;
            }
            if let Some(ots) = names_of.get(other) {
                for ot in ots {
                    if ot.len() > term.len() && ot.contains(term.as_str()) {
                        shadow += text.matches(ot.as_str()).count();
                    }
                }
            }
        }
        if total.saturating_sub(shadow) > 0 {
            return true;
        }
    }
    false
}

pub(super) fn relation_gender_ok(
    a_nm: &str,
    b_nm: &str,
    ar: &str,
    br: &str,
    rel: &str,
    sex_of: &HashMap<String, String>,
) -> bool {
    let ga = sex_of.get(a_nm);
    let gb = sex_of.get(b_nm);
    if let (Some(ga), Some(gb)) = (ga, gb) {
        if let Some((wa, wb)) = rel_expected_sexes(rel) {
            if ga != wa || gb != wb {
                return false;
            }
        } else if matches!(rel, "夫妻" | "夫妇") && ga == gb {
            return false;
        }
    }
    for (role, g) in [(ar, ga), (br, gb)] {
        if let (Some(want), Some(g)) = (role_gender(role.trim()), g) {
            if want != *g {
                return false;
            }
        }
    }
    true
}

pub(super) const CARD_REL_Q: &str = "下面是一个小说人物状态卡里每个人末尾的「关系」行，还有人物表和已有关系。\n\
任务：只把「关系行」里明确写到的关系整理成边，补进【已有关系】里没有的成对关系。\n\
规则：\n\
1. 只在特别明确、直接写出的两个人之间建关系；不要从别处推导或补“亲戚的亲戚”（A 是 B 的侄孙、B 是 C 的弟弟，就不要推出 A 和 C 的关系）。\n\
2. 按卡上写到的层补；补的亲属边依据必须明确指向两端这两个具名人物之间（卡上或原文明写两人之间这层关系，或双方互称能坐实）：不得仅凭对白里的称谓词在说话人与听话人之间新建亲属边，文中未具名的亲属（如只写「她爸爸」「岳父」而没有名字）不得映射到任何已具名人物头上、不得据此补边，拿不准一律不写不补；【已有关系】里这一对已有的同层边不要重复报；同一对人物最终保留哪几层按末尾的统一口径执行；同一对人物若有多层关系，给每条边标 layer：第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，原文明写才建）=2，第三层=3，只有一层写 1，玩笑昵称不算明写、不建第二层。\n\
3. 甲、乙必须是【人物表】里的标准名，或卡上的别称能对到标准名；不要把“父亲/母亲/儿子/女儿”当人名。\n\
4. 甲是/乙是填角色称谓（父亲/母亲/儿子/女儿/丈夫/妻子/兄长/弟弟/姐姐/妹妹/伯父/侄子/侄孙等）；关系词不超过 6 字（父子/父女/母子/母女/夫妻/兄弟/姐妹/姐弟/兄妹/祖孙/叔侄/伯侄/堂兄弟/堂姐妹/师生/同学/同事等），必须和角色、人物性别对得上；关系词方向按甲左乙右（父女=甲父亲男、乙女儿女；母女=甲母亲女、乙女儿女；母子=甲母亲女、乙儿子男；兄妹=甲兄男、乙妹女；姐弟=甲姐女、乙弟男），两端性别或角色与方向对不上就不补。\n\
5. 每条要给「依据」：从关系行里直接抄一小段原文（如「阿明之母」「小周堂弟」），要能在卡里逐字找到。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"layer\":1,\"依据\":\"\"}]}；没有可补的就输出 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【人物状态卡关系行】\n__CARD__";

pub(super) fn fill_card_relations(
    cast: &Value,
    card_txt: &str,
    port: u16,
    model: &str,
) -> (String, Value) {
    let mut blocks: Vec<(String, Vec<String>, String, String)> = Vec::new();
    for l in card_txt.split('\n') {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((
                rest.trim().to_string(),
                Vec::new(),
                String::new(),
                String::new(),
            ));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(r) = t.strip_prefix("- 关系：") {
                cur.1.push(r.trim().to_string());
            } else if let Some(g) = t.strip_prefix("- 性别：") {
                cur.2 = g.trim().to_string();
            } else if let Some(a) = t.strip_prefix("- 年龄：") {
                cur.3 = a.trim().to_string();
            }
        }
    }
    let cblocks: Vec<(String, Vec<String>, String, String)> = blocks
        .into_iter()
        .filter(|(t, r, _, _)| !t.is_empty() && !r.is_empty())
        .collect();
    if cblocks.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                canon.entry(al.clone()).or_insert_with(|| nm.clone());
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
        people_desc.push(format!(
            "{}（性别：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if als.is_empty() {
                "无".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    let mut pairs: HashSet<String> = HashSet::new();
    let mut out: Vec<Value> = arr(cast, "edges").to_vec();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in &out {
        let ea = s(e, "a");
        let eb = s(e, "b");
        if ea.is_empty() || eb.is_empty() {
            continue;
        }
        let pair = if ea <= eb {
            format!("{ea}|{eb}")
        } else {
            format!("{eb}|{ea}")
        };
        pairs.insert(pair);
        edge_desc.push(format!("{}-{}-{}", ea, s(e, "rel"), eb));
    }
    let app_in = |text: &str, nm: &str| -> bool { name_hits(text, nm, &names_of, &canon_list) };
    let card_lines: Vec<String> = cblocks
        .iter()
        .map(|(t, rs, g, ag)| {
            format!(
                "## {}（性别：{}，年龄：{}）\n  关系：{}",
                t,
                if g.is_empty() { "？" } else { g },
                if ag.is_empty() { "？" } else { ag },
                rs.join("；")
            )
        })
        .collect();
    let edges_txt = if edge_desc.is_empty() {
        "（无）".to_string()
    } else {
        edge_desc.join("\n")
    };
    let mut q = CARD_REL_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edges_txt)
        .replace("__CARD__", &card_lines.join("\n"));
    q.push_str(&format!("\n{REL_PRIMARY_RULES}"));
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 16384, 0.1, model, opts) else {
        return (String::new(), cast.clone());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (String::new(), cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (String::new(), cast.clone());
    }
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for item in d
        .get("补")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        if !item.is_object() {
            continue;
        }
        let raw_a = s(&item, "甲").trim().to_string();
        let raw_b = s(&item, "乙").trim().to_string();
        let a_nm = canon.get(&raw_a).cloned().unwrap_or_default();
        let b_nm = canon.get(&raw_b).cloned().unwrap_or_default();
        if a_nm.is_empty() || b_nm.is_empty() || a_nm == b_nm {
            skipped.push(format!("{raw_a}-{raw_b} 不在人物表里"));
            continue;
        }
        let rel: String = s(&item, "关系").trim().chars().take(6).collect();
        if rel.is_empty() {
            skipped.push(format!("{a_nm}-{b_nm} 没写关系词"));
            continue;
        }
        let pair = if a_nm <= b_nm {
            format!("{a_nm}|{b_nm}")
        } else {
            format!("{b_nm}|{a_nm}")
        };
        if pairs.contains(&pair) {
            continue;
        }
        let ground = cblocks.iter().any(|(t, rs, _, _)| {
            let hay = format!("{} {}", t, rs.join(" "));
            app_in(&hay, &a_nm) && app_in(&hay, &b_nm)
        });
        if !ground {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 卡上关系行里没同时写到两人"));
            continue;
        }
        let quote = s(&item, "依据").trim().to_string();
        if quote.is_empty() || !_cast_cue_ok(card_txt, &quote) {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不是卡上原话"));
            continue;
        }
        let ar0 = clean_role_label(&s(&item, "甲是"), &a_nm);
        let br0 = clean_role_label(&s(&item, "乙是"), &b_nm);
        let ar = if ar0 == a_nm || ar0 == b_nm {
            String::new()
        } else {
            ar0
        };
        let br = if br0 == a_nm || br0 == b_nm {
            String::new()
        } else {
            br0
        };
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            skipped.push(format!("{a_nm}-{rel}-{b_nm} 性别/角色对不上"));
            continue;
        }
        out.push(json!({
            "a": a_nm, "ar": ar, "rel": rel,
            "b": b_nm, "br": br, "aa": [], "ba": [],
            "n": 1, "cues": [],
            "layer": norm_layer(item.get("layer")),
        }));
        pairs.insert(pair);
        added.push(format!("{}-{}-{}", a_nm, rel, b_nm));
    }
    if added.is_empty() {
        if skipped.is_empty() {
            return (String::new(), cast.clone());
        }
        return (
            format!(
                "卡关系整理：模型提的 {} 条没过校验（{}）",
                skipped.len(),
                skipped
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("；")
            ),
            cast.clone(),
        );
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(out));
    let mut note = format!("卡关系整理补 {} 条（{}）", added.len(), added.join("；"));
    if !skipped.is_empty() {
        note += &format!(
            "；另有 {} 条没过（{}）",
            skipped.len(),
            skipped
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    (note, Value::Object(res))
}

pub(super) const REL_FILL_Q: &str = "你在核对小说《__FNAME__》人物表里缺的关系。下面给了【人物表】【已有关系】【候选人物对】——每个候选对都附了一段同时提到这两个人的原文。\n\
任务：逐对判断原文里有没有**直接**明确写出这两个人的关系。有就给出关系三要素，没有就标\"有\":false。\n\
硬规则：\n\
1. 只判直接关系；原文没有直接写这两个人的关系就判 false；不要通过中间人推导（A是B的亲戚、B是C的亲戚，不要推A和C），不要因为同住/同姓/一起吃饭就补关系。\n\
2. 甲、乙只能是候选对里的标准名；原文用别称/称呼（如母亲、弟弟、闺女、表哥、小满）时对到标准名。\n\
3. 有关系的「依据」必须逐字抄原文段落里的一句（4～40字），这句里要同时出现这两个人的名字或别称；抄不出来就判 false。\n\
4. 关系不超过6字（父子/父女/母子/母女/夫妻/兄弟/姐妹/姐弟/兄妹/祖孙/叔侄/伯侄/堂兄弟/堂姐妹/堂兄妹/表兄弟/师生/同学/同事/朋友等）；甲是/乙是要跟关系词和人物性别对得上；方向按甲左乙右（父女=甲父亲男、乙女儿女；母女=甲母亲女、乙女儿女；母子=甲母亲女、乙儿子男；兄妹=甲兄男、乙妹女；姐弟=甲姐女、乙弟男）；两端同性或角色/方向对不上就不写，绝不能把两个女性写成父女/父子或把女儿写前面、父亲写后面。\n\
5. 每个候选对都要给一条结果，不能漏；没有关系的标 false。甲、乙要原样用候选对里给的标准名；本批有几对就必须有对应条数的结果。\n\
6. 原文里出现「叫/喊/称呼 + 亲属称谓」算直接关系：如「小陈对小晴说：丫头，叫外婆」→ 小晴与赵姨（外婆）是祖孙；「小满，叫爷爷」但后面纠正「该叫伯公」→ 小满对周伯是伯孙/侄孙关系（伯公），不是祖父；原文写「表哥/堂哥」的按原文写表兄弟/堂兄弟。这一条里的称谓必须能坐实是这两端本人之间的互称（上下文能确定说的就是候选对里这两个具名人物之间的关系）；文中未具名的亲属（如只写「她爸爸」「岳父」而没有名字）不得落成具名人物、不得据此建边，拿不准一律判 false。\n\
7. 「A的弟弟B留下一个儿子C」→ B 与 C 是父子/父女，不是叔侄（A 与 C 才是叔侄）；堂兄妹/表兄妹按人物表年龄写清谁兄谁姐、谁弟谁妹：年纪大的当哥/姐。\n\
只输出 JSON，第一个字符就得是 {：{\"结果\":[{\"甲\":\"\",\"乙\":\"\",\"有\":true,\"关系\":\"\",\"甲是\":\"\",\"乙是\":\"\",\"依据\":\"\"}]}。没有关系的项写 {\"甲\":\"\",\"乙\":\"\",\"有\":false}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【候选人物对与原文】\n__PAIRS__";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_role_label_handles_fullwidth_parens() {
        assert_eq!(clean_role_label("爸爸（继父）", "某人"), "继父");
        assert_eq!(clean_role_label("周伯(小周)", "周伯"), "小周");
        assert_eq!(clean_role_label("（养母）", "某人"), "养母");
        assert_eq!(clean_role_label("伯公", "伯公"), "");
    }
}
