use super::{
    super::{R, access::with, error::bad, net},
    CarRef, change, info, see,
};
use crate::{cars::Rim, input::PLAYERS};
use mlua::{Lua, UserDataFields};
use std::collections::BTreeMap;

fn rims(lua: &Lua, car: u32) -> R<Vec<Rim>> {
    let here = with(lua, |w| {
        let steer = w.input.steer.filter(|_| !w.desk.seized)?;
        Some(Rim { steer, turn: w.input.steer_turn, own: true })
    })?;
    Ok(net::rims(lua, car, here))
}
pub(super) fn fields<F: UserDataFields<CarRef>>(f: &mut F) {
    info(f, "steer", |v| v.car.pedals.steer);
    f.add_field_method_set("steer", |lua, t, x: f32| {
        let rims = rims(lua, t.0)?;
        change(lua, t, |v| v.steer(x, &rims))
    });
    info(f, "wheel_turn", |v| v.car.s.steer.to_degrees() * v.car.lock_turn() / v.make.desc.steering.lock);
    f.add_field_method_set("wheel_turn", |lua, t, x: f32| {
        let rims = rims(lua, t.0)?;
        change(lua, t, |v| v.hold_wheel(x, &rims))
    });
    info(f, "lock_turn", |v| v.car.lock_turn());
    info(f, "direct", |v| v.car.pedals.direct);
    f.add_field_method_get("wheel_player", |lua, t| see(lua, t, |v| v.hands.player.map(|p| p + 1)));
    f.add_field_method_set("wheel_player", |lua, t, n: Option<usize>| {
        if n.is_some_and(|n| !(1..=PLAYERS).contains(&n)) {
            return bad(format!("car.wheel_player is 1 to {PLAYERS}, or nil"));
        }
        change(lua, t, |v| v.hands.player = n.map(|n| n - 1))
    });
    info(f, "wheel_force", |v| {
        let f = v.car.force();
        let all = [("torque", f.torque), ("damper", f.damper), ("shake", f.shake), ("shake_hz", f.shake_hz)];
        BTreeMap::from(all)
    });
}
