//! `press`: Tasten drücken und das Spiel sofort so viele Bilder weiterrechnen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, engine::idle, session::Session};
use anyhow::{Context, Result};
use serde_json::Value;
use skald_core::input::{ACTIONS, Input};

pub const PRESS: Command = Command::new(
    "press",
    "Press keys and run the game on by that many frames at once.",
    &[
        may(
            "keys",
            List,
            "Actions: attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, \
             left, right, up, down, walk",
        ),
        may("move", Text, "Walking direction x;y, forward is 0;1"),
        may("turn", Text, "Camera turn per frame in degrees x;y"),
        may("frames", Num, "How long the keys are held, default 6"),
        may("after", Num, "Frames without input afterwards, default 0"),
    ],
    press,
);

fn press(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let mut i = Input {
        mv: a.floats("move")?.unwrap_or_default().into(),
        look: a.floats("turn")?.unwrap_or_default().into(),
        ..idle()
    };
    for k in a.list("keys").iter().filter(|k| !k.is_empty()) {
        i.down |= Input::action(k).with_context(|| format!("Unknown action '{k}'. Allowed: {}", ACTIONS.join(", ")))?;
    }
    s.advance(i, a.num("frames").unwrap_or(6.0) as u32, &d.eye)?;
    s.advance(idle(), a.num("after").unwrap_or(0.0) as u32, &d.eye)?;
    moment(s)
}
