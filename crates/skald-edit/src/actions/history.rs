use super::{Answer, Args};
use crate::{
    Project,
    project::{Over, Turned, clash, left_alone},
};
use anyhow::{Result, bail, ensure};
use serde_json::json;

pub(super) fn undo(p: &mut Project, args: &Args) -> Result<Answer> {
    walk(p, args, false)
}
pub(super) fn redo(p: &mut Project, args: &Args) -> Result<Answer> {
    walk(p, args, true)
}
pub(super) fn begin(p: &mut Project, args: &Args) -> Result<Answer> {
    let title = args.text("title").unwrap_or_default().trim();
    ensure!(!title.is_empty(), "say in a few words what you are about to do");
    p.task(Some(title));
    Ok(Answer::with("task", json!(title)))
}
pub(super) fn end(p: &mut Project, _: &Args) -> Result<Answer> {
    match p.task(None) {
        Some(title) => Ok(Answer::with("task", json!(title))),
        None => bail!("no task has begun. Begin one with: skald edit begin \"Make the market warmer\""),
    }
}
pub(super) fn proposal(_: &mut Project, _: &Args) -> Result<Answer> {
    bail!("only the open editor keeps proposals. Start it with: skald edit")
}
pub(super) fn list(_: &mut Project, _: &Args) -> Result<Answer> {
    bail!("only the open editor keeps a list of what happened. Start it with: skald edit")
}
fn walk(p: &mut Project, args: &Args, forward: bool) -> Result<Answer> {
    let count = args.number("count").unwrap_or(1.0) as usize;
    let by = p.speaker().cloned().unwrap_or_default();
    let (mut texts, mut alone) = (vec![], vec![]);
    if args.yes("dry") {
        texts = p.own(&by, forward);
        texts.truncate(count);
    }
    while !args.yes("dry") && texts.len() < count {
        match p.turn_of(&by, forward, over(args))? {
            Turned::Nothing => break,
            Turned::Done { label, left } => {
                texts.push(label);
                alone.extend(left);
            }
            Turned::Clash { left, .. } => bail!("{}", clash(&left)),
        }
    }
    ensure!(!texts.is_empty(), "{}", p.nothing_of(forward));
    Ok(Answer { warnings: left_alone(&alone).into_iter().collect(), ..Answer::with("text", json!(texts)) })
}
pub fn over(args: &Args) -> Over {
    if args.yes("over") { Over::Take } else { Over::Ask }
}
