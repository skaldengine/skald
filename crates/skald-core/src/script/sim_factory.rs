//! `sim` für eine Fabrik: Teile, Linien, Rezepte und Mengen je Minute. Bauen, kopieren und zurücknehmen heißen wie in
//! einer Stadt, siehe `sim_build` und `sim_plan`.
use super::{
    R,
    access::V3,
    error::{bad, err},
    sim::{SimU, living, obey, row},
    sim_build::{flat, list, named, town},
    sim_net::{ask, spots},
};
use crate::sim::{Ghost, Living, code};
use glam::Vec2;
use mlua::{Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods};
use skald_sim::{Deed, Done, Factory, factory::Trial, rule::Stage, share::Wish, town::Piece};

const NONE: &str = "this simulation has no factory: it needs at least one [part.…]";

/// `None` = die Simulation ist keine Fabrik
pub(super) fn plant<T>(l: &mut Living, f: impl FnOnce(&mut Factory, &mut Stage) -> R<T>) -> R<Option<T>> {
    let s = &mut l.sim;
    s.factory.as_mut().map(|p| f(p, &mut s.stage)).transpose()
}
fn need<T>(l: &mut Living, f: impl FnOnce(&mut Factory, &mut Stage) -> R<T>) -> R<T> {
    plant(l, f)?.map_or_else(|| bad(NONE), Ok)
}
pub(super) fn kind(f: &Factory, n: &str) -> R<usize> {
    named(f.list.parts.iter().map(|p| &p.name), n, "part")
}
/// Lässt sich hier überhaupt bauen und zurücknehmen?
pub(super) fn builds(l: &mut Living) -> R<()> {
    if l.sim.factory.is_some() { Ok(()) } else { town(l, |_, _| Ok(())) }
}
/// Antwort auf `fits`, für Häuser wie für Teile
pub(super) struct Fitted {
    pub why: String,
    pub at: Vec2,
    pub yaw: f32,
    pub money: f32,
}
pub(super) fn fitted(l: &mut Living, n: &str, at: Vec2, yaw: f32) -> R<Fitted> {
    let part = plant(l, |f, s| {
        f.fresh(s);
        let t = f.fits(s, kind(f, n)?, at, yaw);
        Ok(Fitted { why: t.why, at: t.at, yaw: t.yaw, money: t.money })
    })?;
    if let Some(p) = part {
        return Ok(p);
    }
    town(l, |t, s| {
        t.fresh(s);
        let k = named(t.list.works.iter().map(|w| &w.name), n, "building")?;
        let f = t.fits(s, k, at, yaw);
        Ok(Fitted { why: f.why, at: f.at, yaw: f.yaw, money: f.money })
    })
}
pub(super) fn fields<F: UserDataFields<SimU>>(f: &mut F) {
    f.add_field_method_get("factory", |lua, _| living(lua, |l, _| Ok(l.sim.factory.is_some())));
    f.add_field_method_get("parts", |lua, _| {
        living(lua, |l, _| need(l, |f, _| Ok(f.list.parts.iter().map(|p| p.name.clone()).collect::<Vec<_>>())))
    });
    f.add_field_method_get("cell", |lua, _| living(lua, |l, _| need(l, |f, _| Ok(f.grid.g.cell))));
}
pub(super) fn methods<M: UserDataMethods<SimU>>(m: &mut M) {
    // Bänder, Rohre, Schienen, Masten: eine Linie durch diese Punkte
    m.add_method("run", |lua, _, (n, points, o): (String, Vec<V3>, Option<Table>)| {
        let on = |n: &str| -> R<bool> {
            Ok(o.as_ref().map(|o| o.get::<Option<bool>>(n)).transpose()?.flatten().unwrap_or(false))
        };
        let (only, show, points) = (on("try")?, on("show")?, list(points));
        let (t, why, done) = living(lua, |l, w| {
            let t = need(l, |f, s| {
                f.fresh(s);
                Ok(f.try_run(s, kind(f, &n)?, &points))
            })?;
            if show {
                preview(l, &t);
            }
            let (mut why, mut done) = (t.why.clone(), false);
            if !only && why.is_empty() {
                let wish = Wish::Road { kind: n.clone(), points: spots(&points) };
                done = l.ask(w, || wish.clone());
                if !done {
                    match l.sim.obey(Deed::Wish(wish)) {
                        Ok(_) => done = true,
                        Err(e) => why = e.to_string(),
                    }
                }
            }
            Ok((t, why, done))
        })?;
        told(lua, &t, why, done)
    });
    // Alles in dieser Fläche abreißen
    m.add_method("clear", |lua, _, points: Vec<V3>| {
        let area = spots(&list(points));
        if ask(lua, || Wish::Zone { kind: None, area: area.clone() })? {
            return Ok(0);
        }
        living(lua, |l, _| {
            need(l, |_, _| Ok(()))?;
            let done = obey(l, Deed::Wish(Wish::Zone { kind: None, area }))?;
            Ok(if let Done::Many(n) = done { n } else { 0 })
        })
    });
    // Was auf diesem Feld steht
    m.add_method("at", |lua, _, p: V3| {
        living(lua, |l, _| {
            need(l, |f, s| {
                f.fresh(s);
                Ok(f.find(s, flat(p)).map(|(t, r)| code(t, s.tables[t].id(r))))
            })
        })
    });
    // Rezept und Ware einstellen: { recipe = "gear" }, { only = "iron" }, "" nimmt es weg
    m.add_method("tune", |lua, _, (id, o): (u64, Table)| {
        let (recipe, only): (Option<String>, Option<String>) = (o.get("recipe")?, o.get("only")?);
        let wish = Wish::Tune { id, recipe, only };
        if ask(lua, || wish.clone())? {
            return Ok((true, None));
        }
        living(lua, |l, _| {
            need(l, |_, _| Ok(()))?;
            let done = l.sim.obey(Deed::Wish(wish));
            Ok(done.map_or_else(|e| (false, Some(e.to_string())), |_| (true, None)))
        })
    });
    // Je Ware: was in der Minute entsteht und verbraucht wird, was ginge und was gebraucht würde
    m.add_method("rates", |lua, _, ()| {
        let all = living(lua, |l, _| {
            need(l, |f, s| {
                let one = |(g, n): (usize, &String)| {
                    let b = &f.books;
                    (n.clone(), f.rate(s, g), b.made[g] + b.bought[g], b.sold[g])
                };
                Ok(f.list.goods.iter().enumerate().map(one).collect::<Vec<_>>())
            })
        })?;
        let out = lua.create_table()?;
        for (n, r, made, sold) in all {
            let t = lua.create_table()?;
            (t.set("made", r.made)?, t.set("used", r.used)?, t.set("could", r.could)?, t.set("needs", r.needs)?);
            (t.set("all", made)?, t.set("sold", sold)?);
            out.set(n, t)?;
        }
        Ok(out)
    });
}
/// Beschreibung einer Art, für Menüs. `None`: keine Fabrik
pub(super) fn about(lua: &Lua, n: &str) -> R<Option<Table>> {
    let part = living(lua, |l, _| plant(l, |f, _| Ok(f.list.parts[kind(f, n)?].desc.clone())))?;
    let Some(d) = part else { return Ok(None) };
    let t = lua.create_table()?;
    let cost = lua.create_table()?;
    cost.set("money", d.cost)?;
    (t.set("is", format!("{:?}", d.is).to_lowercase())?, t.set("cost", cost)?, t.set("size", d.size.to_vec())?);
    (t.set("line", d.is.is_line())?, t.set("reach", d.far())?, t.set("around", d.around)?);
    (t.set("speed", d.speed)?, t.set("seconds", d.seconds)?, t.set("holds", d.holds)?);
    (t.set("power", d.power)?, t.set("gives", d.gives)?, t.set("recipes", d.recipes)?);
    (t.set("sells", lua.to_value(&d.sells)?)?, t.set("buys", lua.to_value(&d.buys)?)?);
    t.set("color", d.color.to_vec())?;
    Ok(Some(t))
}
/// Welches Teil ist das? `None`: keines einer Fabrik
pub(super) fn name(l: &Living, id: u64) -> Option<String> {
    let (t, r) = row(l, id)?;
    let f = l.sim.factory.as_ref()?;
    (1..=skald_sim::factory::NAMES.len()).contains(&t).then(|| f.part(&l.sim.stage, t, r).name.clone())
}
/// Einfügen in eine Fabrik: erst zeigen, dann tun
pub(super) fn paste(lua: &Lua, piece: Piece, (at, yaw): (Vec2, f32), (only, show): (bool, bool)) -> R<Table> {
    let (t, why, done) = living(lua, |l, w| {
        let t = need(l, |f, s| {
            f.fresh(s);
            f.try_paste(s, &piece, at, yaw).map_err(err)
        })?;
        if show {
            preview(l, &t);
        }
        let (mut why, mut done) = (t.why.clone(), false);
        if !only && why.is_empty() {
            let wish = Wish::Paste { piece, at: at.into(), yaw };
            done = l.ask(w, || wish.clone());
            if !done {
                match l.sim.obey(Deed::Wish(wish)) {
                    Ok(_) => done = true,
                    Err(e) => why = e.to_string(),
                }
            }
        }
        Ok((t, why, done))
    })?;
    told(lua, &t, why, done)
}
fn told(lua: &Lua, t: &Trial, why: String, done: bool) -> R<Table> {
    let (out, fits) = (lua.create_table()?, t.fits());
    (out.set("ok", why.is_empty())?, out.set("why", why)?, out.set("built", done)?);
    (out.set("cost", t.money)?, out.set("upkeep", 0)?, out.set("goods", lua.create_table()?)?);
    (out.set("fits", fits.0)?, out.set("all", fits.1)?);
    Ok(out)
}
/// Alles durchsichtig: grün, was passt, und rot, wenn es so nicht geht
fn preview(l: &mut Living, t: &Trial) {
    let one = |f: &skald_sim::factory::Fit| Ghost { kind: f.kind, at: f.at, yaw: f.yaw, ok: t.ok() && f.ok() };
    (l.ghosts, l.ghost_lines) = (t.parts.iter().map(one).collect(), vec![]);
}
