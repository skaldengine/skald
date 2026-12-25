//! `sim`: die Simulation der Szene fragen und steuern. Bauen steht in `sim_build`, Zahlen in `sim_ask`.
use super::{
    R,
    access::{V3, attempt, with},
    error::{bad, err},
    net, sim_ask, sim_build, sim_bulk,
    sim_net::{ask, rule},
};
use crate::{
    sim::{Living, code, decode, field, person},
    world::World,
};
use glam::Vec2;
use mlua::{Lua, LuaSerdeExt, MetaMethod, Table, UserData, UserDataFields, UserDataMethods, Value};
use skald_sim::{Deed, Done, Id, share::Wish, table::Type};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("sim", SimU)
}
pub(super) struct SimU;
pub(super) struct ParamU;

/// Etwas mit der Simulation und der Welt tun
pub(super) fn living<T>(lua: &Lua, f: impl FnOnce(&mut Living, &World) -> R<T>) -> R<T> {
    attempt(lua, |w| {
        let Some(mut l) = w.sim.take() else {
            return bad("this scene has no simulation. Add sim = \"name\" to the scene file and write sims/name.toml");
        };
        let r = f(&mut l, w);
        w.sim = Some(l);
        r
    })
}
/// Tabelle und Zeile zu einer Kennung, `None` = es gibt sie nicht mehr
pub(super) fn row(l: &Living, id: u64) -> Option<(usize, usize)> {
    let (t, id) = decode(id);
    Some((t, l.sim.stage.tables.get(t)?.at(id)?))
}
fn need(l: &Living, id: u64) -> R<(usize, usize)> {
    row(l, id).map_or_else(|| bad("this thing is gone. sim:kind(id) is nil for things that no longer exist"), Ok)
}
impl UserData for SimU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("on", |lua, _| with(lua, |w| w.sim.is_some()));
        f.add_field_method_get("speed", |lua, _| living(lua, |l, _| Ok(l.sim.clock.speed)));
        f.add_field_method_set("speed", |lua, _, v: f32| {
            let v = number(v as f64)? as f32;
            if ask(lua, || Wish::Speed(v))? {
                return Ok(());
            }
            living(lua, |l, _| obey(l, Deed::Wish(Wish::Speed(v))).map(drop))
        });
        f.add_field_method_get("paused", |lua, _| living(lua, |l, _| Ok(l.sim.clock.paused)));
        f.add_field_method_set("paused", |lua, _, v: bool| {
            if ask(lua, || Wish::Pause(v))? {
                return Ok(());
            }
            living(lua, |l, _| obey(l, Deed::Wish(Wish::Pause(v))).map(drop))
        });
        f.add_field_method_get("behind", |lua, _| living(lua, |l, _| Ok(l.sim.clock.behind)));
        f.add_field_method_get("steps", |lua, _| living(lua, |l, _| Ok(l.sim.clock.tick)));
        f.add_field_method_get("time", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().time)));
        f.add_field_method_get("day", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().day)));
        f.add_field_method_get("hour", |lua, _| living(lua, |l, _| Ok(l.sim.clock.hour())));
        f.add_field_method_get("year", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().year)));
        f.add_field_method_get("speeds", |lua, _| living(lua, |l, _| Ok(l.sim.clock.desc.speeds.clone())));
        f.add_field_method_get("loaded", |lua, _| {
            living(lua, |l, w| Ok(if l.follows(w) { l.share.loaded() } else { 1.0 }))
        });
        f.add_field_method_get("lost", |lua, _| living(lua, |l, _| Ok(l.sim.lost.clone())));
        f.add_field_method_get("param", |lua, _| lua.create_userdata(ParamU));
        sim_build::fields(f);
        net::sim_fields(f);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        sim_ask::questions(m);
        things(m);
        sim_bulk::columns(m);
        sim_bulk::ground(m);
        sim_build::methods(m);
    }
}
impl UserData for ParamU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        let find = |l: &Living, n: &str| -> R<usize> {
            let all = &l.sim.stage.params;
            let have = || all.iter().map(|p| &p.0[..]).collect::<Vec<_>>().join(", ");
            all.iter()
                .position(|p| p.0 == n)
                .map_or_else(|| bad(format!("there is no [param] '{n}'. Known: {}", have())), Ok)
        };
        m.add_meta_method(MetaMethod::Index, move |lua, _, n: String| {
            living(lua, |l, _| Ok(l.sim.stage.params[find(l, &n)?].1))
        });
        m.add_meta_method(MetaMethod::NewIndex, move |lua, _, (n, v): (String, f32)| {
            rule(lua, |l, _| {
                let k = find(l, &n)?;
                let v = (number(v as f64)? as f32).to_bits();
                obey(l, Deed::Param { k: k as u32, v }).map(drop)
            })
        });
    }
}
fn things<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("kind", |lua, _, id: u64| {
        living(lua, |l, _| Ok(row(l, id).map(|(t, _)| l.sim.stage.tables[t].name.clone())))
    });
    m.add_method("pos", |lua, _, id: u64| living(lua, |l, w| Ok(row(l, id).map(|r| V3(l.pos(w, r.0, r.1))))));
    m.add_method("get", |lua, _, (id, name): (u64, Option<String>)| {
        let v = living(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(None) };
            // Nur das eine Feld: Für alle entstünden dreißig Namen und Werte
            if let Some(n) = &name {
                let table = &l.sim.stage.tables[t];
                if let Some(c) = table.col(n) {
                    return Ok(Some(field(&l.sim, table, c, r)));
                }
            }
            let all = person(&l.sim, t, r);
            match name {
                None => Ok(Some(serde_json::Value::Object(all))),
                Some(n) => match all.get(&n) {
                    Some(v) => Ok(Some(v.clone())),
                    None => bad(format!(
                        "there is no field '{n}'. Known: {}",
                        all.keys().cloned().collect::<Vec<_>>().join(", ")
                    )),
                },
            }
        })?;
        match v {
            None | Some(serde_json::Value::Null) => Ok(Value::Nil),
            Some(v) => lua.to_value(&v),
        }
    });
    m.add_method("set", |lua, _, (id, name, v): (u64, String, Value)| {
        rule(lua, |l, _| {
            let (t, r) = need(l, id)?;
            let c = free(l, t, &name)?;
            let v = bits(l, t, c, &v)?;
            obey(l, Deed::Set { table: t as u32, row: r as u32, col: c as u32, v }).map(drop)
        })
    });
    m.add_method("spawn", |lua, _, (kind, o): (String, Table)| {
        let at: V3 = o.get("pos")?;
        let yaw: Option<f32> = o.get("yaw")?;
        rule(lua, |l, _| {
            let t = l.sim.table(&kind).map_err(err)?;
            if !l.sim.kinds.iter().any(|k| k.table == t) {
                return bad(format!(
                    "sim:spawn makes things of your own kinds, not '{kind}'. Houses come from sim:build, and people move \
                     in by themselves while homes are free"
                ));
            }
            let mut vals = vec![];
            for p in o.pairs::<String, Value>() {
                let (k, v) = p?;
                if k == "pos" || k == "yaw" {
                    continue;
                }
                let c = free(l, t, &k)?;
                vals.push((c as u32, bits(l, t, c, &v)?));
            }
            // Eine Tabelle zählt ihre Felder nicht überall in derselben Reihenfolge auf
            vals.sort_unstable();
            let (at, yaw) = ([at.0.x.to_bits(), at.0.z.to_bits()], yaw.unwrap_or(0.0).to_bits());
            let done = obey(l, Deed::Spawn { table: t as u32, at, yaw, vals })?;
            Ok(if let Done::New(t, id) = done { Some(code(t, id)) } else { None })
        })
    });
    m.add_method("remove", |lua, _, id: u64| {
        rule(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(false) };
            if !l.sim.kinds.iter().any(|k| k.table == t) {
                return bad("sim:remove is for things of your own kinds. Use sim:demolish for buildings");
            }
            obey(l, Deed::Remove { table: t as u32, row: r as u32 }).map(|_| true)
        })
    });
    m.add_method("pick", |lua, _, (from, dir, kind): (V3, V3, Option<String>)| {
        living(lua, |l, w| {
            let t = kind.map(|k| l.sim.table(&k)).transpose().map_err(err)?;
            Ok(l.pick(w, from.0, dir.0, t))
        })
    });
    m.add_method("inside", |lua, _, (a, b, c, d, kind): (f32, f32, f32, f32, Option<String>)| {
        living(lua, |l, w| {
            let t = kind.map(|k| l.sim.table(&k)).transpose().map_err(err)?;
            Ok(l.inside(w, Vec2::new(a, b), Vec2::new(c, d), t))
        })
    });
    m.add_method("mark", |lua, _, ids: Option<Vec<u64>>| living(lua, |l, _| Ok(l.mark(ids.unwrap_or_default()))));
    m.add_method("send", |lua, _, (ids, to): (Vec<u64>, V3)| {
        let to = [to.0.x, to.0.z];
        if ask(lua, || Wish::Send { ids: ids.clone(), to })? {
            return Ok(());
        }
        living(lua, |l, _| obey(l, Deed::Wish(Wish::Send { ids, to })).map(drop))
    });
    m.add_method("halt", |lua, _, ids: Vec<u64>| {
        if ask(lua, || Wish::Halt { ids: ids.clone() })? {
            return Ok(());
        }
        living(lua, |l, _| obey(l, Deed::Wish(Wish::Halt { ids })).map(drop))
    });
}
/// Der einzige Weg, auf dem ein Skript die Simulation ändert: Rechnen andere mit, erfahren sie es
pub(super) fn obey(l: &mut Living, d: Deed) -> R<Done> {
    l.sim.obey(d).map_err(err)
}
/// Was keine Zahl ist, käme aus keinem Spielstand zurück
pub(super) fn number(v: f64) -> R<f64> {
    if v.is_finite() { Ok(v) } else { bad("this is not a number: something was divided by zero") }
}
/// Ein Wert für eine Spalte als Bits: eine Kennung für einen Bezug, ein Wort für eine Auswahl, sonst eine Zahl
fn bits(l: &Living, t: usize, c: usize, v: &Value) -> R<u32> {
    let all = &l.sim.stage.tables;
    let col = &all[t].cols[c];
    let takes = |what: String| -> R<u32> { bad(format!("'{}' takes {what}", col.name)) };
    Ok(match (&col.kind, v) {
        (Type::Ref(_), Value::Nil) => 0,
        (Type::Ref(to), v) => match v.as_f64().map(|v| decode(v as u64)) {
            Some((table, id)) if table == *to || id == Id::NONE => id.0,
            _ => return takes(format!("the id of a {} or nil", all[*to].name)),
        },
        (Type::Choice(w), Value::String(s)) => match w.iter().position(|w| *w == s.to_string_lossy()) {
            Some(k) => k as u32,
            None => return takes(format!("one of {}", w.join(", "))),
        },
        (Type::Flag, Value::Boolean(b)) => *b as u32,
        (_, v) => {
            let Some(x) = v.as_f32().filter(|x| x.is_finite()) else { return takes("a number".into()) };
            if col.kind == Type::Number { x.to_bits() } else { x.max(0.0) as u32 }
        }
    })
}
/// Spalte, die ein Skript ändern darf
pub(super) fn free(l: &Living, t: usize, name: &str) -> R<usize> {
    let t = &l.sim.stage.tables[t];
    let open = || t.cols.iter().filter(|c| !c.fixed).map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
    match t.col(name) {
        Some(c) if !t.cols[c].fixed => Ok(c),
        Some(_) => bad(format!("'{name}' belongs to the engine and can only be read. You can set: {}", open())),
        None => bad(format!("'{}' has no field '{name}'. You can set: {}", t.name, open())),
    }
}
