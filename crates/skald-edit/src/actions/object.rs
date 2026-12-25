use super::{Answer, Args};
use crate::{
    Project, Value,
    arrange::Edge,
    json,
    project::{Aim, Chance, Moved, New, Order, Twins},
};
use anyhow::{Result, bail};
use serde_json::Map;

fn count(args: &Args, name: &str) -> Option<usize> {
    args.number(name).map(|n| n.max(0.0) as usize)
}
pub(super) fn what(args: &Args) -> Value {
    args.get("what").cloned().unwrap_or_default()
}
pub(super) fn first(what: &Value) -> &str {
    what.as_str().or_else(|| what.get(0)?.as_str()).unwrap_or_default()
}
pub(super) fn told(moved: Moved) -> Answer {
    let mut answer = Answer { warnings: moved.warnings, ..Answer::default() };
    let paths = moved.paths;
    if let Some(path) = paths.first() {
        answer.more.insert("path".into(), json!(path));
    }
    if paths.len() > 1 {
        answer.more.insert("paths".into(), json!(paths));
    }
    for (key, all) in [("references", moved.references), ("scripts", moved.scripts)] {
        if !all.is_empty() {
            answer.more.insert(key.into(), all.into());
        }
    }
    answer
}

pub(super) fn list(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = args.text("what");
    let stage = p.stage(args.text("scene"), what.unwrap_or_default())?;
    let mut all = p.list_objects(&p.outline(&stage), what, count(args, "depth"), args.yes("full"))?;
    let more = all.len().saturating_sub(count(args, "limit").unwrap_or(usize::MAX));
    all.truncate(all.len() - more);
    let mut answer = Answer::with("objects", all.into());
    if more > 0 {
        answer.more.insert("more".into(), json!(more));
    }
    answer.warnings = p.hints(&stage);
    Ok(answer)
}
pub(super) fn get(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = args.text("what").unwrap_or_default();
    let stage = p.stage(args.text("scene"), what)?;
    let all = p.get_objects(&p.outline(&stage), what, args.text("key"), args.yes("world"))?;
    Ok(Answer::with("objects", all.into()))
}
pub(super) fn add(p: &mut Project, args: &Args) -> Result<Answer> {
    let near = ["parent", "before", "after"].into_iter().find_map(|k| args.text(k));
    let stage = p.stage(args.text("scene"), near.unwrap_or_default())?;
    let new = New {
        parent: args.text("parent"),
        name: args.text("name"),
        prefab: args.text("prefab"),
        with: pairs(args),
        before: args.text("before"),
        after: args.text("after"),
    };
    Ok(Answer::with("path", json!(p.add_object(&stage, &new)?)))
}
pub(super) fn set(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let mut pairs = pairs(args);
    match (args.text("key"), args.get("value")) {
        (Some(key), Some(value)) => drop(pairs.insert(key.into(), value.clone())),
        (Some(key), None) => bail!("{key} needs a value"),
        (None, Some(_)) => bail!("say which key gets this value"),
        (None, None) => {}
    }
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.set_objects(&stage, &what, &pairs)?;
    Ok(Answer::default())
}
pub(super) fn unset(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    let warning = p.unset_objects(&stage, &what, args.text("key").unwrap_or_default())?;
    Ok(Answer { warnings: warning.into_iter().collect(), ..Answer::default() })
}
pub(super) fn rename(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = args.text("what").unwrap_or_default();
    let stage = p.stage(args.text("scene"), what)?;
    p.rename_object(&stage, what, args.text("name").unwrap_or_default()).map(told)
}
pub(super) fn copy(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let step = args.get("step").and_then(|s| s.as_array()).cloned().unwrap_or_default();
    let step = std::array::from_fn(|i| step.get(i).and_then(Value::as_f64).unwrap_or(0.0));
    let how = Twins { count: count(args, "count").unwrap_or(1), step, to: args.text("to") };
    let stage = p.stage(args.text("scene"), first(&what))?;
    let mut made = p.copy_objects(&stage, &what, &how)?;
    let paths = std::mem::take(&mut made.paths);
    let mut answer = told(made);
    answer.more.insert("paths".into(), json!(paths));
    Ok(answer)
}
pub(super) fn vary(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let number = |name: &str| args.number(name).unwrap_or(0.0);
    let by = Chance { turn: number("turn"), scale: number("scale"), seed: number("seed").max(0.0) as u64 };
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.vary_objects(&stage, &what, &by).map(|()| Answer::default())
}
impl Project {
    pub fn models_to_measure(&mut self, name: &str, args: &Args) -> Result<Vec<String>> {
        if !matches!(name, "object.align" | "object.spread") {
            return Ok(vec![]);
        }
        let what = what(args);
        let stage = self.stage(args.text("scene"), first(&what))?;
        self.models_in(&stage, &what)
    }
}
fn axis(args: &Args) -> usize {
    ["x", "y", "z"].iter().position(|a| args.text("axis") == Some(*a)).unwrap_or_default()
}
fn arrange(p: &mut Project, args: &Args, order: &Order) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    let warnings = p.arrange_objects(&stage, &what, axis(args), order)?;
    Ok(Answer { warnings, ..Answer::default() })
}
pub(super) fn align(p: &mut Project, args: &Args) -> Result<Answer> {
    let edge = match args.text("to") {
        Some("low") => Edge::Low,
        Some("high") => Edge::High,
        _ => Edge::Mid,
    };
    arrange(p, args, &Order::Line(edge))
}
pub(super) fn spread(p: &mut Project, args: &Args) -> Result<Answer> {
    arrange(p, args, &args.number("gap").map_or(Order::Even, |gap| Order::Gap(gap as f32)))
}
pub(super) fn group(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.group_objects(&stage, &what, args.text("name").unwrap_or_default()).map(told)
}
pub(super) fn delete(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.delete_objects(&stage, &what).map(told)
}
pub(super) fn keep(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.keep_objects(&stage, &what, &pairs(args)).map(|()| Answer::default())
}
pub(super) fn pairs(args: &Args) -> Map<String, Value> {
    args.get("with").and_then(Value::as_object).cloned().unwrap_or_default()
}
pub(super) fn shift(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let aim = Aim {
        to: args.text("to"),
        root: args.yes("root"),
        before: args.text("before"),
        after: args.text("after"),
        local: args.text("keep") == Some("local"),
        file: args.text("file"),
    };
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.move_objects(&stage, &what, &aim).map(told)
}
