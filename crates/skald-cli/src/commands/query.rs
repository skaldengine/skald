//! `query`: Zustand der Welt als JSON.
use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::Value;

pub const QUERY: Command = Command::new(
    "query",
    "State of the world as JSON: entities with position, animation and speed; camera, counts, store.",
    &[may("filter", Text, "Name, model or tag")],
    query,
);

fn query(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    Ok(s.e.game.world.borrow().query(a.text("filter").unwrap_or("")))
}
