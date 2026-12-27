//! cast::faction_dedup —— 势力语义去重的机械壳（CHG-033 T-001）
//!
//! 语义判断（「异名同势力」）只在模型：本模块负责提示词材料拼装、模型输出逐行
//! 机械校验（`parse_groups`）、未决提案文件读写（pending）、确认后的机械合并应用
//! （含物品归属名回刷）、解绑归属与状态查询。代码不做任何同义判定。
//! pending 文件与势力表同目录（`<人物表目录>/势力/faction_dedup_pending.json`），
//! 独立文件：cast/faction/items 的 load 都不读它；kind 字段机械判别。
use super::*;

/// 未决去重提案文件名（势力表同目录）。
pub const FAC_DEDUP_PENDING_FILE: &str = "faction_dedup_pending.json";
/// pending 文件形状判别值。
pub const FAC_DEDUP_PENDING_KIND: &str = "faction_dedup_pending";

/// 一组疑似「异名同势力」：std＝保留的标准行名，merged＝将被并入的行名（均已过 canon），
/// why＝模型给的一句依据。
#[derive(Clone, Debug, PartialEq)]
pub struct DedupGroup {
    pub std: String,
    pub merged: Vec<String>,
    pub why: String,
}

impl DedupGroup {
    fn to_json(&self) -> Value {
        json!({"std": self.std, "merged": self.merged, "why": self.why})
    }
}

fn group_from_json(v: &Value) -> Option<DedupGroup> {
    let std = s(v, "std").trim().to_string();
    if std.is_empty() {
        return None;
    }
    Some(DedupGroup {
        std,
        merged: str_arr(v, "merged")
            .iter()
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        why: s(v, "why"),
    })
}

// ---------------------------------------------------------------- pending 文件

/// pending 文件路径：势力表文件同目录（store 根＝书目录，一书一份，不跨书串）。
pub fn pending_file(cast_fn: &Path) -> PathBuf {
    faction_file(cast_fn)
        .parent()
        .map(|p| p.join(FAC_DEDUP_PENDING_FILE))
        .unwrap_or_else(|| PathBuf::from(FAC_DEDUP_PENDING_FILE))
}

/// 读 pending：不存在／kind 不对→None（kind 坏了按没有处理，绝不阻断读表）。
pub fn pending_load(cast_fn: &Path) -> Option<Value> {
    let v = load_file(&pending_file(cast_fn))?;
    if s(&v, "kind") != FAC_DEDUP_PENDING_KIND {
        return None;
    }
    Some(v)
}

/// 写 pending：`new_people`＝导入场景按未合并表算好的归属人表（可空＝手动场景）。
pub fn pending_write(
    cast_fn: &Path,
    groups: &[DedupGroup],
    new_people: Option<&Value>,
) -> Result<(), String> {
    let v = json!({
        "kind": FAC_DEDUP_PENDING_KIND,
        "groups": groups.iter().map(|g| g.to_json()).collect::<Vec<_>>(),
        "new_people": new_people.cloned().unwrap_or(Value::Null),
        "ts": now_ts(),
    });
    pretty_write(&pending_file(cast_fn), &v)
}

/// 清 pending：文件不在＝成功（幂等）。
pub fn pending_clear(cast_fn: &Path) -> Result<(), String> {
    match std::fs::remove_file(pending_file(cast_fn)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("去重提案文件删不掉：{e}")),
    }
}

// ---------------------------------------------------------------- 解析与校验

/// 逐行机械校验模型输出：每行 `标准名|被并名1、被并名2|依据`；名 trim 后过
/// [`faction_canon`] 归一，必须仍在表内；组间不相交、拒自并；坏行跳过记警告；
/// `无`／空／整段不可认→零组（调用方按无重复继续，绝不因判读失败阻断流程）。
pub fn parse_groups(out: &str, facs: &Value) -> (Vec<DedupGroup>, Vec<String>) {
    let canon = faction_canon(facs);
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
        let Some(std) = canon.get(std0).cloned() else {
            warns.push(format!(
                "第 {} 行标准名「{}」不在势力表（标准名/别称），已跳过",
                li + 1,
                cast_short(std0, 16)
            ));
            continue;
        };
        if used.contains(&std) {
            warns.push(format!(
                "第 {} 行标准名「{std}」已在别的组里（组必须不相交），整行跳过",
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
            let Some(m) = canon.get(m0).cloned() else {
                warns.push(format!(
                    "第 {} 行被并名「{}」不在势力表（标准名/别称），已跳过",
                    li + 1,
                    cast_short(m0, 16)
                ));
                bad = true;
                break;
            };
            if m == std {
                warns.push(format!("第 {} 行把「{std}」并给它自己，自并拒收", li + 1));
                bad = true;
                break;
            }
            if used.contains(&m) {
                warns.push(format!(
                    "第 {} 行被并名「{m}」已在别的组里（组必须不相交），整行跳过",
                    li + 1
                ));
                bad = true;
                break;
            }
            if !merged.contains(&m) {
                merged.push(m);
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
        used.insert(std.clone());
        for m in &merged {
            used.insert(m.clone());
        }
        groups.push(DedupGroup {
            std,
            merged,
            why: parts[2].trim().to_string(),
        });
    }
    if saw_none && !groups.is_empty() {
        warns.push("输出里同时有「无」和组行，按组行处理".to_string());
    }
    (groups, warns)
}

/// 势力表材料（每行：标准名｜别称｜类型｜上级｜描述），喂给去重模型。
pub fn dedup_material(facs: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for f in arr(facs, "factions") {
        let nm = s(f, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        lines.push(format!(
            "{nm}｜{}｜{}｜{}｜{}",
            str_arr(f, "aliases").join("、"),
            s(f, "type").trim(),
            s(f, "parent").trim(),
            s(f, "desc").trim()
        ));
    }
    lines.join("\n")
}

/// 去重模型系统提示词（全脱敏通用口径）：逐行输出，不 JSON。
const DEDUP_SYS: &str =
    "你是小说设定校对助手：严格按给定规则逐行输出，不编造表外名字，不输出多余解释、不寒暄。";

/// 去重模型调用壳：提示词经 prompts.rs 注册表取（运行时覆盖＋缺占位符回退内置）；
/// chat_opt temperature 0.1，max_tokens 2048 起按 ctx 钳制；失败/think-only/空输出
/// →零组＋核对说明（不阻断）。返回（组，说明）。
pub fn dedup_call(
    port: u16,
    facs: &Value,
    book_name: &str,
    root: &Path,
) -> (Vec<DedupGroup>, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let prompt = crate::prompts::render(
        root,
        "faction_dedup",
        &[
            ("name", book_name.to_string()),
            ("material", dedup_material(facs)),
        ],
    );
    let ctx = crate::novel::env().ctx as i64;
    let max_tokens = 512i64.max(ctx - 2048 - 512).min(2048) as u64;
    let r = match crate::novel::chat_opt(
        port,
        &prompt,
        DEDUP_SYS,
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
            notes.push(format!("去重模型调用失败（{e}），按无重复处理，不阻断"));
            return (Vec::new(), notes);
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        notes.push("去重模型只出了思考没出正文，按无重复处理，不阻断".to_string());
        return (Vec::new(), notes);
    }
    let (groups, pwarns) = parse_groups(&r.text, facs);
    notes.extend(pwarns);
    (groups, notes)
}

// ---------------------------------------------------------------- 状态与解绑

/// 人物表是否已有归属绑定：任何人 affil 事件数组非空＝已绑（REQ-004 未绑闸判据）。
pub fn dedup_bound(cast: &Value) -> bool {
    arr(cast, "people")
        .iter()
        .any(|p| !affil_events(p).is_empty())
}

/// 状态查询（读盘）：bound／势力行数／pending 提案组与新人物是否随附。
/// GUI 按钮入口与徽标都用它；无表＝fac_exists false、pending 无＝has_pending false。
pub fn dedup_state(cast_fn: &Path) -> Value {
    let cast = load_file(cast_fn).unwrap_or_else(|| json!({"people": []}));
    let (facs, _) = faction_load(cast_fn);
    let fac_n = arr(&facs, "factions")
        .iter()
        .filter(|f| !s(f, "name").trim().is_empty())
        .count();
    let pending = pending_load(cast_fn);
    let groups: Vec<Value> = pending
        .as_ref()
        .map(|p| arr(p, "groups").to_vec())
        .unwrap_or_default();
    let np = pending
        .as_ref()
        .and_then(|p| p.get("new_people").cloned())
        .filter(|v| v.is_array());
    let new_people_rows: Option<&Vec<Value>> = np.as_ref().and_then(Value::as_array);
    let new_people_n = new_people_rows.map(|v| v.len()).unwrap_or(0);
    json!({
        "bound": dedup_bound(&cast),
        "fac_n": fac_n,
        "fac_exists": faction_file(cast_fn).is_file(),
        "has_pending": pending.is_some(),
        "groups": groups,
        "new_people_n": new_people_n,
    })
}

/// 清空人物表全部归属事件（机械，不猜语义），走 snap＋save 自动留底。
/// 返回 (成功?, 清掉的事件数或失败原因)。
pub fn unbind_all(cast_fn: &Path) -> (bool, String) {
    let Some(mut cast) = load_file(cast_fn) else {
        return (false, "人物表文件读不到，没解绑".to_string());
    };
    let mut n = 0usize;
    if let Some(rows) = cast.get_mut("people").and_then(Value::as_array_mut) {
        for p in rows.iter_mut() {
            if let Some(o) = p.as_object_mut() {
                if let Some(old) = o.remove("affil") {
                    n += old.as_array().map(|a| a.len()).unwrap_or(0);
                }
            }
        }
    }
    let (ok, m, _) = snap_save(cast_fn, "势力去重解绑前自动留底");
    if !ok {
        return (false, format!("解绑前留底失败：{m}"));
    }
    if let Err(e) = save_file(cast_fn, &cast) {
        return (false, format!("人物表没保存成：{e}"));
    }
    (true, format!("已清空 {n} 条归属事件（改动前已自动留底）"))
}

// ---------------------------------------------------------------- 确认合并应用

/// 确认弹框点〔合并所选〕／〔全部拒绝〕后的机械应用（REQ-003）。
/// approved＝pending.groups 的下标；reject_all＝原表照落不合并。
/// 合并：被并行整行并进标准行（merge_faction_row＋被并行名并入别称＋描述去重拼接），
/// parent/fedges 过 [`faction_validate`] 归一判重；物品 owner.faction 名过新 canon 回刷；
/// pending.new_people（导入场景）经 [`cast_save_faction_payload`] 落人物表；清 pending。
/// 确认前不落任何合并；表被手改导致组名不在表内的组跳过并说明。
pub fn apply_dedup(cast_fn: &Path, approved: &[usize], reject_all: bool) -> (bool, String) {
    let Some(pending) = pending_load(cast_fn) else {
        return (false, "没有待确认的势力去重提案".to_string());
    };
    let groups: Vec<DedupGroup> = arr(&pending, "groups")
        .iter()
        .filter_map(group_from_json)
        .collect();
    let new_people = pending.get("new_people").filter(|v| v.is_array()).cloned();
    let (mut facs, _) = faction_load(cast_fn);
    let mut notes: Vec<String> = Vec::new();
    let mut merged_n = 0usize;
    if !reject_all {
        let mut rows: Vec<Value> = arr(&facs, "factions").to_vec();
        let mut drop: HashSet<usize> = HashSet::new();
        for &gi in approved {
            let Some(g) = groups.get(gi) else {
                notes.push(format!("第 {} 组提案已失效（表被改过），跳过", gi + 1));
                continue;
            };
            let canon = faction_canon(&json!({"factions": rows.clone()}));
            let Some(std) = canon.get(&g.std).cloned() else {
                notes.push(format!("组「{}」的标准名已不在势力表，跳过", g.std));
                continue;
            };
            let Some(si) = rows.iter().position(|r| s(r, "name") == std) else {
                continue;
            };
            if drop.contains(&si) {
                notes.push(format!("组「{std}」的目标行已被别的组并掉，跳过"));
                continue;
            }
            let mut ok_g = true;
            let mut msi: Vec<usize> = Vec::new();
            for m0 in &g.merged {
                let Some(mn) = canon.get(m0).cloned() else {
                    notes.push(format!("组「{std}」的被并名「{m0}」已不在势力表，整组跳过"));
                    ok_g = false;
                    break;
                };
                let Some(mi) = rows.iter().position(|r| s(r, "name") == mn) else {
                    ok_g = false;
                    break;
                };
                if mi == si || drop.contains(&mi) || msi.contains(&mi) {
                    continue;
                }
                msi.push(mi);
            }
            if !ok_g {
                continue;
            }
            for &mi in &msi {
                let add = rows[mi].clone();
                let base_desc = s(&rows[si], "desc").trim().to_string();
                let add_desc = s(&add, "desc").trim().to_string();
                merge_faction_row(&mut rows[si], &add);
                let mn = s(&add, "name");
                // 被并行的行名并入标准行别称列（canon 自动映射旧名→标准名，
                // 人物 affil/物品 owner 的旧名由此归一，不受别称 8 条上限截断）。
                let mut als = str_arr(&rows[si], "aliases");
                for cand in std::iter::once(mn.clone()) {
                    if !als.iter().any(|a| a == &cand) {
                        als.push(cand);
                    }
                }
                for a in str_arr(&add, "aliases") {
                    if !als.contains(&a) {
                        als.push(a);
                    }
                }
                rows[si]["aliases"] = json!(als);
                if !add_desc.is_empty() && !base_desc.contains(&add_desc) {
                    rows[si]["desc"] = json!(if base_desc.is_empty() {
                        add_desc
                    } else {
                        format!("{base_desc}；{add_desc}")
                    });
                }
                drop.insert(mi);
            }
            merged_n += 1;
        }
        if !drop.is_empty() {
            rows = rows
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !drop.contains(i))
                .map(|(_, r)| r)
                .collect();
        }
        facs["factions"] = json!(rows);
        let (vf, vw) = faction_validate(&facs);
        facs = vf;
        for w in vw.iter().take(4) {
            notes.push(format!("势力表机械修正：{w}"));
        }
    }
    // 物品 owner 名过新 canon 回刷（items_load→改→items_save，计数进说明）。
    let mut item_n = 0usize;
    let (mut items, _) = items_load(cast_fn);
    if items.get("items").and_then(Value::as_array).is_some() {
        let canon = faction_canon(&facs);
        if let Some(rows) = items.get_mut("items").and_then(Value::as_array_mut) {
            for it in rows.iter_mut() {
                let is_fac = it
                    .get("owner")
                    .filter(|o| o.is_object())
                    .map(|o| matches!(s(o, "type").as_str(), "faction" | "势力"))
                    .unwrap_or(false);
                if !is_fac {
                    continue;
                }
                let nm = it
                    .get("owner")
                    .and_then(|o| o.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if nm.is_empty() {
                    continue;
                }
                if let Some(std2) = canon.get(&nm) {
                    if *std2 != nm {
                        if let Some(o) = it.get_mut("owner").and_then(Value::as_object_mut) {
                            o.insert("name".into(), json!(std2));
                            item_n += 1;
                        }
                    }
                }
            }
        }
        if item_n > 0 {
            if let Err(e) = items_save(cast_fn, &items) {
                return (false, format!("物品归属回刷落盘失败：{e}"));
            }
        }
    }
    let affil_n = new_people
        .as_ref()
        .and_then(Value::as_array)
        .map(|rows| rows.iter().flat_map(|p| affil_events(p)).count())
        .unwrap_or(0);
    if reject_all {
        // 全部拒绝＝原表＋pending.new_people 照落＋清 pending。
        if let Some(np) = &new_people {
            let Some(mut cast) = load_file(cast_fn) else {
                return (false, "人物表文件读不到，去重拒绝结果没落盘".to_string());
            };
            cast["people"] = np.clone();
            let (ok, msgs) = cast_save_faction_payload(cast_fn, &cast, &facs);
            if !ok {
                return (false, msgs.join("；"));
            }
        }
        if let Err(e) = pending_clear(cast_fn) {
            return (false, e);
        }
        return (
            true,
            format!("已拒绝全部去重组，归属照原表落盘 {affil_n} 条，提案清除"),
        );
    }
    // 应用合并后落盘：有人物载荷走 cast_save_faction_payload（双留底＋affil canon 同步＋union）；
    // 手动场景（无 new_people）只落势力表（改前自动留底）。
    if let Some(np) = &new_people {
        let Some(mut cast) = load_file(cast_fn) else {
            return (false, "人物表文件读不到，去重合并没落盘".to_string());
        };
        cast["people"] = np.clone();
        let (ok, msgs) = cast_save_faction_payload(cast_fn, &cast, &facs);
        if !ok {
            return (false, msgs.join("；"));
        }
        for m in msgs.iter().take(4) {
            notes.push(m.clone());
        }
    } else if merged_n > 0 {
        let ffp = faction_file(cast_fn);
        if ffp.is_file() {
            let (ok, m, _) = snap_save(&ffp, "势力去重合并前自动留底");
            if !ok {
                return (false, format!("势力表改动前留底失败：{m}"));
            }
        }
        if let Err(e) = faction_save(cast_fn, &facs) {
            return (false, format!("势力表落盘失败：{e}"));
        }
    }
    if let Err(e) = pending_clear(cast_fn) {
        return (false, e);
    }
    notes.insert(
        0,
        format!(
            "去重合并：并了 {merged_n} 组，物品归属回刷 {item_n} 处，归属事件落盘 {affil_n} 条"
        ),
    );
    (true, notes.join("；"))
}

// ---------------------------------------------------------------- 单测（全脱敏夹具）

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("chg033-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fac_table() -> Value {
        json!({
            "kind": "factions",
            "factions": [
                {"name": "势力甲", "aliases": ["甲门"], "type": "门派", "parent": "", "desc": "东方大派", "n": 3, "cues": [], "src": "推断"},
                {"name": "势力乙", "aliases": [], "type": "门派", "parent": "", "desc": "即势力甲的别称分支", "n": 1, "cues": [], "src": "推断"},
                {"name": "势力丙", "aliases": [], "type": "家族", "parent": "势力乙", "desc": "依附分支", "n": 1, "cues": [], "src": "推断"},
            ],
            "fedges": [
                {"a": "势力甲", "b": "势力丙", "rel": "统属", "cues": []},
                {"a": "势力乙", "b": "势力丙", "rel": "统属", "cues": []}
            ],
            "note": ""
        })
    }

    fn cast_file_with(d: &Path, people: Vec<Value>) -> PathBuf {
        let fp = d.join("表一.json");
        let cast = json!({"kind": "people", "book": "测试书甲", "key": "k", "title": "测试书甲", "people": people, "edges": []});
        pretty_write(&fp, &cast).unwrap();
        std::fs::create_dir_all(fp.parent().unwrap()).unwrap();
        fp
    }

    #[test]
    fn 解析合法组与无输出() {
        let facs = fac_table();
        let (g, w) = parse_groups("势力甲|势力乙|同一门派不同称\n无", &facs);
        assert_eq!(g.len(), 1, "{g:?}");
        assert_eq!(g[0].std, "势力甲");
        assert_eq!(g[0].merged, vec!["势力乙".to_string()]);
        assert!(
            w.iter().any(|x| x.contains("无") || x.contains("组行")),
            "{w:?}"
        );
        let (g0, w0) = parse_groups("无", &facs);
        assert!(g0.is_empty() && w0.is_empty(), "{g0:?} {w0:?}");
        let (gx, wx) = parse_groups("完全认不出的句子", &facs);
        assert!(gx.is_empty() && !wx.is_empty(), "{gx:?} {wx:?}");
    }

    #[test]
    fn 解析表外名相交组自并坏行全拒() {
        let facs = fac_table();
        // 表外标准名
        let (g, w) = parse_groups("势力丁|势力乙|编的", &facs);
        assert!(
            g.is_empty() && w.iter().any(|x| x.contains("不在势力表")),
            "{g:?} {w:?}"
        );
        // 坏行（两段）
        let (g, w) = parse_groups("势力甲|势力乙", &facs);
        assert!(
            g.is_empty() && w.iter().any(|x| x.contains("三段")),
            "{g:?} {w:?}"
        );
        // 自并
        let (g, w) = parse_groups("势力甲|势力甲|自己并自己", &facs);
        assert!(
            g.is_empty() && w.iter().any(|x| x.contains("自并")),
            "{g:?} {w:?}"
        );
        // 组间相交
        let (g, w) = parse_groups("势力甲|势力乙|一组\n势力丙|势力乙|二组", &facs);
        assert_eq!(g.len(), 1, "只收第一组：{g:?}");
        assert!(w.iter().any(|x| x.contains("不相交")), "{w:?}");
        // 别称入 canon 可用
        let (g, _w) = parse_groups("甲门|势力乙|别称起头", &facs);
        assert_eq!(g.first().map(|x| x.std.as_str()), Some("势力甲"), "{g:?}");
    }

    #[test]
    fn pending读写与kind判别与不串表() {
        let d = tmp_dir("pending");
        let fp = cast_file_with(
            &d,
            vec![json!({"name": "人物甲", "aliases": [], "kinds": []})],
        );
        assert!(pending_load(&fp).is_none());
        let g = vec![DedupGroup {
            std: "势力甲".into(),
            merged: vec!["势力乙".into()],
            why: "同派".into(),
        }];
        pending_write(&fp, &g, Some(&json!([{"name": "人物甲", "affil": []}]))).unwrap();
        let p = pending_load(&fp).expect("pending 可读");
        assert_eq!(p["kind"], FAC_DEDUP_PENDING_KIND);
        assert_eq!(arr(&p, "groups").len(), 1);
        // 势力表 load 不读 pending（独立文件）
        let _ = faction_file(&fp);
        std::fs::create_dir_all(faction_file(&fp).parent().unwrap()).unwrap();
        faction_save(&fp, &fac_table()).unwrap();
        let (facs, _) = faction_load(&fp);
        assert_eq!(arr(&facs, "factions").len(), 3, "pending 不得混进势力表");
        pending_clear(&fp).unwrap();
        assert!(pending_load(&fp).is_none());
        pending_clear(&fp).unwrap(); // 幂等
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 合并应用含别称并入与物品回刷与级联归一() {
        let d = tmp_dir("apply");
        let fp = cast_file_with(
            &d,
            vec![
                json!({"name": "人物甲", "aliases": [], "kinds": [], "affil": [{"f": "势力乙", "act": "加入", "no": 1, "cue": "", "src": "推断"}]}),
            ],
        );
        faction_save(&fp, &fac_table()).unwrap();
        let (mut items, _) = items_load(&fp);
        items["items"] = json!([
            {"name": "物品一", "owner": {"type": "faction", "name": "势力乙"}},
            {"name": "物品二", "owner": {"type": "faction", "name": "势力丙"}},
            {"name": "物品三", "owner": {"type": "person", "name": "人物甲"}}
        ]);
        items_save(&fp, &items).unwrap();
        let g = vec![DedupGroup {
            std: "势力甲".into(),
            merged: vec!["势力乙".into()],
            why: "同派".into(),
        }];
        pending_write(
            &fp,
            &g,
            Some(&json!([{"name": "人物甲", "affil": [{"f": "势力乙", "act": "加入", "no": 1, "cue": "", "src": "推断"}]}])),
        )
        .unwrap();
        let (ok, msg) = apply_dedup(&fp, &[0], false);
        assert!(ok, "{msg}");
        let (facs, _) = faction_load(&fp);
        let names: Vec<String> = arr(&facs, "factions")
            .iter()
            .map(|f| s(f, "name"))
            .collect();
        assert!(
            !names.contains(&"势力乙".to_string()),
            "被并行已删：{names:?}"
        );
        let a = arr(&facs, "factions")
            .into_iter()
            .find(|f| s(f, "name") == "势力甲")
            .unwrap();
        assert!(
            str_arr(&a, "aliases").contains(&"势力乙".to_string()),
            "被并行名进别称：{a}"
        );
        assert!(
            s(&a, "desc").contains("即势力甲的别称分支"),
            "描述去重拼接：{a}"
        );
        // 势力丙的上级（原指势力乙）归一到势力甲；fedges 无序对判重
        let c = arr(&facs, "factions")
            .into_iter()
            .find(|f| s(f, "name") == "势力丙")
            .unwrap();
        assert_eq!(s(&c, "parent"), "势力甲", "上级归一：{c}");
        let fe = arr(&facs, "fedges");
        assert_eq!(fe.len(), 1, "fedges 判重：{fe:?}");
        // 物品 owner 回刷
        let (items2, _) = items_load(&fp);
        let o0 = &items2["items"][0]["owner"];
        assert_eq!(s(o0, "name"), "势力甲", "物品 owner 回刷：{items2}");
        assert_eq!(
            s(&items2["items"][1]["owner"], "name"),
            "势力丙",
            "未涉及行不动"
        );
        // 人物 affil 经 payload 归一并落盘
        let cast2 = load_file(&fp).unwrap();
        let evs = arr(&cast2["people"][0], "affil");
        assert_eq!(evs.len(), 1, "归属照落：{evs:?}");
        assert_eq!(
            s(&evs[0], "f"),
            "势力甲",
            "affil 旧名经别称 canon 归一：{evs:?}"
        );
        assert!(pending_load(&fp).is_none(), "提案已清");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 全部拒绝原表照落与无提案报错() {
        let d = tmp_dir("reject");
        let fp = cast_file_with(
            &d,
            vec![json!({"name": "人物甲", "aliases": [], "kinds": []})],
        );
        faction_save(&fp, &fac_table()).unwrap();
        let g = vec![DedupGroup {
            std: "势力甲".into(),
            merged: vec!["势力乙".into()],
            why: "同派".into(),
        }];
        pending_write(
            &fp,
            &g,
            Some(&json!([{"name": "人物甲", "affil": [{"f": "势力甲", "act": "加入", "no": 2, "cue": "", "src": "推断"}]}])),
        )
        .unwrap();
        let (ok, msg) = apply_dedup(&fp, &[], true);
        assert!(ok, "{msg}");
        let (facs, _) = faction_load(&fp);
        assert_eq!(arr(&facs, "factions").len(), 3, "原表不动：{msg}");
        let cast2 = load_file(&fp).unwrap();
        assert_eq!(
            arr(&cast2["people"][0], "affil").len(),
            1,
            "new_people 照落"
        );
        assert!(pending_load(&fp).is_none());
        let (ok2, msg2) = apply_dedup(&fp, &[0], false);
        assert!(!ok2 && msg2.contains("没有待确认"), "{ok2} {msg2}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 状态判bound与解绑留底() {
        let d = tmp_dir("state");
        let fp = cast_file_with(
            &d,
            vec![
                json!({"name": "人物甲", "aliases": [], "kinds": [], "affil": [{"f": "势力甲", "act": "加入", "no": 1}]}),
            ],
        );
        let st = dedup_state(&fp);
        assert_eq!(st["bound"], json!(true), "{st}");
        assert_eq!(st["has_pending"], json!(false), "{st}");
        let (ok, msg) = unbind_all(&fp);
        assert!(ok, "{msg}");
        let st2 = dedup_state(&fp);
        assert_eq!(st2["bound"], json!(false), "{st2}");
        assert!(msg.contains("1 条"), "{msg}");
        // 解绑前留底可回导（保存点目录存在）
        assert!(snap_root(&fp).is_dir());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 去重材料行式与注册表就位() {
        let m = dedup_material(&fac_table());
        assert_eq!(m.lines().count(), 3, "{m}");
        assert!(m.starts_with("势力甲｜甲门｜门派"), "{m}");
        let sp = crate::prompts::spec("faction_dedup").expect("faction_dedup 已注册");
        assert_eq!(sp.role, "user");
        assert!(sp.placeholders.contains(&"name") && sp.placeholders.contains(&"material"));
        assert!(sp.default_text.contains("标准名|被并名1、被并名2|一句依据"));
        assert!(sp.default_text.contains("只输出一行 无"));
    }

    #[test]
    fn 模型失败按零组不阻断() {
        // port=1 没服务：dedup_call 必须返回零组＋说明，绝不 panic（不碰真模型）。
        let d = tmp_dir("callfail");
        let fp = cast_file_with(&d, vec![]);
        let facs = fac_table();
        let (g, notes) = dedup_call(1, &facs, "测试书甲", &d);
        assert!(g.is_empty(), "{g:?}");
        assert!(
            notes.iter().any(|x| x.contains("按无重复处理")),
            "{notes:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
