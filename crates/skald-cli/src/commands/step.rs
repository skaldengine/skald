//! `step`: Spiel anhalten und um einige Bilder weiterrechnen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, engine::idle, session::Session};
use anyhow::Result;
use serde_json::Value;

pub const STEP: Command = Command::new(
    "step",
    "Pause the game and run it on by some frames (60 per second).",
    &[may("frames", Num, "Default 1"), may("seconds", Num, "Instead of frames")],
    step,
);

fn step(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    s.paused = true;
    let f = a.num("seconds").map(|x| x * 60.0).or(a.num("frames")).unwrap_or(1.0);
    s.advance(idle(), f.round() as u32, &d.eye)?;
    moment(s)
}
