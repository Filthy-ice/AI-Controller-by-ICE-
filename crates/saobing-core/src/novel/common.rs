//! 小说模块共用的小工具（纯函数；避免各 nXX 模块重复定义）。
#![allow(dead_code)]
use super::*;

pub fn ch_len(s: &str) -> usize {
    s.chars().count()
}

pub fn first_n(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn last_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let start = c.len().saturating_sub(n);
    c[start..].iter().collect()
}

pub fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tchars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tail_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    let start = v.len().saturating_sub(n);
    v[start..].iter().collect()
}

pub fn vstr(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

pub fn nws(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

pub fn no_ws_len(s: &str) -> usize {
    nws(s)
}

pub fn squash_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn file_name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn basename(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn relpath(p: &Path, base: &Path) -> String {
    match p.strip_prefix(base) {
        Ok(r) => r.to_string_lossy().into_owned(),
        Err(_) => p.to_string_lossy().into_owned(),
    }
}

pub fn jstr(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(false)) => String::new(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

pub fn to_i64_val(v: &Value) -> i64 {
    if let Some(x) = v.as_i64() {
        x
    } else if let Some(x) = v.as_u64() {
        x as i64
    } else if let Some(x) = v.as_f64() {
        x as i64
    } else if let Some(s) = v.as_str() {
        s.trim().parse::<f64>().map(|f| f as i64).unwrap_or(0)
    } else {
        0
    }
}

pub fn ch_pos(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

pub fn py_disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn round_n(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub fn ws_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s").unwrap())
}

pub fn vi(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_u64().map(|x| x as i64))
        .or_else(|| v.as_f64().map(|x| x as i64))
        .unwrap_or(0)
}

pub fn vstrs(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn tail_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let start = c.len().saturating_sub(n);
    c[start..].iter().collect()
}

pub fn split_after_chars(s: &str, delims: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        if delims.contains(ch) && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    let target = if dst.is_dir() {
        dst.join(src.file_name().unwrap_or_default())
    } else {
        dst.to_path_buf()
    };
    match std::fs::rename(src, &target) {
        Ok(_) => Ok(()),
        Err(_) => {
            copy_tree(src, &target)?;
            if src.is_dir() {
                std::fs::remove_dir_all(src)
            } else {
                std::fs::remove_file(src)
            }
        }
    }
}

pub fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copy_tree(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(src, dst).map(|_| ())
    }
}

/// QCK-239 统一连续性口径：4 处校验提示词共用的通用规则（只写通用表述，不举具体例子）。
/// 语义判断交给模型，代码只负责把同一段规则注入到草稿校验／事实复核／验收硬约束／写前核对里。
/// QCK-276 修正：把「物件的拥有/持有本身」（持续/恒定事实，默认延续）与「具体时刻的佩戴/持有状态」
/// （可变属性，随场景自然变化不需要交代）分成两层，避免自然摘戴被误判矛盾、也避免延续被误判倒退。
pub const CONTINUITY_RULES: &str = "连续性统一口径：\n\
· 带「（第N章）」标注的条目按截至该章理解；\n\
· 持续/恒定事实（长期身份关系、不可逆事实、物件的拥有/持有本身与长期稳定的佩戴习惯等）默认延续到本章：\
没有明确改变交代就按原状态理解，本章按原状态写不算矛盾；\n\
· 具体时刻的佩戴/持有状态属于可变属性：随场景、时段、活动按生活常理自然变化\
（戴上、脱下、摘下、放下、换上等各类自然变化，不限于所列）不需要改变交代，不算矛盾；\
某一刻该不该延续按物件性质和当时场景判断；穿着、位置、情绪、身体状况等可变属性跨章/跨天自然变化同样不算矛盾；\n\
· 已有明确改变记录（取下/丢失/损坏/送人/换上等）时以最新明确状态为准，本章与之冲突才报；\n\
· 仍然要报：同一章同一时间点自相矛盾、违反[不可逆]/[作者确认]口径、\
变化在本章时间跨度内不可能、数量/件数写错。\n";

/// QCK-239 同一口径的短版：验收约束条目按 NOVEL_REQ_ITEM_CHARS 截断，只留一句通用表述。
/// QCK-276 同步三层语义并压回 NOVEL_REQ_ITEM_CHARS（60 字）上限内：持续事实默认延续 + 具体时刻佩戴/持有按场景自然变化。
pub const CONTINUITY_RULES_SHORT: &str = "持续/恒定事实无改变交代默认延续；具体时刻佩戴/持有等可变属性按场景自然变化，\
按最新明确记录理解，跨章/跨天不算矛盾";

/// QCK-239 旧章历史条目的可变属性豁免句：写前/验收提示里凡是带旧章记录的地方都用这一句。
pub const CONTINUITY_OLD_HISTORY_EXEMPT: &str = "人物可变属性（穿着、具体时刻的佩戴/持有状态、位置、情绪、身体状况等）\
随场景/时段/活动按生活常理自然变化（戴上、脱下、摘下、放下、换上等，不限于所列），\
以及持续/恒定事实没有改变交代时按原状态延续，都不算违反；\
只有本章与最新明确记录冲突、或这种变化在本章时间跨度内不可能，才判违反";

/// QCK-276 章节计划版口径：蓝图→全书计划、分批续排、本卷细化、单章补排、计划审核全链路注入。
/// 与写章版同三层语义，差别在判定对象是「计划行」：计划没提到某持续事实不等于它改变/丢失。
pub const CONTINUITY_RULES_PLAN: &str = "连续性统一口径（章节计划版）：\n\
· 带「（第N章）」标注的条目按截至该章理解；\n\
· 持续/恒定事实（长期身份关系、不可逆事实、物件的拥有/持有本身与长期稳定的佩戴习惯等）默认延续到本批计划：\
没有明确改变交代就按原状态理解；计划没提到某持续事实不等于它改变/丢失，不得据此判倒退或改写；\n\
· 具体时刻的佩戴/持有状态属于可变属性：随场景、时段、活动按生活常理自然变化\
（戴上、脱下、摘下、放下、换上等各类自然变化，不限于所列）不需要改变交代，不算倒退；\
穿着、位置、情绪、身体状况等跨章/跨天自然变化同样不算倒退；\n\
· 已有明确改变记录（取下/丢失/损坏/送人/换上等）时以最新明确状态为准，计划与之冲突才报/才改；\n\
· 仍然要报/要改：同一章同一时间点自相矛盾、违反[不可逆]/[作者确认]口径、\
变化在本章时间跨度内不可能、数量/件数写错、把已确认事实写成尚未发生。\n";

/// QCK-276 蓝图版口径：续写蓝图生成与两道蓝图校对注入——蓝图起点承接原书结尾的既定事实，
/// 蓝图可以规划后续改变（新的剧情记录），但不得无依据把起点状态写成已经改变/丢失。
pub const CONTINUITY_RULES_BLUEPRINT: &str = "连续性统一口径（蓝图版）：蓝图起点承接原书结尾/已写内容的既定事实：\n\
持续/恒定事实（长期身份关系、不可逆事实、物件的拥有/持有本身与长期稳定的佩戴习惯等）\
无明确改变交代默认延续；蓝图可以规划后续改变（那是新的剧情记录），\
但不得无依据把起点状态写成已经改变/丢失；具体时刻的佩戴/持有状态随场景/时段/活动按生活常理自然变化\
（戴上、脱下、摘下、放下、换上等，不限于所列），不需要改变交代；\
校对时蓝图没提到某持续事实不算矛盾，不得据此删改；有明确改变记录时以最新为准。\n";

pub fn fs_move(src: &Path, dst: &Path) -> std::io::Result<()> {
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
        if src.is_dir() {
            std::fs::create_dir_all(dst)?;
            for e in std::fs::read_dir(src)? {
                let e = e?;
                copy_tree(&e.path(), &dst.join(e.file_name()))?;
            }
            Ok(())
        } else {
            if let Some(p) = dst.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(src, dst).map(|_| ())
        }
    }
    copy_tree(src, dst)?;
    if src.is_dir() {
        std::fs::remove_dir_all(src)
    } else {
        std::fs::remove_file(src)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QCK-276 口径修正守卫：五个连续性常量都保住三层语义的关键短语，
    /// 且把「拥有/持有本身」（持续事实）与「具体时刻的佩戴/持有状态」（可变属性）分开写。
    #[test]
    fn 连续性口径三层语义关键短语在位() {
        for c in [
            CONTINUITY_RULES,
            CONTINUITY_RULES_PLAN,
            CONTINUITY_RULES_BLUEPRINT,
        ] {
            assert!(
                c.contains("物件的拥有/持有本身"),
                "缺持续事实层（拥有/持有本身）：{c:?}"
            );
            assert!(c.contains("具体时刻的佩戴/持有状态"), "缺可变属性层：{c:?}");
            assert!(c.contains("不限于所列"), "缺自然变化不限于所列：{c:?}");
            assert!(c.contains("默认延续"), "缺默认延续：{c:?}");
        }
        assert!(CONTINUITY_RULES.contains("带「（第N章）」标注的条目按截至该章理解"));
        assert!(CONTINUITY_RULES.contains("以最新明确状态为准"));
        assert!(CONTINUITY_RULES.contains("数量/件数写错"));
        assert!(CONTINUITY_RULES_PLAN.contains("计划没提到某持续事实不等于它改变/丢失"));
        assert!(CONTINUITY_RULES_PLAN.contains("连续性统一口径（章节计划版）"));
        assert!(CONTINUITY_RULES_BLUEPRINT.contains("连续性统一口径（蓝图版）"));
        assert!(CONTINUITY_RULES_BLUEPRINT.contains("蓝图起点承接原书结尾/已写内容的既定事实"));
        assert!(CONTINUITY_RULES_BLUEPRINT.contains("蓝图可以规划后续改变"));
        assert!(CONTINUITY_RULES_BLUEPRINT.contains("校对时蓝图没提到某持续事实不算矛盾"));
        assert!(CONTINUITY_RULES_SHORT.contains("持续/恒定事实无改变交代默认延续"));
        assert!(CONTINUITY_RULES_SHORT.contains("具体时刻佩戴/持有等可变属性按场景自然变化"));
        assert!(
            CONTINUITY_OLD_HISTORY_EXEMPT.contains("戴上、脱下、摘下、放下、换上等，不限于所列")
        );
        assert!(CONTINUITY_OLD_HISTORY_EXEMPT.contains("持续/恒定事实没有改变交代时按原状态延续"));
    }

    /// QCK-276 旧口径清零：把拥有事实与具体时刻佩戴混为一谈的旧句子不得回流（禁字面用拼接构造防自命中）。
    #[test]
    fn 旧连续性混写口径已清零() {
        let bad_hold = ["一直佩戴", "/持有且无改变交代的物件"].concat();
        let bad_carry = ["携带", "/持有物"].concat();
        let bad_state = ["持续/恒", "定状态"].concat();
        let all = [
            CONTINUITY_RULES,
            CONTINUITY_RULES_SHORT,
            CONTINUITY_OLD_HISTORY_EXEMPT,
            CONTINUITY_RULES_PLAN,
            CONTINUITY_RULES_BLUEPRINT,
            include_str!("common.rs"),
        ];
        for src in &all {
            assert!(!src.contains(bad_hold.as_str()), "残留旧持有口径：{src:?}");
            assert!(!src.contains(bad_carry.as_str()), "残留旧携带口径");
            assert!(!src.contains(bad_state.as_str()), "残留旧措辞：{bad_state}");
        }
    }

    /// QCK-276 注入守卫：章节计划版口径进入蓝图→计划→细化→审核全链路入口。
    #[test]
    fn 章节计划版口径注入各计划入口() {
        let arc = include_str!("n06/novel_archive_path.rs");
        assert!(
            arc.contains("(\"continuity_plan\", CONTINUITY_RULES_PLAN.to_string())"),
            "蓝图→全书/章节计划的模板占位符没传口径"
        );
        assert!(
            arc.contains("format!(\"{}\\n\", CONTINUITY_RULES_PLAN)"),
            "首批计划组装段没追加口径"
        );
        let ext = include_str!("n06/novel_extend_outline.rs");
        assert!(
            ext.contains("total_rule, first_day_rule, CONTINUITY_RULES_PLAN"),
            "分批续排 total_rule 没注入口径"
        );
        assert!(
            ext.contains("q2.push_str(&format!(\"\\n{CONTINUITY_RULES_PLAN}\"))"),
            "单章补排没注入口径"
        );
        let audit = include_str!("n06/plan_audit.rs");
        assert_eq!(
            audit.matches("CONTINUITY_RULES_PLAN);").count(),
            6,
            "六道计划核查没全接连续性口径"
        );
        let vol = include_str!("n05/volume.rs");
        assert_eq!(
            vol.matches("(\"continuity_plan\", CONTINUITY_RULES_PLAN.to_string())")
                .count(),
            2,
            "本卷细化两条模板没传口径"
        );
        assert!(
            vol.contains("CONTINUITY_RULES_PLAN\n            ));"),
            "单章计划补排没注入口径"
        );
        let cal = include_str!("n04.rs");
        assert!(
            cal.contains("(\"continuity_plan\", CONTINUITY_RULES_PLAN.to_string())"),
            "校准大纲没传口径"
        );
    }

    /// QCK-276 模板守卫：四份计划模板含占位符；prompts 注册表已声明该占位符（否则渲染会留字面量）。
    #[test]
    fn 计划模板含连续性占位符且已注册() {
        for f in [
            include_str!("../prompt_defaults/plan_from_blueprint.md"),
            include_str!("../prompt_defaults/detail_volume.md"),
            include_str!("../prompt_defaults/detail_volume_confirmed.md"),
            include_str!("../prompt_defaults/plan_calibrate.md"),
        ] {
            assert!(
                f.contains("{{continuity_plan}}"),
                "模板缺连续性口径占位符：{f:?}"
            );
        }
        for id in [
            "plan_from_blueprint",
            "detail_volume",
            "detail_volume_confirmed",
            "plan_calibrate",
        ] {
            let sp = crate::prompts::spec(id).unwrap();
            assert!(
                sp.placeholders.contains(&"continuity_plan"),
                "{id} 未声明 continuity_plan"
            );
            assert_ne!(
                crate::prompts::placeholder_desc("continuity_plan"),
                "程序插入的固定内容",
                "continuity_plan 缺含义说明"
            );
        }
        // 死规则句已按口径限定，不再是无条件的「一律不许倒退」。
        let dv = include_str!("../prompt_defaults/detail_volume.md");
        assert!(dv.contains("人物状态和已经发生过的事实一律不许倒退（按下面的连续性统一口径判"));
        let dvc = include_str!("../prompt_defaults/detail_volume_confirmed.md");
        assert!(dvc.contains("人物状态和已发生的事实不许倒退（按下面的连续性统一口径判"));
        let cal = include_str!("../prompt_defaults/plan_calibrate.md");
        assert!(cal.contains("凡是已经发生过的事实和人物状态都不许倒退（按下面的连续性统一口径判"));
    }

    /// QCK-276 蓝图链守卫：续写蓝图生成与两道校对接蓝图版口径；开书蓝图按豁免不注入。
    #[test]
    fn 蓝图链注入蓝图版口径且开书蓝图豁免() {
        let mem = include_str!("n06/novel_memory_prompt.rs");
        assert!(
            mem.contains(
                "format!(\"{NOVEL_BLUEPRINT_IMPORT_FMT}\\n{CONTINUITY_RULES_BLUEPRINT}\")"
            ),
            "续写蓝图格式没拼进蓝图版口径"
        );
        let arc = include_str!("n06/novel_archive_path.rs");
        assert_eq!(
            arc.matches("base, CONTINUITY_RULES_BLUEPRINT);").count(),
            2,
            "两道蓝图校对没全接蓝图版口径"
        );
        let create = include_str!("n06/novel_create.rs");
        assert!(
            !create.contains("CONTINUITY_RULES_BLUEPRINT"),
            "开书蓝图被误注入续写连续性口径"
        );
    }

    /// QCK-276 临时状态卡守卫：推进规则新增「不得从卡上删掉」的持续事实条目。
    #[test]
    fn 临时状态卡推进含持续事实不得删条() {
        let st = include_str!("n06/plan_state.rs");
        assert!(st.contains("计划没提到不等于改变或丢失，不得从卡上删掉"));
        assert!(st.contains("具体时刻的佩戴/持有状态属于可变属性"));
        assert!(st.contains("已有明确改变记录（取下/丢失/损坏/送人/换上等）时以最新明确状态为准"));
    }

    /// QCK-276 脱敏守卫：口径常量与本轮改动的注入代码只写通用表述，不举具体物件/人名例子。
    #[test]
    fn 口径与注入代码不举具体物件例子() {
        let banned = [
            ["戒", "指"].concat(),
            ["眼", "镜"].concat(),
            ["项", "链"].concat(),
            ["手", "表"].concat(),
            ["耳", "环"].concat(),
            ["玉", "佩"].concat(),
        ];
        let consts = [
            CONTINUITY_RULES,
            CONTINUITY_RULES_SHORT,
            CONTINUITY_OLD_HISTORY_EXEMPT,
            CONTINUITY_RULES_PLAN,
            CONTINUITY_RULES_BLUEPRINT,
        ];
        for c in &consts {
            for b in &banned {
                assert!(!c.contains(b.as_str()), "口径常量出现具体物件名 {b}：{c:?}");
            }
        }
        let srcs = [
            include_str!("common.rs"),
            include_str!("n06/novel_archive_path.rs"),
            include_str!("n06/novel_memory_prompt.rs"),
            include_str!("n06/novel_extend_outline.rs"),
            include_str!("n06/plan_audit.rs"),
            include_str!("n06/plan_state.rs"),
            include_str!("n05/volume.rs"),
            include_str!("n04.rs"),
            include_str!("../prompt_defaults/plan_from_blueprint.md"),
            include_str!("../prompt_defaults/detail_volume.md"),
            include_str!("../prompt_defaults/detail_volume_confirmed.md"),
            include_str!("../prompt_defaults/plan_calibrate.md"),
        ];
        let old_common = ["一直佩戴", "/持有且无改变交代的物件"].concat();
        for (i, s) in srcs.iter().enumerate() {
            for b in &banned {
                assert!(!s.contains(b.as_str()), "注入处 {i} 出现具体物件名 {b}");
            }
            if i == 0 {
                assert!(
                    !s.contains(old_common.as_str()),
                    "common.rs 残留旧持有口径字面"
                );
            }
        }
    }
}
