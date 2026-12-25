use super::{
    super::{
        R,
        access::table_or,
        error::{bad, err},
    },
    NetU, net, seat, someone,
};
use crate::{
    input::{SEATS, Seat},
    net::{Hands, PersonOpts},
    world::MOST,
};
use mlua::{Table, UserDataMethods};
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Sitting {
    device: Option<String>,
    view: Option<usize>,
    name: String,
    token: String,
}
fn number(n: usize) -> R<usize> {
    match n {
        1..=MOST => Ok(n - 1),
        n => bad(format!("net.person: 1 to {MOST} are possible, not {n}")),
    }
}
pub(super) fn methods<M: UserDataMethods<NetU>>(m: &mut M) {
    m.add_method("person", |lua, _, (n, t): (usize, Option<Table>)| {
        let k = number(n)?;
        if let Some(t) = t {
            let s: Sitting = table_or(lua, Some(t))?;
            let device = match s.device.as_deref() {
                None => None,
                Some(d) => match Seat::index(d) {
                    Some(i) => Some(i),
                    None => return bad(format!("net.person: '{d}' is not a device. Allowed: {}", SEATS.join(", "))),
                },
            };
            let view = number(s.view.unwrap_or(n))?;
            let o = PersonOpts { hands: Hands { device, view }, name: s.name, token: s.token };
            net(lua, |n| if n.replaying { Ok(()) } else { n.person(k, o).map_err(err) })?;
        }
        let p = net(lua, |n| Ok(n.seat_of(k).and_then(|k| seat(n, k))))?;
        someone(lua, p)
    });
    m.add_method("hands", |lua, _, ()| {
        let t = lua.create_table()?;
        for (k, h) in net(lua, |n| Ok(n.mates.hands()))? {
            let one = lua.create_table()?;
            one.set("device", h.device.map(|d| SEATS[d]))?;
            one.set("view", h.view + 1)?;
            t.set(k + 1, one)?;
        }
        Ok(t)
    });
    m.add_method("person_leaves", |lua, _, n: usize| {
        let k = number(n)?;
        if k == 0 {
            return bad("net.person_leaves: the first one stays, net.leave() leaves the game");
        }
        net(lua, |n| {
            if !n.replaying {
                n.person_leaves(k);
            }
            Ok(())
        })
    });
}
