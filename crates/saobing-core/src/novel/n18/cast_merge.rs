//! n18::cast_merge
use super::*;

// ---------------------------------------------------------------- 人物状态卡合并（旧版 15216–15294）

/// 旧版 `cast_merge`：人物状态按姓名合并：新卡里有这个人就整块换掉，没有的旧块原样保留。
pub fn cast_merge(old: &str, new: &str) -> (String, usize, usize, usize) {
    let ocb = cast_mod::card_blocks(old);
    let ncb = cast_mod::card_blocks(new);
    let oo = &ocb.order;
    let no = &ncb.order;
    let alias = _cast_title_alias(oo, no);
    let mut hit_of: HashMap<String, Option<String>> = HashMap::new();
    for name in oo {
        let hit = if ncb.get(name).is_some() {
            Some(name.clone())
        } else {
            no.iter()
                .find(|x| alias.get(*x).map(|v| v == name).unwrap_or(false))
                .cloned()
        };
        hit_of.insert(name.clone(), hit);
    }
    let mut out: Vec<String> = Vec::new();
    let mut changed = 0usize;
    let mut added = 0usize;
    for name in oo {
        let hit = hit_of.get(name).cloned().flatten();
        let Some(hit) = hit else {
            if let Some(b) = ocb.get(name) {
                out.push(b.to_string());
            }
            continue;
        };
        let mut nb = ncb.get(&hit).unwrap_or("").to_string();
        if hit != *name {
            // 认出来是同一个人：标题仍旧用旧卡那个写法，别让卡上的名字一章一个样
            let body = nb
                .split_once('\n')
                .map(|(_, b)| b.to_string())
                .unwrap_or_default();
            nb = if body.is_empty() {
                format!("## {}", name)
            } else {
                format!("## {}\n{}", name, body)
            };
        }
        let old_body = ocb.get(name).unwrap_or("");
        let keep: Vec<String> = old_body
            .split('\n')
            .filter(|x| NOVEL_CARD_KEEP.iter().any(|m| x.contains(*m)) && !nb.contains(x.trim()))
            .map(|x| x.trim().to_string())
            .collect();
        if !keep.is_empty() {
            nb = format!("{}\n{}", nb.trim_end(), keep.join("\n"));
        }
        if _style_norm(&nb) != _style_norm(old_body) {
            changed += 1;
        }
        out.push(nb);
    }
    for name in no {
        let hit_none = hit_of.get(name).map(|h| h.is_none()).unwrap_or(true);
        let alias_in_o = alias
            .get(name)
            .map(|v| ocb.get(v).is_some())
            .unwrap_or(false);
        if hit_none && !alias_in_o {
            added += 1;
            if let Some(b) = ncb.get(name) {
                out.push(b.to_string());
            }
        }
    }
    let kept = oo
        .iter()
        .filter(|x| hit_of.get(*x).map(|h| h.is_none()).unwrap_or(false))
        .count();
    (out.join("\n\n"), changed, added, kept)
}

/// 旧版 `_cast_title_alias`：新卡里字面对不上旧卡的块标题，问模型是不是同一个人的另一种写法。
pub fn _cast_title_alias(old_names: &[String], new_names: &[String]) -> HashMap<String, String> {
    let fresh: Vec<&String> = new_names
        .iter()
        .filter(|x| !old_names.contains(*x))
        .collect();
    if cur_port() == 0 || old_names.is_empty() || fresh.is_empty() {
        return HashMap::new();
    }
    let prompt = format!(
        "下面是同一本小说《人物状态》卡里的两批块标题。\n\
旧的一批是上一版卡片里已经有的名字，新的一批是这一版新写的名字。\n\
任务：把**确定是同一个人**的旧名字和新名字配成一组。\n\
必须遵守：\n\
1. 只按名字判断。看不出来就别配，宁可不配也别配错——配错了会把两个人合成一个。\n\
2. 「妈妈」和「女儿」是两个人，别因为书里关系近就配成一组。\n\
3. 只输出 JSON 数组，形如 [[\"林雪\", [\"林雪（王姨之女）\", \"林雪儿\"]], …]；\n\
   一组里旧名字只能有一个。没有可配的就输出 []。\n\n\
【旧名字】\n{}\n\n【新名字】\n{}",
        old_names
            .iter()
            .map(|x| format!("- {}", x))
            .collect::<Vec<_>>()
            .join("\n"),
        fresh
            .iter()
            .map(|x| format!("- {}", x))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let r = match chat_auto(&prompt, SYS_PROMPT, 2048, 0.1) {
        Ok(r) => r,
        Err(_) => return HashMap::new(),
    };
    let mut alias: HashMap<String, String> = HashMap::new();
    for g in _cast_groups(&r.text) {
        let Some(arr) = g.as_array() else { continue };
        if arr.len() < 2 {
            continue;
        }
        // 约定是 [[旧名字, [新名字…]], …]：旧名字得真在册，不然配的是两个都不存在的人
        let old = py_or_str(arr.get(0)).trim().to_string();
        if !old_names.contains(&old) {
            continue;
        }
        let items: Vec<Value> = if arr[1].is_array() {
            arr[1].as_array().unwrap().clone()
        } else {
            vec![arr[1].clone()]
        };
        for xv in items {
            let x = py_or_str(Some(&xv)).trim().to_string();
            if new_names.contains(&x) {
                alias.entry(x).or_insert_with(|| old.clone());
            }
        }
    }
    alias
}

pub(super) fn py_or_str(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(x) => {
            if !py_truthy(x) {
                return String::new();
            }
            match x {
                Value::String(s) => s.clone(),
                Value::Bool(b) => {
                    if *b {
                        "True".to_string()
                    } else {
                        "False".to_string()
                    }
                }
                Value::Number(n) => n.to_string(),
                other => other.to_string(),
            }
        }
    }
}

#[cfg(test)]
mod continuity_tests {
    use super::*;

    #[test]
    fn 可变属性整行替换旧值_标记行程序回填() {
        let old = "## 人物甲\n- 性别：男\n- 身份：甲职\n\
- 状态：[进行中] 剧情要点A（第3章）\n\
- 状态：[不可逆] 剧情要点B（第2章）\n\
- 状态：[作者确认] 口径C\n";
        let new = "## 人物甲\n- 性别：男\n- 身份：甲职\n\
- 状态：[进行中] 剧情要点A2（第4章）\n";
        let (merged, changed, added, kept) = cast_merge(old, new);
        assert_eq!(changed, 1);
        assert_eq!(added, 0);
        assert_eq!(kept, 0);
        // 新值整行替换旧值：旧的可变属性行不再跨章累积
        assert!(merged.contains("- 状态：[进行中] 剧情要点A2（第4章）"));
        assert!(!merged.contains("剧情要点A（第3章）"));
        // 恒定/不可逆/作者确认行仍由程序强制回填
        assert!(merged.contains("[不可逆] 剧情要点B（第2章）"));
        assert!(merged.contains("[作者确认] 口径C"));
    }

    #[test]
    fn 未出场人物整块保留() {
        let old = "## 人物甲\n- 性别：男\n- 状态：[进行中] 剧情要点A（第3章）\n\n\
## 人物乙\n- 性别：女\n- 状态：[进行中] 剧情要点B（第2章）\n";
        let new = "## 人物甲\n- 性别：男\n- 状态：[进行中] 剧情要点A2（第4章）\n";
        let (merged, changed, added, kept) = cast_merge(old, new);
        assert_eq!(changed, 1);
        assert_eq!(added, 0);
        assert_eq!(kept, 1);
        assert!(merged.contains("剧情要点B（第2章）"));
    }
}
