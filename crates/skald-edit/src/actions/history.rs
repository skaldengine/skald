use super::{Answer, Args};
use crate::Project;
use anyhow::{Result, bail, ensure};
use serde_json::json;

pub(super) fn undo(p: &mut Project, args: &Args) -> Result<Answer> {
    walk(p, args, "undo", Project::undo)
}
pub(super) fn redo(p: &mut Project, args: &Args) -> Result<Answer> {
    walk(p, args, "redo", Project::redo)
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
fn walk(p: &mut Project, args: &Args, word: &str, step: fn(&mut Project) -> Option<String>) -> Result<Answer> {
    let count = args.number("count").unwrap_or(1.0) as usize;
    let texts: Vec<String> = if args.yes("dry") {
        let (all, done) = p.steps();
        let name = |i: usize| all[i].0.to_string();
        match word {
            "undo" => (0..done).rev().take(count).map(name).collect(),
            _ => (done..all.len()).take(count).map(name).collect(),
        }
    } else {
        std::iter::from_fn(|| step(p)).take(count).collect()
    };
    let trouble = p.take_trouble();
    ensure!(!texts.is_empty(), "{}", trouble.unwrap_or_else(|| format!("there is nothing to {word}")));
    Ok(Answer::with("text", json!(texts)))
}
