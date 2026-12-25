use super::{Answer, Args};
use crate::Project;
use anyhow::Result;
use serde_json::Value;
use skald_core::scene::object::Owner;

pub(super) fn list(p: &mut Project, args: &Args) -> Result<Answer> {
    let from = args.text("from");
    let fits = |owner: &Owner| match (from, owner) {
        (Some("engine"), Owner::Engine) | (Some("game"), Owner::Game) | (None, _) => true,
        (Some(word), Owner::Package(name)) => word == "package" || word == name,
        _ => false,
    };
    let some = p.components.iter().filter(|c| fits(&c.from));
    let all: Vec<Value> = some.map(serde_json::to_value).collect::<Result<_, _>>()?;
    Ok(Answer::with("components", Value::Array(all)))
}
