//! `press`: Tasten drücken und das Spiel sofort so viele Bilder weiterrechnen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, engine::idle, session::Session};
use anyhow::Result;
use serde_json::Value;
use skald_core::input::Input;

pub const PRESS: Command = Command::new(
    "press",
    "Press keys and run the game on by that many frames at once.",
    &[
        may(
            "keys",
            List,
            "Actions: attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, \
             left, right, up, down, walk, menu_up, menu_down, menu_left, menu_right, menu_ok, menu_back, \
             menu_prev, menu_next, menu_click and those of input.toml",
        ),
        may("move", Text, "Walking direction x;y, forward is 0;1"),
        may("turn", Text, "Camera turn per frame in degrees x;y"),
        may("pointer", Text, "Mouse pointer x;y, in pixels of a picture with 1080 lines"),
        may("wheel", Num, "Notches of the mouse wheel, up is positive"),
        may("frames", Num, "How long the keys are held, default 6"),
        may("after", Num, "Frames without input afterwards, default 0"),
    ],
    press,
);

fn press(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let mut i = Input {
        mv: a.floats("move")?.unwrap_or_default().into(),
        look: a.floats("turn")?.unwrap_or_default().into(),
        at: a.floats("pointer")?.map(|p: [f32; 2]| p.into()),
        wheel: a.num("wheel").unwrap_or(0.0) as f32,
        ..idle()
    };
    for k in a.list("keys").iter().filter(|k| !k.is_empty()) {
        i.down |= s.e.a.desk.settings.actions.bit(k)?;
    }
    s.advance(i, a.num("frames").unwrap_or(6.0) as u32, &d.eye)?;
    s.advance(idle(), a.num("after").unwrap_or(0.0) as u32, &d.eye)?;
    moment(s)
}
