//! `nav`: Wege, Plätze, Türen, Geräusche, Licht. Was eine einzelne Figur damit macht, steht in `mind`.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{
    ai::{Nav, Noise, sight_clear},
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
pub(super) struct NavU;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PathOpts {
    agent: Option<String>,
    costs: BTreeMap<String, f32>,
}
pub(super) fn mesh<T>(w: &mut World, f: impl FnOnce(&mut Nav, &World) -> R<T>) -> R<T> {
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
        // Für wen es Netze gibt: { name, radius, height }
        f.add_field_method_get("agents", |lua, _| {
            let all = with(lua, |w| {
                let nets = w.ai.nav.iter().flat_map(|n| &n.nets);
                nets.map(|n| (n.desc.name.clone(), n.desc.radius, n.desc.height)).collect::<Vec<_>>()
            })?;
            let table = |(name, radius, height): (String, f32, f32)| -> R<Table> {
                let t = lua.create_table()?;
                (t.set("name", name)?, t.set("radius", radius)?, t.set("height", height)?);
                Ok(t)
            };
            all.into_iter().map(table).collect::<R<Vec<Table>>>()
        });
        // Womit die Uhr der Szene anfängt: { hour, day }, siehe `skald/ai/spots/clock`
        f.add_field_method_get("clock", |lua, _| {
            let (hour, day) = with(lua, |w| w.scene.nav.as_ref().map_or((None, 0.0), |n| (n.hour, n.day)))?;
            let t = lua.create_table()?;
            (t.set("hour", hour)?, t.set("day", day)?);
            Ok(t)
        });
        f.add_field_method_get("busy", |lua, _| with(lua, |w| w.ai.nav.as_ref().is_some_and(|n| n.busy())));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        ways(m);
        doors(m);
        senses(m);
        air(m);
        m.add_method("seek", |lua, _, t| super::seek::seek(lua, t));
        m.add_method("cover", |lua, _, t| super::cover::cover(lua, t));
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
                s.cover = on("cover");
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
    // Grob, auch wo ein wanderndes Netz gerade nicht ist: Punkte oder nil
    m.add_method("outline", |lua, _, (a, b, name): (V3, V3, Option<String>)| {
        let line = attempt(lua, |w| mesh(w, |n, _| Ok(n.outline(agent(n, name.as_deref())?, a.0, b.0))))?;
        Ok(line.map(points))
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
                let (net, f) = (&n.nets[0].mesh, n.filter(&BTreeMap::new()));
                // Wer schon steht, wo niemand hindurch soll, etwa im tiefen Wasser, kommt überall hin
                let free = |p: u32| f.per_metre(net.area(p)).is_some();
                let r = net.ray_over(s, b.0, |p| free(p) || !free(s.poly));
                Ok((V3(r.at.at), r.wall.is_some()))
            })
        })
    });
    // Nächster Ort auf dem Weg dorthin, für alle, die sich selbst bewegen. nil = kein Netz unter ihm
    m.add_method("next", |lua, _, (a, b, name): (V3, V3, Option<String>)| {
        attempt(lua, |w| {
            mesh(w, |n, _| {
                let k = agent(n, name.as_deref())?;
                let (Some(from), Some(to)) = (n.spot(k, a.0), n.spot(k, b.0)) else { return Ok(None) };
                let mut s = std::mem::take(&mut n.scratch);
                let (net, f) = (&n.nets[k].mesh, n.filter(&BTreeMap::new()));
                // Geradeaus nur, wo es unterwegs nicht teurer wird als hier: Sonst ist außen herum vielleicht besser
                let rate = |p: u32| f.per_metre(net.area(p));
                let easy = |p: u32| rate(from.poly).is_none_or(|here| rate(p).is_some_and(|c| c <= here));
                let to = if net.ray_over(from, to.at, easy).wall.is_none() {
                    Some(b)
                } else {
                    let p = net.path(&mut s, from, to, &f);
                    p.and_then(|p| net.corners(&p, 0, from.at, 1, false).first().map(|c| V3(c.at)))
                };
                n.scratch = s;
                Ok(to)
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
            w.ai.walk.dangers.push((d, w.time + f64::from(secs.unwrap_or(4.0))));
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
    // Alle, die nach der Uhr auf und zu sind: { name, hours }
    m.add_method("timed_doors", |lua, _, ()| {
        let all = with(lua, |w| {
            let doors = w.scene.nav.iter().flat_map(|n| &n.door);
            doors.filter_map(|d| Some((d.name.clone(), d.hours?))).collect::<Vec<_>>()
        })?;
        let table = |(name, hours): (String, [f32; 2])| -> R<Table> {
            let t = lua.create_table()?;
            (t.set("name", name)?, t.set("hours", hours)?);
            Ok(t)
        };
        all.into_iter().map(table).collect::<R<Vec<Table>>>()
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
    m.add_method("friends", |lua, _, (a, b): (String, String)| with(lua, |w| w.ai.senses.befriend(a, b)));
    m.add_method("foes", |lua, _, (a, b): (String, String)| with(lua, |w| w.ai.senses.foes(&a, &b)));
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
