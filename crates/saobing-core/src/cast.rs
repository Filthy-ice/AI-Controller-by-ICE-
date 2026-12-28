//! 人物表与人物关系：文笔库存 `文笔库/.人物/`，小说工坊存 `<书目录>/.人物/`，
//! 两边各一份**互不读写、互不复制**（工坊侧没表就是没表，QCK-253 起不再从文笔库迁移）。
//! 工坊侧那一份的入口在 `cast::workshop`（QCK-248）。
//! 口径照旧版 `llama-console.py:16371-18914`（12-15 现文件 `0ff66ad8`）。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use crate::novel;
use crate::style;

pub const SUB_CAST: &str = ".人物";
pub const SNAP_SUB: &str = "保存点";
pub const HIST_SUB: &str = "历史";
/// 表的口径号：1＝一人只存一个身份、边不分头；2＝多身份＋边带角色头
pub const SCHEMA: u64 = 2;
pub const DEIXIS: &str = "这那他它该此某哪";

/// 关系词按「甲在左、乙在右」的性别要求；方向不明确或不限性别的返回 None。
pub(crate) fn rel_expected_sexes(rel: &str) -> Option<(&'static str, &'static str)> {
    Some(match rel.trim() {
        "父子" => ("男", "男"),
        "父女" => ("男", "女"),
        "母子" => ("女", "男"),
        "母女" => ("女", "女"),
        "兄弟" => ("男", "男"),
        "姐妹" => ("女", "女"),
        "兄妹" => ("男", "女"),
        "姐弟" => ("女", "男"),
        "夫妻" | "夫妇" => return None,
        _ => return None,
    })
}

/// 角色词归属：返回 (是否长辈/父母, 该角色性别)；只认父母子女这组清晰角色。
pub(crate) fn role_parent_child(role: &str) -> Option<(bool, &'static str)> {
    Some(match role.trim() {
        "父亲" | "爸爸" | "爹" | "父" | "养父" | "继父" => (true, "男"),
        "母亲" | "妈妈" | "娘" | "母" | "养母" | "继母" => (true, "女"),
        "儿子" | "子" | "养子" | "继子" => (false, "男"),
        "女儿" | "闺女" | "女" | "养女" | "继女" => (false, "女"),
        _ => return None,
    })
}

pub(crate) fn rel_from_parent_child(parent_sex: &str, child_sex: &str) -> Option<&'static str> {
    Some(match (parent_sex, child_sex) {
        ("男", "男") => "父子",
        ("男", "女") => "父女",
        ("女", "男") => "母子",
        ("女", "女") => "母女",
        _ => return None,
    })
}

/// 第一关系优先统一口径：注入全部关系提示词入口（扫描/完善/审核/补边/更新/对账），
/// 语义判断交给模型，代码不做按关系词组合的语义摘边。
pub const REL_PRIMARY_RULES: &str = "同一对人物之间，第一关系优先，必须报、必须留，写章与判断以第一关系为准。第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系）；第二层＝这一对之间别的关系（情人等，凡你按原文能理解坐实的其它关系都算，不限于配偶/情人），与第一层并存保留；第三层同理。这一对若没有血亲/明面关系，它们之间别的关系（情人等任何按原文能坐实的关系）就作为第一层，正常建边、正常显示，绝不因为没有亲缘第一层就不报、不显示或丢掉。第二层是否成立由你按原文判断：能理解、能坐实两人之间确实有这层关系就建，不必原文逐字写明；玩笑、昵称、打趣式称呼不算关系成立，不建第二层，更不得用来否定或顶掉第一关系。是否血亲/明面、是否成立、哪层是第一关系，全由你按原文判断。每条边用 layer 标层级：第一关系=1，第二关系=2，第三层=3。同一对人物已有第一层血亲/明面关系时，第二层只能是与之不同种类的关系（按原文能坐实的别的关系），不得把另一种血亲/明面关系放进第二层，已放进第二层的第一层种类关系边判删，也不得把与第一层同种的关系换方向重复建边。按原文能坐实两者都真实存在的照旧并存保留，不受本句种类限制。同一对人物第一层只报一条：按原文最基础、最坐实的那条血亲/明面关系；另一种第一层种类关系与之常理互斥、按原文又坐实不了同时存在的，不建、已建的判删；按原文能坐实两者都真实存在的，照旧并存保留。两种关系能否在同一对人物身上同时成立，按正常人的常识判断：常理上不能并存的关系，除非按原文能坐实多层都真实存在，否则不建、已建的无依据边判删；按原文能坐实的多层关系照旧并存保留。本条只约束无依据推断，是否同种、是否常理互斥、是否成立，全由你按原文与常理判断。";

/// 关系层次编号的机械读取：整数 1..=3，缺省/非法按 1。只做归一与夹取，
/// 绝不按关系词组合判层或摘边——判层语义全在提示词交模型。
pub(crate) fn norm_layer(v: Option<&Value>) -> i64 {
    let raw = match v {
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(x)) => x.trim().parse::<i64>().ok(),
        _ => None,
    };
    raw.unwrap_or(1).clamp(1, 3)
}

/// QCK-331（QCK-332 扩九词）：叙事角色词表（对读者的叙事地位，区别于故事内身份 kinds）；模型只许输出这九词，词表外值视为空。
pub const NROLE_WORDS: [&str; 9] = [
    "男主",
    "女主",
    "主角",
    "重要配角",
    "配角",
    "重要反派",
    "反派",
    "灰度",
    "路人",
];

/// 叙事角色机械归一：词表内原样返回，词表外（含空/空白）返回空串。
pub fn norm_nrole(v: &str) -> &'static str {
    let t = v.trim();
    NROLE_WORDS.iter().copied().find(|w| *w == t).unwrap_or("")
}

pub fn generic() -> &'static HashSet<&'static str> {
    static G: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        [
            "她",
            "他",
            "它",
            "我",
            "你",
            "您",
            "俩人",
            "两人",
            "二人",
            "对方",
            "那人",
            "那个人",
            "这个女人",
            "那个男人",
            "这女人",
            "那女人",
            "男人",
            "女人",
            "女孩",
            "男孩",
            "姑娘",
            "少年",
            "少女",
            "少妇",
            "人妻",
        ]
        .into_iter()
        .collect()
    })
}

pub fn kin() -> &'static HashSet<&'static str> {
    static K: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        [
            "爸爸", "妈妈", "父亲", "母亲", "女儿", "儿子", "丈夫", "妻子", "老婆", "老公", "哥哥",
            "姐姐", "弟弟", "妹妹", "爷爷", "奶奶", "公公", "婆婆", "儿媳", "女婿", "叔叔", "阿姨",
            "舅舅", "姑姑", "嫂子", "小姨",
        ]
        .into_iter()
        .collect()
    })
}

pub fn cast_dir(style_root: &Path) -> PathBuf {
    style_root.join(SUB_CAST)
}

pub fn abspath(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stamp() -> String {
    let out = std::process::Command::new("date")
        .arg("+%Y%m%d-%H%M%S")
        .output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

fn stamp_human() -> String {
    let out = std::process::Command::new("date")
        .arg("+%Y-%m-%d %H:%M:%S")
        .output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

fn str_arr(v: &Value, k: &str) -> Vec<String> {
    arr(v, k)
        .iter()
        .filter_map(|x| x.as_str())
        .map(|x| x.to_string())
        .collect()
}

fn i64_of(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn pretty_write(path: &Path, v: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    let text = serde_json::to_string_pretty(v).map_err(|e| format!("序列化失败：{e}"))?;
    std::fs::write(&tmp, text).map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))
}

/// QCK-296：叙述身份词提示词通用口径句——所有产出称呼的提示词用 concat! 编译期拼同一句，
/// 运行期常量 [`relations::NARRATION_CALL_PROMPT_RULE`] 与本宏字面同源同文。
macro_rules! narration_call_rule {
    () => {
        "叙述身份词（描述关系身份、当面喊不出口的名词，例：妻子/丈夫/父亲/母亲/儿子/女儿/岳父/岳母/公公/婆婆/老伴）不进称呼栏，除非原文对白里逐字有人这么喊；"
    };
}

mod age;
mod book;
mod calls;
mod card_relations;
mod faction;
mod faction_dedup;
mod history;
mod items;
mod items_dedup;
mod items_guard;
mod merge;
mod model;
mod names;
mod prompt_graph;
mod reconcile;
mod refine;
mod relation_audit;
mod relations;
mod scan_core;
mod slots;
mod snapshots;
mod store;
mod update;
pub mod workshop;
pub use age::*;
pub use book::*;
pub use calls::*;
pub use card_relations::*;
pub use faction::*;
pub use faction_dedup::*;
pub use history::*;
pub use items::*;
pub use items_dedup::*;
pub use items_guard::*;
pub use merge::*;
pub use model::*;
pub use names::*;
pub use prompt_graph::*;
pub use reconcile::*;
pub use refine::*;
pub use relation_audit::*;
pub use relations::*;
pub use scan_core::*;
pub use slots::*;
pub use snapshots::*;
pub use store::*;
pub use update::*;

#[cfg(test)]
mod tests {
    #[test]
    fn 年龄性别提示要求上下文推断() {
        assert!(super::SCAN_PROMPT.contains("3.2 原文没有直接写年龄或性别"));
        assert!(super::SCAN_PROMPT.contains("必须照抄成一个精确值"));
        assert!(super::SCAN_PROMPT.contains("禁止把明确写出的年龄改成区间或约数"));
        assert!(super::SCAN_PROMPT.contains("不要只凭名字常见就猜"));
        assert!(super::CAST_UPDATE_PROMPT.contains("必须照抄那个精确值"));
        assert!(super::CAST_UPDATE_PROMPT.contains("新增人物的性别优先照原文"));
        assert!(super::CAST_UPDATE_PROMPT.contains("时间过了多久"));
        assert_eq!(super::norm_sex("男性"), "男");
        assert_eq!(super::norm_sex("女性"), "女");
        assert_eq!(super::norm_sex("不详"), "");
    }

    #[test]
    fn 扫描单独记录年龄依据并定位明写原句() {
        assert!(super::SCAN_PROMPT.contains("age_quote"));
        assert!(super::SCAN_PROMPT.contains("推断年龄时 age_quote 留空"));
        assert!(super::SCAN_PROMPT.contains("不能拿别人的年龄句当依据"));
        let piece = "人物甲今年才十二岁，背着书包上学。旁人乙今年15岁。人物丙站在门口。";
        assert_eq!(
            super::_locate_age_sentence(piece, "人物甲", "12岁").as_deref(),
            Some("人物甲今年才十二岁，背着书包上学")
        );
        // 没人称可优先时取第一条命中的句子（归属交模型判）
        assert_eq!(
            super::_locate_age_sentence(piece, "路人丁", "15岁").as_deref(),
            Some("旁人乙今年15岁")
        );
        assert_eq!(super::_locate_age_sentence(piece, "人物丙", "30岁"), None);
        assert_eq!(super::_locate_age_sentence("", "人物甲", "12岁"), None);
    }

    #[test]
    fn 明写字面年龄形式与提示词承诺对齐() {
        // 提示词已承诺这些形式算明写（规则 3.1），程序侧字面口径同步兑现
        assert!(super::SCAN_PROMPT.contains("年满十二"));
        assert!(super::SCAN_PROMPT.contains("年方二十"));
        for (cue, n) in [
            ("年方二十", 20i64),
            ("年满十二", 12),
            ("年仅十六", 16),
            ("年已四十", 40),
            ("十八周岁", 18),
            ("18周岁", 18),
            ("年方 二十", 20),
            ("年方12", 12),
            ("才十二岁", 12),
            ("他今年 12 岁", 12),
            ("人物甲的12岁生日", 12),
            // 既有口径不变：本函数只做字面取数，约数由 cast_age_is_approx 判
            ("约二十岁", 20),
        ] {
            assert_eq!(super::cast_age_digit_before_sui(cue), Some(n), "{cue}");
        }
        // 反例：时段串、含糊串、裸中文数字、无数字的「岁数」说法都不取
        assert_eq!(super::cast_age_digit_before_sui("第二十年"), None);
        assert_eq!(super::cast_age_digit_before_sui("十五六"), None);
        assert_eq!(super::cast_age_digit_before_sui("十二"), None);
        assert_eq!(super::cast_age_digit_before_sui("三百六十五天"), None);
        assert_eq!(super::cast_age_digit_before_sui("两年后"), None);
        assert_eq!(super::cast_age_digit_before_sui("他岁数不小"), None);
    }

    #[test]
    fn 字面明写形式的来源初判() {
        assert_eq!(
            super::cast_age_src_of("20", &["年方二十".to_string()]),
            super::AGE_SRC_EXPLICIT
        );
        assert_eq!(
            super::cast_age_src_of("12", &["年满十二".to_string()]),
            super::AGE_SRC_EXPLICIT
        );
        assert_eq!(
            super::cast_age_src_of("18", &["十八周岁".to_string()]),
            super::AGE_SRC_EXPLICIT
        );
        // 数字与年龄值不相等仍判推断（前缀形式也不放宽）
        assert_eq!(
            super::cast_age_src_of("12", &["年方二十".to_string()]),
            super::AGE_SRC_INFERRED
        );
    }

    #[test]
    fn 明写原句定位覆盖周岁与年方形式() {
        assert_eq!(
            super::_locate_age_sentence(
                "人物甲年方二十，站在门口。旁人乙今年15岁。",
                "人物甲",
                "20岁"
            )
            .as_deref(),
            Some("人物甲年方二十，站在门口")
        );
        assert_eq!(
            super::_locate_age_sentence("人物丙年满十八周岁，已成年。", "人物丙", "18岁")
                .as_deref(),
            Some("人物丙年满十八周岁，已成年")
        );
        assert_eq!(
            super::_locate_age_sentence("人物丁今年18周岁，刚入学。", "人物丁", "18岁").as_deref(),
            Some("人物丁今年18周岁，刚入学")
        );
        // 定位不到时仍返回 None：归属与明写交模型判，程序不猜语义
        assert_eq!(
            super::_locate_age_sentence("人物戊站在门口。", "人物戊", "20岁"),
            None
        );
    }

    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-cast-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample_cast() -> Value {
        json!({
            "people": [
                {"name": "林远", "aliases": ["老爷", "阿康"], "kinds": ["父亲", "丈夫"], "n": 3},
                {"name": "王姨", "aliases": ["妈妈"], "kinds": ["母亲", "妻子"], "n": 2},
                {"name": "小夏", "aliases": ["夏雪"], "kinds": ["女儿"], "n": 2},
                {"name": "小满", "aliases": [], "kinds": [], "n": 1}
            ],
            "edges": [
                {"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 1},
                {"a": "小夏", "ar": "母亲", "b": "小满", "br": "儿子", "rel": "母子", "n": 1}
            ]
        })
    }

    #[test]
    fn 称呼判定挡通用词和指示词() {
        assert!(is_generic(""));
        assert!(is_generic("她"));
        assert!(is_generic("那个女人"));
        assert!(is_generic("这爸爸"));
        assert!(!is_generic("林远"));
        assert!(is_kin("妈妈"));
        assert!(!is_kin("林远"));
        assert_eq!(cast_short(" 小 夏 雪 ", 12), "小夏雪");
        assert_eq!(cast_short("一二三四五", 12), "一二三四五");
    }

    #[test]
    fn 别称滤通用词_人工放行的保留() {
        let p = json!({"name": "小夏", "aliases": ["夏雪", " 小 夏 ", "她", "这女人"]});
        assert_eq!(aliases(&p), vec!["小夏".to_string(), "夏雪".to_string()]);
        let p2 = json!({"name": "小夏", "aliases": ["这女人"], "generic": true});
        assert_eq!(aliases(&p2), vec!["小夏".to_string(), "这女人".to_string()]);
        let cast = json!({"people": [{"name": "小夏", "aliases": ["这女人"]}]});
        assert_eq!(
            generic_skipped(&cast),
            vec!["这女人（属于 小夏）".to_string()]
        );
    }

    #[test]
    fn 认人按字面_身份按关系推导补全() {
        let cast = sample_cast();
        let (who_names, hit) = who("小夏推开门", &cast);
        assert_eq!(who_names, vec!["小夏"]);
        assert_eq!(hit, vec!["小夏"]);
        let (empty_who, _) = who("屋里没人", &cast);
        assert!(empty_who.is_empty(), "没点到名字不该替它挑一个人");
        // 身份：kind ＋ 边里的角色
        let ks = person_kinds(&cast, "林远");
        assert!(
            ks.contains(&"父亲".to_string()) && ks.contains(&"丈夫".to_string()),
            "{ks:?}"
        );
        let nm = kinds(&cast, &["母亲".to_string()]);
        assert!(
            nm.contains(&"小夏".to_string()),
            "边里的角色也算身份：{nm:?}"
        );
        assert!(
            kinds(&cast, &["少女".to_string()]).is_empty(),
            "对不上就该空"
        );
        assert_eq!(
            klist("人妻、母亲／女儿，不明"),
            vec!["人妻", "母亲", "女儿"]
        );
    }

    #[test]
    fn 两跳关系只推说得死的那几类() {
        let cast = sample_cast();
        let d = derive(&cast);
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0]["a"], "林远");
        assert_eq!(d[0]["b"], "小满");
        assert_eq!(d[0]["rel"], "祖孙");
        assert_eq!(d[0]["ar"], "外公");
        assert_eq!(d[0]["br"], "外孙");
        assert_eq!(d[0]["via"], "小夏");
        assert_eq!(all_edges(&cast).len(), 3);
        // 兄弟姐妹：父亲—中间人—父亲 vs 儿子/女儿
        let got = derive_roles("父亲", "儿子", "父亲", "女儿").unwrap();
        assert_eq!(
            got,
            ("兄弟姐妹".into(), "兄弟姐妹".into(), "兄弟姐妹".into())
        );
        assert!(
            derive_roles("女儿", "父亲", "儿子", "父亲").is_none(),
            "推不出的不编"
        );
        // 关系筛：父女边
        let rows = rel_rows(&cast, "父女");
        assert_eq!(rows.len(), 1);
        assert!(rows[0].0.contains(&"林远".to_string()));
        assert!(
            rows[0].1.contains(&"夏雪".to_string()),
            "B 的别称也要带上：{:?}",
            rows[0]
        );
    }

    #[test]
    fn 并表只增不减_同对甲乙继承称呼() {
        let base = json!({
            "people": [{"name": "林远", "aliases": ["老爷"], "n": 2, "kinds": ["父亲"]}],
            "edges": [{"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 1, "aa": []}],
            "未核": ["甲"]
        });
        let extra = json!({
            "people": [{"name": "林远", "aliases": ["阿康"], "n": 1, "kind": "父亲"},
                       {"name": "小夏", "aliases": [], "n": 1}],
            "edges": [{"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女", "n": 2,
                       "aa": ["大小姐"]}],
            "未核": ["乙"]
        });
        let out = union(&base, &extra);
        let ppl = arr(&out, "people");
        assert_eq!(ppl.len(), 2);
        let sk = ppl.iter().find(|p| p["name"] == "林远").unwrap();
        assert_eq!(sk["n"], 3);
        assert_eq!(sk["aliases"], json!(["老爷", "阿康"]));
        assert_eq!(sk["kind"], "父亲");
        let eds = arr(&out, "edges");
        assert_eq!(eds.len(), 1);
        assert_eq!(eds[0]["n"], 3);
        assert_eq!(eds[0]["aa"], json!(["大小姐"]));
        assert_eq!(out["未核"], json!(["甲", "乙"]));
    }

    #[test]
    fn 称呼反了的按机械判据挪走或翻面() {
        let people = json!({"people": [
            {"name": "林远", "aliases": ["老爷"]},
            {"name": "王姨", "aliases": ["妈妈"]}
        ]});
        // 没有反方向的边 → 整条翻过来
        let mut edges = vec![
            json!({"a": "林远", "ar": "丈夫", "b": "王姨", "br": "妻子", "rel": "夫妻", "aa": ["老爷"]}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["a"], "王姨");
        assert_eq!(edges[0]["b"], "林远");
        assert_eq!(edges[0]["aa"], json!(["老爷"]));
        assert!(notes[0].contains("整条翻了过来"), "{notes:?}");
        // 有反方向的边 → 挪过去
        let mut edges = vec![
            json!({"a": "林远", "ar": "丈夫", "b": "王姨", "br": "妻子", "rel": "夫妻", "aa": ["老爷"]}),
            json!({"a": "王姨", "ar": "主人", "b": "林远", "br": "仆人", "rel": "主仆", "aa": []}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["aa"], json!([]));
        assert_eq!(edges[1]["aa"], json!(["老爷"]));
        assert!(notes[0].contains("挪到主仆那条"), "{notes:?}");
        // 方向本来就对的不能动
        let mut edges = vec![
            json!({"a": "王姨", "ar": "主人", "b": "林远", "br": "仆人", "rel": "主仆", "aa": ["老爷"]}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert!(notes.is_empty());
        assert_eq!(edges[0]["aa"], json!(["老爷"]));
        // 两头都像的不动
        let both = json!({"people": [{"name": "甲", "aliases": ["小甲"]}, {"name": "乙", "aliases": ["小甲"]}]});
        let mut edges =
            vec![json!({"a": "甲", "b": "乙", "rel": "朋友", "ar": "", "br": "", "aa": ["小甲"]})];
        let notes = fix_aa_dir(&mut edges, &both);
        assert!(notes.is_empty());
        assert_eq!(edges[0]["aa"], json!(["小甲"]));
    }

    #[test]
    fn 称呼栏不收思考过程_排行按年龄摆正_同角色去重() {
        let got = clean_aa(&[
            "林远卡写「二女儿」".to_string(),
            "妈妈".to_string(),
            "小夏30岁".to_string(),
            "爸爸".to_string(),
            "爸爸".to_string(),
            "外祖母".to_string(),
        ]);
        assert_eq!(got, vec!["妈妈".to_string(), "爸爸".to_string()]);
        let mut out = vec![
            json!({"a": "林晴", "ar": "大姐", "b": "小夏", "br": "小妹", "rel": "姐妹"}),
            json!({"a": "小夏", "ar": "女儿", "b": "林远", "br": "父亲", "rel": "父女"}),
            json!({"a": "林远", "ar": "父亲", "b": "小夏", "br": "女儿", "rel": "父女"}),
        ];
        let ages: HashMap<String, f64> = [("林晴".to_string(), 0.0), ("小夏".to_string(), 30.0)]
            .into_iter()
            .collect();
        let fixed = fix_rank_and_dup(&mut out, &ages);
        assert_eq!(out.len(), 2, "小夏-林远 与 林远-小夏 是同一件正反两说");
        assert_eq!(out[0]["ar"], "小妹");
        assert_eq!(out[0]["br"], "大姐");
        assert!(fixed.iter().any(|x| x.contains("排行摆正")), "{fixed:?}");
        assert!(
            fixed
                .iter()
                .any(|x| x.contains("去掉同一种人-角色关系的重复 1 条")),
            "{fixed:?}"
        );
    }

    #[test]
    fn 人物表存取_列表_历史与保存点() {
        let style_root = tmp("store");
        let book = style_root.join("某书.txt");
        std::fs::write(&book, "正文").unwrap();
        let cast = sample_cast();
        let fn_path = save(&style_root, &book, &cast).unwrap();
        assert!(fn_path.is_file());
        let back = load(&style_root, &book).unwrap();
        assert_eq!(
            back["book"],
            style_root.join("某书.txt").display().to_string()
        );
        assert_eq!(back["key"], style::ckpt_key(&abspath(&book)));
        let rows = list(&style_root);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].people, 4);
        assert_eq!(rows[0].edges, 2);
        assert!(rows[0].exists);
        // 历史档：按标签取最早那份，同秒两份按序号排
        let h1 = hist_save(&style_root, &book, &json!({}), "ch016");
        let _ = hist_save(&style_root, &book, &cast, "ch016");
        let hl = hist_list(&style_root, &book);
        assert_eq!(hl.len(), 2);
        assert_eq!(hl[0].0, "ch016");
        assert!(hl[0].2.display().to_string().contains("ch016."));
        assert_eq!(
            hist_pick(&style_root, &book, "ch016").unwrap(),
            PathBuf::from(h1)
        );
        // 保存点：存、列、加还原说明地删
        let (ok, msg, ts) = snap_save(&fn_path, "改前");
        assert!(ok, "{msg}");
        let snaps = snap_list(&fn_path);
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0].ts, ts);
        assert_eq!(snaps[0].title, "改前");
        assert_eq!(snaps[0].people, 4);
        let (ok2, msg2) = snap_restore(&style_root, &fn_path, &ts);
        assert!(ok2, "{msg2}");
        assert!(msg2.contains("4 人 / 2 条关系"), "{msg2}");
        let (ok3, _msg3) = snap_delete(&style_root, &fn_path, &ts, false);
        assert!(ok3);
        assert!(snap_list(&fn_path).is_empty());
        assert!(
            style_root
                .join("回收站")
                .read_dir()
                .unwrap()
                .next()
                .is_some()
        );
        // 表目录里的非 json 目录不会被当成一本书
        assert_eq!(list(&style_root).len(), 1);
        // 删表：挪进回收站并写还原说明
        let (dst, msgd) = delete_file(&style_root, &fn_path, false);
        assert!(dst.is_some(), "{msgd}");
        assert!(!fn_path.exists());
        assert!(msgd.contains("整张人物表已经挪进"));
    }

    #[test]
    fn 人物关系注入只注入选中人物之间的边() {
        let cast = json!({
            "people": [
                {"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "30"},
                {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "28"},
                {"name": "王五", "sex": "男", "aliases": [], "kinds": [], "age": "40"}
            ],
            "edges": [
                {"a": "张三", "b": "李四", "rel": "朋友", "ar": "朋友", "br": "朋友"},
                {"a": "张三", "b": "王五", "rel": "同事", "ar": "同事", "br": "同事"}
            ]
        });
        let (blk, info) = cast_prompt_block(
            &cast,
            "张三和李四周末见面",
            "",
            "张三 李四 王五",
            "",
            "",
            10,
            14,
        );
        assert!(blk.contains("张三") && blk.contains("李四"), "{blk}");
        assert!(
            !blk.contains("王五"),
            "状态卡里提到但不能把无关人物全拉进来: {blk}"
        );
        assert!(blk.contains("朋友"), "{blk}");
        assert!(!blk.contains("同事"), "未选中人物之间的边不能注入: {blk}");
        assert_eq!(info["edges"], 1);
    }

    #[test]
    fn 彻底删人物表连保存点和历史一起清() {
        let style_root =
            std::env::temp_dir().join(format!("sb-cast-delhard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&style_root);
        std::fs::create_dir_all(&style_root).unwrap();
        let book = style_root.join("某书.txt");
        std::fs::write(&book, "x").unwrap();
        let cast = json!({"people": [{"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let fn_path = save(&style_root, &book, &cast).unwrap();
        let (ok, m, _ts) = snap_save(&fn_path, "前");
        assert!(ok, "{m}");
        let _ = hist_save(&style_root, &book, &cast, "import");
        assert!(!snap_root(&fn_path).read_dir().unwrap().next().is_none());
        assert!(
            !hist_root(&style_root, &book)
                .read_dir()
                .unwrap()
                .next()
                .is_none()
        );
        let (_dst, msg) = delete_file(&style_root, &fn_path, true);
        assert!(msg.contains("彻底删除"), "{msg}");
        assert!(!fn_path.exists());
        assert!(!snap_root(&fn_path).exists());
        assert!(!hist_root(&style_root, &book).exists());
        let _ = std::fs::remove_dir_all(&style_root);
    }

    #[test]
    fn 人物状态认三种格式_性别能灌进表() {
        let new_fmt = "## 林远\n- 性别：男\n- 年龄：46\n- 身份：父亲\n- 位置：主卧\n- 状态：在书房\n\n## 小夏\n- 性别：女\n- 身份：女儿\n";
        let ppl = novel::state_people(new_fmt);
        assert_eq!(ppl.len(), 2);
        assert_eq!(ppl[0]["name"], "林远");
        assert_eq!(ppl[0]["sex"], "男");
        assert_eq!(ppl[0]["age"], "46");
        assert_eq!(ppl[0]["role"], "父亲");
        assert_eq!(ppl[0]["place"], "主卧");
        assert!(ppl[0]["desc"].as_str().unwrap().contains("在书房"));
        let old_fmt = "林远｜男｜父亲｜主卧｜描述一\n小夏｜女儿｜医院\n- 小满（儿子）：在客厅\n";
        let ppl2 = novel::state_people(old_fmt);
        assert_eq!(ppl2[0]["name"], "林远");
        assert_eq!(ppl2[0]["sex"], "男");
        assert_eq!(ppl2[0]["role"], "父亲");
        assert_eq!(ppl2[1]["name"], "小夏");
        assert_eq!(ppl2[1]["role"], "女儿");
        assert_eq!(ppl2[1]["place"], "医院");
        assert_eq!(ppl2[2]["name"], "小满");
        assert_eq!(ppl2[2]["role"], "儿子");
        let mut cast =
            json!({"people": [{"name": "林远"}, {"name": "小夏", "sex": "女"}, {"name": "别人"}]});
        let n = fill_sex(&mut cast, new_fmt);
        assert_eq!(n, 1, "已经对的不重复算");
        assert_eq!(cast["people"][0]["sex"], "男");
        assert!(
            cast["people"][2].get("sex").is_none(),
            "状态里没有的留空不猜"
        );
    }
}

#[cfg(test)]
mod cast_patch_tests {
    use super::*;

    fn base_cast() -> Value {
        json!({
            "people": [
                {"name": "张三", "sex": "", "aliases": ["张部长"], "kinds": ["部长"], "kind": "部长", "age": "21", "n": 2},
                {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1}
            ],
            "edges": [
                {"a": "张三", "ar": "父亲", "b": "李四", "br": "女儿", "rel": "父女", "n": 1, "aa": []}
            ]
        })
    }

    #[test]
    fn patch_updates_age_kinds_aliases_sex_only_as_asked() {
        let base = base_cast();
        let text = "一年后，张三升任厅长，大家改口叫他张厅。李四还是老样子。";
        let patch = json!({
            "更新人物": [
                {"姓名": "张三", "性别": "男", "年龄": "22", "身份新增": ["厅长"], "身份删掉": ["部长"], "称呼新增": ["张厅"], "称呼删掉": ["张部长"], "原文": "一年后，张三升任厅长"},
                {"姓名": "李四", "年龄": "30", "原文": "李四今年三十岁"}
            ],
            "新增人物": [],
            "新增关系": []
        });
        let (out, notes) = apply_cast_patch(&base, &patch, text);
        let p = &out["people"][0];
        assert_eq!(p["age"], "22");
        assert_eq!(p["sex"], "男");
        assert_eq!(p["kinds"], json!(["厅长"]));
        assert_eq!(p["aliases"], json!(["张厅"]));
        // 李四没写年龄变化，给的年龄原话也对不上 → 整条更新被跳过，旧值不变（空）且不会乱改
        assert_eq!(out["people"][1]["age"], "");
        // 已有关系原样一条
        assert_eq!(out["edges"].as_array().unwrap().len(), 1);
        assert!(notes.iter().any(|x| x.contains("跳过 李四")));
    }

    #[test]
    fn patch_keeps_explicit_age_over_inferred_range() {
        let base = json!({"people": [
            {"name": "人物甲", "sex": "女", "aliases": [], "kinds": [], "age": "12岁", "age_src": "explicit", "cues": ["人物甲今年12岁"], "n": 3}
        ], "edges": []});
        // 模型把明写值改成推断区间 → 不覆盖、不降级
        let (out, n1) = apply_cast_patch(
            &base,
            &json!({"更新人物": [{"姓名": "人物甲", "年龄": "16-18岁", "原文": "看着像个高中生"}], "新增人物": [], "新增关系": []}),
            "人物甲背着书包去上学，看着像个高中生。",
        );
        assert_eq!(out["people"][0]["age"], "12岁");
        assert_eq!(out["people"][0]["age_src"], "explicit");
        assert!(!n1.iter().any(|x| x.contains("年龄")));
        // 本次正文明写出新的精确年龄 → 覆盖并留依据
        let (out2, n2) = apply_cast_patch(
            &base,
            &json!({"更新人物": [{"姓名": "人物甲", "年龄": "15岁", "原文": "人物甲今年15岁"}], "新增人物": [], "新增关系": []}),
            "三年后，人物甲今年15岁，考上了县中。",
        );
        assert_eq!(out2["people"][0]["age"], "15岁");
        assert_eq!(out2["people"][0]["age_src"], "explicit");
        assert!(n2.iter().any(|x| x.contains("年龄")));
        // 表里本来就是推断区间：按时间线索推出来的新推断值照旧落表（保留写章推进能力）
        let base3 = json!({"people": [
            {"name": "人物乙", "sex": "女", "aliases": [], "kinds": [], "age": "15-18岁", "age_src": "inferred", "cues": [], "n": 1}
        ], "edges": []});
        let (out3, n3) = apply_cast_patch(
            &base3,
            &json!({"更新人物": [{"姓名": "人物乙", "年龄": "18-21岁", "原文": "三年后人物乙毕了业"}], "新增人物": [], "新增关系": []}),
            "三年后人物乙毕了业，进了厂里。",
        );
        assert_eq!(out3["people"][0]["age"], "18-21岁");
        assert_eq!(out3["people"][0]["age_src"], "inferred");
        assert!(n3.iter().any(|x| x.contains("年龄")));
    }

    #[test]
    fn people_ctx_marks_inferred_age_as_correctable() {
        let base = json!({"people": [
            {"name": "人物甲", "sex": "女", "age": "12岁", "age_src": "explicit", "kinds": ["学生"]},
            {"name": "人物乙", "sex": "女", "age": "15-18岁", "age_src": "inferred", "kinds": []},
            {"name": "人物丙", "sex": "男", "age": "30岁", "kinds": []},
            {"name": "人物丁", "sex": "男", "age": "", "kinds": []}
        ], "edges": []});
        let ctx = update::_cast_people_ctx(&base);
        let lines: Vec<&str> = ctx.lines().collect();
        assert_eq!(lines.len(), 4);
        // 明写精确值不加标注
        assert!(lines[0].contains("年龄：12岁｜"));
        // 推断区间与来源缺失都标注可被原文纠正
        assert!(lines[1].contains("15-18岁（推断值，非原文明写，可被原文精确值纠正）"));
        assert!(lines[2].contains("30岁（推断值，非原文明写，可被原文精确值纠正）"));
        assert!(lines[3].contains("年龄：（未填）"));
        // 复核提示词带齐三处占位与逐字依据要求
        assert!(update::PROFILE_RECHECK_Q.contains("__PEOPLE__"));
        assert!(update::PROFILE_RECHECK_Q.contains("__CARD__"));
        assert!(update::PROFILE_RECHECK_Q.contains("__BP__"));
        assert!(update::PROFILE_RECHECK_Q.contains("逐字抄"));
    }

    #[test]
    fn patch_reuses_existing_alias_as_person_and_skips_dup_edge() {
        let base = base_cast();
        let text = "张部长推门进来，李四喊了一声。";
        let patch = json!({
            "更新人物": [],
            "新增人物": [
                {"姓名": "张部长", "性别": "男", "年龄": "", "身份": ["部长"], "别称": ["张部长"], "原文": "张部长推门进来"}
            ],
            "新增关系": [
                {"甲": "张部长", "甲是": "父亲", "乙": "李四", "乙是": "女儿", "关系": "父女", "甲叫乙": [], "原文": "张部长推门进来"},
                {"甲": "张三", "甲是": "朋友", "乙": "李四", "乙是": "朋友", "关系": "朋友", "甲叫乙": [], "原文": "张部长推门进来"}
            ]
        });
        let (out, _notes) = apply_cast_patch(&base, &patch, text);
        // 没新建人：还是 2 人；张部长作为别称已在表里
        assert_eq!(out["people"].as_array().unwrap().len(), 2);
        assert_eq!(out["people"][0]["name"], "张三");
        // 关系：父女已存在→跳过；朋友新增 1 条 → 共 2 条
        let es = out["edges"].as_array().unwrap();
        assert_eq!(es.len(), 2);
        assert!(es.iter().any(|e| e["rel"] == "朋友"));
    }

    #[test]
    fn patch_skips_same_sex_or_reversed_direction_relation() {
        let base = json!({
            "people": [
                {"name": "甲", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1},
                {"name": "乙", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1},
                {"name": "丙", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1}
            ],
            "edges": []
        });
        let text = "甲是丙的母亲，乙是甲的父亲。";
        let patch = json!({
            "更新人物": [], "新增人物": [],
            "新增关系": [
                {"甲": "丙", "甲是": "女儿", "乙": "甲", "乙是": "母亲", "关系": "父女", "甲叫乙": [], "原文": "甲是丙的母亲"},
                {"甲": "甲", "甲是": "女儿", "乙": "乙", "乙是": "父亲", "关系": "父女", "甲叫乙": [], "原文": "乙是甲的父亲"}
            ]
        });
        let (out, notes) = apply_cast_patch(&base, &patch, text);
        assert!(out["edges"].as_array().unwrap().is_empty());
        assert!(notes.iter().any(|x| x.contains("性别或方向对不上")));
    }

    #[test]
    fn fill_sex_from_card_only_fills_empty() {
        let mut base = base_cast();
        base["people"][0]["sex"] = json!("男");
        base["people"].as_array_mut().unwrap().push(
            json!({"name": "王五", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}),
        );
        let card = "# 人物状态\n\n## 张三\n- 性别：女\n- 身份：部长\n\n## 王五\n- 性别：男\n";
        let out = fill_sex_from_card(&base, card);
        assert_eq!(out["people"][0]["sex"], "男"); // 已有不覆盖
        assert_eq!(out["people"][2]["sex"], "男"); // 空值补上
    }

    #[test]
    fn fill_profile_from_card_fills_age_and_sex() {
        let base = json!({"people": [
            {"name": "张三", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "王五", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}
        ], "edges": []});
        let card = "# 人物状态\n\n## 张三\n- 性别：男性\n- 年龄：约30岁（推断）\n- 身份：老师\n\n## 王五\n- 性别：女\n- 年龄：16-18岁\n";
        let (_notes, out) = fill_profile_from_card(&base, card);
        assert_eq!(out["people"][0]["sex"], "男");
        assert_eq!(out["people"][0]["age"], "约30岁");
        assert_eq!(out["people"][1]["sex"], "女");
        assert_eq!(out["people"][1]["age"], "16-18岁");
    }

    #[test]
    fn aa_gender_mismatch_flips_or_drops() {
        let people = json!({"people": [
            {"name": "李四", "sex": "女", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1},
            {"name": "小明", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}
        ]});
        let mut edges = vec![
            json!({"a": "李四", "ar": "妻子", "b": "张三", "br": "老公", "rel": "夫妻", "aa": ["太太"]}),
            json!({"a": "李四", "ar": "妻子", "b": "张三", "br": "丈夫", "rel": "夫妻", "aa": ["老公"]}),
            json!({"a": "张三", "ar": "父亲", "b": "小明", "br": "儿子", "rel": "父子", "aa": ["太太"]}),
        ];
        let notes = fix_aa_dir(&mut edges, &people);
        assert_eq!(edges[0]["a"], "张三");
        assert_eq!(edges[0]["b"], "李四");
        assert_eq!(edges[0]["aa"], json!(["太太"]));
        assert_eq!(edges[1]["a"], "李四");
        assert_eq!(edges[1]["aa"], json!(["老公"]));
        assert_eq!(edges[2]["aa"], json!([]));
        assert!(notes.iter().any(|x| x.contains("跟乙性别对不上")));
    }

    #[test]
    fn patch_filters_wrong_gender_aa_on_new_edge() {
        let base = base_cast();
        let text = "舞会上，李四喊了一声太太。";
        let patch = json!({
            "更新人物": [], "新增人物": [],
            "新增关系": [
                {"甲": "李四", "甲是": "妻子", "乙": "张三", "乙是": "丈夫", "关系": "舞伴", "甲叫乙": ["太太"], "原文": "舞会上，李四喊了一声太太"}
            ]
        });
        let (out, _) = apply_cast_patch(&base, &patch, text);
        let e = out["edges"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["rel"] == "舞伴")
            .unwrap();
        assert_eq!(e["aa"], json!([]));
    }

    #[test]
    fn cue_quote_normalization_accepts_curly_vs_straight() {
        let text = "周伯拍着儿子的肩膀说：“明仔有出息。”";
        assert!(_cast_cue_ok(text, "周伯拍着儿子的肩膀说：\"明仔有出息。\""));
        assert!(!_cast_cue_ok(
            text,
            "周伯拍着儿子的肩膀说：\"明仔没出息。\""
        ));
    }

    #[test]
    fn union_fills_missing_sex() {
        let base = json!({"people": [{"name": "张三", "sex": "", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let extra = json!({"people": [{"name": "张三", "sex": "男", "aliases": [], "kinds": [], "age": "", "n": 1}], "edges": []});
        let out = union(&base, &extra);
        assert_eq!(out["people"][0]["sex"], "男");
    }

    /// QCK-296：守卫单测——无背书的叙述身份词摘掉＋报告；cues 逐字背书保留；非身份词不动；幂等
    #[test]
    fn 守卫_叙述身份词无背书摘除有背书保留() {
        let mut e = json!({"a":"人物甲","ar":"丈夫","b":"人物乙","br":"妻子","rel":"夫妻",
            "aa":["妻子","老爷"],"ba":["老公","丈夫"],"cues":["二人成婚"]});
        let d = guard_edge_role_calls(&mut e);
        assert_eq!(d.len(), 2, "妻子/丈夫 应被摘：{d:?}");
        assert!(d.iter().all(|x| x.contains("叙述身份词")));
        assert_eq!(str_arr(&e, "aa"), vec!["老爷".to_string()]);
        assert_eq!(str_arr(&e, "ba"), vec!["老公".to_string()]);
        let mut e2 = json!({"a":"人物甲","b":"人物乙","aa":["妻子"],"cues":["他当众喊了声「妻子，辛苦了」"]});
        assert!(guard_edge_role_calls(&mut e2).is_empty());
        assert_eq!(str_arr(&e2, "aa"), vec!["妻子".to_string()]);
        let mut e3 = json!({"a":"人物甲","b":"人物乙","aa":["姐姐"],"cues":[]});
        assert!(guard_edge_role_calls(&mut e3).is_empty());
        assert_eq!(str_arr(&e3, "aa"), vec!["姐姐".to_string()]);
        assert!(guard_edge_role_calls(&mut e3).is_empty());
    }

    /// QCK-296：存量脏值在 union 合并时被自动摘掉（角色栏 ar/br 不受影响）
    #[test]
    fn 并表合并自动摘掉存量叙述身份词() {
        let base = json!({"people": [{"name": "人物甲", "n": 1}, {"name": "人物乙", "n": 1}],
            "edges": [{"a":"人物甲","ar":"丈夫","b":"人物乙","br":"妻子","rel":"夫妻","n":1,"cues":["二人成婚"],"aa":["妻子"],"ba":["老公"]}]});
        let extra = json!({"people": [], "edges": []});
        let out = union(&base, &extra);
        let e = arr(&out, "edges")
            .iter()
            .find(|x| x["rel"] == "夫妻")
            .unwrap();
        assert_eq!(e["aa"], json!([]), "无背书的「妻子」应在合并时被摘");
        assert_eq!(e["ba"], json!(["老公"]));
        assert_eq!(e["br"], "妻子", "ar/br 角色栏是正确用法，不许动");
    }

    /// QCK-296：章后更新合并入口——存量与新增的无背书叙述身份词都摘掉并出报告
    #[test]
    fn 章更新合并摘掉叙述身份词并出报告() {
        let base = json!({"people": [{"name":"人物甲","sex":"男","n":1},{"name":"人物乙","sex":"女","n":1}],
            "edges": [{"a":"人物甲","ar":"丈夫","b":"人物乙","br":"妻子","rel":"夫妻","n":1,"cues":["二人成婚"],"aa":["妻子"],"ba":[]}]});
        let patch = json!({"更新人物": [], "新增人物": [], "新增关系": []});
        let (out, notes) = apply_cast_patch(&base, &patch, "");
        assert_eq!(out["edges"][0]["aa"], json!([]));
        assert!(
            notes.iter().any(|x| x.contains("叙述身份词")),
            "报告通道缺摘除说明：{notes:?}"
        );
    }

    /// QCK-296 入口覆盖守卫：每个 aa/ba 写盘/合并入口都调共用守卫；六个产出称呼的提示词都注入通用口径
    #[test]
    fn qck296守卫挂满称呼写盘入口() {
        let mounts: [(&str, &str); 8] = [
            ("cast/merge.rs", include_str!("cast/merge.rs")),
            ("cast/update.rs", include_str!("cast/update.rs")),
            ("cast/scan_core.rs", include_str!("cast/scan_core.rs")),
            ("cast/prompt_graph.rs", include_str!("cast/prompt_graph.rs")),
            ("cast/calls.rs", include_str!("cast/calls.rs")),
            ("cast/refine.rs", include_str!("cast/refine.rs")),
            (
                "cast/relation_audit.rs",
                include_str!("cast/relation_audit.rs"),
            ),
            ("style/incremental.rs", include_str!("style/incremental.rs")),
        ];
        for (name, src) in &mounts {
            assert!(
                src.contains("guard_edge_role_calls")
                    || src.contains("guard_cast_role_calls")
                    || src.contains("is_narration_call_word"),
                "{name} 有 aa/ba 写盘合并却没挂 QCK-296 守卫（guard_* 或谓词内联）"
            );
        }
        assert!(
            include_str!("style/incremental.rs").contains("NARRATION_CALL_PROMPT_RULE"),
            "style 回补提问没复用通用口径常量"
        );
        let prompts: [(&str, &str); 5] = [
            ("cast/relations.rs", include_str!("cast/relations.rs")),
            ("cast/refine.rs", include_str!("cast/refine.rs")),
            ("cast/prompt_graph.rs", include_str!("cast/prompt_graph.rs")),
            ("cast/scan_core.rs", include_str!("cast/scan_core.rs")),
            ("cast/update.rs", include_str!("cast/update.rs")),
        ];
        for (name, src) in &prompts {
            assert!(
                src.contains("narration_call_rule!()"),
                "{name} 没注入叙述身份词通用口径句"
            );
        }
        use relations::NARRATION_CALL_PROMPT_RULE as R;
        assert!(relations::CALL_FILL_Q.contains(R), "CALL_FILL_Q 缺通用口径");
        assert!(refine::CALL_INFER_Q.contains(R), "CALL_INFER_Q 缺通用口径");
        assert!(
            prompt_graph::RECONCILE_Q.contains(R),
            "RECONCILE_Q 缺通用口径"
        );
        assert!(scan_core::SCAN_PROMPT.contains(R), "SCAN_PROMPT 缺通用口径");
        assert!(
            update::CAST_UPDATE_PROMPT.contains(R),
            "CAST_UPDATE_PROMPT 缺通用口径"
        );
        assert!(
            !refine::CALL_INFER_Q.contains("不要填“父亲/母亲"),
            "CALL_INFER_Q 旧特例句应已改写为通用口径"
        );
        assert!(NARRATION_CALL_WORDS.contains(&"妻子") && NARRATION_CALL_WORDS.contains(&"丈夫"));
        assert!(!NARRATION_CALL_WORDS.contains(&"哥哥") && !NARRATION_CALL_WORDS.contains(&"姐姐"));
        assert!(!NARRATION_CALL_WORDS.contains(&"太太") && !NARRATION_CALL_WORDS.contains(&"夫人"));
    }

    #[test]
    fn qck296词表不含旧无条件拦截点破坏项() {
        // 守卫词表是旧 is_narration_role_word 的子集（剔除当面可喊的排行/平辈词），
        // 既有两处无条件拦截（calls.rs 解析、refine.rs 解析）行为不变
        for w in NARRATION_CALL_WORDS {
            assert!(is_narration_role_word(w), "守卫词 {w} 应在旧 24 词基线内");
        }
        for w in ["哥哥", "姐姐", "弟弟", "妹妹", "兄弟", "姐妹"] {
            assert!(
                is_narration_role_word(w) && !is_narration_call_word(w),
                "{w} 只该被旧严拦截点拦，守卫表不含"
            );
        }
    }
}
