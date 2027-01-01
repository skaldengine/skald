use super::{
    Command,
    args::{Args, Kind::*, may},
    ears::Ears,
    moment,
};
use crate::{dev::Dev, engine::idle, session::Session};
use anyhow::Result;
use serde_json::Value;
use skald_core::input::{
    Input,
    steer::steering,
    wheel::{Hold, Rig},
};

pub const PRESS: Command = Command::new(
    "press",
    "Press keys and run the game on by that many frames at once. Says who took each key, or why nobody did.",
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
        may("steering", Num, "Turn of a steering wheel from its middle in degrees, right is positive"),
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
        wheel: a.num("wheel").unwrap_or(0.0),
        ..idle()
    };
    if let Some(degrees) = a.num("steering") {
        let wheel = Rig::holding(&Hold { degrees, ..Default::default() });
        (i.steer, i.steer_turn) = steering(&wheel);
        i.mv.x = i.steer.unwrap_or(i.mv.x);
        (i.pad, i.rim) = (true, true);
    }
    let names: Vec<String> = a.list("keys").into_iter().filter(|k| !k.is_empty()).collect();
    let acts = s.e.settings().actions.clone();
    for name in &names {
        i.down |= acts.bit(name)?;
    }
    let ears = Ears::open(s, names, &acts)?;
    s.advance(i, a.num("frames").unwrap_or(6.0) as u32, &d.eye)?;
    s.advance(idle(), a.num("after").unwrap_or(0.0) as u32, &d.eye)?;
    let mut answer = moment(s)?;
    if let Some(keys) = ears.close(s, &acts) {
        answer["keys"] = keys;
    }
    Ok(answer)
}
