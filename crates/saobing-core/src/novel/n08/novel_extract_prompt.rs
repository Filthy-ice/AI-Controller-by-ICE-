//! n08::novel_extract_prompt
use super::*;

// ---------------------------------------------------------------- 8050

/// 旧版 `_novel_extract_prompt`：一批章的提料提示词。不要求它抄章号：
/// 让它抄账本就是重演 2026-10-26 那次"连着三次丢段"。章号由程序按批次边界对回去。
pub fn _novel_extract_prompt(name: &str, items: &[(usize, String, String)]) -> String {
    let body = items
        .iter()
        .map(|(no, ti, bx)| {
            let t = ti.trim();
            let title = if t.is_empty() {
                "（原来没标题）"
            } else {
                t
            };
            format!("【第{}章 {}】\n{}", no, title, bx)
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let first_no = items.first().map(|x| x.0).unwrap_or(0);
    let last_no = items.last().map(|x| x.0).unwrap_or(0);
    format!(
        "{}{}下面是《{}》第 {}～{} 章的原文，每章前面用【第N章 原标题】标好了。\n\
给每一章记一份素材，四行一组，一章一组，组与组之间空一行；\
不要写章号、不要写解释、不要把两章并成一组、不要照抄原文句子：\n\
章名：按这一章的内容自己起一个，不超过 16 个字。下面标的原标题很多是被发布网站\
砍断的半截话（读到一半就没了），那种必须重起，不许照抄半截；\
原标题已经完整达意，就沿用它的关键字。\n\
内容：一句话讲清这一章主线（谁对谁做了什么、结果怎样），不超过 80 个字；必须用人物标准姓名，禁止用「他/她/对方/那人/这人」指代；多人时写清谁做了什么，不准换人。\n\
人物线：本章每个重要人物单独一行，只写这个人在本章做了什么、遭遇什么、发生什么变化，不超过 60 字；行首写标准姓名，后接冒号；不要把别人的事写进这一行；没有重要变化的人物可以省略。\n\
（人物线按这个形状写，每人一行：）\n- 姓名：这个人本章自己的事\n- 姓名：这个人本章自己的事\n\
人物：本章出场的人，顿号分隔，每个写成 姓名（身份），身份不超过 8 个字。\
路人也要有名有姓；原文没给名字的写「无名（干什么的）」。\n\
伏笔：只记正文里真埋了的线索——本章刻意埋下、后文有明确兑现或揭晓安排的未决悬念（没揭开的谜、说好以后要做的事、关键信物、身份秘密等），前面写「埋=」；\
只存在于章节计划、续写蓝图而正文还没写出来的安排不记（归章节计划模块）。\
威胁、逼迫、条件式狠话，当场景内生效并了结的（对方当场就范、条件当场解决）不算伏笔，只有明确挂到后文、至今没兑现的约定才算；\
只为解释当前剧情/设定/背景、没有未决悬念的解释性提及不算；情绪宣泄、普通事件场景都不算。\
本章埋下又在本章就了结的（当章自埋自收）两头都不写。\
旧伏笔在任何已写章（含埋它的当章）被揭晓／兑现／解决的，前面写「收=」——回收判全跨度，写明收在第几章；\
两头都没有就整行写「伏笔：无」。\n\n\
只照这个形状输出，内容别抄示例：\n\
章名：…\n内容：…\n人物线：\n- 姓名：…\n- 姓名：…\n人物：…\n伏笔：埋=…；收=…\n\n{}",
        genre_line_for(name),
        // QCK-285 v0.3 REQ-006：逐章提料只记录原文已有事实，本书写作要求在此只作参照。
        novel_requirements_ref_block(name),
        name,
        first_no,
        last_no,
        body
    )
}

#[cfg(test)]
mod book_req_tests {
    use super::*;

    const REQ_TEXT: &str = "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓";

    /// 跑一次提料提示词组装：mode 见 n14 同名助手（none/blank/req）。
    fn extract_prompt_run(tag: &str, mode: &str) -> String {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285d-{}-{}-{:?}",
            tag,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("小说").join(name);
        std::fs::create_dir_all(&book).unwrap();
        if mode == "req" {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), REQ_TEXT).unwrap();
        } else if mode == "blank" {
            std::fs::write(book.join(NOVEL_REQUIREMENTS_FILE), "  \n\t\n").unwrap();
        }
        let env = crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port: 1,
            model: "假模型".to_string(),
            ctx: 8192,
        };
        let items = vec![(
            11usize,
            "测试章".to_string(),
            "人物甲在测试城撞上了事件A。".to_string(),
        )];
        let want = mode == "req";
        let mut p = String::new();
        for _ in 0..5 {
            crate::novel::set_env(env.clone());
            p = _novel_extract_prompt(name, &items);
            if p.contains("人物甲之后不得黑化") == want {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        let _ = std::fs::remove_dir_all(&root);
        p
    }

    /// QCK-285 v0.3 REQ-006：逐章提料是事实提取趟，要求只能以参照形态进提示词。
    #[test]
    fn book_requirements_ref_block_in_extract_prompt() {
        let p = extract_prompt_run("ext", "req");
        assert!(
            p.contains("仅供参照"),
            "提料提示词应以参照形态注入：{}",
            first_n(&p, 160)
        );
        assert!(
            p.contains("不得据此改写"),
            "参照块必须写明不得据此改写已有内容"
        );
        assert!(p.contains(REQ_TEXT), "参照块要带作者要求原文");
        assert!(
            !p.contains("【本书必须遵守的硬性要求"),
            "提料是提取趟，不得吃硬约束块"
        );
        let at = p.find("【本书写作要求").unwrap();
        let body = p.find("下面是《测试书甲》").unwrap();
        assert!(at < body, "参照块应前置在正文样本之前");
    }

    /// v0.3 兼容性：没有要求文件时提料提示词逐字不变（含缓存键不变）。
    #[test]
    fn book_requirements_empty_file_keeps_extract_prompt_unchanged() {
        let none = extract_prompt_run("e1", "none");
        let blank = extract_prompt_run("e2", "blank");
        assert!(!none.is_empty());
        assert_eq!(none, blank, "空要求时提料提示词必须逐字一致");
        assert!(!none.contains("本书写作要求"), "空要求时不该出现参照块字样");
        assert!(
            none.contains("下面是《测试书甲》第 11～11 章的原文"),
            "原提示词主体完好"
        );
    }
}
