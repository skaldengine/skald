use super::{
    Answer, Args,
    object::{first, pairs, what},
};
use crate::{Project, json};
use anyhow::Result;

pub(super) fn add(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.add_component(&stage, &what, args.text("name").unwrap_or_default(), &pairs(args)).map(|()| Answer::default())
}
pub(super) fn remove(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.remove_component(&stage, &what, args.text("name").unwrap_or_default()).map(|()| Answer::default())
}
pub(super) fn new(p: &mut Project, args: &Args) -> Result<Answer> {
    let file = p.new_component(args.text("name").unwrap_or_default(), args.text("like"))?;
    Ok(Answer::with("file", json!(file)))
}
