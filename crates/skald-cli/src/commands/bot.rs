//! `bot`: einen Testspieler im laufenden Spiel ans Steuer lassen.
use super::{
    Command,
    args::{Args, Kind::*, must},
    moment,
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::Value;

pub const BOT: Command = Command::new(
    "bot",
    "Let a bot from bots/ play, 'off' stops it.",
    &[must("name", Text, "File name without extension, or off")],
    bot,
);

fn bot(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let n = a.need_text("name")?;
    s.e.game.set_bot(&s.e.a, (n != "off").then_some(n))?;
    moment(s)
}
