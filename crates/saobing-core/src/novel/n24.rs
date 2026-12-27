//! CHG-025 支柱 B 流程可见视图：PIPELINE 登记表（代码定死逻辑，贡献者扩展只加登记行）＋只读 pipeline_view。
//! 无 per-book 文件、无 save、无 job——逻辑只读；布局位置纯前端 localStorage，后端不碰。
use serde_json::{Value, json};

/// 一个流程步骤：id 稳定（前端存储/跳转引用），deps 指向前置步骤 id，
/// prompt_ids 挂 prompts::PROMPTS 登记的功能提示词 id，entry 指向前端操作入口（sub=子页签，act="attr:value"）。
pub struct PipelineNode {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub deps: &'static [&'static str],
    pub prompt_ids: &'static [&'static str],
    pub entry_sub: &'static str,
    pub entry_act: &'static str,
}

/// 前端小说工坊子页签已知集合（镜像 index.html data-subs="nv"）。
pub const FLOW_SUBS: &[&str] = &[
    "outline", "cards", "cast", "fac", "items", "timeline", "emotion", "power", "plan", "write",
    "chapters", "flow",
];

/// 前端已知操作入口白名单："data-属性:值"（镜像 index.html 静态按钮）。
pub const FLOW_ACTS: &[&str] = &[
    "nv:new",
    "nv:archive",
    "cast:scan",
    "nvact:memory",
    "nvact:blueprint",
    "nvplan:fill",
    "nvact:write",
    "nvch:view",
    "nvplan:written_fill",
];

/// 固定写作流程登记表（通用语言，无真实书名人名剧情例子）。
pub const PIPELINE: &[PipelineNode] = &[
    PipelineNode {
        id: "start",
        name: "开书·导入",
        desc: "新建一本书或导入已有书稿；导入会自动切章、提取素材，并停在人工闸口等待核对。",
        deps: &[],
        prompt_ids: &[],
        entry_sub: "write",
        entry_act: "nv:new",
    },
    PipelineNode {
        id: "cast",
        name: "人物核对",
        desc: "核对人物表、势力与物品清单：改错漏后保存，认不出的可让模型复核；这是后续注入的底座。",
        deps: &["start"],
        // QCK-326：物品去重挂「人物核对」节点（物品账核对同属该闸口径）。
        prompt_ids: &["faction_keyperson", "faction_dedup", "item_dedup"],
        entry_sub: "cast",
        entry_act: "cast:scan",
    },
    PipelineNode {
        id: "memory",
        name: "记忆卡",
        desc: "整理长期记忆卡（设定、人物状态、前情摘要等）；写章只读这几份，可随时手动更新或重压。",
        deps: &["cast"],
        prompt_ids: &[],
        entry_sub: "cards",
        entry_act: "nvact:memory",
    },
    PipelineNode {
        id: "outline",
        name: "大纲·蓝图",
        desc: "写全书大纲或续写蓝图，定题材走向与结局；改完保存大纲，蓝图是章节计划的输入。",
        deps: &["memory"],
        prompt_ids: &["plan_from_blueprint"],
        entry_sub: "outline",
        entry_act: "nvact:blueprint",
    },
    PipelineNode {
        id: "plan",
        name: "章节计划",
        desc: "把大纲细化成逐章任务单：细化本卷、按原话拆、给缺任务单的章补上、按进度校准；计划同时驱动情感线、实力线等随动视图。",
        deps: &["outline"],
        prompt_ids: &[
            "detail_volume",
            "detail_volume_confirmed",
            "plan_extend",
            "plan_calibrate",
        ],
        entry_sub: "plan",
        entry_act: "nvplan:fill",
    },
    PipelineNode {
        id: "write",
        name: "写章",
        desc: "按计划逐章生成正文；文笔、伏笔、情感线、实力体系与人物状态内容由程序注入写作提示词，缺什么先回上一步补。",
        deps: &["plan"],
        prompt_ids: &[
            "write_chapter",
            "foreshadow_ledger",
            "emotion_extract",
            "power_dimensions",
            "power_extract",
        ],
        entry_sub: "write",
        entry_act: "nvact:write",
    },
    PipelineNode {
        id: "review",
        name: "审阅·验收",
        desc: "读草稿与已写章节的事件、情绪、钩子，不满意让模型改或重写；已写章缺事件钩子时可按分镜反推补进计划。",
        deps: &["write"],
        prompt_ids: &["written_plan_extract"],
        entry_sub: "chapters",
        entry_act: "nvch:view",
    },
    PipelineNode {
        id: "finish",
        name: "保存点·收官",
        desc: "关键节点存保存点防丢，可随时回档；全书完成后归档收官，归档后各编辑入口转只读。",
        deps: &["review"],
        prompt_ids: &[],
        entry_sub: "chapters",
        entry_act: "nv:archive",
    },
];

/// 只读投影视图 {version, nodes:[{id,name,desc,deps,prompt_ids,entry:{sub,act}}], edges:[{from,to}]}；
/// edges 由 deps 派生（先 → 后），登记表即唯一事实源。
pub fn pipeline_view() -> Value {
    let nodes: Vec<Value> = PIPELINE
        .iter()
        .map(|n| {
            json!({
                "id": n.id,
                "name": n.name,
                "desc": n.desc,
                "deps": n.deps,
                "prompt_ids": n.prompt_ids,
                "entry": { "sub": n.entry_sub, "act": n.entry_act },
            })
        })
        .collect();
    let edges: Vec<Value> = PIPELINE
        .iter()
        .flat_map(|n| n.deps.iter().map(move |d| json!({ "from": d, "to": n.id })))
        .collect();
    json!({ "version": 1, "nodes": nodes, "edges": edges })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topo_ok() -> bool {
        let mut indeg: std::collections::HashMap<&str, usize> =
            PIPELINE.iter().map(|n| (n.id, n.deps.len())).collect();
        let mut q: Vec<&str> = indeg
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(i, _)| *i)
            .collect();
        let mut seen = 0usize;
        while let Some(u) = q.pop() {
            seen += 1;
            for n in PIPELINE {
                if n.deps.contains(&u) {
                    *indeg.get_mut(n.id).unwrap() -= 1;
                    if indeg[n.id] == 0 {
                        q.push(n.id);
                    }
                }
            }
        }
        seen == PIPELINE.len()
    }

    #[test]
    fn pipeline_ids_unique_and_deps_exist() {
        let mut seen = std::collections::HashSet::new();
        for n in PIPELINE {
            assert!(seen.insert(n.id), "节点 id 重复: {}", n.id);
        }
        let ids: std::collections::HashSet<&str> = PIPELINE.iter().map(|n| n.id).collect();
        for n in PIPELINE {
            for d in n.deps {
                assert!(ids.contains(d), "节点 {} 的依赖 {} 不存在", n.id, d);
                assert_ne!(d, &n.id, "节点 {} 不能依赖自身", n.id);
            }
            assert!(
                !n.name.is_empty() && !n.desc.is_empty(),
                "节点 {} 名称/说明为空",
                n.id
            );
        }
    }

    #[test]
    fn pipeline_deps_acyclic() {
        assert!(topo_ok(), "PIPELINE 依赖存在环");
    }

    #[test]
    fn pipeline_prompt_ids_all_registered() {
        for n in PIPELINE {
            for pid in n.prompt_ids {
                assert!(
                    crate::prompts::spec(pid).is_some(),
                    "节点 {} 挂了未登记的提示词 id: {}",
                    n.id,
                    pid
                );
            }
        }
        // 全部登记提示词都被流程挂到（除计划指纹类纯随动条目外也不许留孤儿）
        let linked: std::collections::HashSet<&str> = PIPELINE
            .iter()
            .flat_map(|n| n.prompt_ids.iter().copied())
            .collect();
        for sp in crate::prompts::PROMPTS {
            assert!(
                linked.contains(sp.id),
                "提示词 {} 未挂进任何流程节点",
                sp.id
            );
        }
    }

    #[test]
    fn pipeline_entry_in_frontend_whitelists() {
        for n in PIPELINE {
            assert!(
                FLOW_SUBS.contains(&n.entry_sub),
                "节点 {} 的入口子页签不在白名单: {}",
                n.id,
                n.entry_sub
            );
            assert!(
                FLOW_ACTS.contains(&n.entry_act),
                "节点 {} 的入口按钮不在白名单: {}",
                n.id,
                n.entry_act
            );
        }
    }

    #[test]
    fn pipeline_view_golden_counts_and_shape() {
        let v = pipeline_view();
        let nodes = v["nodes"].as_array().unwrap();
        let edges = v["edges"].as_array().unwrap();
        assert_eq!(nodes.len(), 8, "流程节点数黄金断言");
        assert_eq!(edges.len(), 7, "流程边数黄金断言（链式 8 节点 7 依赖）");
        assert_eq!(v["version"], json!(1));
        // 首节点是起点（无依赖），末节点收敛收官
        assert!(nodes[0]["deps"].as_array().unwrap().is_empty());
        assert_eq!(nodes[0]["id"], json!("start"));
        assert_eq!(nodes[7]["id"], json!("finish"));
        for e in edges {
            let f = e["from"].as_str().unwrap();
            let t = e["to"].as_str().unwrap();
            let tn = PIPELINE.iter().find(|n| n.id == t).unwrap();
            assert!(tn.deps.contains(&f), "边 {f}->{t} 不是登记表里的依赖");
        }
        // 只读纯投影：两次调用输出逐字节一致（无隐藏状态）
        assert_eq!(pipeline_view().to_string(), v.to_string());
    }
}
