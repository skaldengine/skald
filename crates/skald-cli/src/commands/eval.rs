//! `eval`: Luau im laufenden Spiel ausführen.
use super::{
    Command,
    args::{Args, Kind::*, must},
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::{Value, json};

pub const EVAL: Command = Command::new(
    "eval",
    "Run Luau in the game and return the result. Example: world:find('held'):play('hieb1')",
    &[must("code", Text, "Luau code")],
    eval,
);

fn eval(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    Ok(json!({"result": s.e.game.eval(a.need_text("code")?)?}))
}
