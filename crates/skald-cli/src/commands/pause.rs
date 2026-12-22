//! `pause` und `resume`: Spiel anhalten und weiterlaufen lassen.
use super::{Command, args::Args, moment};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::Value;

pub const PAUSE: Command = Command::new("pause", "Pause the game.", &[], pause);
pub const RESUME: Command = Command::new("resume", "Let the game run on.", &[], resume);

fn pause(_: &mut Dev, s: &mut Session, _: &Args) -> Result<Value> {
    s.paused = true;
    moment(s)
}
fn resume(_: &mut Dev, s: &mut Session, _: &Args) -> Result<Value> {
    s.paused = false;
    moment(s)
}
