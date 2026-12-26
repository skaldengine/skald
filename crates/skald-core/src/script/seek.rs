use super::{
    R,
    access::{V3, amount, attempt, with},
    entity::Ent,
    error::bad,
    nav::{agent, mesh},
};
use crate::ai::{Found, Seek, Test};
use glam::Vec3;
use mlua::{Lua, Table, Value};

pub(super) fn seek(lua: &Lua, t: Table) -> R<Vec<Table>> {
    let opt = |k: &str| t.get::<Option<V3>>(k);
    let Some(center) = opt("at")? else { return bad("nav:seek needs `at`, the place to look around") };
    let name: Option<String> = t.get("agent")?;
    let tests = tests(lua, &t)?;
    let labels: Vec<String> = tests.iter().map(|t| t.0.clone()).collect();
    let pts: Option<Vec<V3>> = t.get("points")?;
    let mut s = Seek {
        center: center.0,
        radius: t.get::<Option<f32>>("radius")?.unwrap_or(12.0).min(60.0),
        step: t.get::<Option<f32>>("step")?.unwrap_or(1.6).clamp(0.3, 60.0),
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
    let one = |f: Found| {
        let r = lua.create_table()?;
        (r.set("pos", V3(f.at))?, r.set("score", f.score)?);
        let n = lua.create_table()?;
        labels.iter().zip(&f.notes).try_for_each(|(k, v)| n.set(k.as_str(), *v))?;
        r.set("notes", n)?;
        Ok(r)
    };
    found.into_iter().map(one).collect()
}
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
        let num = |i: usize, or: f32| -> R<f32> {
            match get(i)? {
                Value::Nil => Ok(or),
                v => match amount(&v) {
                    Some(x) => Ok(x as f32),
                    None => bad(format!("nav:seek: '{k}' needs a number in place {i}, not a {}", v.type_name())),
                },
            }
        };
        let own = amount(&v).unwrap_or(1.0) as f32;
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
