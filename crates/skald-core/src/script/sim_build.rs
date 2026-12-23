//! `sim` für eine Stadt: Geld, Preise, bauen, abreißen, zurücknehmen, Übersichten, Erklärungen.
use super::{
    R,
    access::V3,
    error::{bad, err},
    sim::{SimU, living, number, row},
    sim_net::{ask, rule, spots},
};
use crate::sim::{Ghost, Living, code};
use glam::{Vec2, Vec3};
use mlua::{Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods, Value};
use skald_render::{PlanLine, rgba};
use skald_sim::{Town, rule::Stage, share::Wish, town::col::HOUSES};

fn town<T>(l: &mut Living, f: impl FnOnce(&mut Town, &mut Stage) -> R<T>) -> R<T> {
    let s = &mut l.sim;
    match &mut s.town {
        Some(t) => f(t, &mut s.stage),
        None => bad("this simulation has no town: it needs at least one [building.…]"),
    }
}
/// Ob es ging, und wenn etwas im Weg steht, was
fn went(r: anyhow::Result<bool>) -> (bool, Option<String>) {
    r.map_or_else(|e| (false, Some(e.to_string())), |yes| (yes, None))
}
fn flat(p: V3) -> Vec2 {
    Vec2::new(p.0.x, p.0.z)
}
fn named<'a>(mut all: impl Iterator<Item = &'a String> + Clone, n: &str, what: &str) -> R<usize> {
    let have = all.clone().cloned().collect::<Vec<_>>().join(", ");
    all.position(|a| a == n).map_or_else(|| bad(format!("there is no [{what}.{n}]. Known: {have}")), Ok)
}
pub(super) fn fields<F: UserDataFields<SimU>>(f: &mut F) {
    f.add_field_method_get("money", |lua, _| living(lua, |l, _| town(l, |t, _| Ok(t.books.money))));
    f.add_field_method_set("money", |lua, _, v: f64| {
        let v = number(v)?;
        rule(lua, |l, _| {
            town(l, |t, _| {
                let more = v - t.books.money;
                t.books.town("script", more);
                t.books.flow("script", more as f32);
                Ok(())
            })
        })
    });
    f.add_field_method_get("goods", |lua, _| living(lua, |l, _| town(l, |t, _| Ok(t.list.goods.clone()))));
    f.add_field_method_get("needs", |lua, _| {
        living(lua, |l, _| town(l, |t, _| Ok(t.list.needs.iter().map(|n| n.name.clone()).collect::<Vec<_>>())))
    });
    f.add_field_method_get("buildings", |lua, _| {
        living(lua, |l, _| town(l, |t, _| Ok(t.list.works.iter().map(|w| w.name.clone()).collect::<Vec<_>>())))
    });
    f.add_field_method_get("roads", |lua, _| living(lua, |l, _| town(l, |t, _| Ok(t.roads.names.clone()))));
    f.add_field_method_get("zones", |lua, _| {
        living(lua, |l, _| town(l, |t, _| Ok(t.list.zones.iter().map(|z| z.0.clone()).collect::<Vec<_>>())))
    });
    f.add_field_method_get("overlay", |lua, _| living(lua, |l, _| Ok(l.show.clone())));
}
pub(super) fn methods<M: UserDataMethods<SimU>>(m: &mut M) {
    numbers(m);
    houses(m);
    streets(m);
    m.add_method("undo", |lua, _, ()| {
        if ask(lua, || Wish::Undo)? {
            return Ok((true, None));
        }
        living(lua, |l, _| town(l, |t, s| Ok(went(t.undo(s)))))
    });
    m.add_method("redo", |lua, _, ()| {
        if ask(lua, || Wish::Redo)? {
            return Ok((true, None));
        }
        living(lua, |l, _| town(l, |t, s| Ok(went(t.redo(s)))))
    });
    m.add_method("explain", |lua, _, id: u64| {
        living(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(None) };
            Ok(l.sim.town.as_ref().map(|w| w.explain(&l.sim.stage, t, r)).filter(|s| !s.is_empty()))
        })
    });
    m.add_method("name", |lua, _, id: u64| {
        living(lua, |l, _| {
            let Some((t, r)) = row(l, id) else { return Ok(None) };
            let s = &l.sim.stage;
            let house = l.sim.town.as_ref().filter(|_| t == HOUSES).map(|w| w.works(s, r).name.clone());
            Ok(Some(house.unwrap_or_else(|| s.tables[t].name.clone())))
        })
    });
    m.add_method("show", |lua, _, what: Option<String>| living(lua, |l, _| l.overlay(what).map_err(err)));
}
fn numbers<M: UserDataMethods<SimU>>(m: &mut M) {
    let good = |t: &Town, n: &str| named(t.list.goods.iter(), n, "goods");
    m.add_method("price", move |lua, _, n: String| {
        living(lua, |l, _| town(l, |t, _| Ok(t.books.prices[good(t, &n)?])))
    });
    m.add_method("stock", move |lua, _, n: String| living(lua, |l, _| town(l, |t, _| Ok(t.books.stock[good(t, &n)?]))));
    // Geld von und nach draußen, seit Beginn
    m.add_method("flows", |lua, _, ()| {
        let v = living(lua, |l, _| {
            town(l, |t, _| Ok(t.books.today.iter().map(|(n, v)| (n.clone(), *v)).collect::<Vec<_>>()))
        })?;
        lua.to_value(&v)
    });
    // Was der Stadt an Häusern fehlt
    m.add_method("shortage", |lua, _, people: Option<f32>| {
        let v = living(lua, |l, _| {
            town(l, |t, s| {
                let n = people.unwrap_or(s.tables[skald_sim::town::col::PEOPLE].count() as f32);
                let all = t.shortage(s, n);
                Ok(t.list.works.iter().zip(all).map(|(w, n)| (w.name.clone(), n)).collect::<Vec<_>>())
            })
        })?;
        let t = lua.create_table()?;
        v.into_iter().try_for_each(|(n, x)| t.set(n, x))?;
        Ok(t)
    });
    // Woran es hakt, in einem Satz
    m.add_method("stuck", |lua, _, ()| living(lua, |l, _| Ok(skald_sim::trial::stuck(&l.sim))));
    // Beschreibung einer Hausart, für Menüs
    m.add_method("about", |lua, _, n: String| {
        let (d, size) = living(lua, |l, _| {
            town(l, |t, _| {
                let w = &t.list.works[named(t.list.works.iter().map(|w| &w.name), &n, "building")?];
                Ok((w.desc.clone(), w.desc.size))
            })
        })?;
        let t = lua.create_table()?;
        (t.set("cost", lua.to_value(&d.cost.0)?)?, t.set("homes", d.homes)?, t.set("workers", d.workers)?);
        (t.set("size", size.to_vec())?, t.set("tags", d.tags)?, t.set("upkeep", d.upkeep)?);
        (t.set("recipes", d.recipes)?, t.set("sells", d.sells)?, t.set("room", d.room)?);
        t.set("keeps", d.keeps)?;
        Ok(t)
    });
}
fn houses<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("fits", |lua, _, (kind, p, yaw): (String, V3, Option<f32>)| {
        let f = living(lua, |l, _| {
            town(l, |t, s| {
                t.fresh(s);
                let k = named(t.list.works.iter().map(|w| &w.name), &kind, "building")?;
                Ok(t.fits(s, k, flat(p), yaw.unwrap_or(0.0)))
            })
        })?;
        let t = lua.create_table()?;
        (t.set("ok", f.ok())?, t.set("why", &f.why[..])?, t.set("yaw", f.yaw)?, t.set("cost", f.money)?);
        t.set("pos", living(lua, |_, w| Ok(V3(Vec3::new(f.at.x, w.ground(f.at.x, f.at.y), f.at.y))))?)?;
        Ok(t)
    });
    m.add_method("build", |lua, _, (kind, p, yaw): (String, V3, Option<f32>)| {
        // Was schon hier nicht geht, muss niemand fragen
        let no = living(lua, |l, w| {
            let follows = l.follows(w);
            town(l, |t, s| {
                if !follows {
                    return Ok(None);
                }
                t.fresh(s);
                let k = named(t.list.works.iter().map(|w| &w.name), &kind, "building")?;
                Ok(Some(t.fits(s, k, flat(p), yaw.unwrap_or(0.0))).filter(|f| !f.ok()).map(|f| f.why))
            })
        })?;
        let wish = || Wish::Build { kind: kind.clone(), at: flat(p).into(), yaw: yaw.unwrap_or(0.0) };
        if no.is_some() || ask(lua, wish)? {
            return Ok((None, no));
        }
        living(lua, |l, _| {
            town(l, |t, s| {
                let k = named(t.list.works.iter().map(|w| &w.name), &kind, "building")?;
                Ok(match t.build(s, k, flat(p), yaw.unwrap_or(0.0)) {
                    Ok(id) => (Some(code(HOUSES, id)), None),
                    Err(e) => (None, Some(e.to_string())),
                })
            })
        })
    });
    // Durchsichtig zeigen, was man bauen will. Ohne Angabe verschwindet es
    m.add_method("ghost", |lua, _, (kind, p, yaw, ok): (Option<String>, Option<V3>, Option<f32>, Option<bool>)| {
        living(lua, |l, _| {
            let Some((kind, p)) = kind.zip(p) else { return Ok(l.ghost = None) };
            let k = town(l, |t, _| named(t.list.works.iter().map(|w| &w.name), &kind, "building"))?;
            Ok(l.ghost = Some(Ghost { kind: k, at: flat(p), yaw: yaw.unwrap_or(0.0), ok: ok.unwrap_or(true) }))
        })
    });
    // Striche und Ringe auf dem Boden, bis zum nächsten Aufruf
    m.add_method("draw", |lua, _, all: Option<Vec<Table>>| {
        let mut out = vec![];
        for t in all.unwrap_or_default() {
            let c = t.get::<Option<V3>>("color")?.map_or([1.0, 0.85, 0.4], |c| c.0.to_array());
            let color = rgba(c, t.get::<Option<f32>>("alpha")?.unwrap_or(1.0));
            if let Some(p) = t.get::<Option<V3>>("pos")? {
                let width = t.get::<Option<f32>>("radius")?.unwrap_or(1.0);
                out.push(PlanLine { a: flat(p).into(), b: flat(p).into(), width, color });
            }
            let width = t.get::<Option<f32>>("width")?.unwrap_or(0.2) * 0.5;
            let line = list(t.get::<Option<Vec<V3>>>("line")?.unwrap_or_default());
            out.extend(line.windows(2).map(|e| PlanLine { a: e[0].into(), b: e[1].into(), width, color }));
        }
        if out.len() > 256 {
            return bad("sim:draw takes at most 256 lines and rings at once");
        }
        living(lua, |l, _| Ok(l.lines = out))
    });
    m.add_method("demolish", |lua, _, id: u64| {
        let (t, row) = crate::sim::decode(id);
        if t != HOUSES {
            return bad("sim:demolish takes a building. For a street use sim:demolish_road(pos)");
        }
        if ask(lua, || Wish::Demolish { id })? {
            return Ok(());
        }
        living(lua, |l, _| town(l, |t, s| t.demolish(s, row).map_err(err)))
    });
    m.add_method("ignite", |lua, _, id: u64| {
        rule(lua, |l, _| {
            let Some((HOUSES, r)) = row(l, id) else { return bad("only buildings can be set on fire") };
            town(l, |t, s| Ok(t.ignite(s, r)))
        })
    });
}
fn list(v: Vec<V3>) -> Vec<Vec2> {
    v.into_iter().map(flat).collect()
}
fn streets<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("road", |lua: &Lua, _, (kind, points, o): (String, Vec<V3>, Option<Table>)| {
        let only = o.map(|o| o.get::<Option<bool>>("try")).transpose()?.flatten().unwrap_or(false);
        let points = list(points);
        if points.len() < 2 {
            return bad("a street needs at least two points");
        }
        let (why, cost, line, done, width) = living(lua, |l, w| {
            let follows = l.follows(w);
            let (way, mut done, width) = town(l, |t, s| {
                let k = named(t.roads.names.iter(), &kind, "road")?;
                let mut way = t.way(s, k, &points);
                let mut done = false;
                if !only && !follows && way.why.is_empty() {
                    match t.road(s, k, &points) {
                        Ok(_) => done = true,
                        Err(e) => way.why = e.to_string(),
                    }
                }
                Ok((way, done, t.roads.kinds[k].width))
            })?;
            if !only && way.why.is_empty() && !done {
                done = l.ask(w, || Wish::Road { kind: kind.clone(), points: spots(&points) });
            }
            let line: Vec<V3> = way.curve.pts.iter().map(|p| V3(Vec3::new(p[0], w.ground(p[0], p[1]), p[1]))).collect();
            Ok((way.why, way.money, line, done, width))
        })?;
        let t = lua.create_table()?;
        (t.set("ok", why.is_empty())?, t.set("why", why)?, t.set("cost", cost)?);
        (t.set("line", line)?, t.set("built", done)?, t.set("width", width)?);
        Ok(t)
    });
    m.add_method("demolish_road", |lua, _, p: V3| {
        if ask(lua, || Wish::DemolishRoad { at: flat(p).into() })? {
            return Ok(true);
        }
        living(lua, |l, _| {
            town(l, |t, s| match t.roads.nearest(flat(p), 8.0) {
                Some(h) => t.demolish_road(s, h.spot.seg).map(|_| true).map_err(err),
                None => Ok(false),
            })
        })
    });
    // Nächste Stelle auf einer Straße: Ort, Richtung, Abstand
    m.add_method("nearest_road", |lua, _, (p, r): (V3, Option<f32>)| {
        let hit = living(lua, |l, w| {
            let h = town(l, |t, _| Ok(t.roads.nearest(flat(p), r.unwrap_or(30.0))))?;
            Ok(h.map(|h| {
                (V3(Vec3::new(h.at.x, w.ground(h.at.x, h.at.y), h.at.y)), V3(Vec3::new(h.dir.x, 0.0, h.dir.y)), h.dist)
            }))
        })?;
        let Some((at, dir, dist)) = hit else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        (t.set("pos", at)?, t.set("dir", dir)?, t.set("dist", dist)?);
        Ok(Value::Table(t))
    });
    m.add_method("zone", |lua, _, (kind, points): (Option<String>, Vec<V3>)| {
        let points = list(points);
        if ask(lua, || Wish::Zone { kind: kind.clone(), area: spots(&points) })? {
            return Ok(Default::default());
        }
        living(lua, |l, _| {
            town(l, |t, s| {
                let k = kind.map(|k| named(t.list.zones.iter().map(|z| &z.0), &k, "zone")).transpose()?;
                Ok(t.mark(s, k, &points))
            })
        })
    });
}
