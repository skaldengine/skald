//! `rewind`: in der Zeit zurück, indem dieselben Eingaben bis dahin noch einmal laufen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::Value;
use std::time::Duration;

pub const REWIND: Command = Command::new(
    "rewind",
    "Go back in time: rebuilds the game and replays the same inputs up to the earlier moment.",
    &[may("seconds", Num, "Default 3")],
    rewind,
);

fn rewind(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let f = &s.e.game.replay.frames;
    let (mut left, mut at) = (a.num("seconds").unwrap_or(3.0), f.len());
    while at > 0 && left > 0.0 {
        at -= 1;
        left -= f[at].dt;
    }
    let g = s.e.game.resimulate(&s.e.a, at, Duration::from_secs(60))?;
    s.e.replace(g)?;
    s.error = None;
    moment(s)
}
