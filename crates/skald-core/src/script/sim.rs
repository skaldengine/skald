//! `sim`: die Simulation der Szene fragen und steuern. Bauen steht in `sim_build`.
use super::{
    R,
    access::{V3, attempt, with},
    error::{bad, err},
    sim_build,
};
use crate::{
    sim::{Living, code, decode, person},
    world::World,
};
use glam::Vec2;
use mlua::{Buffer, Lua, LuaSerdeExt, MetaMethod, Table, UserData, UserDataFields, UserDataMethods, Value};
use skald_sim::{Ask, rule::CELLS, table::Data};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("sim", SimU)
}
pub(super) struct SimU;
struct ParamU;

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
            living(lua, |l, _| Ok(l.sim.clock.speed = v.clamp(0.0, 1000.0)))
        });
        f.add_field_method_get("paused", |lua, _| living(lua, |l, _| Ok(l.sim.clock.paused)));
        f.add_field_method_set("paused", |lua, _, v: bool| living(lua, |l, _| Ok(l.sim.clock.paused = v)));
        f.add_field_method_get("behind", |lua, _| living(lua, |l, _| Ok(l.sim.clock.behind)));
        f.add_field_method_get("steps", |lua, _| living(lua, |l, _| Ok(l.sim.clock.tick)));
        f.add_field_method_get("time", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().time)));
        f.add_field_method_get("day", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().day)));
        f.add_field_method_get("hour", |lua, _| living(lua, |l, _| Ok(l.sim.clock.hour())));
        f.add_field_method_get("year", |lua, _| living(lua, |l, _| Ok(l.sim.clock.now().year)));
        f.add_field_method_get("speeds", |lua, _| living(lua, |l, _| Ok(l.sim.clock.desc.speeds.clone())));
        f.add_field_method_get("param", |lua, _| lua.create_userdata(ParamU));
        sim_build::fields(f);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        questions(m);
        things(m);
        columns(m);
        ground(m);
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
            living(lua, |l, _| {
                let k = find(l, &n)?;
                l.sim.stage.params[k].1 = v;
                Ok(())
            })
        });
    }
}
fn questions<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("count", |lua, _, (kind, when): (String, Option<String>)| {
        living(lua, |l, _| ask(l, "count", &kind, None, when.as_deref()))
    });
    for how in ["sum", "mean", "most", "least"] {
        m.add_method(how, move |lua, _, (kind, value, when): (String, String, Option<String>)| {
            living(lua, |l, _| ask(l, how, &kind, Some(&value), when.as_deref()))
        });
    }
    // Eine ganze Frage als Text, wie in [series]
    m.add_method("ask", |lua, _, text: String| {
        living(lua, |l, _| {
            let a = Ask::read(&l.sim.stage, &text).map_err(err)?;
            Ok(l.sim.stage.ask(&a))
        })
    });
    m.add_method("find", |lua, _, (kind, when, n): (String, Option<String>, Option<usize>)| {
        living(lua, |l, _| {
            let a = Ask::new(&l.sim.stage, "count", &kind, None, when.as_deref()).map_err(err)?;
            let s = &mut l.sim.stage;
            let rows = s.find(&a, n.unwrap_or(100));
            Ok(rows.into_iter().map(|r| code(a.table, s.tables[a.table].id(r))).collect::<Vec<_>>())
        })
    });
    m.add_method("last", |lua, _, n: String| living(lua, |l, _| Ok(l.sim.series.last(&n))));
    m.add_method("series", |lua, _, n: String| {
        living(lua, |l, _| match l.sim.series.get(&n) {
            Some(v) => Ok((v.to_vec(), l.sim.series.hours())),
            // Vor der ersten vollen Stunde steht noch nichts da
            None if l.sim.series.names().next().is_none() => Ok((vec![], 1)),
            None => {
                let all = l.sim.series.names().cloned().collect::<Vec<_>>().join(", ");
                bad(format!("there is no series '{n}'. Known: {all}"))
            }
        })
    });
}
fn ask(l: &mut Living, how: &str, kind: &str, value: Option<&str>, when: Option<&str>) -> R<f64> {
    let a = Ask::new(&l.sim.stage, how, kind, value, when).map_err(err)?;
    Ok(l.sim.stage.ask(&a))
}
fn things<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("kind", |lua, _, id: u64| {
        living(lua, |l, _| Ok(row(l, id).map(|(t, _)| l.sim.stage.tables[t].name.clone())))
    });
    m.add_method("pos", |lua, _, id: u64| living(lua, |l, w| Ok(row(l, id).map(|r| V3(l.pos(w, r.0, r.1))))));
    m.add_method("get", |lua, _, (id, name): (u64, Option<String>)| {
        let v = living(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(None) };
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
    m.add_method("set", |lua, _, (id, name, v): (u64, String, f32)| {
        living(lua, |l, _| {
            let (t, r) = need(l, id)?;
            let c = free(l, t, &name)?;
            l.sim.stage.tables[t].cols[c].set(r, v);
            Ok(())
        })
    });
    m.add_method("spawn", |lua, _, (kind, o): (String, Table)| {
        let at: V3 = o.get("pos")?;
        let yaw: Option<f32> = o.get("yaw")?;
        living(lua, |l, _| {
            let t = l.sim.table(&kind).map_err(err)?;
            if !l.sim.kinds.iter().any(|k| k.table == t) {
                return bad(format!(
                    "sim:spawn makes things of your own kinds. For '{kind}' use sim:build or sim:people"
                ));
            }
            let Some(id) = l.sim.spawn(t, Vec2::new(at.0.x, at.0.z), yaw.unwrap_or(0.0)) else { return Ok(None) };
            for p in o.pairs::<String, Value>() {
                let (k, v) = p?;
                if k == "pos" || k == "yaw" {
                    continue;
                }
                let c = free(l, t, &k)?;
                let Some(v) = v.as_f32() else { return bad(format!("'{k}' has to be a number")) };
                l.sim.stage.tables[t].cols[c].set(id.row(), v);
            }
            Ok(Some(code(t, id)))
        })
    });
    m.add_method("remove", |lua, _, id: u64| {
        living(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(false) };
            if !l.sim.kinds.iter().any(|k| k.table == t) {
                return bad("sim:remove is for things of your own kinds. Use sim:demolish for buildings");
            }
            l.sim.stage.tables[t].remove(r);
            Ok(true)
        })
    });
    m.add_method("pick", |lua, _, (from, dir): (V3, V3)| living(lua, |l, w| Ok(l.pick(w, from.0, dir.0))));
    m.add_method("inside", |lua, _, (a, b, c, d, kind): (f32, f32, f32, f32, Option<String>)| {
        living(lua, |l, w| {
            let t = kind.map(|k| l.sim.table(&k)).transpose().map_err(err)?;
            Ok(l.inside(w, Vec2::new(a, b), Vec2::new(c, d), t))
        })
    });
    m.add_method("mark", |lua, _, ids: Option<Vec<u64>>| living(lua, |l, _| Ok(l.marked = ids.unwrap_or_default())));
    m.add_method("send", |lua, _, (ids, to): (Vec<u64>, V3)| {
        living(lua, |l, _| {
            each_table(l, &ids, |l, t, rows| l.sim.send(t, rows, Vec2::new(to.0.x, to.0.z)).map_err(err))
        })
    });
    m.add_method("halt", |lua, _, ids: Vec<u64>| {
        living(lua, |l, _| {
            each_table(l, &ids, |l, t, rows| {
                l.sim.halt(t, rows);
                Ok(())
            })
        })
    });
}
fn each_table(l: &mut Living, ids: &[u64], mut f: impl FnMut(&mut Living, usize, &[usize]) -> R<()>) -> R<()> {
    let mut all: Vec<(usize, usize)> = ids.iter().filter_map(|i| row(l, *i)).collect();
    all.sort_unstable();
    all.dedup();
    for part in all.chunk_by(|a, b| a.0 == b.0) {
        f(l, part[0].0, &part.iter().map(|r| r.1).collect::<Vec<_>>())?;
    }
    Ok(())
}
/// Spalte, die ein Skript ändern darf
fn free(l: &Living, t: usize, name: &str) -> R<usize> {
    let t = &l.sim.stage.tables[t];
    let open = || t.cols.iter().filter(|c| !c.fixed).map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
    match t.col(name) {
        Some(c) if !t.cols[c].fixed => Ok(c),
        Some(_) => bad(format!("'{name}' belongs to the engine and can only be read. You can set: {}", open())),
        None => bad(format!("'{}' has no field '{name}'. You can set: {}", t.name, open())),
    }
}
fn columns<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("column", |lua, _, (kind, formula): (String, String)| {
        let v = living(lua, |l, _| {
            let a = Ask::new(&l.sim.stage, "sum", &kind, Some(&formula), None).map_err(err)?;
            Ok(l.sim.stage.values(&a))
        })?;
        Ok((lua.create_buffer(bytemuck::cast_slice::<f32, u8>(&v))?, v.len()))
    });
    m.add_method("write", |lua, _, (kind, field, b): (String, String, Buffer)| {
        living(lua, |l, _| {
            let t = l.sim.table(&kind).map_err(err)?;
            let c = free(l, t, &field)?;
            let bytes = b.to_vec();
            let n = l.sim.stage.tables[t].rows();
            if bytes.len() != n * 4 {
                return bad(format!("the buffer has {} bytes, '{kind}' has {n} rows of 4 bytes", bytes.len()));
            }
            let new = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            match &mut l.sim.stage.tables[t].cols[c].data {
                Data::F(v) => v.iter_mut().zip(new).for_each(|(v, x)| *v = x),
                Data::U(v) => v.iter_mut().zip(new).for_each(|(v, x)| *v = x.max(0.0) as u32),
            }
            Ok(())
        })
    });
}
fn ground<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("layer", |lua, _, (name, p): (String, V3)| {
        living(lua, |l, _| {
            let c = layer(l, &name)?;
            let s = &l.sim.stage;
            Ok(s.ground.smooth(s.tables[CELLS].f(c), Vec2::new(p.0.x, p.0.z)))
        })
    });
    m.add_method("paint", |lua, _, (name, p, r, v): (String, V3, f32, f32)| {
        living(lua, |l, _| {
            layer(l, &name)?;
            let (c, g) = (free(l, CELLS, &name)?, l.sim.stage.ground);
            let to = l.sim.stage.tables[CELLS].f_mut(c);
            let at = Vec2::new(p.0.x, p.0.z);
            g.within(at, r.max(g.cell * 0.71)).for_each(|(c, _)| to[c] = v);
            Ok(())
        })
    });
}
fn layer(l: &Living, name: &str) -> R<usize> {
    let t = &l.sim.stage.tables[CELLS];
    let have = || t.cols.iter().map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
    t.col(name).map_or_else(|| bad(format!("there is no layer '{name}'. Known: {}", have())), Ok)
}
