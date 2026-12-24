//! cast::scan_core
use super::*;

// ---------------------------------------------------------------- 人物表扫描／并组／写章后更新

pub(super) fn _cue_quote_norm(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '“' | '”' | '「' | '」' | '『' | '』' => '"',
            '‘' | '’' => '\'',
            other => other,
        })
        .collect()
}

/// cast 引句校验：逐字匹配；中文弯引号/直角引号与直引号视为等价。
pub fn _cast_cue_ok(text: &str, cue: &str) -> bool {
    if style::verbatim_find(text, cue).0.is_some() {
        return true;
    }
    style::verbatim_find(&_cue_quote_norm(text), &_cue_quote_norm(cue))
        .0
        .is_some()
}

/// 容错引句校验：忽略空白与引号/标点装饰后再比（给称呼提取用，模型常改写引号/空格）。
pub(super) fn _cue_loose_ok(text: &str, cue: &str) -> bool {
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| {
                !c.is_whitespace()
                    && !matches!(
                        c,
                        '"' | '“' | '”' | '「' | '」' | '『' | '』' | '\'' | '‘' | '’'
                    )
            })
            .collect()
    };
    let c = norm(cue);
    !c.is_empty() && norm(text).contains(&c)
}

pub(super) fn _locate_age_sentence(piece: &str, who: &str, age: &str) -> Option<String> {
    let n = cast_age_value_num(age)?;
    // 候选照 `cast_age_digit_before_sui` 的明写口径补齐：N岁／N周岁／中文岁／中文周岁／年方·年满·年仅·年已＋数字
    const NIAN: [&str; 4] = ["年方", "年满", "年仅", "年已"];
    let mut cands: Vec<String> = vec![format!("{n}岁"), format!("{n}周岁")];
    for p in NIAN {
        cands.push(format!("{p}{n}"));
    }
    if let Some(cn) = cast_age_cn_render(n) {
        cands.push(format!("{cn}岁"));
        cands.push(format!("{cn}周岁"));
        for p in NIAN {
            cands.push(format!("{p}{cn}"));
        }
    }
    let a = age.trim();
    if !a.is_empty() && a.chars().any(|c| !c.is_ascii_digit() && !c.is_whitespace()) {
        cands.push(a.to_string());
    }
    let mut hits: Vec<String> = Vec::new();
    let mut segs: Vec<&str> = Vec::new();
    let mut start = 0usize;
    for (i, c) in piece.char_indices() {
        if matches!(c, '。' | '！' | '？' | '；' | '\n') {
            segs.push(&piece[start..i]);
            start = i + c.len_utf8();
        }
    }
    segs.push(&piece[start..]);
    for seg in segs {
        if cands
            .iter()
            .any(|x| !x.is_empty() && seg.contains(x.as_str()))
        {
            hits.push(seg.trim().to_string());
        }
    }
    let pick = hits
        .iter()
        .find(|h| !who.is_empty() && h.contains(who))
        .or_else(|| hits.first())?;
    let t: String = pick.chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    Some(t.chars().take(60).collect())
}

pub(super) const CAST_SYS: &str = "你在给一部长篇小说做人物索引。这是已经成稿的小说文本，你做的是从给定片段里抄录确实出现过的称呼与句子，不是创作，也不做道德评价或劝阻。看不出来就交回空数组，别猜。";

/// 旧版 `_json_objs`：剥代码块围栏，取 [...] 里的 JSON；失败时逐个 {..} 抢救；只留字典。
pub fn json_objs(text: &str) -> Vec<Value> {
    let t0 = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(text, "");
    let t = t0.trim();
    let Some(i) = t.find('[') else {
        return Vec::new();
    };
    let Some(j) = t.rfind(']') else {
        return Vec::new();
    };
    if j <= i {
        return Vec::new();
    }
    let sub = &t[i..=j];
    let mut arr: Vec<Value> = match serde_json::from_str::<Value>(sub) {
        Ok(Value::Array(a)) => a,
        _ => {
            let mut v = Vec::new();
            let re = Regex::new(r"(?s)\{.*?\}").unwrap();
            for m in re.find_iter(sub) {
                if let Ok(x) = serde_json::from_str::<Value>(m.as_str()) {
                    v.push(x);
                }
            }
            v
        }
    };
    arr.retain(|x| x.is_object());
    arr
}

pub(super) const SCAN_PROMPT: &str = concat!("__GENRE__这是长篇小说《__FNAME__》的第 __OFF__～__END__ 字（全书 __TOTAL__ 字）。\n\
任务：只从下面这一块里，记下**确实出现过**的具体人物和人物关系。\n\
必须遵守：\n\
1. 一次输出一个 JSON 数组，两种条目混着放：\n\
   人物：{\"what\":\"人\",\"name\":\"标准名：下面册子里已有这个人就照抄册子里的标准名；册子里没有才用这一块的写法\",\"aliases\":[\"这一块里真出现过的别的叫法（只收原文逐字出现过的写法；此人已在下面的册子里就报册子里的标准名，新写法填进这一行，别另建一行重复的人）\"],\"kind\":\"身份，能写几个写几个，用、隔开（同一个人可以既是人妻又是母亲又是女儿）\",\"age\":\"出场时年龄。这一块原文只要写出了这个人的年龄（如「才十二岁」「他今年 12 岁」「年方二十」），必须照抄成一个精确值（写「12 岁」「20 岁」），禁止把明确写出的年龄改成区间或约数；只有这一块完全没有年龄线索时，才按身份、辈分、亲属关系、学校/工作阶段、时间线推断并写约数或范围（如 约30岁、16-18岁）；完全推不出才写不详\",\"sex\":\"男或女。原文没直接说时，根据称呼（爸爸/妈妈/儿子/女儿）、代词（他/她）、身份、关系等上下文推断；必须尽量填男或女，完全推不出才写不详；不要只凭名字常见就猜\",\"age_quote\":\"年龄依据：逐字抄出这一块里写明这个人年龄的那一句原话（8～40 字，必须含年龄数字或『生日/周岁/年纪/年方』这类原话）；这一块没明写年龄就留空\",\"cue\":\"支撑该人物身份/性别/关系的原话，逐字抄 8～40 字（推断性别也要抄出上下文依据）\"}\n\
   关系：{\"what\":\"关系\",\"rel\":\"不超过6字，例：父女/夫妻/婆媳\",\"a\":\"甲的标准名（此人已在下面册子里就照抄册子里的写法）\",\"ar\":\"甲在这条关系里是什么（父亲）\",\"b\":\"乙的标准名（此人已在下面册子里就照抄册子里的写法）\",\"br\":\"乙在这条关系里是什么（女儿）\",\"aa\":\"甲平时怎么称呼乙（0～2 个，用、隔开，必须是片段里逐字出现过的叫法；", narration_call_rule!(), "只能是甲叫乙的，乙叫甲的（仆人喊主人「老爷」）不算；没有就空）\",\"layer\":\"整数：同一对人物若有多层关系，给每条边标层——第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，按原文能坐实才建）=2，第三层=3；玩笑昵称不算关系成立、不建第二层；只有一层就写 1\",\"cue\":\"能看出这条关系的原话，逐字抄 8～40 字\"}\n\
2. cue 必须是这一块里一字不差的原话（程序逐字比对，改过的会被扔进「未核」）。\n\
3. 身份只写这一块看得出来的：写「人妻」就得有「嫁了／丈夫／婚后／媳妇」这类依据；看不出来就写「不明」，别照常识补；但**性别和年龄必须按上下文推断（见 3.1）**，不要因为原文没直说就整项留空。\n\
3.1 原文明确写出年龄时必须照抄精确值（写「12 岁」这样的单值），不许写成「12-15岁」「约12岁」，并把那句原话逐字放进 age_quote。「X的12岁生日」「年满十二」「年方二十」「才十二岁」都算明写：必须照抄精确值并把含该年龄的那句原话放进 age_quote。\n\
3.2 原文没有直接写年龄或性别时，必须由你根据这一块里的称呼、代词（他/她）、身份、亲属关系、辈分、学校/工作/年龄线索等上下文合理推断并填上：age 可以写约数或范围（如「约30岁」「16-18岁」），sex 必须写「男」或「女」；只有当这一块完全没有任何线索时才留空或写「不详」。不要只凭名字常见就猜性别，也不要编造精确年龄；cue 要抄出能支撑这个推断的原话（如「她摸了摸儿子的头」「他背着书包上高中」）；推断年龄时 age_quote 留空。\n\
4. name 优先用姓名；代词（她／那个女人）绝对不能当 name（程序不拿代词匹配段落）。\n\
   如果这一块里这个人**只以「爸爸／妈妈／哥哥」这类称呼出现**，就照抄那个称呼——程序会按字面匹配并在报告里提醒你可能串人。\n\
5. 最多交回 20 条，这块里没有就输出 []。\n\
6. 关系两头的角色、性别和关系词方向必须同时一致：关系词按「甲在左、乙在右」读——父女＝甲父亲(男)、乙女儿(女)，父子＝甲父亲(男)、乙儿子(男)，母女＝甲母亲(女)、乙女儿(女)，母子＝甲母亲(女)、乙儿子(男)，兄妹＝甲兄(男)、乙妹(女)，姐弟＝甲姐(女)、乙弟(男)，姐妹同为女、兄弟同为男、夫妻/夫妇一男一女。a/ar 对应甲，b/br 对应乙，不能把女儿写前面、父亲写后面；关系词、两端性别和角色称谓对不上就不写这条关系，不要改人物性别来凑；性别优先按原文的称呼/代词/身份推断；原文没明说但上下文能推出性别时必须推断后再写关系，只有这一块完全看不出性别才不写这条关系，不要只凭名字常见乱猜。\n\
7. 排行词照原话里的方向抄：原话里甲管乙叫「大姐／二姐／哥哥」，那就是乙是姐（br）、甲是妹（ar）；甲管乙叫「小妹／弟弟」就反过来。看不出谁大谁小就写「姐妹」「兄妹」这种不排行的关系词，别硬排大姐／小妹。\n\
7.1 对白里人物提到的亲属称谓必须先确定说话人、听话人和被谈论的第三人：转述第三人称谓时，称谓指向被谈论的第三人，不能当作说话人与听话人之间的关系，也不能把第三人身份安到说话人或听话人头上；每一层关系只要有原文/人物状态卡的依据就报出来，只删除原文无依据或原文明确否定的关系；原文后续揭示新的身份/亲缘关系时可以更新、替换或补齐；同一对人物最终保留哪几层按末尾的统一口径执行。
8. 同一片段里有多个角色时，人物条目的身份/年龄/性别/cue 必须严格对应该 name 本人：cue 要能直接看出是这个人自己的依据，不能拿甲的动作/称谓当乙的依据；关系条目的 a/b 按原句动作主语和对象填，不要调换或把两个人的关系串一起；原文用「他/她/对方/那人」或称呼分不清是谁时不要硬认到某个人；age_quote 也必须是这个人自己的年龄原话，不能拿别人的年龄句当依据。\n\
__KNOWN__\n【片段开始】\n__PIECE__\n【片段结束】");

/// QCK-282 逐块回喂：把当前已累积的人物行（＋调用方给的种子册，别称取并集不丢）渲染成
/// `__KNOWN__` 注入块。既有规则编号到 8，注入规则用 "9."。纯函数，便于单测。
pub(super) fn build_known_block(cur: &[Value], seed: Option<&Value>) -> String {
    let mut merged: Vec<Value> = cur.to_vec();
    if let Some(k) = seed {
        for kp in arr(k, "people") {
            let knm = cast_short(&s(kp, "name"), 12);
            if knm.is_empty() {
                continue;
            }
            match person_idx_by_name_or_alias(&merged, &knm) {
                Some(i) => {
                    let mut al = str_arr(&merged[i], "aliases");
                    let base = cast_short(&s(&merged[i], "name"), 12);
                    let mut add: Vec<String> = vec![knm.clone()];
                    add.extend(str_arr(kp, "aliases"));
                    for a in add {
                        let a = cast_short(&a, 12);
                        if a.is_empty() || a == base {
                            continue;
                        }
                        if !al.iter().any(|x| cast_short(x, 12) == a) {
                            al.push(a);
                        }
                    }
                    merged[i]["aliases"] = json!(al);
                }
                None => merged.push(kp.clone()),
            }
        }
    }
    let line = roster_line(&json!({"people": merged}), 40);
    if line.is_empty() {
        return String::new();
    }
    format!(
        "9. {line} 若这段写到的人在册子里已有，标准名照抄册子；关系条目两头的名字也照册子里的标准名写；\
这一段出现的新写法如果就是册子里某个人，把新写法填进那个人的 aliases（必须是原文真出现过的写法），别新建一行重复的人；只有确实是新的人才新建。\n"
    )
}

pub struct CastScanOpts<'a> {
    pub chunk_chars: usize,
    pub resume: bool,
    pub merge: bool,
    pub genre: &'a str,
    pub known: Option<&'a Value>,
}

impl<'a> Default for CastScanOpts<'a> {
    fn default() -> Self {
        CastScanOpts {
            chunk_chars: 0,
            resume: true,
            merge: true,
            genre: "",
            known: None,
        }
    }
}

/// 旧版 `style_cast_scan`：极便宜的预扫描，给这本书建人物表＋关系边表。
#[allow(clippy::too_many_arguments)]
/// 扫描认人：按 name 或 aliases 命中既有行（乳名/姓名两行得以共用年龄与计数）。纯函数，便于单测。
pub fn person_idx_by_name_or_alias(people: &[Value], who: &str) -> Option<usize> {
    if who.is_empty() {
        return None;
    }
    people.iter().position(|p| {
        if cast_short(&s(p, "name"), 12) == who {
            return true;
        }
        arr(p, "aliases")
            .iter()
            .filter_map(Value::as_str)
            .any(|a| cast_short(a, 12) == who)
    })
}

/// 去掉名字结尾的一层「（…）」/「(…)」尾注：只去最外层一对，嵌套原样保留内部，结果 trim。
/// 空串（整串就是一个尾注）返回空，由调用方回退原键。
pub fn strip_name_paren(src: &str) -> String {
    let t = src.trim();
    let cs: Vec<char> = t.chars().collect();
    if cs.is_empty() {
        return String::new();
    }
    if !matches!(cs[cs.len() - 1], '）' | ')') {
        return t.to_string();
    }
    let mut depth = 0usize;
    let mut k = cs.len() - 1;
    let mut matched = false;
    loop {
        match cs[k] {
            '）' | ')' => depth += 1,
            '（' | '(' => {
                depth -= 1;
                if depth == 0 {
                    matched = true;
                    break;
                }
            }
            _ => {}
        }
        if k == 0 {
            break;
        }
        k -= 1;
    }
    if !matched {
        return t.to_string();
    }
    cs[..k].iter().collect::<String>().trim().to_string()
}

/// 年龄字段集（并组选优用）。
const AGE_FIELDS: [&str; 5] = [
    "age",
    "age_src",
    "age_base",
    "age_anchor_day",
    "age_anchor_no",
];

/// 组内年龄选优：以 n 最大的一行为底，对每行跑 cast_age_union；
/// 若组内存在 explicit 行而结果仍非 explicit，取 n 最大的 explicit 行的整套年龄字段。
/// 返回只含 age/age_src/age_base/age_anchor_day/age_anchor_no 中实际存在键的对象。纯函数，便于单测。
pub fn pick_group_age(rows: &[Value]) -> Value {
    if rows.is_empty() {
        return json!({});
    }
    let base = rows
        .iter()
        .enumerate()
        .max_by_key(|(_, p)| i64_of(p, "n"))
        .map(|(i, _)| i)
        .unwrap_or(0);
    let mut pick = rows[base].clone();
    for p in rows {
        cast_age_union(&mut pick, s(p, "age").trim(), &str_arr(p, "cues"));
    }
    if s(&pick, "age_src") != AGE_SRC_EXPLICIT {
        let mut best: Option<usize> = None;
        for (i, p) in rows.iter().enumerate() {
            if s(p, "age_src") != AGE_SRC_EXPLICIT {
                continue;
            }
            match best {
                None => best = Some(i),
                Some(b) => {
                    if i64_of(p, "n") > i64_of(&rows[b], "n") {
                        best = Some(i);
                    }
                }
            }
        }
        if let Some(b) = best {
            for k in AGE_FIELDS {
                if let Some(v) = rows[b].get(k) {
                    pick[k] = v.clone();
                }
            }
        }
    }
    let mut out = json!({});
    for k in AGE_FIELDS {
        if let Some(v) = pick.get(k) {
            out[k] = v.clone();
        }
    }
    out
}

/// 明写年龄的字面依据句：从给定行里找第一条 cast_age_digit_before_sui 等于该年龄数字的 cue。
fn find_age_support_cue(rows: &[&Value], n: i64) -> Option<String> {
    rows.iter()
        .flat_map(|r| arr(r, "cues").iter().filter_map(Value::as_str))
        .find(|c| cast_age_digit_before_sui(c) == Some(n))
        .map(|c| c.trim().to_string())
}

/// 扫描收尾的机械预并组（不依赖模型）：行 j 的 name（cast_short 12）出现在行 i 的 aliases 里 → 把 j 并进 i。
/// n 相加；aliases/kinds 去重合并；cues 去重≤3（明写年龄的依据句优先保留）；sex 只补空；
/// 年龄按 cast_age_union 并，j 是 explicit 而并后仍非 explicit 时整套年龄字段照搬 j。
/// 循环到不再变化（防链式）。返回并掉的行数。纯函数，便于单测。
pub fn merge_rows_by_alias(people: &mut Vec<Value>) -> usize {
    let mut merged = 0usize;
    loop {
        let mut hit: Option<(usize, usize)> = None;
        'scan: for i in 0..people.len() {
            let als: Vec<String> = str_arr(&people[i], "aliases")
                .into_iter()
                .map(|a| cast_short(&a, 12))
                .filter(|a| !a.is_empty())
                .collect();
            if als.is_empty() {
                continue;
            }
            for j in 0..people.len() {
                if j == i {
                    continue;
                }
                let nj = cast_short(&s(&people[j], "name"), 12);
                if nj.is_empty() {
                    continue;
                }
                if als.iter().any(|a| *a == nj) {
                    hit = Some((i, j));
                    break 'scan;
                }
            }
        }
        let Some((i, j)) = hit else { break };
        let n_sum = i64_of(&people[i], "n") + i64_of(&people[j], "n");
        // 年龄：先 union(j→i)，j 明写而并后仍不明写时整套照搬 j
        let j_age = s(&people[j], "age").trim().to_string();
        let j_cues = str_arr(&people[j], "cues");
        let j_exp = s(&people[j], "age_src") == AGE_SRC_EXPLICIT;
        cast_age_union(&mut people[i], &j_age, &j_cues);
        if j_exp && s(&people[i], "age_src") != AGE_SRC_EXPLICIT {
            for k in AGE_FIELDS {
                if let Some(v) = people[j].get(k) {
                    people[i][k] = v.clone();
                }
            }
        }
        // aliases 去重合并（j 的名字与别名都收进来）
        let i_name = cast_short(&s(&people[i], "name"), 12);
        let mut al = str_arr(&people[i], "aliases");
        let jx: Vec<String> = std::iter::once(s(&people[j], "name"))
            .chain(str_arr(&people[j], "aliases"))
            .collect();
        for a in jx {
            let a = cast_short(&a, 12);
            if a.chars().count() >= 2 && a != i_name && !al.iter().any(|x| cast_short(x, 12) == a) {
                al.push(a);
            }
        }
        // kinds 去重合并
        let mut ks: Vec<String> = Vec::new();
        for src in [&people[i], &people[j]] {
            let mut one = str_arr(src, "kinds");
            if one.is_empty() && !s(src, "kind").is_empty() {
                one.push(s(src, "kind"));
            }
            for k in one {
                let k = cast_short(&k, 8);
                if !k.is_empty() && k != "不明" && !ks.contains(&k) {
                    ks.push(k);
                }
            }
        }
        // sex 只补空
        if s(&people[i], "sex").trim().is_empty() {
            let sx = s(&people[j], "sex");
            people[i]["sex"] = json!(sx);
        }
        people[i]["n"] = json!(n_sum);
        people[i]["aliases"] = json!(al);
        people[i]["kinds"] = json!(ks.clone());
        if let Some(first) = ks.first() {
            people[i]["kind"] = json!(first);
        }
        // cues 去重≤3；并后是明写但前 3 条没带上依据句时，把依据句顶到最前
        let mut cs: Vec<String> = Vec::new();
        for c in arr(&people[i], "cues")
            .iter()
            .chain(arr(&people[j], "cues").iter())
            .filter_map(Value::as_str)
        {
            let c = c.trim().to_string();
            if !c.is_empty() && !cs.contains(&c) && cs.len() < 3 {
                cs.push(c);
            }
        }
        if s(&people[i], "age_src") == AGE_SRC_EXPLICIT {
            if let Some(n) = cast_age_value_num(&s(&people[i], "age")) {
                if !cs.iter().any(|c| cast_age_digit_before_sui(c) == Some(n)) {
                    let sup = find_age_support_cue(&[&people[i], &people[j]], n);
                    if let Some(hit) = sup {
                        if cs.len() >= 3 {
                            cs.pop();
                        }
                        cs.insert(0, hit);
                    }
                }
            }
        }
        people[i]["cues"] = json!(cs);
        people.remove(j);
        merged += 1;
    }
    merged
}

pub fn cast_scan(
    style_root: &Path,
    path: &Path,
    port: u16,
    model: &str,
    ctx: u64,
    opts: &CastScanOpts,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String, Option<Value>) {
    if !path.is_file() {
        return (false, format!("找不到文件：{}", path.display()), None);
    }
    let (text, _enc, _trunc) = match novel::read_text_file(path, 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, e, None),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let step = if opts.chunk_chars > 0 {
        opts.chunk_chars
    } else {
        style::chunk_chars(ctx)
    };
    let mut cast = if opts.resume {
        load(style_root, path).unwrap_or_else(|| json!({}))
    } else {
        json!({})
    };
    let scan = cast.get("scan").cloned().unwrap_or_else(|| json!({}));
    let mut off = scan.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    if off > total {
        off = 0;
    }
    let mut people: Vec<Value> = arr(&cast, "people").to_vec();
    let mut edges: Vec<Value> = arr(&cast, "edges").to_vec();
    let mut suspect: Vec<Value> = arr(&cast, "未核").to_vec();
    let mut blocks = scan.get("blocks").and_then(Value::as_i64).unwrap_or(0);
    let mut cue_bad = scan.get("cue_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut name_bad = scan.get("name_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut name_kept = scan.get("name_kept").and_then(Value::as_i64).unwrap_or(0);
    let mut alias_bad = scan.get("alias_bad").and_then(Value::as_i64).unwrap_or(0);
    let mut kin_alias = scan.get("kin_alias").and_then(Value::as_i64).unwrap_or(0);
    let rsc = scan.get("schema").and_then(Value::as_i64).unwrap_or(1);
    let mut schema_note = String::new();
    if rsc != SCHEMA as i64 && (!people.is_empty() || !edges.is_empty()) {
        schema_note = format!(
            "人物表换了口径（第 {rsc} 号 → 第 {} 号：一人可以有几个身份、关系记两头各是什么），这次整本重扫",
            SCHEMA
        );
        off = 0;
        blocks = 0;
    } else if people.is_empty() && blocks > 0 && off >= total {
        schema_note =
            "表里一个人没有但进度档写着扫完了（旧版并组的 bug 删空的），这次整本重扫".into();
        off = 0;
        blocks = 0;
    }
    if !schema_note.is_empty() {
        cue_bad = 0;
        name_bad = 0;
        name_kept = 0;
        alias_bad = 0;
        kin_alias = 0;
    }
    let mut stopped = false;
    let mut premerge = 0usize;
    let mut canon_rw = 0usize;
    let mut canon_mg = 0usize;
    let base = path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let genre_line = crate::novel::genre_line(opts.genre);
    let sep_aa = Regex::new(r"[、，,；;｜/／\n]+").unwrap();
    while off < total {
        if stop() {
            stopped = true;
            break;
        }
        let mut end = total.min(off + step);
        if end < total {
            let start = off + step / 2;
            'outer: for p in ['。', '！', '？', '…', '\n'] {
                if start < end {
                    if let Some(rel) = chars[start..end].iter().rposition(|c| *c == p) {
                        let i = start + rel;
                        if i > off {
                            end = i + 1;
                            break 'outer;
                        }
                    }
                }
            }
        }
        let pstart = off.saturating_sub(300);
        let piece: String = chars[pstart..end].iter().collect();
        let known_block = build_known_block(&people, opts.known);
        let mut prompt = SCAN_PROMPT
            .replace("__GENRE__", &genre_line)
            .replace("__FNAME__", &base)
            .replace("__OFF__", &off.to_string())
            .replace("__END__", &end.to_string())
            .replace("__TOTAL__", &total.to_string())
            .replace("__KNOWN__", &known_block)
            .replace("__PIECE__", &piece);
        prompt.push_str(&format!("\n{REL_PRIMARY_RULES}"));
        progress(
            &format!(
                "正在给《{base}》建人物表：{off}～{end} 字 / 共 {total} 字，已认出 {} 个人、{} 条关系…",
                people.len(),
                edges.len()
            ),
            if total <= off {
                1.0
            } else {
                0.05 + 0.9 * (end - off) as f64 / (total - off).max(1) as f64
            },
        );
        let mt_raw = ctx as i64 - (step as f64 * 1.5) as i64 - 512;
        let max_tokens = 1024i64.max(mt_raw).min(16384) as u64;
        let r = match novel::chat_opt(
            port,
            &prompt,
            CAST_SYS,
            max_tokens,
            0.1,
            model,
            semantic_opts(),
        ) {
            Ok(r) => r,
            Err(e) => {
                let mut c = cast.as_object().cloned().unwrap_or_default();
                c.insert("scan".into(), json!({"offset": off, "blocks": blocks, "cue_bad": cue_bad, "name_bad": name_bad, "name_kept": name_kept, "alias_bad": alias_bad, "kin_alias": kin_alias, "chars": total, "schema": SCHEMA}));
                let mut pv = people.clone();
                pv.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
                c.insert("people".into(), Value::Array(pv));
                c.insert("edges".into(), Value::Array(edges.clone()));
                let mut sv = suspect.clone();
                sv.truncate(40);
                c.insert("未核".into(), Value::Array(sv));
                let mut cval = Value::Object(c);
                let (rw, mg) = canon_edge_endpoints(&mut cval);
                canon_rw += rw;
                canon_mg += mg;
                let _ = save(style_root, path, &cval);
                return (
                    false,
                    format!(
                        "第 {off} 字这块扫不动（{e}），已扫的存进表了，再点一次会从第 {off} 字接着扫"
                    ),
                    Some(cval),
                );
            }
        };
        blocks += 1;
        let got = json_objs(&r.text);
        for mut item in got {
            let cue0 = s(&item, "cue").trim().to_string();
            let keep = if cue0.is_empty() {
                None
            } else if _cast_cue_ok(&piece, &cue0) {
                Some(cue0.clone())
            } else {
                None
            };
            let who = cast_short(&s(&item, "name"), 12);
            let mut cue = cue0.clone();
            // 年龄依据独立校验（不随身份依据被清空）：age_quote 逐字 → 容错比对 → 在片段里机械定位含该数字的原句
            let age_probe = cast_short(&s(&item, "age"), 16);
            let mut age_cue = String::new();
            if s(&item, "what") != "关系" && !age_probe.is_empty() {
                let aq = s(&item, "age_quote").trim().to_string();
                if !aq.is_empty() && (_cast_cue_ok(&piece, &aq) || _cue_loose_ok(&piece, &aq)) {
                    age_cue = aq;
                } else if let Some(hit) = _locate_age_sentence(&piece, &who, &age_probe) {
                    age_cue = hit;
                }
            }
            if cue.is_empty() || keep.is_none() {
                if s(&item, "what") != "关系"
                    && !who.is_empty()
                    && piece.contains(&who)
                    && !is_generic(&who)
                {
                    name_kept += 1;
                    let mut why =
                        "名字这块里逐字有，人进表；身份的依据不是原话，身份记「不明」没当事实"
                            .to_string();
                    if !age_cue.is_empty() {
                        why.push_str("；年龄依据已单独逐字核过，按明写保留");
                    }
                    suspect.push(
                        json!({"块": format!("{off}～{end} 字"), "条目": item.clone(),
                        "为什么": why}),
                    );
                    item["kind"] = json!("");
                    cue = String::new();
                } else {
                    cue_bad += 1;
                    suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item, "为什么": "没给依据，或依据不是原话"}));
                    continue;
                }
            }
            if s(&item, "what") == "关系" {
                let a = cast_short(&s(&item, "a"), 12);
                let b = cast_short(&s(&item, "b"), 12);
                let rel = cast_short(&s(&item, "rel"), 8);
                if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
                    continue;
                }
                let pair = if a <= b {
                    format!("{a}|{b}")
                } else {
                    format!("{b}|{a}")
                };
                let k = format!("{rel}|{pair}");
                let idx = match edges.iter().position(|e| {
                    s(e, "rel") == rel && {
                        let ea = cast_short(&s(e, "a"), 12);
                        let eb = cast_short(&s(e, "b"), 12);
                        let p2 = if ea <= eb {
                            format!("{ea}|{eb}")
                        } else {
                            format!("{eb}|{ea}")
                        };
                        p2 == pair
                    }
                }) {
                    Some(i) => i,
                    None => {
                        edges.push(json!({"a": a, "b": b, "rel": rel, "n": 0, "cues": [], "ar": "", "br": "", "aa": [], "layer": norm_layer(item.get("layer"))}));
                        edges.len() - 1
                    }
                };
                let _ = k;
                for (kk, key) in [
                    (cast_short(&s(&item, "ar"), 8), "ar"),
                    (cast_short(&s(&item, "br"), 8), "br"),
                ] {
                    if !kk.is_empty() && kk != "不明" && s(&edges[idx], key).is_empty() {
                        edges[idx][key] = json!(kk);
                    }
                }
                let aa_s = s(&item, "aa");
                for t in sep_aa.split(&aa_s) {
                    let t = cast_short(t, 8);
                    if t.is_empty() || !piece.contains(&t) {
                        continue;
                    }
                    let has = edges[idx]
                        .get("aa")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().any(|x| x.as_str() == Some(t.as_str())))
                        .unwrap_or(false);
                    let cur = edges[idx]
                        .get("aa")
                        .and_then(Value::as_array)
                        .map(|a| a.len())
                        .unwrap_or(0);
                    if !has && cur < 4 {
                        if edges[idx].get("aa").is_none() {
                            edges[idx]["aa"] = json!([]);
                        }
                        edges[idx]["aa"].as_array_mut().unwrap().push(json!(t));
                    }
                }
                let n0 = i64_of(&edges[idx], "n");
                edges[idx]["n"] = json!(n0 + 1);
                let cues_has = edges[idx]
                    .get("cues")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().any(|x| x.as_str() == Some(cue.as_str())))
                    .unwrap_or(false);
                let cues_len = edges[idx]
                    .get("cues")
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0);
                if !cue.is_empty() && !cues_has && cues_len < 3 {
                    if edges[idx].get("cues").is_none() {
                        edges[idx]["cues"] = json!([]);
                    }
                    edges[idx]["cues"].as_array_mut().unwrap().push(json!(cue));
                }
                let at_empty = edges[idx].get("at").map(|v| v.is_null()).unwrap_or(true);
                if at_empty {
                    edges[idx]["at"] = json!(off);
                }
            } else {
                if is_generic(&who) {
                    name_bad += 1;
                    if !who.is_empty() {
                        suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item,
                            "为什么": "name 是代词或通用称呼，不能当名字用"}));
                    }
                    continue;
                }
                let idx = match person_idx_by_name_or_alias(&people, &who) {
                    Some(i) => i,
                    None => {
                        people.push(json!({"name": who, "sex": "", "aliases": [], "kind": "", "age": "", "age_src": "", "n": 0, "cues": []}));
                        people.len() - 1
                    }
                };
                let n0 = i64_of(&people[idx], "n");
                people[idx]["n"] = json!(n0 + 1);
                let age = cast_short(&s(&item, "age"), 16);
                if !age.is_empty() {
                    // 年龄依据优先用单独核过的 age_quote／定位句，回退才用身份依据
                    let src_cue = if age_cue.is_empty() {
                        cue.as_str()
                    } else {
                        age_cue.as_str()
                    };
                    let block_cues: Vec<String> = if src_cue.is_empty() {
                        Vec::new()
                    } else {
                        vec![src_cue.to_string()]
                    };
                    cast_age_union(&mut people[idx], &age, &block_cues);
                }
                let sx = norm_sex(&s(&item, "sex"));
                if !sx.is_empty() && s(&people[idx], "sex").trim().is_empty() {
                    people[idx]["sex"] = json!(sx);
                }
                for al in str_arr(&item, "aliases") {
                    let al = cast_short(&al, 12);
                    let has = people[idx]
                        .get("aliases")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().any(|x| x.as_str() == Some(al.as_str())))
                        .unwrap_or(false);
                    if al.chars().count() >= 2 && !has && !is_generic(&al) {
                        if is_kin(&al) {
                            kin_alias += 1;
                            suspect.push(json!({"块": format!("{off}～{end} 字"), "条目": item.clone(),
                                "为什么": format!("别称是关系称呼（{al}），它该单独一行「人」，不当谁的别称")}));
                            continue;
                        }
                        if text.contains(&al) {
                            if people[idx].get("aliases").is_none() {
                                people[idx]["aliases"] = json!([]);
                            }
                            people[idx]["aliases"]
                                .as_array_mut()
                                .unwrap()
                                .push(json!(al));
                        } else {
                            alias_bad += 1;
                        }
                    }
                }
                for k2 in klist(&s(&item, "kind")) {
                    if people[idx].get("kinds").is_none() {
                        people[idx]["kinds"] = json!([]);
                    }
                    let has = people[idx]["kinds"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|x| x.as_str() == Some(k2.as_str()));
                    if !has {
                        people[idx]["kinds"].as_array_mut().unwrap().push(json!(k2));
                    }
                }
                if let Some(kinds_arr) = people[idx].get("kinds").and_then(Value::as_array) {
                    if !kinds_arr.is_empty() {
                        people[idx]["kind"] = kinds_arr[0].clone();
                    }
                }
                let cues_has = people[idx]
                    .get("cues")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().any(|x| x.as_str() == Some(cue.as_str())))
                    .unwrap_or(false);
                let cues_len = people[idx]
                    .get("cues")
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0);
                if !cue.is_empty() && !cues_has && cues_len < 3 {
                    if people[idx].get("cues").is_none() {
                        people[idx]["cues"] = json!([]);
                    }
                    people[idx]["cues"].as_array_mut().unwrap().push(json!(cue));
                }
                let at_empty = people[idx].get("at").map(|v| v.is_null()).unwrap_or(true);
                if at_empty {
                    people[idx]["at"] = json!(off);
                }
            }
        }
        off = end;
        premerge += merge_rows_by_alias(&mut people);
        people.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
        edges.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
        let mut c = cast.as_object().cloned().unwrap_or_default();
        c.insert("scan".into(), json!({"offset": off, "blocks": blocks, "cue_bad": cue_bad, "name_bad": name_bad, "name_kept": name_kept, "alias_bad": alias_bad, "kin_alias": kin_alias, "chars": total, "schema": SCHEMA}));
        c.insert("people".into(), Value::Array(people.clone()));
        c.insert("edges".into(), Value::Array(edges.clone()));
        let mut sv = suspect.clone();
        sv.truncate(40);
        c.insert("未核".into(), Value::Array(sv));
        cast = Value::Object(c);
        let mut ef = arr(&cast, "edges").to_vec();
        let _ = fix_aa_dir(&mut ef, &cast);
        cast["edges"] = json!(ef);
        edges = ef;
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        canon_rw += rw;
        canon_mg += mg;
        edges = arr(&cast, "edges").to_vec();
        let _ = save(style_root, path, &cast);
    }
    let mut cast = load(style_root, path).unwrap_or(cast);
    if let Some(ps) = cast.get_mut("people").and_then(Value::as_array_mut) {
        for p in ps.iter_mut() {
            let nm = s(p, "name");
            if is_kin(&nm) {
                p["kin"] = json!(true);
                p["hits"] = json!(text.matches(&nm).count());
            }
        }
    }
    let kind = if style_root.components().any(|c| c.as_os_str() == "文笔库") {
        "文笔库"
    } else {
        "小说工坊"
    };
    if premerge > 0 {
        novel::act_log(kind, &format!("人物表：按别称机械并组 {premerge} 行"));
    }
    let demoted = cast_age_demote_unsupported(&mut cast);
    if !demoted.is_empty() {
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        canon_rw += rw;
        canon_mg += mg;
        let _ = save(style_root, path, &cast);
    }
    if canon_rw + canon_mg > 0 {
        novel::act_log(
            kind,
            &format!("人物表：边端点机械归一 {canon_rw} 处、并掉重复边 {canon_mg} 条"),
        );
    }
    let mut msg = format!(
        "《{base}》人物表：{} 个人（{}{}）、{} 条关系，扫了 {} 块 / 到第 {} 字",
        arr(&cast, "people").len(),
        arr(&cast, "people")
            .iter()
            .take(8)
            .map(|p| s(p, "name"))
            .collect::<Vec<_>>()
            .join("、"),
        if arr(&cast, "people").len() > 8 {
            "…"
        } else {
            ""
        },
        arr(&cast, "edges").len(),
        blocks,
        cast.get("scan")
            .and_then(|s2| s2.get("offset"))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    );
    if !schema_note.is_empty() {
        msg = format!("\n{schema_note}\n{msg}");
    }
    if !demoted.is_empty() {
        msg += &format!("\n年龄纠偏 {} 人：{}", demoted.len(), {
            let mut x: Vec<String> = demoted.iter().take(3).cloned().collect();
            if demoted.len() > 3 {
                x.push("…".to_string());
            }
            x.join("；")
        });
    }
    if stopped {
        cast["scan"]["done"] = json!(false);
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        canon_rw += rw;
        canon_mg += mg;
        if canon_rw + canon_mg > 0 {
            msg += &format!(
                "\n边端点机械归一：改写 {canon_rw} 处、并掉重复边 {canon_mg} 条（未知端点一条不删）"
            );
        }
        let _ = save(style_root, path, &cast);
        return (
            false,
            format!("{msg}。中途停了，表已存着，再点一次从第 {off} 字接着扫"),
            Some(cast),
        );
    }
    if cue_bad > 0 {
        msg += &format!(
            "\n依据句逐字对不上原书的有 {cue_bad} 条，全放进「未核」没进主表（改一个字都不给过）"
        );
    }
    if name_bad > 0 {
        msg += &format!(
            "\n模型拿代词（她／那个女人）或空名字当称呼的有 {name_bad} 条，一条都没进表——进了表就等于把整本书都算成它在场"
        );
    }
    if name_kept > 0 {
        msg += &format!(
            "\n还有 {name_kept} 行人物是靠「名字在这块里逐字出现过」进的表：身份的依据没对上原话，所以身份记「不明」、那几句单独放进「未核」，没当事实用"
        );
    }
    if alias_bad > 0 {
        msg += &format!(
            "\n模型给人物补的别称里有 {alias_bad} 个整本书一次都没出现过，没收进表（收了要么永远匹配不上，要么匹配到另一个人头上）"
        );
    }
    if kin_alias > 0 {
        msg += &format!(
            "\n「{kin_alias} 条别称其实是另一个称呼（妈妈／爸爸这种），没当别称收——谁在场就单独交一行「人」，收了会把提到妈妈的段落算成爸爸在场"
        );
    }
    let gs = generic_skipped(&cast);
    if !gs.is_empty() {
        msg += &format!(
            "\n默认挡下来的通用称呼：{}——要用就在表里给那行加 \"generic\": true",
            gs.iter().take(8).cloned().collect::<Vec<_>>().join("、")
        );
    }
    let kn = kin_notes(&cast, &text);
    if !kn.is_empty() {
        msg += &format!("\n按字面算的关系称呼 {} 行：{}", kn.len(), {
            let mut x: Vec<String> = kn.iter().take(3).cloned().collect();
            if kn.len() > 3 {
                x.push("…".to_string());
            }
            x.join("；")
        });
    }
    cast["scan"]["done"] = json!(off >= total);
    let (sg, cleaned) = sanitize_relation_gender(&cast);
    cast = cleaned;
    if !sg.is_empty() {
        msg += &format!("\n{}", sg.join("；"));
    }
    let (rw, mg) = canon_edge_endpoints(&mut cast);
    canon_rw += rw;
    canon_mg += mg;
    if canon_rw + canon_mg > 0 {
        msg += &format!(
            "\n边端点机械归一：改写 {canon_rw} 处、并掉重复边 {canon_mg} 条（未知端点一条不删）"
        );
    }
    // QCK-296：章扫入口守卫——存量的无背书叙述身份词在落盘前摘掉，说明拼进扫描消息
    let gr = guard_cast_role_calls(&mut cast);
    if !gr.is_empty() {
        msg += &format!(
            "\n摘掉称呼栏叙述身份词 {} 个（{}）",
            gr.len(),
            gr.iter().take(5).cloned().collect::<Vec<_>>().join("；")
        );
    }
    let _ = save(style_root, path, &cast);
    if opts.merge && off >= total {
        let (ok, m2, c2) = cast_merge(style_root, path, &cast, port, model);
        msg = format!("{msg}\n{m2}");
        cast = c2;
        if !ok {
            return (
                false,
                format!("{msg}\n（书扫完了，人物表已存，只有并组这一步没成）"),
                Some(cast),
            );
        }
    }
    (true, msg, Some(cast))
}

/// 旧版 `style_cast_merge`：把「同一个人的不同写法」并成一行。
pub fn cast_merge(
    style_root: &Path,
    anchor: &Path,
    cast: &Value,
    port: u16,
    model: &str,
) -> (bool, String, Value) {
    let people: Vec<Value> = arr(cast, "people").to_vec();
    // QCK-282：每个早退分支也要先做边端点机械归一（有改动就落盘），未知端点一条不删。
    let canon_ret = |src: &Value, ok: bool, note: String| -> (bool, String, Value) {
        let mut c = src.clone();
        let (rw, mg) = canon_edge_endpoints(&mut c);
        let msg = if rw + mg > 0 {
            let _ = save(style_root, anchor, &c);
            format!("{note}；边端点机械归一 {rw} 处、并掉重复边 {mg} 条（未知端点一条不删）")
        } else {
            note
        };
        (ok, msg, c)
    };
    if people.len() < 2 {
        return canon_ret(cast, true, "人太少，不用并组".into());
    }
    let lst = people
        .iter()
        .take(60)
        .map(|p| {
            let kinds: Vec<String> = {
                let mut k = str_arr(p, "kinds");
                if k.is_empty() && !s(p, "kind").is_empty() {
                    k.push(s(p, "kind"));
                }
                k
            };
            let als = str_arr(p, "aliases");
            let cue: String = arr(p, "cues")
                .first()
                .and_then(Value::as_str)
                .unwrap_or("")
                .chars()
                .take(30)
                .collect();
            format!(
                "- {}｜{}｜别名：{}｜依据：{}",
                s(p, "name"),
                if kinds.is_empty() {
                    "不明".to_string()
                } else {
                    kinds.join("、")
                },
                if als.is_empty() {
                    "无".to_string()
                } else {
                    als.join("、")
                },
                cue
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let base = anchor
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut prompt = format!(
        "下面是从小说《{base}》里认出的人物行（相邻的两行可能是同一个人的不同叫法）。\n\
任务：把**确定是同一个人**的行归到一组。\n\
必须遵守：\n\
1. 只按上面给的信息判断，看不出来就别归一组，宁可不并也别并错——并错了会把「她女儿」的描写算到母亲头上。\n\
2. 只输出 JSON 数组，形如 [[\"王芳\", [\"王芳\", \"芳姐\"]], [\"小美\", [\"小美\", \"美美\"]]]；没有可并的就输出 []。\n\
3. 一组里最多 6 个写法，标准名用大家最熟的那个。\n\n【人物行】\n{lst}"
    );
    // QCK-282：把边端点里不在人物行的悬空写法列给模型逐条判归属；判否/看不准的代码原样保留。
    let (dang_lines, _) = dangling_endpoint_lines(cast, 20);
    if !dang_lines.is_empty() {
        let dang_txt = dang_lines.join("\n");
        prompt.push_str(&format!(
            "\n\n【悬空端点】下面这些关系边里的写法不在上面人物行里，逐条判断它是不是上面某个人的另一种叫法：\n\
{dang_txt}\n\
确定是同一个人的，在分组之外再各输出一个对象：{{\"what\":\"端点\",\"lit\":\"那个写法\",\"as\":\"表里那个人的标准名\"}}；\
判断不是同一人或看不准就把 as 写成空串。这些对象和分组放在同一个 JSON 数组里；as 非空时必须是上面人物行里出现过的标准名，宁可留空也别认亲。"
        ));
    }
    let r = match novel::chat_opt(port, &prompt, CAST_SYS, 16384, 0.1, model, semantic_opts()) {
        Ok(r) => r,
        Err(e) => {
            return canon_ret(
                cast,
                false,
                format!(
                    "并组这步没跑成（{e}），表照旧按名字精确匹配，你在 json 里手动加 aliases 也一样用"
                ),
            );
        }
    };
    let grp = groups(&r.text);
    // QCK-282：模型对悬空端点的确认归属（{"what":"端点","lit":…,"as":…}）；as 空/非法一律不应用。
    let mut confirm: Vec<(String, String)> = Vec::new();
    for g in &grp {
        if g.get("what").and_then(Value::as_str) == Some("端点") {
            let lit = cast_short(&s(g, "lit"), 12);
            let asg = cast_short(&s(g, "as"), 12);
            if !lit.is_empty() && !asg.is_empty() && lit != asg {
                confirm.push((lit, asg));
            }
        }
    }
    if grp.is_empty() {
        return canon_ret(
            cast,
            true,
            "并组没并出新东西（模型回的是空），表照旧".into(),
        );
    }
    let mut by: HashMap<String, usize> = HashMap::new();
    for (i, p) in people.iter().enumerate() {
        let mut xs = vec![s(p, "name")];
        xs.extend(str_arr(p, "aliases"));
        for a in xs {
            // 复合名「姓名（乳名）」归一后再做键，让变体「姓名」「乳名」都能命中
            let raw = cast_short(&a, 12);
            let stripped = strip_name_paren(&raw);
            let key = if stripped.is_empty() { raw } else { stripped };
            by.entry(key).or_insert(i);
        }
    }
    let mut merged: Vec<Value> = Vec::new();
    let mut used: HashSet<usize> = HashSet::new();
    let mut solo = 0usize;
    for g in &grp {
        let Some(ga) = g.as_array() else { continue };
        if ga.len() < 2 {
            continue;
        }
        let std = cast_short(ga[0].as_str().unwrap_or(""), 12);
        let std_key = {
            let s2 = strip_name_paren(&std);
            if s2.is_empty() { std.clone() } else { s2 }
        };
        let vs: Vec<String> = if let Some(a2) = ga[1].as_array() {
            a2.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        } else {
            vec![ga[1].as_str().unwrap_or("").to_string()]
        };
        // 变体键与 by 索引同口径：先 cast_short 再 strip_name_paren
        let variants: Vec<String> = vs
            .iter()
            .map(|x| {
                let raw = cast_short(x, 12);
                let stripped = strip_name_paren(&raw);
                if stripped.is_empty() { raw } else { stripped }
            })
            .collect();
        let mut rows: Vec<usize> = Vec::new();
        for v in std::iter::once(&std_key).chain(variants.iter()) {
            if let Some(&p) = by.get(v.as_str()) {
                if !used.contains(&p) && !rows.contains(&p) {
                    rows.push(p);
                }
            }
        }
        if rows.len() < 2 {
            if !rows.is_empty() {
                solo += 1;
            }
            continue;
        }
        for p in &rows {
            used.insert(*p);
        }
        let base_idx = rows
            .iter()
            .copied()
            .max_by_key(|&i| i64_of(&people[i], "n"))
            .unwrap();
        let mut out_p = people[base_idx].clone();
        // 年龄单独选优：组内逐行 cast_age_union，explicit 优先（低频行的明写能赢高频行的推断）
        let group_rows: Vec<Value> = rows.iter().map(|&i| people[i].clone()).collect();
        let age_pick = pick_group_age(&group_rows);
        for k in AGE_FIELDS {
            if let Some(v) = age_pick.get(k) {
                out_p[k] = v.clone();
            }
        }
        let mut als: Vec<String> = Vec::new();
        for &i in &rows {
            let mut xs = vec![s(&people[i], "name")];
            xs.extend(str_arr(&people[i], "aliases"));
            for a in xs {
                let a = cast_short(&a, 12);
                if a.chars().count() >= 2 && !als.contains(&a) {
                    als.push(a);
                }
            }
        }
        let mut kinds: Vec<String> = Vec::new();
        for &i in &rows {
            let mut ks = str_arr(&people[i], "kinds");
            if ks.is_empty() && !s(&people[i], "kind").is_empty() {
                ks.push(s(&people[i], "kind"));
            }
            for k in ks {
                let k = cast_short(&k, 8);
                if !k.is_empty() && k != "不明" && !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
        }
        let kind = kinds.first().cloned().unwrap_or_default();
        let keep_name = cast_short(&s(&out_p, "name"), 12);
        let new_name = if !keep_name.is_empty() {
            keep_name
        } else if !std.is_empty() {
            std.clone()
        } else {
            s(&out_p, "name")
        };
        if s(&out_p, "sex").trim().is_empty() {
            for &i in &rows {
                let sx = s(&people[i], "sex").trim().to_string();
                if sx == "男" || sx == "女" {
                    out_p["sex"] = json!(sx);
                    break;
                }
            }
        }
        let n_sum: i64 = rows.iter().map(|&i| i64_of(&people[i], "n")).sum();
        let mut cues: Vec<Value> = rows
            .iter()
            .flat_map(|&i| arr(&people[i], "cues").iter().cloned().collect::<Vec<_>>())
            .take(3)
            .collect();
        // 明写年龄的依据句不能被截掉，否则收尾自愈会把真明写误降
        if s(&out_p, "age_src") == AGE_SRC_EXPLICIT {
            if let Some(n) = cast_age_value_num(&s(&out_p, "age")) {
                let has = cues
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|c| cast_age_digit_before_sui(c) == Some(n));
                if !has {
                    let refs: Vec<&Value> = rows.iter().map(|&i| &people[i]).collect();
                    if let Some(hit) = find_age_support_cue(&refs, n) {
                        if cues.len() >= 3 {
                            cues.pop();
                        }
                        cues.insert(0, json!(hit));
                    }
                }
            }
        }
        let merged_names: Vec<Value> = rows.iter().map(|&i| json!(s(&people[i], "name"))).collect();
        out_p["name"] = json!(new_name);
        out_p["aliases"] = json!(als.into_iter().filter(|a| *a != std).collect::<Vec<_>>());
        out_p["kind"] = json!(kind);
        out_p["kinds"] = json!(kinds);
        out_p["n"] = json!(n_sum);
        out_p["cues"] = json!(cues);
        out_p["merged"] = json!(merged_names);
        // CHG-008 T-005：两人合并→affil 归属事件拼接去重（f+act+day+no 全等）并按 (day,no) 归序
        let affil = affil_union(&group_rows);
        if !affil.is_empty() {
            out_p["affil"] = json!(affil);
        }
        merged.push(out_p);
    }
    let mut out: Vec<Value> = merged.clone();
    for (i, p) in people.iter().enumerate() {
        if !used.contains(&i) {
            out.push(p.clone());
        }
    }
    // QCK-282：模型确认的悬空端点归属先加进那个人 aliases（标准名行存在才应用），
    // 之后端点改写与重复边合并统一走 canon_edge_endpoints（替换旧手工闭包：只改写不去重）。
    for (lit, asg) in &confirm {
        if let Some(i) = out
            .iter()
            .position(|p| cast_short(&s(p, "name"), 12) == *asg)
        {
            let base = cast_short(&s(&out[i], "name"), 12);
            let mut al = str_arr(&out[i], "aliases");
            if *lit != base && !al.iter().any(|a| cast_short(a, 12) == *lit) {
                al.push(lit.clone());
                out[i]["aliases"] = json!(al);
            }
        }
    }
    out.sort_by(|a, b| i64_of(b, "n").cmp(&i64_of(a, "n")));
    let mut cast2 = cast.clone();
    cast2["people"] = json!(out);
    let (crw, cmg) = canon_edge_endpoints(&mut cast2);
    let (sg, cleaned) = sanitize_relation_gender(&cast2);
    cast2 = cleaned;
    let (_, keep_set) = dangling_endpoint_lines(&cast2, usize::MAX);
    if !keep_set.is_empty() {
        let kind = if style_root.components().any(|c| c.as_os_str() == "文笔库") {
            "文笔库"
        } else {
            "小说工坊"
        };
        novel::act_log(
            kind,
            &format!("人物表并组：悬空端点 {} 个字面原样保留", keep_set.len()),
        );
    }
    let _ = save(style_root, anchor, &cast2);
    let m = if !merged.is_empty() {
        format!(
            "并组：{} 组叫法合成 {} 行人物，现在表里 {} 个人",
            merged
                .iter()
                .map(|p| p
                    .get("merged")
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0))
                .sum::<usize>(),
            merged.len(),
            arr(&cast2, "people").len()
        )
    } else if solo > 0 {
        format!(
            "并组：一组都没并上（模型提的 {} 组里，{} 组只对上表里一行；认不出是不是同一个人的写法就原样留着，这种人一行不删）",
            grp.len(),
            solo
        )
    } else {
        "并组：一组都没并上（模型认为这些是不同的人）".into()
    };
    let m = if sg.is_empty() {
        m
    } else {
        format!("{}；{}", m, sg.join("；"))
    };
    let mut m = m;
    if crw + cmg > 0 {
        m.push_str(&format!("；边端点机械归一 {crw} 处、并掉重复边 {cmg} 条"));
    }
    if !keep_set.is_empty() {
        m.push_str(&format!(
            "；悬空端点 {} 个字面原样保留（模型判不是同一人或看不准，一条边没删）",
            keep_set.len()
        ));
    }
    (true, m, cast2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 认人按name或别称命中() {
        let people = vec![
            json!({"name": "人物甲", "aliases": ["人物乙"], "n": 3}),
            json!({"name": "人物丙", "aliases": [], "n": 1}),
        ];
        assert_eq!(person_idx_by_name_or_alias(&people, "人物甲"), Some(0));
        assert_eq!(person_idx_by_name_or_alias(&people, "人物乙"), Some(0));
        assert_eq!(person_idx_by_name_or_alias(&people, "人物丙"), Some(1));
        assert_eq!(person_idx_by_name_or_alias(&people, "人物丁"), None);
        assert_eq!(person_idx_by_name_or_alias(&people, ""), None);
    }

    #[test]
    fn 别称机械并组明写年龄胜出() {
        let mut people = vec![
            json!({"name": "人物甲", "aliases": ["人物乙"], "n": 10, "sex": "", "kinds": ["少年"], "kind": "少年", "age": "15-18岁", "age_src": AGE_SRC_INFERRED, "cues": ["看着像高中生"]}),
            json!({"name": "人物乙", "aliases": [], "n": 2, "sex": "男", "kinds": ["学生"], "kind": "学生", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "age_base": "12岁", "age_anchor_day": 100, "age_anchor_no": 3, "cues": ["人物乙今年12岁"]}),
        ];
        let m = merge_rows_by_alias(&mut people);
        assert_eq!(m, 1);
        assert_eq!(people.len(), 1);
        assert_eq!(i64_of(&people[0], "n"), 12);
        assert_eq!(s(&people[0], "age"), "12岁");
        assert_eq!(s(&people[0], "age_src"), AGE_SRC_EXPLICIT);
        let cues = str_arr(&people[0], "cues");
        assert!(cues.iter().any(|c| c == "人物乙今年12岁"));
        assert!(cues.len() <= 3);
        assert_eq!(s(&people[0], "sex"), "男");
    }

    #[test]
    fn 组内年龄选优低频明写胜出() {
        // 低频行明写但 cues 没带字面句 → 走 explicit 整套字段覆盖
        let rows = vec![
            json!({"name": "人物甲", "n": 9, "age": "16-18岁", "age_src": AGE_SRC_INFERRED, "cues": ["看着像高中生"]}),
            json!({"name": "人物乙", "n": 2, "age": "30岁", "age_src": AGE_SRC_EXPLICIT, "age_base": "30岁", "age_anchor_day": 55, "age_anchor_no": 2, "cues": []}),
        ];
        let pick = pick_group_age(&rows);
        assert_eq!(pick["age"], "30岁");
        assert_eq!(pick["age_src"], AGE_SRC_EXPLICIT);
        assert_eq!(pick["age_base"], "30岁");
        assert_eq!(pick["age_anchor_day"], 55);
        // 低频行明写带字面句 → cast_age_union 直接判赢
        let rows2 = vec![
            json!({"name": "人物甲", "n": 9, "age": "16-18岁", "age_src": AGE_SRC_INFERRED, "cues": ["看着像高中生"]}),
            json!({"name": "人物乙", "n": 2, "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物乙今年12岁"]}),
        ];
        let pick2 = pick_group_age(&rows2);
        assert_eq!(pick2["age"], "12岁");
        assert_eq!(pick2["age_src"], AGE_SRC_EXPLICIT);
        assert_eq!(pick_group_age(&[]), json!({}));
    }

    #[test]
    fn 复合名剥尾注() {
        assert_eq!(strip_name_paren("姓名（乳名）"), "姓名");
        assert_eq!(strip_name_paren("人物甲"), "人物甲");
        assert_eq!(strip_name_paren("甲(乙)"), "甲");
        assert_eq!(strip_name_paren("甲（乙（丙））"), "甲");
        assert_eq!(strip_name_paren("甲（乙"), "甲（乙");
        assert_eq!(strip_name_paren("（甲）"), "");
    }

    // ------------------------------------------------ QCK-282 别称分裂源头修复

    fn qck282_tmp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("qck282-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn 逐块回喂注入编号九且含前块累积别称() {
        let cur = vec![json!({"name": "人物甲", "aliases": ["昵称甲"], "n": 2})];
        let seed = json!({"people": [
            {"name": "人物乙", "aliases": ["昵称乙"]},
            {"name": "人物甲", "aliases": ["别称甲"]}
        ]});
        let block = build_known_block(&cur, Some(&seed));
        assert!(block.starts_with("9. "), "注入块编号应为 9：{block}");
        assert!(block.contains("人物甲") && block.contains("昵称甲"));
        assert!(block.contains("人物乙") && block.contains("昵称乙"));
        assert!(block.contains("别称甲"), "种子册合并不得丢别称");
        assert!(!block.contains("\n8. ") && !block.starts_with("8. "));
        assert!(
            SCAN_PROMPT.contains("8. 同一片段里有多个角色时"),
            "既有规则 8 保留"
        );
        assert!(SCAN_PROMPT.contains("标准名：下面册子里已有这个人就照抄册子里的标准名"));
        assert!(SCAN_PROMPT.contains("甲的标准名（此人已在下面册子里就照抄册子里的写法）"));
        assert!(block.contains("新写法填进那个人的 aliases") || block.contains("新写法填进"));
        assert_eq!(build_known_block(&[], None), "");
    }

    #[test]
    fn 并组早退人太少仍机械归一不删边() {
        let root = qck282_tmp("few");
        let style_root = root.join("库");
        let anchor = root.join("测试书甲.txt");
        std::fs::write(&anchor, "人物甲与人物乙的事件A。").unwrap();
        let cast = json!({"people": [{"name": "人物甲", "aliases": ["昵称甲"], "n": 3}],
        "edges": [
            {"a": "昵称甲", "b": "人物乙", "rel": "关系A", "n": 1, "cues": ["依据句一"], "layer": 2},
            {"a": "未知丁", "b": "未知戊", "rel": "关系B", "n": 1, "cues": ["依据句二"], "layer": 1}
        ]});
        let (ok, msg, out) = cast_merge(&style_root, &anchor, &cast, 1, "模型");
        assert!(ok);
        assert!(msg.contains("人太少"));
        assert!(msg.contains("边端点机械归一"), "早退也要报归一计数：{msg}");
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 2, "早退归一绝不删边");
        assert_eq!(s(&es[0], "a"), "人物甲");
        assert_eq!(s(&es[1], "a"), "未知丁");
        let disk = load(&style_root, &anchor).unwrap();
        let de = arr(&disk, "edges");
        assert_eq!(de.len(), 2);
        assert_eq!(s(&de[0], "a"), "人物甲", "早退也要落盘一致");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 并组早退模型失败仍机械归一不删边() {
        let root = qck282_tmp("fail");
        let style_root = root.join("库");
        let anchor = root.join("测试书甲.txt");
        std::fs::write(&anchor, "人物甲与人物丙的事件A。").unwrap();
        let cast = json!({"people": [
            {"name": "人物甲", "aliases": ["昵称甲"], "n": 5},
            {"name": "人物丙", "aliases": [], "n": 2}
        ],
        "edges": [
            {"a": "昵称甲", "b": "人物丙", "rel": "关系A", "n": 2, "cues": ["依据句一"], "layer": 1},
            {"a": "昵称甲", "b": "人物丙", "rel": "关系A", "n": 1, "cues": ["依据句二"], "layer": 3},
            {"a": "未知丁", "b": "未知戊", "rel": "关系B", "n": 1, "cues": ["依据句三"], "layer": 1}
        ]});
        let (ok, msg, out) = cast_merge(&style_root, &anchor, &cast, 1, "模型");
        assert!(!ok, "port=1 连不上，应走模型失败早退");
        assert!(msg.contains("没跑成"));
        assert!(msg.contains("边端点机械归一"), "模型失败也要归一：{msg}");
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 2, "命中端点归一后重复边并一条，未知端点边保留");
        assert_eq!(s(&es[0], "a"), "人物甲");
        assert_eq!(i64_of(&es[0], "n"), 3);
        assert_eq!(es[0]["layer"], json!(1), "layer 取最小");
        assert_eq!(s(&es[1], "a"), "未知丁");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 并组早退空返回仍机械归一不删边() {
        let root = qck282_tmp("empty");
        let style_root = root.join("库");
        let anchor = root.join("测试书甲.txt");
        std::fs::write(&anchor, "人物甲与人物丙的事件A。").unwrap();
        let payload = json!({"choices": [{"message": {"content": "[]"}, "finish_reason": "stop"}]})
            .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for stream in listener.incoming().take(2) {
                if let Ok(mut s) = stream {
                    let mut buf = [0u8; 8192];
                    let _ = s.read(&mut buf);
                    let _ = s.write_all(resp.as_bytes());
                    let _ = s.flush();
                }
            }
        });
        let cast = json!({"people": [
            {"name": "人物甲", "aliases": ["昵称甲"], "n": 5},
            {"name": "人物丙", "aliases": [], "n": 2}
        ],
        "edges": [
            {"a": "昵称甲", "b": "人物丙", "rel": "关系A", "n": 1, "cues": ["依据句一"], "layer": 1},
            {"a": "未知丁", "b": "人物丙", "rel": "关系B", "n": 1, "cues": ["依据句二"], "layer": 2}
        ]});
        let (ok, msg, out) = cast_merge(&style_root, &anchor, &cast, port, "模型");
        assert!(ok);
        assert!(
            msg.contains("并组没并出新东西"),
            "应走空 groups 早退：{msg}"
        );
        assert!(msg.contains("边端点机械归一"), "空返回也要归一：{msg}");
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 2, "一条边不删");
        assert_eq!(s(&es[0], "a"), "人物甲");
        assert_eq!(s(&es[1], "a"), "未知丁");
        std::fs::remove_dir_all(&root).ok();
    }
}
