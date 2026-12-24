//! `sim`: vorher zeigen, was man bauen will, und ganze Stücke der Stadt kopieren und einfügen.
use super::{
    R,
    access::V3,
    error::err,
    sim::{SimU, living},
    sim_build::{flat, list, named, town},
    sim_factory,
};
use crate::sim::{Ghost, Living};
use mlua::{LuaSerdeExt, Table, UserDataMethods, Value};
use skald_render::{PlanLine, rgba};
use skald_sim::{
    Deed,
    share::Wish,
    town::{Piece, Trial},
};

/// So viele Striche zeigen die Straßen der Vorschau höchstens
const LINES: usize = 200;

pub(super) fn methods<M: UserDataMethods<SimU>>(m: &mut M) {
    // Durchsichtig zeigen, was man bauen will. Ohne Angabe verschwindet es
    m.add_method("ghost", |lua, _, (kind, p, yaw, ok): (Option<String>, Option<V3>, Option<f32>, Option<bool>)| {
        living(lua, |l, _| {
            (l.ghosts, l.ghost_lines) = (vec![], vec![]);
            let Some((kind, p)) = kind.zip(p) else { return Ok(()) };
            let k = match sim_factory::plant(l, |f, _| sim_factory::kind(f, &kind))? {
                Some(k) => k,
                None => town(l, |t, _| named(t.list.works.iter().map(|w| &w.name), &kind, "building"))?,
            };
            l.ghosts.push(Ghost { kind: k, at: flat(p), yaw: yaw.unwrap_or(0.0), ok: ok.unwrap_or(true) });
            Ok(())
        })
    });
    m.add_method("copy", |lua, _, points: Vec<V3>| {
        let area = list(points);
        let p = living(lua, |l, _| match sim_factory::plant(l, |f, s| Ok(f.copy(s, &area)))? {
            Some(p) => Ok(p),
            None => town(l, |t, s| Ok(t.copy(s, &area))),
        })?;
        lua.to_value(&p)
    });
    m.add_method("paste", |lua, _, (piece, p, yaw, o): (Value, V3, Option<f32>, Option<Table>)| {
        let on = |n: &str| -> R<bool> {
            Ok(o.as_ref().map(|o| o.get::<Option<bool>>(n)).transpose()?.flatten().unwrap_or(false))
        };
        let (only, show) = (on("try")?, on("show")?);
        let piece: Piece = lua.from_value(piece)?;
        let (at, yaw) = (flat(p), yaw.unwrap_or(0.0));
        if living(lua, |l, _| Ok(l.sim.factory.is_some()))? {
            return sim_factory::paste(lua, piece, (at, yaw), (only, show));
        }
        let (t, why, done, goods) = living(lua, |l, w| {
            let (t, goods) = town(l, |t, s| {
                t.fresh(s);
                let new = t.try_paste(s, &piece, at, yaw).map_err(err)?;
                let goods: Vec<_> = new.goods.iter().map(|(g, n)| (t.list.goods[*g].clone(), *n)).collect();
                Ok((new, goods))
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
            Ok((t, why, done, goods))
        })?;
        let (out, need, fits) = (lua.create_table()?, lua.create_table()?, t.fits());
        goods.into_iter().try_for_each(|(g, n)| need.set(g, n))?;
        (out.set("ok", why.is_empty())?, out.set("why", why)?, out.set("built", done)?);
        (out.set("cost", t.money)?, out.set("upkeep", t.upkeep)?, out.set("goods", need)?);
        (out.set("fits", fits.0)?, out.set("all", fits.1)?);
        Ok(out)
    });
}
/// Häuser durchsichtig, Straßen als Striche. Grün ist, was passt, und alles rot, wenn es so nicht geht
fn preview(l: &mut Living, t: &Trial) {
    let good = |why: &str| t.ok() && why.is_empty();
    l.ghosts = t.houses.iter().map(|f| Ghost { kind: f.kind, at: f.at, yaw: f.yaw, ok: good(&f.why) }).collect();
    let all: usize = t.roads.iter().map(|r| r.1.curve.pts.len()).sum();
    let step = (all / LINES + 1).max(2);
    let kinds = l.sim.town.as_ref().map(|t| &t.roads.kinds[..]).unwrap_or_default();
    let mut out = vec![];
    for (k, w) in &t.roads {
        let color = if good(&w.why) { rgba([0.4, 1.0, 0.5], 0.7) } else { rgba([1.0, 0.3, 0.2], 0.7) };
        let width = kinds.get(*k).map_or(2.0, |d| d.width * 0.5);
        let last = w.curve.pts.last().copied();
        let some: Vec<[f32; 2]> = w.curve.pts.iter().copied().step_by(step).chain(last).collect();
        out.extend(some.windows(2).map(|e| PlanLine { a: e[0], b: e[1], width, color }));
    }
    // Jeder Strich kostet an jedem Bildpunkt darunter
    out.truncate(LINES);
    l.ghost_lines = out;
}
