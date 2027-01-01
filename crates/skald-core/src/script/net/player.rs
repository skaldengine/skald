use super::{
    super::{
        R,
        access::{V3, with},
        entity::{Ent, handle},
        error::bad,
        presses,
    },
    lasting, net,
};
use crate::{cars::Rim, input::Bits, net::Player};
use mlua::{FromLua, Lua, Table, UserData, UserDataFields, UserDataMethods, Value};

#[derive(Clone, Copy)]
pub(in crate::script) struct PlayerU {
    pub seat: usize,
    pub serial: u32,
}
impl FromLua for PlayerU {
    fn from_lua(v: Value, _: &Lua) -> R<Self> {
        match &v {
            Value::UserData(u) if u.is::<PlayerU>() => Ok(*u.borrow::<PlayerU>()?),
            v => bad(format!("expected a player, got {}", v.type_name())),
        }
    }
}
#[derive(Clone)]
struct Known {
    people: Table,
    data: Table,
}
fn known(lua: &Lua) -> R<Known> {
    if let Some(k) = lua.app_data_ref::<Known>() {
        return Ok(k.clone());
    }
    let k = Known { people: lua.create_table()?, data: lua.create_table()? };
    lua.set_app_data(k.clone());
    Ok(k)
}
pub(super) fn who(lua: &Lua, seat: usize, serial: u32) -> R<Value> {
    let t = known(lua)?.people;
    let v: Value = t.raw_get(serial)?;
    if !v.is_nil() {
        return Ok(v);
    }
    let u = lua.create_userdata(PlayerU { seat, serial })?;
    t.raw_set(serial, &u)?;
    Ok(Value::UserData(u))
}
pub(super) fn data(lua: &Lua) -> R<Table> {
    known(lua).map(|k| k.data)
}
pub(super) fn forget(lua: &Lua, serial: u32) -> R<()> {
    let k = known(lua)?;
    k.people.raw_set(serial, Value::Nil)?;
    lasting::forget(lua, serial)?;
    k.data.raw_set(serial, Value::Nil)
}
impl PlayerU {
    fn is_me(&self, lua: &Lua) -> R<bool> {
        net(lua, |n| Ok(n.me == Some(self.seat)))
    }
    fn hear(&self, lua: &Lua, bit: Bits, hit: bool) -> R<bool> {
        if hit && self.is_me(lua)? {
            presses::hear(lua, bit, hit, false);
        }
        Ok(hit)
    }
    fn read<T: Default>(&self, lua: &Lua, f: impl FnOnce(&Player) -> T) -> R<T> {
        net(lua, |n| Ok(n.known(self.seat, self.serial).map(f).unwrap_or_default()))
    }
    pub fn stays(&self, n: &crate::net::Net) -> bool {
        n.players[self.seat].as_ref().is_some_and(|q| q.serial == self.serial)
    }
}
impl UserData for PlayerU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, p| Ok(p.seat + 1));
        f.add_field_method_get("name", |lua, p| p.read(lua, |p| p.name.clone()));
        f.add_field_method_get("ping", |lua, p| p.read(lua, |p| p.ping));
        f.add_field_method_get("here", |lua, p| {
            net(lua, |n| Ok(p.stays(n) && n.players[p.seat].as_ref().is_some_and(|q| q.here)))
        });
        f.add_field_method_get("ago", |lua, p| {
            net(lua, |n| {
                let now = n.stage.secs;
                Ok(if p.stays(n) { n.sees(p.seat).map_or(0.0, |t| now - t) } else { 0.0 })
            })
        });
        f.add_field_method_get("bot", |lua, p| p.read(lua, |p| p.bot));
        f.add_field_method_get("watcher", |lua, p| net(lua, |n| Ok(n.is_watcher(p.seat))));
        f.add_field_method_get("watching", |lua, p| match p.read(lua, |p| p.watching)? {
            Some(e) if with(lua, |w| w.get(e).is_some())? => handle(lua, e),
            _ => Ok(Value::Nil),
        });
        f.add_field_method_set("watching", |lua, p, e: Option<Ent>| {
            net(lua, |n| match n.leads() {
                true => {
                    let stays = p.stays(n);
                    n.players[p.seat].iter_mut().filter(|_| stays).for_each(|q| q.watching = e.map(|e| e.0));
                    Ok(())
                }
                false => bad("p.watching: only the server decides whom somebody watches"),
            })
        });
        f.add_field_method_get("sees_all", |lua, p| p.read(lua, |p| p.sees_all));
        f.add_field_method_set("sees_all", |lua, p, on: bool| {
            net(lua, |n| match n.leads() {
                true => {
                    let stays = p.stays(n);
                    n.players[p.seat].iter_mut().filter(|_| stays).for_each(|q| q.sees_all = on);
                    Ok(())
                }
                false => bad("p.sees_all: only the server decides who knows everything"),
            })
        });
        f.add_field_method_get("voice", |lua, p| super::voice::level(lua, p));
        f.add_field_method_get("muted", |lua, p| p.read(lua, |p| p.muted));
        f.add_field_method_set("muted", |lua, p, on: bool| {
            net(lua, |n| {
                let stays = p.stays(n);
                n.players[p.seat].iter_mut().filter(|_| stays).for_each(|q| q.muted = on);
                Ok(())
            })
        });
        f.add_field_method_get("rank", |lua, p| p.read(lua, |p| p.rank.name()));
        f.add_field_method_get("key", |lua, p| p.read(lua, crate::net::Net::key_of));
        f.add_field_method_get("last", |lua, p| lasting::last(lua, p));
        f.add_field_method_get("kept", |lua, p| lasting::kept(lua, p));
        f.add_field_method_set("kept", |lua, p, t: Table| lasting::set_kept(lua, p, t));
        f.add_field_method_get("input", |_, p| Ok(InputOf(*p)));
        f.add_field_method_get("figure", |lua, p| {
            let Some(e) = p.read(lua, |p| p.figure)? else { return Ok(Value::Nil) };
            if with(lua, |w| w.get(e).is_some())? { handle(lua, e) } else { Ok(Value::Nil) }
        });
        f.add_field_method_set("figure", |lua, p, e: Option<Ent>| {
            let e = e.map(|e| e.0);
            net(lua, |n| {
                if p.stays(n) {
                    return with(lua, |w| n.embody(w, p.seat, e))?.or_else(|e| bad(format!("p.figure: {e}")));
                }
                n.parted.iter_mut().filter(|q| q.1.serial == p.serial).for_each(|q| q.1.figure = e);
                Ok(())
            })
        });
        f.add_field_method_get("data", |lua, p| {
            let t = known(lua)?.data;
            if let Some(d) = t.raw_get::<Option<Table>>(p.serial)? {
                return Ok(d);
            }
            let d = lua.create_table()?;
            t.raw_set(p.serial, &d)?;
            Ok(d)
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__tostring", |lua, p, ()| {
            let name = p.read(lua, |q| q.name.clone())?;
            Ok(format!("player {} ({name})", p.seat + 1))
        });
    }
}
pub(in crate::script) fn rims(lua: &Lua, car: u32, here: Option<Rim>) -> Vec<Rim> {
    let n = lua.app_data_ref::<super::SharedNet>().map(|n| n.clone());
    let n = n.as_ref().map(|n| n.borrow()).filter(|n| n.awake);
    let Some(n) = n else { return here.into_iter().collect() };
    let of = |k: usize| {
        let (steer, turn) = n.players[k].as_ref()?.now.held();
        Some(Rim { steer: steer?, turn, own: n.is_local(k) })
    };
    if let Some(k) = n.player_of(n.moving.unwrap_or(car)) {
        return of(k).into_iter().collect();
    }
    here.filter(|_| !n.rules.roll()).into_iter().chain((0..n.players.len()).filter_map(of)).collect()
}
pub(in crate::script) struct InputOf(PlayerU);
impl InputOf {
    fn bit(lua: &Lua, n: &str) -> R<Bits> {
        with(lua, |w| w.desk.settings.actions.bit(n))?.or_else(|e| bad(e.to_string()))
    }
}
impl UserData for InputOf {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("x", |lua, i| i.0.read(lua, |p| p.mv()[0]));
        f.add_field_method_get("y", |lua, i| i.0.read(lua, |p| p.mv()[1]));
        f.add_field_method_get("look_x", |lua, i| i.0.read(lua, |p| p.look()[0]));
        f.add_field_method_get("look_y", |lua, i| i.0.read(lua, |p| p.look()[1]));
        f.add_field_method_get("yaw", |lua, i| i.0.read(lua, Player::yaw));
        f.add_field_method_get("dir", |lua, i| i.0.read(lua, Player::dir).map(V3));
        f.add_field_method_get("n", |lua, i| i.0.read(lua, |p| p.now.n));
        f.add_field_method_get("wheel", |lua, i| i.0.read(lua, |p| p.now.wheel as f32 / 8.0));
        f.add_field_method_get("pad", |lua, i| i.0.read(lua, |p| p.now.pad));
        f.add_field_method_get("steer", |lua, i| i.0.read(lua, |p| p.now.held().0));
        f.add_field_method_get("steer_degrees", |lua, i| i.0.read(lua, |p| p.now.held().1.map(|t| t[0])));
        f.add_field_method_get("steer_range", |lua, i| i.0.read(lua, |p| p.now.held().1.map(|t| t[1])));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("pressed", |lua, i, n: String| {
            let b = Self::bit(lua, &n)?;
            let moving = net(lua, |n| Ok(n.moving.is_some()))?;
            let hit = i.0.read(lua, |p| p.pressed(b, moving))?;
            i.0.hear(lua, b, hit)
        });
        m.add_method("down", |lua, i, n: String| {
            let b = Self::bit(lua, &n)?;
            let hit = i.0.read(lua, |p| p.now.down & !p.used & b != 0)?;
            i.0.hear(lua, b, hit)
        });
        m.add_method(
            "answer",
            |lua, i, (n, took, why): (String, bool, Value)| {
                if i.0.is_me(lua)? { presses::answer(lua, &n, took, why) } else { Ok(()) }
            },
        );
        m.add_method("value", |lua, i, n: String| {
            let b = Self::bit(lua, &n)?;
            let k = with(lua, |w| w.desk.settings.actions.pull(&n))?;
            i.0.read(lua, |p| match k {
                Some(k) => p.now.pull[k] as f32 / 255.0,
                None => (p.now.down & b != 0) as u32 as f32,
            })
        });
        m.add_method("consume", |lua, i, n: String| {
            let b = Self::bit(lua, &n)?;
            net(lua, |n| {
                let stays = i.0.stays(n);
                n.players[i.0.seat].iter_mut().filter(|_| stays).for_each(|p| p.consume(b));
                Ok(())
            })
        });
    }
}
