//! Werte zwischen Luau und der Leitung, dazu `net.state` und `e.net`.
use super::{
    super::{
        R,
        access::{V3, with},
        entity::{Ent, handle},
        error::bad,
    },
    net,
    player::PlayerU,
    seat, someone,
};
use crate::net::Net;
use glam::Vec3;
use mlua::{IntoLua, Lua, MetaMethod, UserData, UserDataMethods, Value};
use skald_net::share::Value as V;

/// Ein Wert fürs Skript
pub(super) fn give(lua: &Lua, n: &Net, v: &V) -> R<Value> {
    Ok(match v {
        V::None => Value::Nil,
        V::Bool(b) => Value::Boolean(*b),
        V::Number(n) => Value::Number(*n),
        V::Text(t) => return t.as_str().into_lua(lua),
        V::Vector(v) => return V3(*v).into_lua(lua),
        V::Turn(q) => return V3(*q * Vec3::NEG_Z).into_lua(lua),
        V::Thing(k) => return n.stage.nets.get(k).map_or(Ok(Value::Nil), |e| handle(lua, *e)),
        V::Player(k) => return someone(lua, seat(n, (*k as usize).wrapping_sub(1))),
    })
}
/// Ein Wert aus dem Skript
pub(super) fn take(lua: &Lua, n: &Net, v: &Value) -> R<V> {
    Ok(match v {
        Value::Nil => V::None,
        Value::Boolean(b) => V::Bool(*b),
        Value::Integer(i) => V::Number(*i as f64),
        Value::Number(n) => V::Number(*n),
        Value::String(s) => V::Text(s.to_str()?.to_string()),
        Value::Vector(v) => V::Vector(Vec3::new(v.x(), v.y(), v.z())),
        Value::UserData(u) if u.is::<PlayerU>() => {
            let p = *u.borrow::<PlayerU>()?;
            // Wer schon ging, ist niemand mehr
            let here = seat(n, p.seat).is_some_and(|s| s.1 == p.serial);
            if here { V::Player(p.seat as u8 + 1) } else { V::None }
        }
        Value::UserData(u) if u.is::<Ent>() => {
            let id = u.borrow::<Ent>()?.0;
            match n.stage.live.get(&id) {
                Some(l) => V::Thing(l.net),
                None if with(lua, |w| w.get(id).is_none())? => V::None,
                None if unheard(lua, n, id)?.is_some() => V::None,
                None => return bad("this entity is not shared: no [thing.…] in net.toml matches it"),
            }
        }
        v => return bad(format!("a {} cannot be shared", v.type_name())),
    })
}
/// Die Sorte eines Dings, das ein Mitspieler nur aus der Szene kennt: Der Server sagte noch nichts darüber, oder nichts
/// mehr, weil es zu weit weg ist
fn unheard(lua: &Lua, n: &Net, id: u32) -> R<Option<usize>> {
    if n.leads() {
        return Ok(None);
    }
    with(lua, |w| w.get(id).and_then(|e| n.rules.sort_of(e)))
}
/// Was im selben Bild entstand, bekommt hier seine Nummer
fn known(lua: &Lua, n: &mut Net, v: &Value) -> R<V> {
    if n.leads() && v.is_userdata() {
        with(lua, |w| n.stage.adopt(w))?;
    }
    take(lua, n, v)
}
/// `net.state`
pub(in crate::script) struct StateU;

fn shared_value(n: &Net, k: &str) -> R<usize> {
    let all = &n.rules.state().fields[1..];
    match all.iter().position(|f| f.name == k) {
        Some(k) => Ok(k),
        None => {
            let all: Vec<_> = all.iter().map(|f| &f.name[..]).collect();
            bad(format!("net.state.{k}: [state] in net.toml has no '{k}'. Known: {}", all.join(", ")))
        }
    }
}
impl UserData for StateU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, _, k: String| {
            net(lua, |n| {
                let k = shared_value(n, &k)?;
                give(lua, n, &n.stage.state[k])
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, _, (name, v): (String, Value)| {
            net(lua, |n| {
                let k = shared_value(n, &name)?;
                // Beim Mitspieler gilt, was der Server schreibt
                if !n.leads() {
                    return Ok(());
                }
                let v = known(lua, n, &v)?;
                n.stage.put_state(k, &v, &mut n.deeds).or_else(|e| bad(format!("net.state.{name}: {e}")))
            })
        });
    }
}
/// `e.net`
pub(in super::super) struct EntNet(pub u32);

impl EntNet {
    /// Stelle eines eigenen Feldes, dazu sein Anfangswert, solange hier noch niemand einen anderen nannte
    fn find(&self, lua: &Lua, n: &mut Net, k: &str) -> R<(usize, Option<V>)> {
        let id = self.0;
        let unknown = || bad(format!("e.net.{k}: the fields of this entity in net.toml have no '{k}'"));
        if with(lua, |w| n.stage.meet(w, id).is_none())? {
            if let Some(sort) = unheard(lua, n, id)? {
                return n.stage.start(sort, k).map_or_else(unknown, |(k, v)| Ok((k, Some(v))));
            }
            return bad(match with(lua, |w| w.get(id).is_some())? {
                true => format!("e.net.{k}: no [thing.…] in net.toml matches this entity"),
                false => format!("e.net.{k}: the entity no longer exists"),
            });
        }
        match n.stage.field(id, k) {
            Some(k) => Ok((k, None)),
            None => unknown(),
        }
    }
}
impl UserData for EntNet {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, e, k: String| {
            net(lua, |n| {
                if k == "owner" {
                    let k = n.stage.live.get(&e.0).and_then(|l| l.owner);
                    return someone(lua, k.and_then(|k| seat(n, k)));
                }
                if k == "hidden" {
                    return Ok(Value::Boolean(n.stage.live.get(&e.0).is_some_and(|l| l.veiled)));
                }
                let (k, start) = e.find(lua, n, &k)?;
                give(lua, n, start.as_ref().unwrap_or_else(|| &n.stage.live[&e.0].own[k]))
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, e, (name, v): (String, Value)| {
            net(lua, |n| {
                if name == "owner" {
                    return own(lua, n, e.0, &v);
                }
                let (k, _) = e.find(lua, n, &name)?;
                // Ein Mitspieler ändert nur seine eigene Figur, und auch die nur, während sie geht
                if !n.leads() && n.moving != Some(e.0) {
                    return Ok(());
                }
                let v = known(lua, n, &v)?;
                n.stage.put(e.0, k, &v, &mut n.deeds).map(drop).or_else(|e| bad(format!("e.net.{name}: {e}")))
            })
        });
    }
}
/// `e.net.owner = p`: für `for = "owner"`, und damit jeder weiß, wem etwas gehört
fn own(lua: &Lua, n: &mut Net, e: u32, v: &Value) -> R<()> {
    let seat = match take(lua, n, v)? {
        V::Player(k) => Some(k as usize - 1),
        V::None => None,
        _ => return bad("e.net.owner: expected a player or nil"),
    };
    if !n.leads() {
        return Ok(());
    }
    match with(lua, |w| n.stage.meet(w, e).map(|l| l.owner = seat))? {
        Some(()) => Ok(()),
        None => bad("e.net.owner: no [thing.…] in net.toml matches this entity"),
    }
}
