use super::{Answer, Args};
use crate::Project;
use anyhow::{Error, Result};
use serde_json::{Value, json};
use skald_core::scene::object::{Component, Owner};

pub(super) fn list(p: &mut Project, args: &Args) -> Result<Answer> {
    if let Some(name) = args.text("name") {
        let one = p.components.find(name).map_err(Error::msg)?;
        return Ok(Answer::with("components", json!([one])));
    }
    let from = args.text("from");
    let fits = |owner: &Owner| match (from, owner) {
        (Some("engine"), Owner::Engine) | (Some("game"), Owner::Game) | (None, _) => true,
        (Some(word), Owner::Package(name)) => word == "package" || word == name,
        _ => false,
    };
    let told = |c: &Component| if args.yes("full") { json!(c) } else { short(c) };
    let all: Vec<Value> = p.components.iter().filter(|c| fits(&c.from)).map(told).collect();
    Ok(Answer::with("components", Value::Array(all)))
}
fn short(c: &Component) -> Value {
    let keys: Vec<&str> = c.fields.iter().map(|f| f.name.as_str()).collect();
    json!({"name": c.name, "from": c.from, "help": c.help, "keys": keys.join(", ")})
}
