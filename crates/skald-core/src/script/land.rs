//! Landschaft im Skript: Straßen und Flüsse als Linien, Böden, Gegenden, Pflanzen.
use super::{
    R,
    access::{V3, attempt, with},
    error::bad,
    world::WorldU,
};
use crate::{land::Country, world::World};
use glam::{Vec2, Vec3Swizzles};
use mlua::{Lua, Table, UserData, UserDataFields, UserDataMethods};
use skald_land::Line;
use std::sync::Arc;

/// Eine Linie des Landes, gefunden über ihren Namen
pub(super) struct SplineU {
    country: Arc<Country>,
    at: usize,
}
impl SplineU {
    fn line(&self) -> &Line {
        &self.country.land.lines[self.at]
    }
}
fn country(w: &World) -> R<Arc<Country>> {
    let Some(s) = &w.scape else { return bad("this scene has no land = \"…\"") };
    Ok(s.country.clone())
}
pub(super) fn places<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("spline", |lua, _, n: String| {
        let country = attempt(lua, |w| country(w))?;
        let lines = &country.land.lines;
        match lines.iter().position(|l| l.name == n) {
            Some(at) => Ok(SplineU { country, at }),
            None => {
                let all: Vec<&str> = lines.iter().map(|l| l.name.as_str()).collect();
                bad(format!("the land has no spline or river called '{n}'. Available: {}", all.join(", ")))
            }
        }
    });
    m.add_method("ground_kind", |lua, _, (x, z): (f32, f32)| {
        attempt(lua, |w| Ok(country(w)?.land.kind_on(Vec2::new(x, z), w.dug().map(|d| &**d)).to_string()))
    });
    m.add_method("region", |lua, _, at: V3| {
        attempt(lua, |w| {
            let names = |s: &crate::world::Scape| s.names(at.0).iter().map(|n| n.to_string()).collect::<Vec<_>>();
            w.scape.as_ref().map_or_else(|| bad("this scene has no land = \"…\""), |s| Ok(names(s)))
        })
    });
    m.add_method("plants", |lua, _, (at, radius): (V3, f32)| {
        if radius > 100.0 {
            return bad("world:plants looks at most 100 m far");
        }
        let (c, gone) = attempt(lua, |w| Ok((country(w)?, w.scape.as_ref().map(|s| s.gone.clone()))))?;
        let p = at.0.xz();
        let mut all = c.flora.plants(&c.land, p - radius, p + radius, 0.0, &gone.unwrap_or_default());
        all.retain(|q| q.pos.xz().distance(p) <= radius);
        all.sort_by(|a, b| a.pos.xz().distance(p).total_cmp(&b.pos.xz().distance(p)).then(a.id.cmp(&b.id)));
        let one = |q: skald_land::Plant| {
            let t = lua.create_table()?;
            // Als Text: Eine Zahl in Luau ist zu klein für alle Stellen
            (t.set("id", q.id.to_string())?, t.set("pos", V3(q.pos))?, t.set("scale", q.scale)?);
            t.set("name", c.flora.kinds[q.kind as usize].desc.name.as_str())?;
            Ok(t)
        };
        all.into_iter().map(one).collect::<R<Vec<Table>>>()
    });
    m.add_method("cut_plant", |lua, _, id: String| {
        let Ok(id) = id.parse() else { return bad("world:cut_plant wants the id from world:plants") };
        with(lua, |w| w.cut_plant(id))
    });
}
/// `world:fell_plant(id, push)`: umwerfen statt wegnehmen
pub(super) fn fell<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("fell_plant", |lua, _, (id, push): (String, Option<V3>)| {
        let Ok(id) = id.parse() else { return bad("world:fell_plant wants the id from world:plants") };
        with(lua, |w| w.topple(id, push.map_or(glam::Vec3::X, |p| p.0)))
    });
}
fn spot(lua: &Lua, p: skald_land::Spot) -> R<Table> {
    let t = lua.create_table()?;
    (t.set("pos", V3(p.pos))?, t.set("dir", V3(p.dir))?, t.set("right", V3(p.right))?, t.set("up", V3(p.up))?);
    (t.set("width", p.width)?, t.set("bank", p.bank)?, t.set("curve", p.curve)?, t.set("grade", p.grade)?);
    Ok(t)
}
impl UserData for SplineU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("name", |_, s| Ok(s.line().name.clone()));
        f.add_field_method_get("kind", |_, s| Ok(s.line().kind.word()));
        f.add_field_method_get("length", |_, s| Ok(s.line().way.length()));
        f.add_field_method_get("closed", |_, s| Ok(s.line().way.closed()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("at", |lua, s, at: f32| spot(lua, s.line().way.at(at)));
        // Mit der letzten Stelle bleibt die Suche auf derselben Strecke. Dritter Wert: Abstand von der Mitte
        m.add_method("nearest", |_, s, (p, last): (V3, Option<f32>)| {
            let (way, p) = (&s.line().way, p.0.xz());
            let n = last.map_or_else(|| way.nearest(p), |l| way.follow(p, l));
            Ok((n.s, n.side, n.away))
        });
    }
}
