use super::{Answer, Args};
use crate::{
    Project, Value, json,
    project::{Aim, Moved, New},
};
use anyhow::{Result, bail};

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
    answer.more.insert("path".into(), json!(paths.first()));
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
        with: args.get("with").and_then(|w| w.as_object()).cloned().unwrap_or_default(),
        before: args.text("before"),
        after: args.text("after"),
    };
    Ok(Answer::with("path", json!(p.add_object(&stage, &new)?)))
}
pub(super) fn set(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let mut pairs = args.get("with").and_then(|w| w.as_object()).cloned().unwrap_or_default();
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
