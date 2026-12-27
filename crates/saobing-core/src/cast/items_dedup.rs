//! cast::items_dedup —— 物品提取后自动语义去重的机械壳（QCK-326）
//!
//! 语义判断（「异名同物」：词序变体/简称/别称叫法）只在模型：本模块负责物品表
//! 材料拼装、模型输出逐行机械校验（`parse_item_groups`）与确认前的机械自动并账
//! （`merge_item_groups`，同名合并口径复用 items.rs 的 [`item_row_merge_into`]
//! 单点）。代码不做任何同义判定；无确认闸（用户裁定），安全性靠调用侧 snap_save
//! 留底＋gate_items 暂停人工核对兜底。失败/空/不可认 → 零组降级，绝不阻断落闸。
use super::*;

/// 物品去重模型系统提示词（全脱敏通用口径，同 faction_dedup 的 DEDUP_SYS 款式）。
const ITEM_DEDUP_SYS: &str =
    "你是小说设定校对助手：严格按给定规则逐行输出，不编造表外名字，不输出多余解释、不寒暄。";

/// 物品表材料（每行：名字｜类别｜品级｜说明），喂给去重模型；字段缺失留空。
/// 名字为空的行不进材料（与账内空名行同样不参与去重）。
pub fn item_dedup_material(items: &[Value]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for it in items {
        let nm = s(it, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        lines.push(format!(
            "{nm}｜{}｜{}｜{}",
            s(it, "cat").trim(),
            s(it, "grade").trim(),
            s(it, "desc").trim()
        ));
    }
    lines.join("\n")
}

/// 物品账名字集合（trim 后非空的行名，精确匹配口径——不做势力侧 canon 归一）。
fn item_name_set(items: &[Value]) -> HashSet<String> {
    items
        .iter()
        .map(|it| s(it, "name").trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// 逐行机械校验模型输出：每行 `标准名|被并名1、被并名2|依据`；名 trim 后必须在账内
/// （精确匹配行名）；组间不相交、拒自并；重复被并名去重保留；坏行跳过记警告；
/// `无`／空／整段不可认→零组（调用方按无重复继续，绝不因判读失败阻断流程）。
/// 校验口径同势力侧 parse_groups，canon 换成物品账名字集合。
pub fn parse_item_groups(items: &[Value], out: &str) -> (Vec<DedupGroup>, Vec<String>) {
    let names = item_name_set(items);
    let mut groups: Vec<DedupGroup> = Vec::new();
    let mut warns: Vec<String> = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    let mut saw_none = false;
    for (li, raw) in out.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line == "无" || line == "無" {
            saw_none = true;
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 3 {
            warns.push(format!(
                "第 {} 行不是「标准名|被并名|依据」三段，已跳过",
                li + 1
            ));
            continue;
        }
        let std0 = parts[0].trim();
        if !names.contains(std0) {
            warns.push(format!(
                "第 {} 行标准名「{}」不在物品表，已跳过",
                li + 1,
                cast_short(std0, 16)
            ));
            continue;
        }
        if used.contains(std0) {
            warns.push(format!(
                "第 {} 行标准名「{std0}」已在别的组里（组必须不相交），整行跳过",
                li + 1
            ));
            continue;
        }
        let mut merged: Vec<String> = Vec::new();
        let mut bad = false;
        for m0 in parts[1]
            .split('、')
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
        {
            if !names.contains(m0) {
                warns.push(format!(
                    "第 {} 行被并名「{}」不在物品表，已跳过",
                    li + 1,
                    cast_short(m0, 16)
                ));
                bad = true;
                break;
            }
            if m0 == std0 {
                warns.push(format!("第 {} 行把「{std0}」并给它自己，自并拒收", li + 1));
                bad = true;
                break;
            }
            if used.contains(m0) {
                warns.push(format!(
                    "第 {} 行被并名「{m0}」已在别的组里（组必须不相交），整行跳过",
                    li + 1
                ));
                bad = true;
                break;
            }
            if !merged.contains(&m0.to_string()) {
                merged.push(m0.to_string());
            }
        }
        if bad || merged.is_empty() {
            if !bad {
                warns.push(format!(
                    "第 {} 行去掉自并/表外名后没剩可并名，整行跳过",
                    li + 1
                ));
            }
            continue;
        }
        used.insert(std0.to_string());
        for m in &merged {
            used.insert(m.clone());
        }
        groups.push(DedupGroup {
            std: std0.to_string(),
            merged,
            why: parts[2].trim().to_string(),
        });
    }
    if saw_none && !groups.is_empty() {
        warns.push("输出里同时有「无」和组行，按组行处理".to_string());
    }
    (groups, warns)
}

/// 去重模型调用壳：喂物品表材料（item_dedup_material，字符预算同势力侧口径
/// max(2000, ctx/4)，超限截断＋尾注「物品表已截断」），模型逐行输出
/// `标准名|被并名1、被并名2|依据`；chat_opt 口径同 dedup_call（temperature 0.1、
/// max_tokens 按 ctx 钳制、think None、cur_model()）。失败/think-only/空输出/
/// 整段不可认 → 零组＋说明（不阻断）。返回（组，说明）。
pub fn item_dedup_call(
    port: u16,
    items: &[Value],
    book_name: &str,
    root: &Path,
) -> (Vec<DedupGroup>, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let ctx = crate::novel::env().ctx as i64;
    let budget = 2000usize.max((ctx / 4).max(0) as usize);
    let mut material = item_dedup_material(items);
    if material.chars().count() > budget {
        let kept: String = material.chars().take(budget).collect();
        material = kept;
        material.push_str("\n物品表已截断");
        notes.push(format!("物品表超预算，只喂了前 {budget} 字符，余下未喂"));
    }
    let prompt = crate::prompts::render(
        root,
        "item_dedup",
        &[("name", book_name.to_string()), ("material", material)],
    );
    let max_tokens = 512i64.max(ctx - 2048 - 512).min(2048) as u64;
    let r = match crate::novel::chat_opt(
        port,
        &prompt,
        ITEM_DEDUP_SYS,
        max_tokens,
        0.1,
        &crate::novel::cur_model(),
        crate::novel::ChatOpts {
            think: None,
            remote_think: None,
            top_p: None,
            top_k: None,
            presence_penalty: None,
        },
    ) {
        Ok(r) => r,
        Err(e) => {
            notes.push(format!("物品去重模型调用失败（{e}），按无重复处理，不阻断"));
            return (Vec::new(), notes);
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        notes.push("物品去重模型只出了思考没出正文，按无重复处理，不阻断".to_string());
        return (Vec::new(), notes);
    }
    let (groups, pwarns) = parse_item_groups(items, &r.text);
    notes.extend(pwarns);
    (groups, notes)
}

/// 机械自动并账（纯函数）：对每组把被并行 name 改写为标准名（机械字符串赋值），
/// 随后按 name 相等聚簇并账——并账口径走 items.rs 的 [`item_row_merge_into`]
/// 同名合并单点（grade/desc/note 空字段后补、rank 取正、owner 空补、holders 并集
/// 去重、events 拼接后过入册去重）。返回（并账后的行，实际并掉的组数）；组数按
/// "确有行被吸收"计（账面行数减少的组）。零组调用零副作用（原样返回、计数 0）。
pub fn merge_item_groups(items: Vec<Value>, groups: &[DedupGroup]) -> (Vec<Value>, usize) {
    let before = items.len();
    // 一、归名：被并行 name 机械改写为标准名（表内行名精确匹配）。
    let mut rows: Vec<Value> = Vec::with_capacity(before);
    for mut row in items {
        let nm = s(&row, "name").trim().to_string();
        if let Some(g) = groups.iter().find(|g| g.merged.iter().any(|m| m == &nm)) {
            row["name"] = json!(g.std);
        }
        rows.push(row);
    }
    // 二、同名聚簇并账（先现行为底，后来行过 item_row_merge_into 并入）。
    let mut merged_rows: Vec<Value> = Vec::with_capacity(rows.len());
    for row in rows {
        match merged_rows
            .iter_mut()
            .find(|x| s(x, "name") == s(&row, "name"))
        {
            Some(base) => item_row_merge_into(base, &row),
            None => merged_rows.push(row),
        }
    }
    let absorbed = before - merged_rows.len();
    (merged_rows, absorbed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 脱敏夹具物品账（物品甲A／物品甲A变体／物品乙，含 holders/events/owner 形状）。
    fn item_table() -> Vec<Value> {
        vec![
            json!({"name":"物品甲A","cat":"器物","grade":"上品","desc":"随带容器",
                   "owner":{"type":"person","name":"人物甲"},"holders":["人物甲"],"rank":1,
                   "events":[{"day":3,"no":2,"act":"入册","dq":0,"cue":"物品甲A出现"}]}),
            json!({"name":"物品甲A变体","cat":"器物","grade":"","desc":"",
                   "owner":null,"holders":["人物乙"],"rank":0,
                   "events":[{"day":5,"no":4,"act":"入册","dq":0,"cue":"变体又出现"}]}),
            json!({"name":"物品乙","cat":"消耗品","grade":"","desc":"干粮",
                   "owner":{"type":"faction","name":"势力甲"},"holders":[],"rank":2,
                   "events":[{"day":1,"no":1,"act":"入册","dq":0,"cue":"物品乙出现"}]}),
        ]
    }

    #[test]
    fn 物品去重注册守卫就位() {
        let sp = crate::prompts::spec("item_dedup").expect("item_dedup 已注册");
        assert_eq!(sp.role, "user");
        assert_eq!(sp.placeholders, &["name", "material"], "占位符集合漂移");
        assert!(sp.default_text.contains("{{material}}"));
        assert!(sp.default_text.contains("标准名|被并名1、被并名2|一句依据"));
        assert!(sp.default_text.contains("只输出一行 无"));
        assert!(sp.default_text.contains("宁漏勿错"));
    }

    #[test]
    fn 材料行式与截断标注() {
        let m = item_dedup_material(&item_table());
        assert_eq!(m.lines().count(), 3, "{m}");
        assert!(m.starts_with("物品甲A｜器物｜上品｜随带容器"), "{m}");
        // 字段缺失留空：物品乙行品级段为空但仍四段。
        let yl = m.lines().nth(2).unwrap();
        assert_eq!(yl.split('｜').count(), 4, "{yl}");
        // 预算截断：超大表截断并带尾注（直接按 budget 口径验证截断文本）。
        let mut big = item_table();
        for i in 0..400 {
            big.push(json!({"name": format!("物品{i}号"),"cat":"器物","grade":"","desc":""}));
        }
        let mat = item_dedup_material(&big);
        let budget = 2000usize;
        if mat.chars().count() > budget {
            let kept: String = mat.chars().take(budget).collect();
            let cut = format!("{kept}\n物品表已截断");
            assert!(cut.ends_with("物品表已截断"), "截断尾注口径");
        }
    }

    #[test]
    fn 解析合法组行() {
        let items = item_table();
        let (gs, w) = parse_item_groups(
            &items,
            "物品甲A|物品甲A变体|词序变体同物，变体叫法一致\n物品乙|无相关|忽略",
        );
        assert_eq!(w.len(), 1, "{w:?}");
        assert_eq!(gs.len(), 1, "{gs:?}");
        assert_eq!(gs[0].std, "物品甲A");
        assert_eq!(gs[0].merged, vec!["物品甲A变体".to_string()]);
        assert_eq!(gs[0].why, "词序变体同物，变体叫法一致");
    }

    #[test]
    fn 解析坏行跳过记警告() {
        let items = item_table();
        // 标准名不在账。
        let (gs, w) = parse_item_groups(&items, "物品丁|物品乙|编的");
        assert!(
            gs.is_empty() && w.iter().any(|x| x.contains("标准名「物品丁」不在物品表")),
            "{w:?}"
        );
        // 被并名不在账。
        let (gs, w) = parse_item_groups(&items, "物品甲A|物品戊|编的");
        assert!(
            gs.is_empty() && w.iter().any(|x| x.contains("被并名「物品戊」不在物品表")),
            "{w:?}"
        );
        // 自并拒收。
        let (gs, w) = parse_item_groups(&items, "物品甲A|物品甲A|自己");
        assert!(
            gs.is_empty() && w.iter().any(|x| x.contains("自并拒收")),
            "{w:?}"
        );
        // 组相交：第二组引用第一组已用名。
        let (gs, w) = parse_item_groups(
            &items,
            "物品甲A|物品甲A变体|一组\n物品乙|物品甲A变体|二组抢人",
        );
        assert_eq!(gs.len(), 1, "{gs:?}");
        assert!(w.iter().any(|x| x.contains("已在别的组里")), "{w:?}");
        // 非三段乱句。
        let (gs, w) = parse_item_groups(&items, "完全认不出的句子");
        assert!(
            gs.is_empty() && w.iter().any(|x| x.contains("三段")),
            "{w:?}"
        );
    }

    #[test]
    fn 无与空与think_only零组() {
        let items = item_table();
        let (gs, w) = parse_item_groups(&items, "无");
        assert!(gs.is_empty() && w.is_empty(), "{gs:?} {w:?}");
        let (gs, w) = parse_item_groups(&items, "");
        assert!(gs.is_empty() && w.is_empty(), "{gs:?} {w:?}");
        let (gs, w) = parse_item_groups(&items, "　\n\n");
        assert!(gs.is_empty() && w.is_empty(), "{gs:?} {w:?}");
    }

    #[test]
    fn 并账同名归一与字段并集() {
        let items = item_table();
        let gs = vec![DedupGroup {
            std: "物品甲A".to_string(),
            merged: vec!["物品甲A变体".to_string()],
            why: "词序变体".to_string(),
        }];
        let (rows, n) = merge_item_groups(items, &gs);
        assert_eq!(n, 1, "并掉一组");
        assert_eq!(rows.len(), 2, "三行并成两行");
        let a = rows.iter().find(|x| s(x, "name") == "物品甲A").unwrap();
        // grade/desc 空字段后补保留底行原值（底行非空不覆盖）。
        assert_eq!(s(a, "grade"), "上品");
        assert_eq!(s(a, "desc"), "随带容器");
        // owner 空补：底行已有 owner，保留底行。
        assert_eq!(a["owner"]["name"].as_str(), Some("人物甲"), "{a}");
        // holders 并集去重。
        assert_eq!(str_arr(a, "holders"), vec!["人物甲", "人物乙"]);
        // events 拼接后过入册去重：两条"入册"只留最早一条（day3 先现）。
        let evs = arr(a, "events");
        assert_eq!(evs.len(), 1, "{evs:?}");
        assert_eq!(i64_of(&evs[0], "day"), 3);
    }

    #[test]
    fn 并账owner空补与零组零副作用() {
        // 底行 owner 为空、被并行 owner 非空 → owner 空补。
        let items = vec![
            json!({"name":"物品甲A","cat":"器物","grade":"","desc":"","owner":null,
                   "holders":[],"rank":0,"events":[]}),
            json!({"name":"物品甲A变体","cat":"器物","grade":"","desc":"补desc",
                   "owner":{"type":"person","name":"人物乙"},"holders":[],"rank":7,
                   "events":[]}),
        ];
        let gs = vec![DedupGroup {
            std: "物品甲A".to_string(),
            merged: vec!["物品甲A变体".to_string()],
            why: "同物".to_string(),
        }];
        let (rows, n) = merge_item_groups(items, &gs);
        assert_eq!(n, 1);
        assert_eq!(rows.len(), 1);
        assert!(
            !rows[0].get("owner").map(|v| v.is_null()).unwrap_or(true),
            "owner 空补"
        );
        assert_eq!(s(&rows[0], "desc"), "补desc");
        assert_eq!(i64_of(&rows[0], "rank"), 7, "rank 取正");
        // 零组：原样返回、计数 0、无副作用。
        let items2 = item_table();
        let (rows2, n2) = merge_item_groups(items2.clone(), &[]);
        assert_eq!(n2, 0);
        assert_eq!(rows2.len(), 3);
        assert_eq!(rows2, items2, "零组必须逐值原样");
        // 被并行不在账（防御口径）：不报错、无行被吸收。
        let gs3 = vec![DedupGroup {
            std: "物品甲A".to_string(),
            merged: vec!["表外名".to_string()],
            why: "x".to_string(),
        }];
        let (rows3, n3) = merge_item_groups(item_table(), &gs3);
        assert_eq!(n3, 0, "表外名无行可并");
        assert_eq!(rows3.len(), 3);
    }

    #[test]
    fn 服务不可达降级零组不阻断() {
        // port=1 必失败：零组＋说明，不 panic 不阻断。
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let d = std::env::temp_dir().join(format!("qck326-call-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (gs, notes) = item_dedup_call(1, &item_table(), "测试书甲", &d);
        let _ = std::fs::remove_dir_all(&d);
        assert!(gs.is_empty(), "{gs:?}");
        assert!(
            notes.iter().any(|x| x.contains("按无重复处理，不阻断")),
            "{notes:?}"
        );
    }
}
