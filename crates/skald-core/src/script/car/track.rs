//! Runden, Orte auf der Strecke und was `world` und die Ereignisse darüber sagen.
use super::{CarRef, R, V3, info, with};
use glam::{EulerRot, Vec3};
use mlua::{Lua, Table, UserDataFields, Value};

/// Runden und Ort auf der Strecke
pub(super) fn laps<F: UserDataFields<CarRef>>(f: &mut F) {
    info(f, "lap", |v| v.lap.lap);
    info(f, "sector", |v| v.lap.sector + 1);
    info(f, "lap_time", |v| v.lap.time);
    info(f, "best", |v| v.lap.best);
    info(f, "last", |v| v.lap.last);
    info(f, "total", |v| v.lap.total);
    info(f, "wrong_way", |v| v.lap.wrong_way);
    info(f, "across", |v| v.place.map(|p| p.t));
    f.add_field_method_get("along", |lua, t| {
        with(lua, |w| {
            let g = w.garage.as_ref()?;
            let (r, v) = (g.road()?, g.cars.get(&t.0)?);
            // Weit draußen gilt weiter, wo es die Straße verließ. Dass es dort ist, sagt `across`
            Some(r.from_start(v.place.or_else(|| v.lap.seen(r))?.s))
        })
    });
    f.add_field_method_get("off_track", |lua, t| {
        with(lua, |w| {
            let Some((r, v)) = w.garage.as_ref().and_then(|g| Some((g.road()?, g.cars.get(&t.0)?))) else {
                return false;
            };
            let half = v.make.desc.size[1] * 0.5;
            v.place.is_none_or(|p| p.t.abs() > r.at(p.s).half + half + 0.8)
        })
    });
}
/// Was `world` über die Strecke weiß
pub(in crate::script) fn track(lua: &Lua) -> R<Option<Table>> {
    let all = with(lua, |w| {
        let g = w.garage.as_ref()?;
        let r = g.road()?;
        let (name, t) = (g.track.as_ref()?.name.clone(), r.desc.title.clone());
        let pit = r.pit().map(|p| (r.from_start(p.from), p.len, p.speed, r.desc.pit.as_ref().map_or(1, |p| p.stands)));
        let ends = (r.len, r.goal());
        Some((name, t, ends, r.desc.closed, r.sectors(), r.desc.grid.slots, r.corners().len(), pit))
    })?;
    let Some((name, title, (len, goal), closed, sectors, slots, corners, pit)) = all else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("title", if title.is_empty() { name.clone() } else { title })?;
    t.set("name", name)?;
    t.set("length", len)?;
    t.set("goal", goal)?;
    t.set("closed", closed)?;
    t.set("sectors", sectors)?;
    t.set("slots", slots)?;
    t.set("corners", corners)?;
    if let Some((from, len, speed, stands)) = pit {
        let p = lua.create_table()?;
        (p.set("from", from)?, p.set("length", len)?, p.set("speed", speed)?, p.set("stands", stands)?);
        t.set("pit", p)?;
    }
    Ok(Some(t))
}
/// Stelle auf der Straße: Ort, Blickrichtung in Grad, halbe Breite
pub(in crate::script) fn track_at(lua: &Lua, along: f32, across: f32) -> R<(Option<V3>, Option<f32>, Option<f32>)> {
    with(lua, |w| {
        let Some(r) = w.garage.as_ref().and_then(|g| g.road()) else { return (None, None, None) };
        let s = r.wrap(along + r.start);
        let (p, q) = r.pose(s, across);
        (Some(V3(p)), Some(q.to_euler(EulerRot::YXZ).0.to_degrees()), Some(r.at(s).half))
    })
}
/// Felder eines Ereignisses so nennen, wie es in docs/en/cars.md steht
pub(in crate::script) fn describe(kind: &str, t: &Table, by: u32) -> R<()> {
    let value: f32 = t.get("value")?;
    let name: String = t.get("name")?;
    match kind {
        "crash" => {
            let n: Vec<f32> = name.split(' ').filter_map(|x| x.parse().ok()).collect();
            t.set("normal", V3(if n.len() == 3 { Vec3::new(n[0], n[1], n[2]) } else { Vec3::Y }))?;
            t.set("speed", value)?;
            t.set("with", t.get::<Value>("by")?)?;
        }
        "thrown" => t.set("speed", value)?,
        "part" => {
            t.set("speed", value)?;
            t.set("thing", t.get::<Value>("by")?)?;
        }
        "lap" => {
            t.set("time", value)?;
            t.set("best", name == "best")?;
            t.set("lap", by)?;
            t.set("by", Value::Nil)?;
        }
        "sector" => {
            t.set("time", value)?;
            t.set("gap", name.parse::<f32>().ok())?;
            t.set("sector", by)?;
            t.set("by", Value::Nil)?;
        }
        _ => {}
    }
    Ok(())
}
