//! `world:rays(…)`: viele Sehstrahlen in einem Aufruf. Die Antwort sind Spalten, das ist schneller als hundert Tabellen.
use super::{ends, sight};
use crate::{
    assets::Height,
    phys::Beam,
    script::{
        R,
        access::{V3, with},
        entity::handle,
        error::bad,
    },
    world::is_plant,
};
use glam::Vec3;
use mlua::{FromLua, Lua, Table, Value};

/// Wer unendlich weit schaut und nichts trifft, bekommt einen Ort in dieser Entfernung: Unendlich mal 0 ist keine Zahl
const END: f32 = 1e5;
/// Mehr auf einmal ist ein Versehen
const MOST: usize = 100_000;

pub(super) fn rays(lua: &Lua, (from, to, max, o): (Value, Vec<V3>, Option<f32>, Option<Table>)) -> R<Table> {
    let starts: Vec<V3> = match from {
        Value::Table(t) => t.sequence_values().collect::<R<_>>()?,
        v => vec![V3::from_lua(v, lua)?],
    };
    if to.len() > MOST {
        return bad(format!("world:rays takes at most {MOST} rays, there are {}", to.len()));
    }
    if starts.len() != 1 && starts.len() != to.len() {
        return bad(format!(
            "world:rays: {} starts do not fit {} directions, give one or as many",
            starts.len(),
            to.len()
        ));
    }
    let o = o.map(|t| ends(lua, &t, &[])).transpose()?;
    let take = |k: &str| -> R<Value> {
        let Some(t) = &o else { return Ok(Value::Nil) };
        let v = t.get(k)?;
        t.set(k, Value::Nil)?;
        Ok(v)
    };
    let points = matches!(take("points")?, Value::Boolean(true));
    let radius = Option::<f32>::from_lua(take("radius")?, lua)?.unwrap_or(0.0);
    let (sight, soil) = sight(o.clone())?;
    if max.is_none() && !points {
        return bad("world:rays needs how far to look, or { points = true } to look from the start to each point");
    }
    let beam = |(k, t): (usize, &V3)| {
        let from = starts[if starts.len() == 1 { 0 } else { k }].0;
        let way = if points { t.0 - from } else { t.0 };
        let max = if points { way.length().min(max.unwrap_or(f32::MAX)) } else { max.unwrap_or(0.0) };
        Beam { from, dir: way.normalize_or_zero(), max }
    };
    let all: Vec<Beam> = to.iter().enumerate().map(beam).collect();
    let flat = with(lua, |w| w.is_flat())?;
    if flat {
        return bad("world:rays only works in 3D, use world:ray in a scene with a [canvas]");
    }
    let hits = with(lua, |w| {
        let ground = w.height.as_deref().unwrap_or(Height::flat());
        w.phys.looks(&all, radius, Some(ground).filter(|_| soil), &sight)
    })?;
    let n = hits.len();
    let new = || lua.create_table_with_capacity(n, 0);
    let (dist, pos, normal, entity) = (new()?, new()?, new()?, lua.create_table()?);
    let mut free = 0;
    for (k, (h, b)) in hits.iter().zip(&all).enumerate() {
        let (d, p, up) = match h {
            Some(h) => (h.dist, h.pos, h.normal),
            None => (b.max, b.from + b.dir * b.max.min(END), Vec3::ZERO),
        };
        (dist.raw_push(d)?, pos.raw_push(V3(p))?, normal.raw_push(V3(up))?);
        match h {
            Some(h) if h.entity != 0 && !is_plant(h.entity) => entity.raw_set(k + 1, handle(lua, h.entity)?)?,
            Some(_) => {}
            None => free += 1,
        }
    }
    let t = lua.create_table()?;
    (t.set("dist", dist)?, t.set("pos", pos)?, t.set("normal", normal)?, t.set("entity", entity)?);
    t.set("free", free)?;
    Ok(t)
}
