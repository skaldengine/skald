//! `replay`: Aufzeichnung der Eingaben sichern oder abspielen.
use super::{
    Command,
    args::{Args, Kind::*, must},
    moment,
};
use crate::{dev::Dev, session::Session};
use anyhow::{Result, bail};
use serde_json::Value;
use skald_core::{input::Replay, script::Game};
use std::path::PathBuf;

pub const REPLAY: Command = Command::new(
    "replay",
    "Write inputs, eval commands and the store since the start to a file (save), or play a recording (load).",
    &[must("do", Text, "save or load"), must("file", Text, "File")],
    replay,
);

fn replay(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let p = PathBuf::from(a.need_text("file")?);
    match a.text("do").unwrap_or("") {
        "save" => s.e.game.replay.save(&p)?,
        "load" => {
            let r = Replay::load(&p, &s.e.a.desk.settings.actions)?;
            let g = Game::play(&s.e.a, &r, usize::MAX)?;
            s.e.replace(g)?;
        }
        x => bail!("replay: unknown '{x}'. Allowed: save, load"),
    }
    moment(s)
}
