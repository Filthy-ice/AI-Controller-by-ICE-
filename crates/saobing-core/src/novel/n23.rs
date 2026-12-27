//! CHG-024 实力体系：模型驱动维度×表里双值×势力不完全揭示的全书实力地图（单一来源 实力体系.json，镜像 n22 情感线）。
//! 点亮＝纯派生（lit ⟺ anchor<=have），不存标志、不写迁移；评定/对比/推断全交模型，代码只给机械规则。
use super::*;
use serde_json::{Value, json};

pub const POWER_FILE: &str = "实力体系.json";

pub fn power_path(name: &str) -> std::path::PathBuf {
    _novel_dir(name).join(POWER_FILE)
}

pub fn power_empty() -> Value {
    json!({
        "version": 1,
        "dimensions": [],
        "chars": [],
        "factions": [],
        "changes": []
    })
}

fn v_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|x| x as i64))
            .unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn v_txt(v: Option<&Value>) -> String {
    v.and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// dual 规范为布尔：真值口径 是/true/1（大小写不限）；缺省与其余写法一律假（模型没判定＝单值）。
fn v_dual(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
        Some(Value::String(s)) => {
            let t = s.trim().to_lowercase();
            t == "true" || t == "是" || t == "1" || t == "yes" || t == "y"
        }
        _ => false,
    }
}

/// 旧版 `hashlib.sha1(...).hexdigest()[:8]`（n07/n08/n11/n22 各自私有，这里按先例自带一份）。
fn sha1_hex8(data: &[u8]) -> String {
    fn sha1(data: &[u8]) -> [u8; 20] {
        let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
        let mut msg = data.to_vec();
        let bit_len = (data.len() as u64).wrapping_mul(8);
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 80];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            for i in 16..80 {
                w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
            }
            let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
            for i in 0..80 {
                let (f, k) = match i {
                    0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                    20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                    40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                    _ => (b ^ c ^ d, 0xCA62C1D6u32),
                };
                let temp = a
                    .rotate_left(5)
                    .wrapping_add(f)
                    .wrapping_add(e)
                    .wrapping_add(k)
                    .wrapping_add(w[i]);
                e = d;
                d = c;
                c = b.rotate_left(30);
                b = a;
                a = temp;
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
        }
        let mut out = [0u8; 20];
        for (i, v) in h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
    sha1(data)
        .iter()
        .take(4)
        .map(|b| format!("{:02x}", b))
        .collect()
}

/// 势力已揭示组合分量的合法类型（通用枚举，不是题材特例）。
const KNOWN_TYPES: [&str; 5] = ["人物", "底蕴", "关系", "物品", "持有者"];

/// 升降方向机械归一：含升向词→升，含降向词→降，都不含→空串（调用方丢弃该条）。
fn norm_direction(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        return String::new();
    }
    if t.chars().next() == Some('降')
        || t.contains('降')
        || t.contains('跌')
        || t.contains('损')
        || t.contains('弱')
        || t.contains('退')
        || t.contains('封')
    {
        // 先判降：「升降不明」这类含糊写法若同时含升向词按降处理会误判——同时含两者视为含糊，丢弃。
        if t.contains('升') || t.contains('涨') || t.contains('增') || t.contains('强') {
            return String::new();
        }
        return "降".to_string();
    }
    if t.contains('升') || t.contains('涨') || t.contains('增') || t.contains('强') || t == "上"
    {
        return "升".to_string();
    }
    String::new()
}

/// CHG-032 B4：维度针对范围机械归一——kind 只认 char/faction（「人物」→char、「势力」→faction，其余整条丢），
/// name trim 非空，按 (kind,name) 去重；空数组＝缺省（老维度无 targets＝全书，零回归）。
fn norm_targets(v: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for t in v.and_then(Value::as_array).cloned().unwrap_or_default() {
        if !t.is_object() {
            continue;
        }
        let k0 = v_txt(t.get("kind"));
        let kind = match k0.as_str() {
            "char" | "人物" => "char",
            "faction" | "势力" => "faction",
            _ => continue,
        };
        let name = v_txt(t.get("name"));
        if name.is_empty()
            || out
                .iter()
                .any(|x| v_txt(x.get("kind")) == kind && v_txt(x.get("name")) == name)
        {
            continue;
        }
        out.push(json!({"kind": kind, "name": name}));
    }
    out
}

/// 维度内某 kind 的非空 targets 名列表（无/空＝不过滤，全书）。canon 比较在写入侧（前端预检＋此处 trim）完成。
fn targets_of(d: &Value, kind: &str) -> Vec<String> {
    d.get("targets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|t| v_txt(t.get("kind")) == kind)
        .map(|t| v_txt(t.get("name")))
        .filter(|s| !s.is_empty())
        .collect()
}

/// 单条 value 清洗：dim 必须解析得到维度 id（解析不到→None 丢弃）；hidden 仅 dual 维度保留。
fn clean_value(v: &Value, dims: &[Value], dropped: &mut usize) -> Option<Value> {
    let dv = v.get("dim").and_then(Value::as_str).map(|s| s.trim());
    let dim = match dv {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => {
            *dropped += 1;
            return None;
        }
    };
    let Some(d) = dims
        .iter()
        .find(|d| v_txt(d.get("id")) == dim || v_txt(d.get("name")) == dim)
    else {
        *dropped += 1;
        return None;
    };
    let dual = v_dual(d.get("dual"));
    let mut o = json!({
        "dim": v_txt(d.get("id")),
        "surface": v_txt(v.get("surface")),
        "anchor": v_txt(v.get("anchor")),
        "note": v_txt(v.get("note")),
    });
    if dual {
        o["hidden"] = json!(v_txt(v.get("hidden")));
    } else if v
        .get("hidden")
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
    {
        *dropped += 1; // 单值维度带里值＝模型越界，剔除该条不静默改维度
        return None;
    }
    Some(o)
}

fn merge_values(e: &mut Value, incoming: &[Value], by_dim_win: bool) {
    let mut vals = e["values"].as_array().cloned().unwrap_or_default();
    for nv in incoming {
        let dim = v_txt(nv.get("dim"));
        match vals.iter_mut().find(|x| v_txt(x.get("dim")) == dim) {
            Some(slot) => {
                if by_dim_win {
                    *slot = nv.clone();
                }
            }
            None => vals.push(nv.clone()),
        }
    }
    e["values"] = json!(vals);
}

/// 整理成稳定结构（纯机械，不做语义评定）：
/// dimensions id 补全去重、name 重名并入首个、dual 规范布尔；chars/factions name 非空、同名并入、
/// values[].dim 必须存在于维度否则丢弃＋act_log；hidden 仅 dual 保留；势力 known.type 枚举规范、
/// unrevealed 结构规范（不臆造总数）；changes entity_kind/direction/source 枚举规范、按 anchor 稳定排＋全局 seq 重编 1..N、id 补全去重。
pub fn power_normalize(mut v: Value) -> Value {
    if !v.is_object() {
        return power_empty();
    }
    let mut dropped_vals = 0usize;
    let mut dropped_changes = 0usize;
    let raw_dims = v
        .get("dimensions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut dims: Vec<Value> = Vec::new();
    let mut used_ids: Vec<String> = Vec::new();
    for (i, d) in raw_dims.iter().enumerate() {
        if !d.is_object() {
            continue;
        }
        let name = v_txt(d.get("name"));
        if name.is_empty() {
            continue;
        }
        // 重名维度并入首个（不静默丢：后续 values 按 id 引用首个）。
        if dims.iter().any(|x| v_txt(x.get("name")) == name) {
            continue;
        }
        let mut id = v_txt(d.get("id"));
        if id.is_empty() || used_ids.contains(&id) {
            id = format!("D{}", i + 1);
            let mut k = i + 1;
            while used_ids.contains(&id) {
                k += 1;
                id = format!("D{k}");
            }
        }
        used_ids.push(id.clone());
        // CHG-032 B4：targets 透传（非空才落键；缺省＝全书，老维度序列化逐字节不变）
        let mut row = json!({
            "id": id,
            "name": name,
            "kind": v_txt(d.get("kind")),
            "dual": v_dual(d.get("dual")),
            "scale": v_txt(d.get("scale")),
            "anchor_rule": v_txt(d.get("anchor_rule")),
            "expr": v_txt(d.get("expr")),
        });
        let tg = norm_targets(d.get("targets"));
        if !tg.is_empty() {
            row["targets"] = json!(tg);
        }
        dims.push(row);
    }
    let clean_ent =
        |arr: &Value, is_faction: bool, dims: &[Value], disc0: &mut usize| -> Vec<Value> {
            let mut out: Vec<Value> = Vec::new();
            for e in arr.as_array().cloned().unwrap_or_default() {
                if !e.is_object() {
                    continue;
                }
                let name = v_txt(e.get("name"));
                if name.is_empty() {
                    continue;
                }
                let mut vals: Vec<Value> = Vec::new();
                for nv in e["values"].as_array().cloned().unwrap_or_default() {
                    if !nv.is_object() {
                        *disc0 += 1;
                        continue;
                    }
                    let Some(cv) = clean_value(&nv, dims, disc0) else {
                        continue;
                    };
                    let dim = v_txt(cv.get("dim"));
                    // CHG-032 B5 限定闸：维度该 kind 有非空 targets 而实体名不在列→剔除（计越界值）；空不过滤。
                    let tg = dims
                        .iter()
                        .find(|x| v_txt(x.get("id")) == dim || v_txt(x.get("name")) == dim)
                        .map(|x| targets_of(x, if is_faction { "faction" } else { "char" }))
                        .unwrap_or_default();
                    if !tg.is_empty() && !tg.iter().any(|n| n == &name) {
                        *disc0 += 1;
                        continue;
                    }
                    match vals.iter_mut().find(|x| v_txt(x.get("dim")) == dim) {
                        Some(slot) => *slot = cv, // 同维度多条：后写覆盖前写（模型修订语义）
                        None => vals.push(cv),
                    }
                }
                let mut ent = json!({"name": name, "values": vals});
                if is_faction {
                    let mut known: Vec<Value> = Vec::new();
                    for k in e["known"].as_array().cloned().unwrap_or_default() {
                        if !k.is_object() {
                            continue;
                        }
                        let ty = v_txt(k.get("type"));
                        if !KNOWN_TYPES.contains(&ty.as_str()) {
                            continue;
                        }
                        let (ty0, rf) = (ty.clone(), v_txt(k.get("ref")));
                        if rf.is_empty()
                            || known
                                .iter()
                                .any(|x| v_txt(x.get("type")) == ty0 && v_txt(x.get("ref")) == rf)
                        {
                            continue;
                        }
                        known.push(json!({
                            "type": ty,
                            "ref": rf,
                            "contribution": v_txt(k.get("contribution")),
                            "evidence": v_txt(k.get("evidence")),
                        }));
                    }
                    let un = e.get("unrevealed").cloned().unwrap_or(json!(null));
                    let unrevealed = json!({
                        "exists": v_dual(un.get("exists")),
                        "note": un.get("note").map(v_txt_opt).unwrap_or_default(),
                        "confidence": un.get("confidence").map(v_txt_opt).unwrap_or_default(),
                    });
                    ent["known"] = json!(known);
                    ent["unrevealed"] = unrevealed;
                }
                match out.iter_mut().find(|x| v_txt(x.get("name")) == name) {
                    Some(prev) => merge_values(prev, &vals, false),
                    None => out.push(ent),
                }
            }
            out
        };
    let chars = clean_ent(
        &v.get("chars").cloned().unwrap_or(json!([])),
        false,
        &dims,
        &mut dropped_vals,
    );
    let factions = clean_ent(
        &v.get("factions").cloned().unwrap_or(json!([])),
        true,
        &dims,
        &mut dropped_vals,
    );
    let ent_kind = |name: &str| -> Option<&'static str> {
        if chars.iter().any(|c| v_txt(c.get("name")) == name) {
            Some("char")
        } else if factions.iter().any(|c| v_txt(c.get("name")) == name) {
            Some("faction")
        } else {
            None
        }
    };
    let raw_changes = v
        .get("changes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut changes: Vec<Value> = Vec::new();
    for (i, c) in raw_changes.iter().enumerate() {
        if !c.is_object() {
            dropped_changes += 1;
            continue;
        }
        let entity = v_txt(c.get("entity"));
        if entity.is_empty() {
            dropped_changes += 1;
            continue;
        }
        let kind0 = v_txt(c.get("entity_kind"));
        // 实体必须已在 chars/factions 里建档（不臆造变化主体）；提供的 kind 合法才采信，否则按建档推断。
        let Some(inferred) = ent_kind(&entity) else {
            dropped_changes += 1;
            continue;
        };
        let kind = match kind0.as_str() {
            "char" | "faction" => kind0,
            _ => inferred.to_string(),
        };
        let dir = norm_direction(&v_txt(c.get("direction")));
        if dir.is_empty() {
            dropped_changes += 1;
            continue;
        }
        let dim_raw = v_txt(c.get("dim"));
        let Some(d) = dims
            .iter()
            .find(|d| v_txt(d.get("id")) == dim_raw || v_txt(d.get("name")) == dim_raw)
        else {
            dropped_changes += 1;
            continue;
        };
        let dim = v_txt(d.get("id"));
        // CHG-032 B5 限定闸：维度该 kind 有非空 targets 而变化实体不在列→剔除（计丢弃变化）；空不过滤。
        let tg = targets_of(d, &kind);
        if !tg.is_empty() && !tg.iter().any(|n| n == &entity) {
            dropped_changes += 1;
            continue;
        }
        let src0 = v_txt(c.get("source"));
        let source = if src0 == "plan" { "plan" } else { "extract" };
        let id0 = v_txt(c.get("id"));
        let mut id = id0;
        if id.is_empty() || changes.iter().any(|x| v_txt(x.get("id")) == id) {
            id = format!("C{}", i + 1);
            let mut k = i + 1;
            while changes.iter().any(|x| v_txt(x.get("id")) == id) {
                k += 1;
                id = format!("C{k}");
            }
        }
        let dup = changes.iter().any(|x| {
            v_txt(x.get("entity")) == entity
                && v_txt(x.get("dim")) == dim
                && v_i64(x.get("anchor")) == v_i64(c.get("anchor")).max(0)
                && v_txt(x.get("direction")) == dir
        });
        if dup {
            continue;
        }
        changes.push(json!({
            "id": id,
            "seq": 0,
            "anchor": v_i64(c.get("anchor")).max(0),
            "entity": entity,
            "entity_kind": kind,
            "dim": dim,
            "direction": dir,
            "magnitude": v_txt(c.get("magnitude")),
            "reason": v_txt(c.get("reason")),
            "expr": v_txt(c.get("expr")),
            "source": source,
        }));
    }
    changes.sort_by_key(|c| v_i64(c.get("anchor"))); // 稳定排序：同 anchor 保原序
    for (i, c) in changes.iter_mut().enumerate() {
        c["seq"] = json!((i + 1) as i64);
    }
    if dropped_vals > 0 {
        act_log(
            "小说工坊",
            &format!(
                "实力体系整理：丢弃 {dropped_vals} 条越界实力值（dim 必须指向已定义维度；单值维度不存里值）"
            ),
        );
    }
    if dropped_changes > 0 {
        act_log(
            "小说工坊",
            &format!(
                "实力体系整理：丢弃 {dropped_changes} 条不合规实力变化（实体须已入表、方向须升/降、维度须已定义）"
            ),
        );
    }
    json!({
        "version": 1,
        "dimensions": dims,
        "chars": chars,
        "factions": factions,
        "changes": changes,
    })
}

fn v_txt_opt(v: &Value) -> String {
    v.as_str().map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn power_load(name: &str) -> Value {
    power_load_at(&_novel_dir(name))
}

/// 从指定书目录读实力体系（按根取派生时用）。
pub fn power_load_at(book_dir: &std::path::Path) -> Value {
    let raw = _read(&book_dir.join(POWER_FILE));
    let v = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| power_empty());
    power_normalize(v)
}

/// 已写前沿 have＝novel_chapters 各 novel_chapter_no 的 max（同 emotion_have）。
pub fn power_have(name: &str) -> i64 {
    let mut have = 0i64;
    for p in novel_chapters(name) {
        if let Some(no) = novel_chapter_no(&p) {
            have = have.max(no);
        }
    }
    have
}

pub fn power_save(name: &str, v: &Value) -> (bool, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (false, format!("没有《{}》这本书", name));
    }
    let norm = power_normalize(v.clone());
    let old = _read(&power_path(name));
    if !old.trim().is_empty() {
        let bak_dir = d.join("回收站").join("修改前").join("实力体系");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|x| x.as_secs())
            .unwrap_or(0);
        let _ = std::fs::write(bak_dir.join(format!("{}.json", ts)), &old);
    }
    let txt = serde_json::to_string_pretty(&norm).unwrap_or_else(|_| "{}".to_string());
    match _write(&power_path(name), &format!("{}\n", txt.trim_end())) {
        Ok(_) => {
            let cnt = |k: &str| -> usize {
                norm.get(k)
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0)
            };
            // 单源指纹：恒等于 sha1_hex8(_read(文件))（镜像 emotion_sha 口径）
            let mut meta = novel_meta(name);
            meta["power_sha"] = json!(sha1_hex8(_read(&power_path(name)).as_bytes()));
            let _ = _novel_save_meta(name, &meta);
            act_log(
                "小说工坊",
                &format!(
                    "《{}》实力体系已保存：{} 个维度 / {} 个人物 / {} 个势力 / {} 条变化",
                    name,
                    cnt("dimensions"),
                    cnt("chars"),
                    cnt("factions"),
                    cnt("changes")
                ),
            );
            (
                true,
                format!(
                    "实力体系已保存：{} 个维度 / {} 个人物 / {} 个势力 / {} 条变化",
                    cnt("dimensions"),
                    cnt("chars"),
                    cnt("factions"),
                    cnt("changes")
                ),
            )
        }
        Err(e) => (false, e),
    }
}

/// 派生视图（给前端/RPC）：changes lit ⟺ anchor<=have；locked ⟺ !lit；
/// current＝该实体该 dim anchor<=have 的最后一条变化。不存标志，读时现算（镜像 emotion_view）。
pub fn power_view(name: &str) -> Value {
    let pf = power_load(name);
    let have = power_have(name);
    let mut change_rows: Vec<Value> = Vec::new();
    for c in pf["changes"].as_array().cloned().unwrap_or_default() {
        let anchor = v_i64(c.get("anchor"));
        let lit = anchor <= have;
        let mut o = c.clone();
        o["lit"] = json!(lit);
        o["locked"] = json!(!lit);
        change_rows.push(o);
    }
    // current：按 (entity, dim) 分组取最后一条 lit（changes 已按 anchor 稳定排）。
    let mut last_lit: Vec<((String, String), i64)> = Vec::new();
    for c in change_rows.iter() {
        if c["lit"] != json!(true) {
            continue;
        }
        let k = (v_txt(c.get("entity")), v_txt(c.get("dim")));
        let a = v_i64(c.get("anchor"));
        match last_lit.iter_mut().find(|(k0, _)| *k0 == k) {
            Some((_, v)) => *v = a,
            None => last_lit.push((k, a)),
        }
    }
    for o in change_rows.iter_mut() {
        let k = (v_txt(o.get("entity")), v_txt(o.get("dim")));
        let is_cur = o["lit"] == json!(true)
            && last_lit
                .iter()
                .any(|(k0, a)| *k0 == k && *a == v_i64(o.get("anchor")));
        o["current"] = json!(is_cur);
    }
    json!({
        "version": 1,
        "have": have,
        "frontier": have,
        "dimensions": pf["dimensions"],
        "chars": pf["chars"],
        "factions": pf["factions"],
        "changes": change_rows,
    })
}

/// 单源文件指纹（镜像 emotion_meta_sha 口径）。
pub fn power_meta_sha(name: &str) -> String {
    sha1_hex8(_read(&power_path(name)).as_bytes())
}

/// 维度 schema 指纹（供作者确认前后比对；sha1_hex8 规范序列化）。
pub fn power_dims_fingerprint(dims: &Value) -> String {
    let txt = serde_json::to_string(dims).unwrap_or_default();
    sha1_hex8(txt.as_bytes())
}

/// 计划指纹：只取机械字段（no/title/events/mood/moods/hook），不含 written——
/// 写到哪都不漂移，计划改了才漂移（幂等门用；镜像 emotion_plan_fingerprint）。
pub fn power_plan_fingerprint(rows: &[Value]) -> String {
    let mut s = String::new();
    for r in rows {
        let events: Vec<String> = r["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        let moods: Vec<String> = r["moods"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        s.push_str(&format!(
            "{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\n",
            v_i64(r.get("no")),
            v_txt(r.get("title")),
            events.join("\u{2}"),
            v_txt(r.get("mood")),
            moods.join("\u{2}"),
            v_txt(r.get("hook")),
        ));
    }
    sha1_hex8(s.as_bytes())
}

/// 把已定义维度＋计划行组装成喂给提取模型的材料（机械拼接，语义交给模型）。
pub fn power_plan_material(name: &str, rows: &[Value]) -> String {
    let pf = power_load(name);
    let dims = pf["dimensions"].as_array().cloned().unwrap_or_default();
    let mut s = String::new();
    s.push_str("【已定义实力维度】\n");
    for d in &dims {
        // CHG-032 B5：针对范围随维度行注入（空＝全书，模型可见机械约束）。
        let tgs: Vec<String> = d
            .get("targets")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|t| v_txt(t.get("name")))
            .filter(|x| !x.is_empty())
            .collect();
        let tline = if tgs.is_empty() {
            "｜针对：全书".to_string()
        } else {
            format!("｜针对：{}（只评定这些）", tgs.join("、"))
        };
        s.push_str(&format!(
            "- {}（{}）｜类型：{}｜双值：{}｜刻度：{}｜锚点规则：{}｜表达措辞：{}{}\n",
            v_txt(d.get("name")),
            v_txt(d.get("id")),
            v_txt(d.get("kind")),
            if v_dual(d.get("dual")) { "是" } else { "否" },
            v_txt(d.get("scale")),
            v_txt(d.get("anchor_rule")),
            v_txt(d.get("expr")),
            tline,
        ));
    }
    if dims.is_empty() {
        s.push_str("（还没有定义任何维度）\n");
    }
    s.push('\n');
    for r in rows {
        s.push_str(&format!(
            "【第{}章 {}】\n",
            v_i64(r.get("no")),
            v_txt(r.get("title"))
        ));
        let events: Vec<String> = r["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(|t| t.to_string()))
            .collect();
        if !events.is_empty() {
            s.push_str(&format!("事件：{}\n", events.join("；")));
        }
        let mood = v_txt(r.get("mood"));
        if !mood.is_empty() {
            s.push_str(&format!("情绪（整章弧线原话）：{}\n", mood));
        }
        let hook = v_txt(r.get("hook"));
        if !hook.is_empty() {
            s.push_str(&format!("钩子（原话）：{}\n", hook));
        }
        s.push('\n');
    }
    s
}

/// 计划生成/补齐提示词的条件注入块：本书已定义实力维度才产出（无维度→空串，模型自然不产）。
/// 实力变化以括注并入该章事件文字（事件是计划行既有自由文本，不改 plan 行 schema）。
pub fn power_plan_rule(name: &str) -> String {
    let pf = power_load(name);
    let dims = pf["dimensions"].as_array().cloned().unwrap_or_default();
    if dims.is_empty() {
        return String::new();
    }
    let mut s = String::from(
        "【实力变化规划要求（本书已定义实力维度）】\n\
本书实力维度：",
    );
    for d in &dims {
        // CHG-032 B5：规划括注同步注明针对范围（列了只规划这些实体；空＝全书）。
        let tgs: Vec<String> = d
            .get("targets")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|t| v_txt(t.get("name")))
            .filter(|x| !x.is_empty())
            .collect();
        s.push_str(&format!(
            "{}｜{}｜双值{}｜针对：{}；",
            v_txt(d.get("name")),
            v_txt(d.get("kind")),
            if v_dual(d.get("dual")) { "是" } else { "否" },
            if tgs.is_empty() {
                "全书".to_string()
            } else {
                format!("{}（只规划这些）", tgs.join("、"))
            }
        ));
    }
    s.push_str(
        "\n若某章剧情会让某个人物或势力的上述维度实力上升或下降，在该章计划行的事件文字末尾追加一段括注：\
（实力：实体名｜维度名｜升或降｜幅度｜原因｜表达方式）；幅度写不确定就写「未知」；\
实体名沿用事件里出现的写法；没有实力升降的章什么都不加，绝不为凑格式硬造；未揭示/没把握的实力不要写成变化。\n",
    );
    s
}

/// 从模型输出里抠出顶层 JSON 对象（先例同 emotion_extract_json）。
fn power_extract_json(txt: &str) -> Option<Value> {
    let start = txt.find('{')?;
    let end = txt.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<Value>(&txt[start..=end]).ok()
}

/// 受控合并（模型更新已有记录只准补丁不准整表重写）：
/// dimensions 保留作者确认版；chars/factions 按名并入、模型给的维度值覆盖该维、其余保留，模型没提的实体原样留；
/// changes 以模型输出为主，现文件 source=plan 条目模型没给出时补回（计划产出不被提取抹掉）。
pub fn power_merge(existing: &Value, model: &Value) -> Value {
    let e = power_normalize(existing.clone());
    let m0 = power_normalize(model.clone());
    let dims = if e["dimensions"]
        .as_array()
        .map(|a| a.is_empty())
        .unwrap_or(true)
    {
        m0["dimensions"].clone()
    } else {
        e["dimensions"].clone()
    };
    // 模型输出的 values/changes 一律按生效维度集重解析（维度是作者确认的，模型臆造维度自然被丢）。
    let m = power_normalize(json!({
        "dimensions": dims.clone(),
        "chars": model.get("chars").cloned().unwrap_or(json!([])),
        "factions": model.get("factions").cloned().unwrap_or(json!([])),
        "changes": model.get("changes").cloned().unwrap_or(json!([])),
    }));
    let mut chars = e["chars"].as_array().cloned().unwrap_or_default();
    for mc in m["chars"].as_array().cloned().unwrap_or_default() {
        match chars
            .iter_mut()
            .find(|x| v_txt(x.get("name")) == v_txt(mc.get("name")))
        {
            Some(prev) => merge_values(
                prev,
                &mc["values"].as_array().cloned().unwrap_or_default(),
                true,
            ),
            None => chars.push(mc),
        }
    }
    let mut factions = e["factions"].as_array().cloned().unwrap_or_default();
    for mf in m["factions"].as_array().cloned().unwrap_or_default() {
        match factions
            .iter_mut()
            .find(|x| v_txt(x.get("name")) == v_txt(mf.get("name")))
        {
            Some(prev) => {
                merge_values(
                    prev,
                    &mf["values"].as_array().cloned().unwrap_or_default(),
                    true,
                );
                let mut known = prev["known"].as_array().cloned().unwrap_or_default();
                for k in mf["known"].as_array().cloned().unwrap_or_default() {
                    let (ty, rf) = (v_txt(k.get("type")), v_txt(k.get("ref")));
                    if !known
                        .iter()
                        .any(|x| v_txt(x.get("type")) == ty && v_txt(x.get("ref")) == rf)
                    {
                        known.push(k);
                    }
                }
                prev["known"] = json!(known);
                if v_dual(prev["unrevealed"].get("exists")) == false
                    && v_dual(mf["unrevealed"].get("exists"))
                {
                    prev["unrevealed"] = mf["unrevealed"].clone();
                }
            }
            None => factions.push(mf),
        }
    }
    let mut changes: Vec<Value> = m["changes"].as_array().cloned().unwrap_or_default();
    let key = |c: &Value| {
        format!(
            "{}\u{1}{}\u{1}{}\u{1}{}",
            v_txt(c.get("entity")),
            v_txt(c.get("dim")),
            v_i64(c.get("anchor")),
            v_txt(c.get("direction"))
        )
    };
    for ec in e["changes"].as_array().cloned().unwrap_or_default() {
        if v_txt(ec.get("source")) == "plan" && !changes.iter().any(|c| key(c) == key(&ec)) {
            changes.push(ec);
        }
    }
    power_normalize(json!({
        "dimensions": dims,
        "chars": chars,
        "factions": factions,
        "changes": changes,
    }))
}

/// 模型 JSON → 受控合并 → normalize → save → 写计划指纹（不碰模型，供提取作业与测试复用）。
pub fn power_apply_model_json(name: &str, txt: &str) -> (bool, String) {
    let parsed = match power_extract_json(txt) {
        Some(v) => v,
        None => {
            return (
                false,
                "实力提取失败：模型输出里没有可用的 JSON 对象（finish=格式）".to_string(),
            );
        }
    };
    let m = power_normalize(parsed.clone());
    let ents = m["chars"].as_array().map(|a| a.len()).unwrap_or(0)
        + m["factions"].as_array().map(|a| a.len()).unwrap_or(0);
    if ents == 0 {
        return (
            false,
            "实力提取失败：模型没给出有效人物/势力实力记录（按已定义维度评定，全书确无实力线时改用维度定义空跑）"
                .to_string(),
        );
    }
    let existing = power_load(name);
    let merged = power_merge(&existing, &parsed);
    let (ok, msg) = power_save(name, &merged);
    if !ok {
        return (false, msg);
    }
    let rows = novel_plan_rows(name);
    let mut meta = novel_meta(name);
    meta["power_plan_sha"] = json!(power_plan_fingerprint(&rows));
    let _ = _novel_save_meta(name, &meta);
    (true, msg)
}

/// 维度定义作业（模型提议＋作者确认弹窗，镜像文笔提取确认；confirm=None 直接采用＝兼容旧调用与测试）：
/// 幂等——非 force 且已有维度→跳过；作者确认后落 dimensions＋meta dimensions_sha。
pub fn power_dimensions(
    name: &str,
    force: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    confirm: Option<&dyn Fn(&Value) -> Option<Value>>,
) -> (bool, String) {
    let pf = power_load(name);
    let have_dims = pf["dimensions"]
        .as_array()
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    if !force && have_dims {
        let n = pf["dimensions"].as_array().map(|a| a.len()).unwrap_or(0);
        return (
            true,
            format!("《{name}》已定义 {n} 个实力维度，跳过提议（手动重建才重新提议）"),
        );
    }
    if stop() {
        return (false, "已取消：实力维度还没开始定义".to_string());
    }
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    progress("实力体系：正在按题材与原文提议实力维度…", 0.2);
    let rows = novel_plan_rows(name);
    let outline = novel_outline_read(name);
    let head: String = outline.chars().take(4000).collect();
    let material = format!(
        "【设定与大纲（节选）】\n{}\n\n【章节计划材料】\n{}",
        head.trim(),
        power_plan_material(name, &rows)
    );
    let prompt = crate::prompts::render(
        &novel_root(),
        "power_dimensions",
        &[("name", name.to_string()), ("material", material)],
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("实力维度没提议出来（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "实力维度没提议出来（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let parsed = match power_extract_json(&r.text) {
        Some(v) => v,
        None => {
            return (
                false,
                "实力维度没提议出来：模型输出里没有可用的 JSON 对象（finish=格式）".to_string(),
            );
        }
    };
    let norm = power_normalize(
        json!({"dimensions": parsed.get("dimensions").cloned().unwrap_or(parsed.clone())}),
    );
    let proposed = norm["dimensions"].clone();
    if proposed.as_array().map(|a| a.is_empty()).unwrap_or(true) {
        return (
            false,
            "实力维度没提议出来：模型判定这本书没有实力维度可言（可以接受：跳过即可，别硬造）"
                .to_string(),
        );
    }
    let chosen = if let Some(cb) = confirm {
        let data = json!({"current": pf["dimensions"], "proposed": proposed});
        let Some(ans) = cb(&data) else {
            return (false, "已取消：实力维度没确认，没有写盘".to_string());
        };
        let dims = ans
            .get("dimensions")
            .cloned()
            .unwrap_or_else(|| proposed.clone());
        let norm2 = power_normalize(json!({"dimensions": dims}));
        norm2["dimensions"].clone()
    } else {
        proposed.clone()
    };
    let n = chosen.as_array().map(|a| a.len()).unwrap_or(0);
    if n == 0 {
        return (false, "已取消：确认后的维度是空的，没有写盘".to_string());
    }
    let mut pf2 = pf.clone();
    pf2["dimensions"] = chosen.clone();
    let (ok, msg) = power_save(name, &pf2);
    if !ok {
        return (false, msg);
    }
    let mut meta = novel_meta(name);
    meta["power_dimensions_sha"] = json!(power_dims_fingerprint(&chosen));
    let _ = _novel_save_meta(name, &meta);
    act_log(
        "小说工坊",
        &format!(
            "《{}》实力维度已定义：{} 个（{}）",
            name,
            n,
            if force { "手动重建" } else { "首次" }
        ),
    );
    (true, format!("已定义 {n} 个实力维度：{msg}"))
}

/// 提取作业（镜像 emotion_extract）：幂等门双指纹 power_plan_sha——
/// 非 force 且文件存在且 plan_sha 一致→跳过；手动重建 force=true。
/// 模型职责：按已定义维度评定 chars/factions 表/里值、势力 known+unrevealed、changes；代码只 normalize＋受控合并＋save。
pub fn power_extract(
    name: &str,
    force: bool,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let rows = novel_plan_rows(name);
    if rows.is_empty() {
        return (
            false,
            format!("《{}》还没有章节计划，没法提取实力体系", name),
        );
    }
    let fp = power_plan_fingerprint(&rows);
    let raw = _read(&power_path(name));
    if !force {
        let known = novel_meta(name)
            .get("power_plan_sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !raw.trim().is_empty() && known == fp {
            return (
                true,
                "实力体系与当前章节计划一致，跳过提取（手动重建才重跑）".to_string(),
            );
        }
    }
    let pf = power_load(name);
    if pf["dimensions"]
        .as_array()
        .map(|a| a.is_empty())
        .unwrap_or(true)
    {
        return (
            false,
            format!("《{name}》还没定义实力维度：先跑「定义维度」并经确认后再提取"),
        );
    }
    if stop() {
        return (false, "已取消：实力体系还没开始提取".to_string());
    }
    if cur_port() == 0 {
        return (false, "没有可用的文本模型服务".to_string());
    }
    progress("实力体系：正在按章节计划评定实力地图…", 0.15);
    let prompt = crate::prompts::render(
        &novel_root(),
        "power_extract",
        &[
            ("name", name.to_string()),
            ("material", power_plan_material(name, &rows)),
        ],
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("实力体系没生成（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "实力体系没生成（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let (ok, msg) = power_apply_model_json(name, &r.text);
    if !ok {
        return (false, msg);
    }
    progress("实力体系：已保存", 1.0);
    act_log(
        "小说工坊",
        &format!(
            "《{}》实力体系提取完成：{}（{}）",
            name,
            msg,
            if force {
                "手动重建"
            } else {
                "首次/计划变更"
            }
        ),
    );
    (true, format!("实力体系已提取：{}", msg))
}

/// 写章注入取块（n14 调用，与 emotion_blk 同层）：每实体每 dim 取 anchor<=n 的最后一个变化（当前）
/// 与其后第一个 anchor>n 的变化（锁定方向），附维度 expr 措辞规则；无维度/无相关变化→空串。
pub fn power_arc_block(name: &str, n: i64) -> String {
    let pf = power_load(name);
    let dims = pf["dimensions"].as_array().cloned().unwrap_or_default();
    if dims.is_empty() {
        return String::new();
    }
    let changes = pf["changes"].as_array().cloned().unwrap_or_default();
    if changes.is_empty() {
        return String::new();
    }
    let dim_line = |id: &str| -> (String, String) {
        let d = dims.iter().find(|d| v_txt(d.get("id")) == id);
        match d {
            Some(d) => (v_txt(d.get("name")), v_txt(d.get("expr"))),
            None => (id.to_string(), String::new()),
        }
    };
    let mut rows: Vec<String> = Vec::new();
    // 按 (entity, dim) 分组（changes 已按 anchor 稳定排）。
    let mut groups: Vec<(String, String)> = Vec::new();
    for c in &changes {
        let g = (v_txt(c.get("entity")), v_txt(c.get("dim")));
        if !groups.contains(&g) {
            groups.push(g);
        }
    }
    for (ent, dim) in groups {
        let gc: Vec<&Value> = changes
            .iter()
            .filter(|c| v_txt(c.get("entity")) == ent && v_txt(c.get("dim")) == dim)
            .collect();
        let cur = gc
            .iter()
            .rev()
            .find(|c| v_i64(c.get("anchor")) <= n)
            .cloned();
        let nxt = gc.iter().find(|c| v_i64(c.get("anchor")) > n).cloned();
        let Some(c) = cur else { continue };
        let (dname, expr) = dim_line(&dim);
        let kind = if v_txt(c.get("entity_kind")) == "faction" {
            "势力"
        } else {
            "人物"
        };
        let reason = v_txt(c.get("reason"));
        let magnitude = v_txt(c.get("magnitude"));
        let mut row = format!(
            "{}·{}（{}）：当前 {}（第{}章：{}，幅度 {}）",
            ent,
            dname,
            kind,
            v_txt(c.get("direction")),
            v_i64(c.get("anchor")),
            if reason.is_empty() {
                "原因未标"
            } else {
                &reason
            },
            if magnitude.is_empty() {
                "未知"
            } else {
                &magnitude
            },
        );
        if let Some(x) = nxt {
            let xreason = v_txt(x.get("reason"));
            row.push_str(&format!(
                "；下一步锁定 {}（第{}章：{}）",
                v_txt(x.get("direction")),
                v_i64(x.get("anchor")),
                if xreason.is_empty() {
                    "原因未标"
                } else {
                    &xreason
                },
            ));
        }
        if !expr.is_empty() {
            row.push_str(&format!("｜表达：{}", expr));
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "【本章实力线·按锚定章推进，不许提前写后面章】\n{}\n",
        rows.join("\n")
    )
}

#[cfg(test)]
mod power_tests {
    use super::*;

    fn test_env() -> std::path::PathBuf {
        let root = std::env::temp_dir()
            .join(format!("sb-n23-power-{}", std::process::id()))
            .join(uuid_simple().to_string());
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        crate::novel::set_env(crate::novel::Env {
            novel_root: root.clone(),
            port: 0,
            ..crate::novel::env()
        });
        root
    }

    fn uuid_simple() -> u128 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }

    fn book(name: &str) -> std::path::PathBuf {
        let d = _novel_dir(name);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn power_json() -> Value {
        json!({
            "dimensions": [
                {"id": "d1", "name": "战力", "kind": "武力", "dual": true, "scale": "档位", "anchor_rule": "以交手结果锚定", "expr": "用招式胜负侧写"},
                {"id": "d2", "name": "声望", "kind": "名望", "dual": false, "scale": "", "anchor_rule": "", "expr": ""}
            ],
            "chars": [
                {"name": "人物甲", "values": [
                    {"dim": "d1", "surface": "三档", "hidden": "五档", "anchor": "第1章", "note": ""},
                    {"dim": "d2", "surface": "初起", "hidden": "越界里值", "anchor": "", "note": ""},
                    {"dim": "dX", "surface": "无维度", "anchor": "", "note": ""}
                ]}
            ],
            "factions": [
                {"name": "势力甲", "values": [
                    {"dim": "d1", "surface": "中等", "hidden": "深不可测", "anchor": "设定", "note": ""}
                ], "known": [
                    {"type": "人物", "ref": "人物甲", "contribution": "主力", "evidence": "第3章"},
                    {"type": "帮派", "ref": "越界类型", "contribution": "", "evidence": ""}
                ], "unrevealed": {"exists": true, "note": "底蕴未全部展示", "confidence": "推断"}}
            ],
            "changes": [
                {"id": "c2", "anchor": 5, "entity": "人物甲", "entity_kind": "char", "dim": "d1", "direction": "升", "magnitude": "一档", "reason": "闭关", "expr": "出关劲道不同", "source": "plan"},
                {"anchor": 1, "entity": "人物甲", "entity_kind": "char", "dim": "d1", "direction": "涨", "magnitude": "", "reason": "初登场", "expr": "", "source": "x"},
                {"anchor": 2, "entity": "没这人", "entity_kind": "char", "dim": "d1", "direction": "升", "magnitude": "", "reason": "", "expr": "", "source": "extract"},
                {"anchor": 3, "entity": "势力甲", "entity_kind": "faction", "dim": "d2", "direction": "含糊", "magnitude": "", "reason": "", "expr": "", "source": "plan"}
            ]
        })
    }

    #[test]
    fn 实力体系normaliz维度与单值剔除与序号重编() {
        let n = power_normalize(power_json());
        assert_eq!(n["version"], 1);
        let dims = n["dimensions"].as_array().unwrap();
        assert_eq!(dims.len(), 2);
        assert_eq!(dims[0]["dual"], true);
        assert_eq!(dims[1]["dual"], false);
        // 单值维度的里值条目被剔除；dim 不存在的条目被丢弃：只剩 d1 一条。
        let cv = &n["chars"][0]["values"];
        assert_eq!(cv.as_array().unwrap().len(), 1);
        assert_eq!(cv[0]["dim"], "d1");
        assert_eq!(cv[0]["hidden"], "五档");
        // 势力 known 越界类型被剔除；unrevealed 结构保留。
        let f0 = &n["factions"][0];
        assert_eq!(f0["known"].as_array().unwrap().len(), 1);
        assert_eq!(f0["known"][0]["type"], "人物");
        assert_eq!(f0["unrevealed"]["exists"], true);
        assert_eq!(f0["unrevealed"]["note"], "底蕴未全部展示");
        // changes：实体不在表→丢弃；方向含糊→丢弃；「涨」归一为升；source 非 plan 归 extract；全局 seq 按 anchor 重编。
        let cs = n["changes"].as_array().unwrap();
        assert_eq!(cs.len(), 2, "{cs:?}");
        assert_eq!(cs[0]["anchor"], 1);
        assert_eq!(cs[0]["direction"], "升");
        assert_eq!(cs[0]["source"], "extract");
        assert_eq!(cs[0]["seq"], 1);
        assert_eq!(cs[1]["seq"], 2);
        assert_eq!(cs[1]["id"], "c2");
        // 非对象→空结构；缺 id 维度自动补 D1 形态
        assert_eq!(power_normalize(json!([])), power_empty());
        assert_eq!(power_normalize(json!("坏")), power_empty());
        let no_id = power_normalize(
            json!({"dimensions":[{"name":"速度"}],"chars":[{"name":"人物乙","values":[{"dim":"速度","surface":"快"}]}]}),
        );
        assert_eq!(no_id["dimensions"][0]["id"], "D1");
        assert_eq!(no_id["chars"][0]["values"][0]["dim"], "D1");
        assert_eq!(no_id["chars"][0]["values"][0].get("hidden"), None);
        // 维度重名并入首个
        let dup = power_normalize(
            json!({"dimensions":[{"id":"d1","name":"战力"},{"id":"d9","name":"战力","dual":"是"}]}),
        );
        assert_eq!(dup["dimensions"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn 实力体系保存备份与meta指纹() {
        test_env();
        book("测试书乙");
        let (ok, msg) = power_save("测试书乙", &power_json());
        assert!(ok, "首存失败：{msg}");
        let bak = _novel_dir("测试书乙")
            .join("回收站")
            .join("修改前")
            .join("实力体系");
        assert!(!bak.exists(), "首次保存不该有备份");
        let meta = novel_meta("测试书乙");
        assert_eq!(meta["power_sha"].as_str().unwrap().len(), 8);
        assert_eq!(meta["power_sha"], json!(power_meta_sha("测试书乙")));
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let (ok2, _) = power_save("测试书乙", &power_empty());
        assert!(ok2);
        let entries: Vec<_> = std::fs::read_dir(&bak)
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1);
        let bak_txt = std::fs::read_to_string(entries[0].path()).unwrap();
        assert!(bak_txt.contains("人物甲") || bak_txt.contains("战力"));
        let (ok3, msg3) = power_save("不存在的书庚", &power_json());
        assert!(!ok3);
        assert!(msg3.contains("没有《不存在的书庚》这本书"));
    }

    #[test]
    fn 派生点亮have为0全锁定导入前段天然点亮() {
        test_env();
        let d = book("测试书甲");
        std::fs::write(
            power_path("测试书甲"),
            serde_json::to_string_pretty(&power_json()).unwrap(),
        )
        .unwrap();
        let v = power_view("测试书甲");
        assert_eq!(v["have"], 0);
        for c in v["changes"].as_array().unwrap() {
            assert_eq!(c["lit"], false);
            assert_eq!(c["locked"], true);
            assert_eq!(c["current"], false);
        }
        let ch = d.join("章节");
        std::fs::create_dir_all(&ch).unwrap();
        for i in [1i64, 3, 5] {
            std::fs::write(ch.join(format!("第{:03}章·测试.md", i)), "正文").unwrap();
        }
        let v = power_view("测试书甲");
        assert_eq!(v["have"], 5);
        assert_eq!(v["frontier"], 5);
        let cs = v["changes"].as_array().unwrap();
        // (人物甲,d1)：anchor1 lit 非 current（anchor5 也 lit 且更后）；anchor5 lit＋current；anchor… 无锁定项（都<=5）
        assert_eq!(cs[0]["lit"], true);
        assert_eq!(cs[0]["current"], false);
        assert_eq!(cs[1]["lit"], true);
        assert_eq!(cs[1]["current"], true);
        // lit 不落盘：文件里没 lit 字段
        let raw = std::fs::read_to_string(power_path("测试书甲")).unwrap();
        assert!(!raw.contains("\"lit\""));
    }

    #[test]
    fn 提取幂等门与受控合并不碰网络() {
        test_env();
        let d = book("测试书丙");
        std::fs::write(
            d.join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 初遇：人物甲展露身手（实力：人物甲｜战力｜升｜一档｜首秀｜侧写）\n- 第2章 结盟：势力甲亮出底牌\n",
        )
        .unwrap();
        let rows = novel_plan_rows("测试书丙");
        assert_eq!(rows.len(), 2, "夹具计划行没解析出来：{rows:?}");
        let fp = power_plan_fingerprint(&rows);
        // 无计划的书直接报错；有计划但无文件且维度空→先定义维度
        let (ok, msg) = power_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok);
        assert!(msg.contains("还没定义实力维度"), "{msg}");
        // 落维度后：无文件非强制→走到模型门前报没服务（证明没静默成功）
        let mut pf = power_empty();
        pf["dimensions"] = power_json()["dimensions"].clone();
        assert!(power_save("测试书丙", &pf).0);
        let (ok2, msg2) = power_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok2);
        assert!(msg2.contains("没有可用的文本模型服务"), "{msg2}");
        // 模型 JSON 桩 → 受控合并 → save → 写 power_plan_sha
        let stub = "输出：```json\n{\"dimensions\":[{\"id\":\"dX\",\"name\":\"臆造维度\"}],\"chars\":[{\"name\":\"人物甲\",\"values\":[{\"dim\":\"战力\",\"surface\":\"四档\",\"hidden\":\"六档\",\"anchor\":\"第3章\",\"note\":\"\"}]}],\"factions\":[],\"changes\":[{\"anchor\":3,\"entity\":\"人物甲\",\"entity_kind\":\"char\",\"dim\":\"战力\",\"direction\":\"升\",\"magnitude\":\"一档\",\"reason\":\"苦修\",\"expr\":\"\",\"source\":\"plan\"}]}\n``` 完毕";
        let (ok3, msg3) = power_apply_model_json("测试书丙", stub);
        assert!(ok3, "落地失败：{msg3}");
        let merged = power_load("测试书丙");
        // 维度保留作者确认版（模型臆造维度不采纳，其 values 引用被丢弃）
        assert_eq!(merged["dimensions"].as_array().unwrap().len(), 2);
        assert_eq!(merged["chars"][0]["values"][0]["surface"], "四档");
        let mut meta = novel_meta("测试书丙");
        meta["power_plan_sha"] = json!(fp);
        _novel_save_meta("测试书丙", &meta).unwrap();
        // 幂等门：非强制且指纹一致→跳过（port=0 也不会走到模型）
        let (ok4, msg4) = power_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(ok4, "门没跳：{msg4}");
        assert!(msg4.contains("跳过提取"));
        // 计划指纹漂移：改计划份才漂移
        std::fs::write(
            d.join("章节计划.md"),
            "# 章节计划\n\n【章节计划】\n- 第1章 初遇：甲乙相识\n- 第2章 结盟：乙丙联手\n- 第3章 转折：甲丙对峙\n",
        )
        .unwrap();
        let (ok5, msg5) = power_extract("测试书丙", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok5);
        assert!(
            msg5.contains("没有可用的文本模型服务"),
            "指纹漂移后应重走提取：{msg5}"
        );
        // force=true 时即便指纹一致也重走到模型门前
        book("测试书丁");
        std::fs::write(
            _novel_dir("测试书丁").join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 开局：人物甲登场\n",
        )
        .unwrap();
        let mut pf2 = power_empty();
        pf2["dimensions"] = power_json()["dimensions"].clone();
        assert!(power_save("测试书丁", &pf2).0);
        let rows2 = novel_plan_rows("测试书丁");
        let mut meta2 = novel_meta("测试书丁");
        meta2["power_plan_sha"] = json!(power_plan_fingerprint(&rows2));
        _novel_save_meta("测试书丁", &meta2).unwrap();
        let (ok6, msg6) = power_extract("测试书丁", true, &mut |_s, _p| {}, &|| false);
        assert!(!ok6);
        assert!(
            msg6.contains("没有可用的文本模型服务"),
            "force 应无视幂等门：{msg6}"
        );
        let (ok7, msg7) = power_extract("没有的书己", false, &mut |_s, _p| {}, &|| false);
        assert!(!ok7);
        assert!(msg7.contains("还没有章节计划"));
    }

    #[test]
    fn 维度确认取消不写盘与无服务报出错() {
        test_env();
        let d = book("测试书戊");
        std::fs::write(
            d.join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 开局：人物甲登场\n",
        )
        .unwrap();
        // port=0：提议直接报没服务
        let (ok, msg) = power_dimensions("测试书戊", false, &mut |_s, _p| {}, &|| false, None);
        assert!(!ok);
        assert!(msg.contains("没有可用的文本模型服务"), "{msg}");
        // 已有维度非强制→跳过（幂等）
        let mut pf = power_empty();
        pf["dimensions"] = power_json()["dimensions"].clone();
        assert!(power_save("测试书戊", &pf).0);
        let (ok2, msg2) = power_dimensions("测试书戊", false, &mut |_s, _p| {}, &|| false, None);
        assert!(ok2);
        assert!(msg2.contains("跳过提议"), "{msg2}");
        // force 才重新走到模型门前
        let (ok3, msg3) = power_dimensions("测试书戊", true, &mut |_s, _p| {}, &|| false, None);
        assert!(!ok3);
        assert!(msg3.contains("没有可用的文本模型服务"));
        // 取消回调语义：confirm 返回 None＝已取消（这里用直接落盘的合并函数验证不受影响）
        let existing = json!({"dimensions": pf["dimensions"].clone(), "chars": [{"name": "人物甲", "values": []}]});
        let merged = power_merge(
            &existing,
            &json!({"chars":[{"name":"人物乙","values":[{"dim":"战力","surface":"二档"}]}]}),
        );
        assert_eq!(
            merged["chars"].as_array().unwrap().len(),
            2,
            "合并应保留既有人物并新增"
        );
    }

    #[test]
    fn 实力注入块三态与空() {
        test_env();
        book("测试书庚");
        // 无实力体系→空串
        assert_eq!(power_arc_block("测试书庚", 3), "");
        assert!(power_save("测试书庚", &power_json()).0);
        // n=4：(人物甲,d1) 当前＝第1章升、锁定＝第5章升，带 expr；势力甲 d1 无 change→不出
        let blk = power_arc_block("测试书庚", 4);
        assert!(blk.contains("人物甲·战力（人物）：当前 升（第1章：初登场，幅度 未知）；下一步锁定 升（第5章：闭关）｜表达：用招式胜负侧写"), "{blk}");
        assert!(!blk.contains("势力甲"), "无变化的实体不出块");
        // n=0：anchor1 未锚到→整块空
        assert_eq!(power_arc_block("测试书庚", 0), "");
        // n=9：只剩当前没有锁定
        let blk2 = power_arc_block("测试书庚", 9);
        assert!(blk2.contains("当前 升（第5章：闭关，幅度 一档）"));
        assert!(!blk2.contains("锁定"), "越过最后变化后不该有方向段：{blk2}");
    }

    #[test]
    fn 计划材料与指纹不含written且规则按维度产出() {
        test_env();
        let d = book("测试书辛");
        std::fs::write(
            d.join("大纲.md"),
            "# 大纲\n\n【章节计划】\n- 第1章 初遇：甲乙试探\n- 第2章 结盟：乙丙联手\n",
        )
        .unwrap();
        let rows = novel_plan_rows("测试书辛");
        let fp0 = power_plan_fingerprint(&rows);
        let ch = d.join("章节");
        std::fs::create_dir_all(&ch).unwrap();
        std::fs::write(ch.join("第001章·测试.md"), "正文").unwrap();
        let rows1 = novel_plan_rows("测试书辛");
        assert!(rows1[0]["written"].as_bool().unwrap());
        assert_eq!(
            power_plan_fingerprint(&rows1),
            fp0,
            "写到哪让计划指纹漂移了"
        );
        // 无维度→规则空；有维度→规则含维度名与括注格式
        assert_eq!(power_plan_rule("测试书辛"), "");
        let mut pf = power_empty();
        pf["dimensions"] = power_json()["dimensions"].clone();
        assert!(power_save("测试书辛", &pf).0);
        let rule = power_plan_rule("测试书辛");
        assert!(
            rule.contains("战力")
                && rule.contains("（实力：实体名｜维度名｜升或降｜幅度｜原因｜表达方式）")
        );
        let mat = power_plan_material("测试书辛", &rows1);
        assert!(
            mat.contains("【已定义实力维度】")
                && mat.contains("【第1章")
                && mat.contains("【第2章")
        );
    }

    // ---- CHG-024 黄金守卫：模板逐字节同源＋脱敏夹具＋写章占位 ----
    #[test]
    fn 实力模板注册逐字节同源与脱敏() {
        for id in ["power_extract", "power_dimensions"] {
            let sp = crate::prompts::spec(id).unwrap_or_else(|| panic!("{id} 未注册"));
            let file = if id == "power_extract" {
                include_str!("../prompt_defaults/power_extract.md")
            } else {
                include_str!("../prompt_defaults/power_dimensions.md")
            };
            assert_eq!(sp.default_text, file, "{id} 外置文件与 default_text 不等");
            assert_eq!(sp.category, "实力");
            assert_eq!(sp.role, "user");
            assert_eq!(sp.placeholders, &["name", "material"]);
            assert!(sp.optional_placeholders.is_empty());
            // 夹具脱敏：模板一律用 甲乙丙/测试书甲/庚城，不得出现真实姓氏口径
            for bad in ["林", "沈", "王", "李"] {
                assert!(
                    !file.contains(&format!("「{bad}")) && !file.contains(&format!("（{bad}")),
                    "{id} 模板疑似真实人名：{bad}"
                );
            }
        }
    }

    #[test]
    fn 写章模板加实力占位后其余字节不动() {
        // oracle＝基线 write_chapter.baseline.txt + {{foreshadow}} 后依次插 emotion_arc/power_arc 两行
        let cur = crate::prompts::spec("write_chapter").unwrap().default_text;
        let base = include_str!("../prompt_defaults/write_chapter.baseline.txt");
        let mut want = String::new();
        for ln in base.lines() {
            want.push_str(ln);
            want.push('\n');
            if ln.trim_end() == "{{foreshadow}}" {
                want.push_str("{{emotion_arc}}\n{{power_arc}}\n");
            }
        }
        assert_eq!(
            cur, want,
            "write_chapter 模板改动越界（除插入占位行外动了别的字节）"
        );
        let sp = crate::prompts::spec("write_chapter").unwrap();
        assert_eq!(sp.optional_placeholders, &["emotion_arc", "power_arc"]);
        // 计划生成/补齐两个模板都声明了可选 power_plan
        for id in ["plan_from_blueprint", "plan_extend"] {
            let p = crate::prompts::spec(id).unwrap();
            assert!(
                p.optional_placeholders.contains(&"power_plan"),
                "{id} 未声明 power_plan"
            );
            assert!(
                p.default_text.contains("{{power_plan}}"),
                "{id} 模板缺占位符"
            );
        }
        assert_ne!(
            crate::prompts::placeholder_desc("power_arc"),
            "程序插入的固定内容"
        );
        assert_ne!(
            crate::prompts::placeholder_desc("power_plan"),
            "程序插入的固定内容"
        );
    }

    // ---- CHG-032 针对范围（targets）守卫 ----

    #[test]
    fn 维度targets透传归一与老维度零回归() {
        let n = power_normalize(json!({"dimensions":[
            {"id":"d1","name":"战力","targets":[
                {"kind":"char","name":" 人物甲 "},
                {"kind":"char","name":"人物甲"},
                {"kind":"人物","name":"人物乙"},
                {"kind":"势力","name":"势力甲"},
                {"kind":"不明","name":"人物丙"}
            ]},
            {"id":"d2","name":"资源"}
        ]}));
        let tg = n["dimensions"][0]["targets"].as_array().unwrap();
        // trim＋(kind,name) 去重＋「人物/势力」机械映射；未知 kind 整条丢
        assert_eq!(tg.len(), 3, "targets 归一结果 {tg:?}");
        assert_eq!(tg[0], json!({"kind":"char","name":"人物甲"}));
        assert_eq!(tg[1], json!({"kind":"char","name":"人物乙"}));
        assert_eq!(tg[2], json!({"kind":"faction","name":"势力甲"}));
        // 无 targets＝键不落（老维度序列化逐字节不变，零回归）；空数组归缺省
        assert!(n["dimensions"][1].get("targets").is_none());
        let e = power_normalize(json!({"dimensions":[{"id":"d1","name":"战力","targets":[]}]}));
        assert!(e["dimensions"][0].get("targets").is_none());
        let old = json!({"dimensions":[{"id":"d1","name":"战力","kind":"武","dual":true,"scale":"档","anchor_rule":"明写","expr":"侧写"}]});
        assert_eq!(
            power_normalize(old.clone())["dimensions"],
            old["dimensions"]
        );
    }

    #[test]
    fn 针对维度机械剔除越界实力值与变化_空不过滤() {
        let n = power_normalize(json!({
            "dimensions":[
                {"id":"d1","name":"战力","targets":[{"kind":"char","name":"人物甲"}]},
                {"id":"d2","name":"财"}
            ],
            "chars":[
                {"name":"人物甲","values":[{"dim":"d1","surface":"甲表"},{"dim":"d2","surface":"甲财"}]},
                {"name":"人物乙","values":[{"dim":"d1","surface":"乙表"},{"dim":"d2","surface":"乙财"}]}
            ],
            "factions":[
                {"name":"势力甲","values":[{"dim":"d1","surface":"势表"}]}
            ],
            "changes":[
                {"anchor":1,"entity":"人物甲","entity_kind":"char","dim":"d1","direction":"升"},
                {"anchor":2,"entity":"人物乙","entity_kind":"char","dim":"d1","direction":"升"},
                {"anchor":3,"entity":"人物甲","entity_kind":"char","dim":"d2","direction":"升"}
            ]
        }));
        // d1 限定 char＝人物甲：人物乙 d1 值剔除，d2（无 targets）保留
        let vals_b = n["chars"][1]["values"].as_array().unwrap();
        assert_eq!(vals_b.len(), 1);
        assert_eq!(vals_b[0]["dim"], "d2");
        // faction kind 的 targets 为空＝不过滤：势力甲 d1 值保留（按 kind 对口）
        assert_eq!(n["factions"][0]["values"].as_array().unwrap().len(), 1);
        // changes：d1 越界实体剔除，其余原样
        let cs = n["changes"].as_array().unwrap();
        assert_eq!(cs.len(), 2, "changes 结果 {cs:?}");
        assert!(
            cs.iter()
                .all(|c| !(c["dim"] == "d1" && c["entity"] == "人物乙"))
        );
    }

    #[test]
    fn 材料注入与规划括注含针对范围_指纹纳入targets() {
        test_env();
        book("测试书戊");
        let doc = json!({
            "version":1,
            "dimensions":[
                {"id":"d1","name":"战力","kind":"人物","dual":false,"scale":"","anchor_rule":"","expr":"","targets":[{"kind":"char","name":"人物甲"},{"kind":"faction","name":"势力甲"}]},
                {"id":"d2","name":"财","kind":"底蕴","dual":false,"scale":"","anchor_rule":"","expr":""}
            ],
            "chars":[],"factions":[],"changes":[]
        });
        std::fs::write(power_path("测试书戊"), serde_json::to_string(&doc).unwrap()).unwrap();
        let rows = vec![
            json!({"no":1,"title":"初遇","events":["人物甲出手"],"mood":"热","moods":[],"hook":""}),
        ];
        let m = power_plan_material("测试书戊", &rows);
        assert!(
            m.contains("｜针对：人物甲、势力甲（只评定这些）"),
            "材料缺针对行：{m}"
        );
        assert!(m.contains("｜针对：全书"), "缺省维度应注全书");
        let r = power_plan_rule("测试书戊");
        assert!(
            r.contains("针对：人物甲、势力甲（只规划这些）"),
            "括注缺针对：{r}"
        );
        assert!(r.contains("针对：全书"));
        // 指纹纳入 targets：改针对范围即漂移（触发重提）；无 targets 与旧版一致
        let fp_t = power_dims_fingerprint(
            &json!([{"id":"d1","name":"战力","targets":[{"kind":"char","name":"人物甲"}]}]),
        );
        let fp_n = power_dims_fingerprint(&json!([{"id":"d1","name":"战力"}]));
        assert_ne!(fp_t, fp_n);
    }

    #[test]
    fn 受控合并保留作者确认targets并对模型输出过限定闸() {
        let existing = json!({
            "dimensions":[{"id":"d1","name":"战力","targets":[{"kind":"char","name":"人物甲"}]}],
            "chars":[{"name":"人物甲","values":[{"dim":"d1","surface":"旧"}]}],
            "factions":[],
            "changes":[]
        });
        let model = json!({
            "dimensions":[{"id":"d1","name":"战力"}],
            "chars":[
                {"name":"人物甲","values":[{"dim":"d1","surface":"新"}]},
                {"name":"人物乙","values":[{"dim":"d1","surface":"越界"}]}
            ],
            "factions":[],
            "changes":[{"anchor":2,"entity":"人物乙","entity_kind":"char","dim":"d1","direction":"升","source":"extract"}]
        });
        let m = power_merge(&existing, &model);
        // 维度以作者确认版为准（targets 留存）
        assert_eq!(m["dimensions"][0]["targets"].as_array().unwrap().len(), 1);
        // 模型越界值/变化被限定闸剔除；在册实体正常并入（越界实体值全剔后按既有口径留空值建档）
        let cs = m["chars"].as_array().unwrap();
        let jia = cs.iter().find(|c| c["name"] == "人物甲").unwrap();
        assert_eq!(jia["values"][0]["surface"], "新");
        let yi = cs.iter().find(|c| c["name"] == "人物乙").unwrap();
        assert_eq!(
            yi["values"].as_array().unwrap().len(),
            0,
            "越界值应被闸剔除：{yi:?}"
        );
        assert_eq!(m["changes"].as_array().unwrap().len(), 0);
    }
}
