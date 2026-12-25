use super::{Answer, Args, object::told};
use crate::{Project, json};
use anyhow::Result;

fn word<'a>(args: &'a Args, name: &str) -> &'a str {
    args.text(name).unwrap_or_default()
}
pub(super) fn make(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("scene"), word(args, "what"))?;
    let (file, moved) = p.make_from(&stage, word(args, "what"), word(args, "name"))?;
    let mut answer = told(moved);
    answer.more.insert("file".into(), json!(file));
    Ok(answer)
}
pub(super) fn variant(p: &mut Project, args: &Args) -> Result<Answer> {
    Ok(Answer::with("file", json!(p.make_variant(word(args, "prefab"), word(args, "name"))?)))
}
pub(super) fn changes(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("scene"), word(args, "what"))?;
    Ok(Answer::with("changes", p.changes_of(&stage, word(args, "what"))?.into()))
}
pub(super) fn apply(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("scene"), word(args, "what"))?;
    let (instances, moved) = p.apply(&stage, word(args, "what"), args.text("key"), args.text("to"))?;
    let mut answer = told(moved);
    answer.more.insert("instances".into(), json!(instances));
    Ok(answer)
}
pub(super) fn revert(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("scene"), word(args, "what"))?;
    p.revert(&stage, word(args, "what"), args.text("key")).map(told)
}
pub(super) fn unpack(p: &mut Project, args: &Args) -> Result<Answer> {
    let stage = p.stage(args.text("scene"), word(args, "what"))?;
    let paths = p.unpack_objects(&stage, word(args, "what"), args.yes("all"))?;
    Ok(told(crate::project::Moved { paths, ..Default::default() }))
}
