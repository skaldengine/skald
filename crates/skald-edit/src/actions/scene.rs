use super::{Action, Answer, Arg, Args, Effect, Kind};
use crate::Project;
use anyhow::{Result, ensure};

pub(super) const LIST: Action = Action {
    name: "scene.list",
    help: "List the files of a scene",
    args: &[Arg::may("name", Kind::Text, "The scene")],
    effect: Effect::Reads,
    run: Some(list),
};

fn list(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("name"), "")?;
    Ok(Answer::with("files", p.stage_list(&stage).into()))
}
pub(super) fn format(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("name"), "")?;
    Ok(Answer::with("files", p.format_stage(&stage)?.into()))
}
pub(super) fn split(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("name"), "")?;
    let lines = args.number("lines");
    ensure!(lines.is_none_or(|l| l >= 1.0), "lines has to be at least 1");
    Ok(Answer::with("files", p.split_stage(&stage, lines.map(|l| l as usize))?.into()))
}
