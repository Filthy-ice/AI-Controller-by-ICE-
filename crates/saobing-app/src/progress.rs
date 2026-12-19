//! 阶段式任务进度：阶段顺序固定，权重按上次实测耗时自动校准（本地/远程分开记）。
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn weights_path(data_dir: &Path) -> PathBuf {
    data_dir.join("progress_weights.json")
}

fn read_all(data_dir: &Path) -> Value {
    std::fs::read_to_string(weights_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}))
}

pub struct StageMeter {
    key: String,
    plan: Vec<&'static str>,
    weights: HashMap<String, f64>,
    timings: HashMap<String, f64>,
    cur: Option<String>,
    cur_start: Option<Instant>,
    base: f64,
    span: f64,
    max_progress: f64,
}

impl StageMeter {
    pub fn load(data_dir: &Path, key: &str, plan: &[&'static str], base: f64, span: f64) -> Self {
        let all = read_all(data_dir);
        let mut weights = HashMap::new();
        let saved = all
            .get(key)
            .and_then(|v| v.get("weights"))
            .and_then(Value::as_object);
        for p in plan {
            let w = saved
                .and_then(|o| o.get(*p))
                .and_then(Value::as_f64)
                .filter(|x| *x > 0.0)
                .unwrap_or(1.0);
            weights.insert((*p).to_string(), w);
        }
        Self {
            key: key.to_string(),
            plan: plan.to_vec(),
            weights,
            timings: HashMap::new(),
            cur: None,
            cur_start: None,
            base,
            span,
            max_progress: 0.0,
        }
    }

    pub fn set_window(&mut self, base: f64, span: f64) {
        self.base = base;
        self.span = span;
    }

    pub fn enter_current(&mut self, stage: &str, frac: f64) -> (String, f64) {
        let cur = self
            .cur
            .clone()
            .or_else(|| self.plan.first().map(|x| (*x).to_string()))
            .unwrap_or_else(|| "prose".to_string());
        self.enter(&cur, stage, frac)
    }

    fn record_current(&mut self) {
        if let (Some(cur), Some(st)) = (self.cur.clone(), self.cur_start) {
            let secs = st.elapsed().as_secs_f64().max(0.01);
            *self.timings.entry(cur).or_default() += secs;
        }
    }

    /// 进入/更新某个阶段。`stage` 是给用户看的阶段文字，`frac` 是该阶段内 0～1 进度。
    pub fn enter(&mut self, phase: &str, stage: &str, frac: f64) -> (String, f64) {
        if phase == "wait" {
            // 等作者检查/编辑的时间不计入任何阶段耗时，也不污染下一轮的进度权重。
            self.record_current();
            self.cur = None;
            self.cur_start = None;
            return (stage.to_string(), self.max_progress);
        }
        if self.cur.as_deref() != Some(phase) {
            self.record_current();
            self.cur = Some(phase.to_string());
            self.cur_start = Some(Instant::now());
        }
        let w_of = |p: &str| self.weights.get(p).copied().unwrap_or(1.0).max(0.01);
        let total: f64 = self.plan.iter().map(|p| w_of(p)).sum();
        let total = total.max(0.01);
        let mut off = 0.0f64;
        let mut found = false;
        for p in &self.plan {
            if *p == phase {
                found = true;
                break;
            }
            off += w_of(p);
        }
        let local = if found {
            let w = w_of(phase);
            ((off + w * frac.clamp(0.0, 1.0)) / total).clamp(0.0, 1.0)
        } else {
            frac.clamp(0.0, 1.0)
        };
        let p = (self.base + self.span * local).clamp(0.0, 0.995);
        self.max_progress = self.max_progress.max(p);
        (stage.to_string(), self.max_progress)
    }

    /// 收尾：把本次各阶段实测耗时写成下一轮权重（没跑到的阶段保留旧权重）。
    pub fn finish(&mut self, data_dir: &Path) {
        self.record_current();
        self.cur = None;
        self.cur_start = None;
        if self.timings.is_empty() {
            return;
        }
        for p in &self.plan {
            if let Some(secs) = self.timings.get(*p) {
                if *secs > 0.0 {
                    self.weights.insert((*p).to_string(), *secs);
                }
            }
        }
        let mut all = read_all(data_dir);
        if !all.is_object() {
            all = json!({});
        }
        if let Some(obj) = all.as_object_mut() {
            let wmap: serde_json::Map<String, Value> = self
                .plan
                .iter()
                .map(|p| {
                    (
                        (*p).to_string(),
                        json!(self.weights.get(*p).copied().unwrap_or(1.0)),
                    )
                })
                .collect();
            let at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            obj.insert(
                self.key.clone(),
                json!({"weights": Value::Object(wmap), "timings": self.timings, "at": at}),
            );
        }
        let _ = std::fs::create_dir_all(data_dir);
        if let Ok(s) = serde_json::to_string_pretty(&all) {
            let _ = std::fs::write(weights_path(data_dir), s);
        }
    }
}

/// 把核心层阶段标记（\x1fphase\x1f文字）拆成 (phase, 文字)。
pub fn split_phase(stage: &str) -> (Option<&str>, &str) {
    if let Some(rest) = stage.strip_prefix('\u{1f}') {
        if let Some(i) = rest.find('\u{1f}') {
            return (Some(&rest[..i]), &rest[i + 1..]);
        }
    }
    (None, stage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 阶段权重可保存并读回() {
        let dir = std::env::temp_dir().join(format!("sb-progress-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("progress_weights.json"),
            r#"{"write|remote":{"weights":{"prepare":1,"draft":4,"prose":10,"check":2,"memory":5,"cast":20}}}"#,
        )
        .unwrap();
        let plan = ["prepare", "draft", "prose", "check", "memory", "cast"];
        let mut m = StageMeter::load(&dir, "write|remote", &plan, 0.0, 1.0);
        let (_, p1) = m.enter("draft", "写草稿", 1.0);
        let (_, p2) = m.enter("cast", "更新人物表", 0.0);
        assert!(p1 > 0.0 && p1 < 0.2, "draft 范围应按权重靠前: {p1}");
        assert!(p2 > 0.5, "cast 权重大应靠后: {p2}");
        m.finish(&dir);
        let back = read_all(&dir);
        assert!(back["write|remote"]["weights"]["prose"].as_f64().unwrap() >= 1.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 等作者看草稿的时间不计入阶段耗时() {
        let dir = std::env::temp_dir().join(format!("sb-progress-wait-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let plan = ["draft", "prose"];
        let mut m = StageMeter::load(&dir, "write|local", &plan, 0.0, 1.0);
        let (_, p1) = m.enter("draft", "写草稿", 1.0);
        let (lab, p2) = m.enter("wait", "等作者检查草稿", 0.0);
        assert_eq!(lab, "等作者检查草稿");
        assert_eq!(p1, p2);
        assert!(m.cur.is_none(), "wait 后不应继续计时之前的阶段");
        let (_, _) = m.enter("prose", "写正文", 0.0);
        assert_eq!(m.cur.as_deref(), Some("prose"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
