//! `nav`: Wege, Plätze, Türen, Geräusche, Licht. Was eine einzelne Figur damit macht, steht in `mind`.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{
    ai::{Nav, Noise, Seek, Test, sight_clear},
    world::World,
};
use glam::Vec3;
use mlua::{Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;
use skald_nav::Danger;
use std::collections::BTreeMap;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("nav", NavU)
}
struct NavU;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PathOpts {
    agent: Option<String>,
    costs: BTreeMap<String, f32>,
}
fn mesh<T>(w: &mut World, f: impl FnOnce(&mut Nav, &World) -> R<T>) -> R<T> {
    let mut ai = std::mem::take(&mut w.ai);
    let r = match &mut ai.nav {
        Some(n) => f(n, w),
        None => bad("this scene has no [nav] table, so nobody can look for a way. Add [nav] to the scene file"),
    };
    w.ai = ai;
    r
}
pub(super) fn agent(n: &Nav, name: Option<&str>) -> R<usize> {
    let Some(name) = name else { return Ok(0) };
    let have: Vec<_> = n.nets.iter().map(|n| &n.desc.name[..]).collect();
    n.net(name).map_or_else(|| bad(format!("there is no [[nav.agent]] called '{name}'. Available: {have:?}")), Ok)
}
fn door(n: &Nav, name: &str) -> R<usize> {
    let have: Vec<_> = n.doors.iter().map(|d| &d.desc.name[..]).collect();
    n.door(name).map_or_else(|| bad(format!("there is no [[nav.door]] called '{name}'. Available: {have:?}")), Ok)
}
fn points(p: Vec<Vec3>) -> Vec<V3> {
    p.into_iter().map(V3).collect()
}

impl UserData for NavU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("ready", |lua, _| with(lua, |w| w.ai.nav.is_some()));
        f.add_field_method_get("busy", |lua, _| with(lua, |w| w.ai.nav.as_ref().is_some_and(|n| n.busy())));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        ways(m);
        doors(m);
        senses(m);
        air(m);
        m.add_method("seek", seek);
        m.add_method("spots", |lua, _, kind: Option<String>| {
            let all = with(lua, |w| w.scene.nav.as_ref().map(|n| n.spot.clone()))?.unwrap_or_default();
            let good = all.into_iter().filter(|s| kind.as_ref().is_none_or(|k| *k == s.kind || s.tags.contains(k)));
            let table = |s: crate::scene::SpotDesc| {
                let Value::Table(t) = lua.to_value(&s)? else { return bad("a spot is a table") };
                t.set("pos", V3(s.pos))?;
                Ok(t)
            };
            good.map(table).collect::<R<Vec<Table>>>()
        });
        m.add_method("show", |lua, _, what: Option<String>| {
            with(lua, |w| {
                let what = what.unwrap_or_default();
                let on = |n: &str| what.contains(n) || what.contains("all");
                let s = &mut w.ai.show;
                (s.mesh, s.paths, s.senses, s.places) = (on("mesh"), on("paths"), on("senses"), on("places"));
            })
        });
    }
}
fn ways<M: UserDataMethods<NavU>>(m: &mut M) {
    m.add_method("spot", |lua, _, (p, name): (V3, Option<String>)| {
        attempt(lua, |w| {
            mesh(w, |n, _| {
                let k = agent(n, name.as_deref())?;
                Ok(n.spot(k, p.0).map(|s| V3(s.at)))
            })
        })
    });
    m.add_method("path", |lua, _, (a, b, o): (V3, V3, Option<Table>)| {
        let o: PathOpts = table_or(lua, o)?;
        let found = attempt(lua, |w| {
            mesh(w, |n, _| {
                let k = agent(n, o.agent.as_deref())?;
                let (Some(from), Some(to)) = (n.spot(k, a.0), n.spot(k, b.0)) else { return Ok(None) };
                let mut s = std::mem::take(&mut n.scratch);
                let p = n.nets[k].mesh.path(&mut s, from, to, &n.filter(&o.costs));
                n.scratch = s;
                Ok(p.map(|p| {
                    let line: Vec<Vec3> =
                        n.nets[k].mesh.corners(&p, 0, from.at, 512, true).iter().map(|c| c.at).collect();
                    (line, n.nets[k].mesh.length(&p, from.at), p.whole)
                }))
            })
        })?;
        let Some((line, length, whole)) = found else { return Ok(None) };
        let t = lua.create_table()?;
        (t.set("points", points(line))?, t.set("length", length)?, t.set("whole", whole)?);
        Ok(Some(t))
    });
    // Kommt man irgendwie von hier nach dort?
    m.add_method("reach", |lua, _, (a, b): (V3, V3)| {
        attempt(lua, |w| {
            mesh(w, |n, _| Ok(n.spot(0, a.0).zip(n.spot(0, b.0)).is_some_and(|(a, b)| n.nets[0].mesh.joined(a, b))))
        })
    });
    // Geradeaus laufen: wie weit, und war etwas im Weg?
    m.add_method("walk", |lua, _, (a, b): (V3, V3)| {
        attempt(lua, |w| {
            mesh(w, |n, _| {
                let Some(s) = n.spot(0, a.0) else { return Ok((a, true)) };
                let r = n.nets[0].mesh.ray(s, b.0);
                Ok((V3(r.at.at), r.wall.is_some()))
            })
        })
    });
    // Zufälliger erreichbarer Ort im Umkreis
    m.add_method("random", |lua, _, (p, radius): (V3, f32)| {
        attempt(lua, |w| {
            for _ in 0..12 {
                let (a, r) = (w.rng.range(0.0, std::f32::consts::TAU), w.rng.f().sqrt() * radius);
                let to = p.0 + Vec3::new(a.cos(), 0.0, a.sin()) * r;
                let good = mesh(w, |n, _| {
                    let m = &n.nets[0].mesh;
                    let s = m.nearest(to, 1.0, 3.0);
                    Ok(s.zip(n.spot(0, p.0)).filter(|(s, a)| m.joined(*a, *s)).map(|(s, _)| V3(s.at)))
                })?;
                if good.is_some() {
                    return Ok(good);
                }
            }
            Ok(None)
        })
    });
    m.add_method("danger", |lua, _, (at, radius, cost, secs): (V3, f32, Option<f32>, Option<f32>)| {
        with(lua, |w| {
            let d = Danger { at: at.0, radius, cost: cost.unwrap_or(5.0) };
            w.ai.walk.dangers.push((d, w.time + secs.unwrap_or(4.0)));
        })
    });
}
fn doors<M: UserDataMethods<NavU>>(m: &mut M) {
    m.add_method("door", |lua, _, name: String| {
        let (open, locked, id, at) = attempt(lua, |w| {
            mesh(w, |n, _| {
                let k = door(n, &name)?;
                Ok((n.doors[k].open, n.shut[k], n.doors[k].id, n.doors[k].at))
            })
        })?;
        let t = lua.create_table()?;
        (t.set("open", open)?, t.set("locked", locked)?, t.set("pos", V3(at))?);
        if id != 0 {
            t.set("entity", handle(lua, id)?)?;
        }
        Ok(t)
    });
    m.add_method("open", |lua, _, (name, from): (String, Option<V3>)| {
        attempt(lua, |w| {
            mesh(w, |n, _| {
                let k = door(n, &name)?;
                n.set_door(k, true, from.map(|p| p.0));
                Ok(!n.shut[k])
            })
        })
    });
    m.add_method("close", |lua, _, name: String| {
        attempt(lua, |w| mesh(w, |n, _| door(n, &name).map(|k| n.set_door(k, false, None))))
    });
    m.add_method("lock", |lua, _, (name, on): (String, Option<bool>)| {
        attempt(lua, |w| mesh(w, |n, _| door(n, &name).map(|k| n.shut[k] = on.unwrap_or(true))))
    });
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct NoiseOpts {
    kind: Option<String>,
}
fn senses<M: UserDataMethods<NavU>>(m: &mut M) {
    m.add_method("noise", |lua, _, (at, radius, who, o): (V3, f32, Option<Ent>, Option<Table>)| {
        let o: NoiseOpts = table_or(lua, o)?;
        let kind = o.kind.unwrap_or_else(|| "noise".into());
        with(lua, |w| w.ai.senses.noises.push(Noise { at: at.0, radius, who: who.map_or(0, |e| e.0), kind }))
    });
    m.add_method("light", |lua, _, at: V3| {
        with(lua, |w| {
            let mut ai = std::mem::take(&mut w.ai);
            let l = ai.senses.light(w, at.0, None);
            w.ai = ai;
            l
        })
    });
    m.add_method("sees", |lua, _, (a, b): (V3, V3)| with(lua, |w| sight_clear(w, a.0, b.0)));
    m.add_method("friends", |lua, _, (a, b): (String, String)| with(lua, |w| w.ai.senses.friends.push((a, b))));
}
fn air<M: UserDataMethods<NavU>>(m: &mut M) {
    fn sky<T>(w: &mut World, f: impl FnOnce(&skald_nav::Air) -> T) -> R<T> {
        mesh(w, |n, _| match &n.sky {
            Some(s) => Ok(f(&s.air)),
            None => bad("this scene has no air space. Add [nav.air] with low and high to the scene file"),
        })
    }
    m.add_method("fly", |lua, _, (a, b): (V3, V3)| {
        let r = attempt(lua, |w| sky(w, |s| s.path(a.0, b.0, 4000)))?;
        Ok(r.map_or((None, false), |(p, whole)| (Some(points(p)), whole)))
    });
    m.add_method("clear", |lua, _, (a, b): (V3, V3)| attempt(lua, |w| sky(w, |s| s.clear(a.0, b.0))));
}

/// `nav:seek{ at=, radius=, step=, from=, points=, count=, range={ziel, von, bis, gewicht}, cover={ziel, gewicht} … }`
fn seek(lua: &Lua, _: &NavU, t: Table) -> R<Vec<Table>> {
    let opt = |k: &str| t.get::<Option<V3>>(k);
    let Some(center) = opt("at")? else { return bad("nav:seek needs `at`, the place to look around") };
    let name: Option<String> = t.get("agent")?;
    let tests = tests(lua, &t)?;
    let labels: Vec<String> = tests.iter().map(|t| t.0.clone()).collect();
    let pts: Option<Vec<V3>> = t.get("points")?;
    let mut s = Seek {
        center: center.0,
        radius: t.get::<Option<f32>>("radius")?.unwrap_or(12.0).min(60.0),
        step: t.get::<Option<f32>>("step")?.unwrap_or(1.6),
        net: 0,
        from: opt("from")?.map(|p| p.0),
        points: pts.unwrap_or_default().into_iter().map(|p| p.0).collect(),
        tests,
        most: t.get::<Option<usize>>("count")?.unwrap_or(5),
    };
    let found = attempt(lua, |w| {
        s.net = mesh(w, |n, _| agent(n, name.as_deref()))?;
        let mut ai = std::mem::take(&mut w.ai);
        let r = ai.seek(w, &s);
        w.ai = ai;
        Ok(r)
    })?;
    let one = |f: crate::ai::Found| {
        let r = lua.create_table()?;
        (r.set("pos", V3(f.at))?, r.set("score", f.score)?);
        let n = lua.create_table()?;
        labels.iter().zip(&f.notes).try_for_each(|(k, v)| n.set(k.as_str(), *v))?;
        r.set("notes", n)?;
        Ok(r)
    };
    found.into_iter().map(one).collect()
}
/// Prüfungen aus der Tabelle. Zahlen am Ende sind Gewichte
fn tests(lua: &Lua, t: &Table) -> R<Vec<(String, f32, Test)>> {
    const REST: [&str; 8] = ["at", "radius", "step", "from", "points", "count", "agent", "keep"];
    let mut keys: Vec<String> = t.clone().pairs::<String, Value>().map(|p| p.map(|p| p.0)).collect::<R<_>>()?;
    keys.retain(|k| !REST.contains(&&k[..]));
    keys.sort();
    let mut out = vec![];
    for k in keys {
        let v: Value = t.get(k.as_str())?;
        let list = v.as_table().cloned();
        let get = |i: usize| list.as_ref().map_or(Ok(Value::Nil), |l| l.get::<Value>(i));
        let point = |i: usize| -> R<Vec3> {
            match if list.is_some() { get(i)? } else { v.clone() } {
                Value::UserData(u) => {
                    let id = u.borrow::<Ent>()?.0;
                    with(lua, |w| w.get(id).map_or(Vec3::ZERO, |e| e.pos))
                }
                Value::Vector(v) => Ok(Vec3::new(v.x(), v.y(), v.z())),
                _ => bad(format!("nav:seek: '{k}' needs a place or an entity")),
            }
        };
        let num = |i: usize, or: f32| -> R<f32> { Ok(get(i)?.as_f32().unwrap_or(or)) };
        let own = v.as_f32().unwrap_or(1.0);
        let (weight, test) = match &k[..] {
            "range" => (num(4, 1.0)?, Test::Range(point(1)?, num(2, 0.0)?, num(3, 10.0)?)),
            "path" => (own, Test::Path),
            "sight" => (num(2, 1.0)?, Test::Sight(point(1)?)),
            "cover" => (num(2, 1.0)?, Test::Cover(point(1)?)),
            "flank" => {
                let dir = match get(1)? {
                    Value::UserData(u) => {
                        let id = u.borrow::<Ent>()?.0;
                        with(lua, |w| w.get(id).map_or(Vec3::NEG_Z, |e| e.rot * Vec3::NEG_Z))?
                    }
                    _ => return bad("nav:seek: 'flank' needs an entity: { enemy, weight }"),
                };
                (num(2, 1.0)?, Test::Flank(point(1)?, dir))
            }
            "apart" => {
                let who: Vec<V3> = match get(1)? {
                    Value::Table(t) => t.sequence_values::<V3>().collect::<R<_>>()?,
                    _ => return bad("nav:seek: 'apart' needs a list of places: { { pos, … }, distance, weight }"),
                };
                (num(3, 1.0)?, Test::Apart(who.into_iter().map(|p| p.0).collect(), num(2, 3.0)?))
            }
            "dark" => (own, Test::Dark),
            "bright" => (own, Test::Bright),
            "above" => (num(2, 1.0)?, Test::Above(point(1)?)),
            "away" => (num(2, 1.0)?, Test::Away(point(1)?)),
            _ => {
                return bad(format!(
                    "nav:seek: there is no test '{k}'. Available: range, path, sight, cover, flank, apart, dark, \
                     bright, above, away"
                ));
            }
        };
        out.push((k, weight, test));
    }
    Ok(out)
}
