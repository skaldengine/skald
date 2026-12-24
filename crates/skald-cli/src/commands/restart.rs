//! `restart`: Szene von vorn beginnen oder in eine andere wechseln.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::Value;

pub const RESTART: Command = Command::new(
    "restart",
    "Start the scene again with an empty store (--keep: keep the store).",
    &[may("scene", Text, "Another scene"), may("keep", Bool, "Keep the store")],
    restart,
);

fn restart(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let scene = a.text("scene").map(String::from).unwrap_or_else(|| s.e.game.world.borrow().scene_name.clone());
    let store = if a.yes("keep") {
        s.e.game.script.settle()?;
        s.e.game.world.borrow().store.clone()
    } else {
        Default::default()
    };
    let g = s.e.game.again(&s.e.a, &scene, store)?;
    s.e.replace(g)?;
    s.error = None;
    moment(s)
}
