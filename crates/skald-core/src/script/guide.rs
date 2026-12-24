//! Hände an Dinge legen, mit einer Waffe zielen, zwei Figuren zusammenbringen.
use super::{
    R,
    access::{V3, attempt, table_or},
    character::edit,
    entity::Ent,
    error::{bad, err},
    flat_puppet,
    world::WorldU,
};
use crate::{
    anim::motion::Reach,
    scene::quat_deg,
    world::{Char, Entity, PairHow, Tie, Tied},
};
use glam::Vec3;
use mlua::{FromLua, Lua, Table, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct ReachOpts {
    fade: Option<f32>,
    weight: Option<f32>,
    /// Stelle am Ding, in seinen Achsen, oder an diesem Knochen
    at: Vec3,
    bone: Option<String>,
    /// Drehung der Hand, Grad: in der Welt oder gegen das Ding
    rot: Option<[f32; 3]>,
    /// Anderes Ende einer Stange, in denselben Achsen wie `at`: Die Hand greift, wo sie am nächsten ist
    to: Option<Vec3>,
    /// Radius dessen, was sie umfasst, Meter
    round: Option<f32>,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct AimOpts {
    with: Option<String>,
    weight: Option<f32>,
    fade: Option<f32>,
    at: Vec3,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PairOpts {
    speed: Option<f32>,
    fade: Option<f32>,
    hold: Keep,
}
/// Wer am Ende in seiner letzten Haltung bleibt: `true` = beide
#[derive(Deserialize)]
#[serde(untagged)]
enum Keep {
    All(bool),
    One(Side),
}
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Side {
    A,
    B,
}
impl Default for Keep {
    fn default() -> Self {
        Self::All(false)
    }
}
/// Eine Stelle der Welt oder ein Ding
enum Target {
    Spot(Vec3),
    Thing(u32),
}
fn target(lua: &Lua, v: Value) -> R<Option<Target>> {
    Ok(match v {
        Value::Nil => None,
        Value::UserData(u) => Some(Target::Thing(u.borrow::<Ent>()?.0)),
        v => Some(Target::Spot(V3::from_lua(v, lua)?.0)),
    })
}
fn hand(n: &str, who: &str) -> R<usize> {
    match n {
        "hand_l" => Ok(0),
        "hand_r" => Ok(1),
        _ => bad(format!("{who} needs \"hand_l\" or \"hand_r\", not \"{n}\"")),
    }
}
/// Etwas mit einem Ding tun, das es noch gibt
fn thing<T>(lua: &Lua, id: u32, f: impl FnOnce(&Entity) -> R<T>) -> R<T> {
    attempt(lua, |w| match w.get(id) {
        Some(e) => f(e),
        None => bad("the target no longer exists"),
    })
}
fn tie(c: &mut Char, what: Tied, t: Option<Tie>) {
    c.ties.retain(|t| t.what != what);
    c.ties.extend(t);
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("reach", |lua, t, (n, to, o): (String, Value, Option<Table>)| {
        if flat_puppet::drawn(lua, t)? {
            return flat_puppet::reach(lua, t, &n, to);
        }
        let k = hand(&n, "e:reach")?;
        let o: ReachOpts = table_or(lua, o)?;
        let (fade, w, rot) = (o.fade.unwrap_or(0.2), o.weight.unwrap_or(1.0).clamp(0.0, 1.0), o.rot.map(quat_deg));
        let round = o.round.or(o.to.map(|_| 0.02)).map(|r| r.clamp(0.002, 1.0));
        let (to, link) = match target(lua, to)? {
            None => (None, None),
            Some(Target::Spot(p)) => (Some(Reach { pos: p + o.at, rot, w, round, bar: o.to.map(|b| p + b) }), None),
            Some(Target::Thing(id)) => thing(lua, id, |e| {
                let bone = match &o.bone {
                    None => None,
                    Some(n) => match e.char.as_ref().and_then(|c| c.anim.rig.bone(n)) {
                        None => return bad(format!("e:reach: the target has no bone '{n}'")),
                        b => b,
                    },
                };
                let (q, pos) = e.spot_on(bone, o.at);
                let link = Tie { what: Tied::Hand(k), to: id, bone, at: o.at, rot, bar: o.to };
                let bar = o.to.map(|b| pos + q * (b - o.at));
                Ok((Some(Reach { pos, rot: rot.map(|r| q * r), w, round, bar }), Some(link)))
            })?,
        };
        edit(lua, t, |c| {
            tie(c, Tied::Hand(k), link);
            c.anim.motion().reach(k, to, fade);
            Ok(())
        })
    });
    // Hand öffnen oder schließen, `nil`: wieder wie in der Haltung
    m.add_method("fingers", |lua, t, (n, v): (String, Option<f32>)| {
        let k = hand(&n, "e:fingers")?;
        edit(lua, t, |c| {
            c.anim.side.fists.own[k] = v.map(|v| v.clamp(0.0, 1.0));
            Ok(())
        })
    });
    // Die Scheide auf der Waffe lassen, wie sie gerade darauf liegt
    m.add_method("sheathe", |lua, t, on: bool| {
        edit(lua, t, |c| {
            if on && c.anim.side.things.sheath.is_none() {
                return bad("e:sheathe: the figure has no scabbard, name its bone as sheath under [weapon]");
            }
            c.anim.side.things.on_weapon = on;
            Ok(())
        })
    });
    m.add_method("aim", |lua, t, (to, o): (Value, Option<Table>)| {
        let o: AimOpts = table_or(lua, o)?;
        let k = hand(o.with.as_deref().unwrap_or("hand_r"), "e:aim")?;
        let (w, fade) = (o.weight.unwrap_or(1.0).clamp(0.0, 1.0), o.fade.unwrap_or(0.15));
        let (to, link) = match target(lua, to)? {
            None => (None, None),
            Some(Target::Spot(p)) => (Some(p + o.at), None),
            Some(Target::Thing(id)) => {
                let p = thing(lua, id, |e| Ok(e.mark() + e.rot * o.at))?;
                (Some(p), Some(Tie { what: Tied::Aim, to: id, bone: None, at: o.at, rot: None, bar: None }))
            }
        };
        edit(lua, t, |c| {
            if c.anim.rig.free.is_some() || c.anim.rig.beast.is_some() {
                return bad("e:aim needs a human character");
            }
            tie(c, Tied::Aim, link);
            match to {
                Some(p) => c.anim.aim_at(p, k, w, fade),
                None => c.anim.drop_aim(fade),
            }
            Ok(())
        })
    });
}
pub(super) fn pairs<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method(
        "pair",
        |lua, _, (n, a, b, o): (String, mlua::UserDataRef<Ent>, mlua::UserDataRef<Ent>, Option<Table>)| {
            let o: PairOpts = table_or(lua, o)?;
            let hold = match o.hold {
                Keep::All(x) => [x; 2],
                Keep::One(s) => [s == Side::A, s == Side::B],
            };
            let how = PairHow { speed: o.speed.unwrap_or(1.0), fade: o.fade.unwrap_or(0.14), hold };
            attempt(lua, |w| w.pair(&n, a.0, b.0, how).map_err(err))
        },
    );
}
