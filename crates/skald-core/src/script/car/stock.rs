//! Reifen, Benzin und Boxenstopps eines Autos.
use super::{
    super::{
        R,
        access::{V3, attempt},
        error::bad,
    },
    CarRef, change, info, see, unit, value,
};
use crate::world::World;
use mlua::{Lua, Table, UserDataFields, UserDataMethods, Value};
use skald_drive::pilot::Stop;

/// 0 bis `most`, auch wenn aus dem Skript keine Zahl kommt
fn amount(x: f32, most: f32) -> f32 {
    if x.is_nan() { 0.0 } else { x.clamp(0.0, most) }
}
pub(super) fn fields<F: UserDataFields<CarRef>>(f: &mut F) {
    info(f, "tank", |v| v.make.desc.tank);
    value(f, "fuel", |v| v.car.s.fuel, |v, x: f32| v.car.s.fuel = amount(x, v.make.desc.tank));
    value(f, "thirst", |v| v.car.thirst, |v, x: f32| v.car.thirst = amount(x, 1000.0));
    value(
        f,
        "limiter",
        |v| (v.car.cap < f32::MAX).then_some(v.car.cap),
        |v, x: Option<f32>| v.car.cap = x.map_or(f32::MAX, |x| x.max(1.0)),
    );
    info(f, "rider", |v| V3(v.car.rider()));
    // Tempo der Ketten links und rechts, nil bei Rädern
    info(f, "belts", |v| {
        let r = v.make.desc.front.radius;
        v.make.desc.belts.as_ref().map(|_| [0, 1].map(|i| v.car.s.wheels[i].spin * r).to_vec())
    });
    info(f, "tyres", |v| v.tyres.to_vec());
    // Die, mit denen das Auto gebaut wird
    info(f, "make_tyres", |v| vec![v.make.desc.front.tyre.clone(), v.make.desc.rear.tyre.clone()]);
    f.add_field_method_get("in_pit", |lua, t| {
        attempt(lua, |w| {
            let Some(g) = &w.garage else { return bad("the car no longer exists") };
            let Some(v) = g.cars.get(&t.0) else { return bad("the car no longer exists") };
            Ok(g.road().zip(v.place).is_some_and(|(r, p)| r.in_pit(p)))
        })
    });
    // Was der Fahrer an der Box gerade tut
    info(f, "stopping", |v| {
        let s = v.driver.as_ref()?.pilot.stop?;
        Some(if s.go {
            "out"
        } else if s.there {
            "there"
        } else {
            "in"
        })
    });
}
pub(super) fn methods<M: UserDataMethods<CarRef>>(m: &mut M) {
    m.add_method("fit", |lua, t, x: Value| fit(lua, t, x));
    m.add_method("puncture", |lua, t, (wheel, seconds): (usize, Option<f32>)| {
        if !(1..=4).contains(&wheel) {
            return bad("car:puncture wants the number of a wheel, 1 to 4");
        }
        change(lua, t, |v| v.car.puncture(wheel - 1, seconds.unwrap_or(1.0)))
    });
    // Fahrer an den Stand `k` schicken, 1 = der erste
    m.add_method("pit", |lua, t, k: u32| {
        attempt(lua, |w: &mut World| {
            if !w.garage.as_ref().and_then(|g| g.road()).is_some_and(|r| r.desc.pit.is_some()) {
                return bad("the track has no [pit]");
            }
            let Some(d) = w.car_mut(t.0).and_then(|v| v.driver.as_mut()) else {
                return bad("car:pit needs a car with a driver");
            };
            d.pilot.stop = Some(Stop { stand: k.max(1) - 1, ..Default::default() });
            Ok(())
        })
    });
    m.add_method("leave_pit", |lua, t, ()| {
        change(lua, t, |v| {
            if let Some(s) = v.driver.as_mut().and_then(|d| d.pilot.stop.as_mut()) {
                s.go = true;
            }
        })
    });
    m.add_method("mend", |lua, t, share: Option<f32>| change(lua, t, |v| v.damage *= 1.0 - unit(share.unwrap_or(1.0))));
}
/// Neue Reifen: ein Name für alle vier, `{ front = …, rear = … }`, oder nichts für dieselben noch einmal
fn fit(lua: &Lua, t: &CarRef, x: Value) -> R<()> {
    let now = see(lua, t, |v| v.tyres.clone())?;
    let names: [Option<String>; 2] = match x {
        Value::Nil => now.map(Some),
        Value::String(s) => {
            let s = s.to_str()?.to_string();
            [Some(s.clone()), Some(s)]
        }
        Value::Table(o) => axles(&o)?,
        _ => return bad("car:fit wants the name of a tyre or { front = …, rear = … }"),
    };
    attempt(lua, |w| {
        let Some(v) = w.car_mut(t.0) else { return bad("the car no longer exists") };
        for (a, name) in names.into_iter().enumerate() {
            let Some(name) = name else { continue };
            match v.make.tyre(&name) {
                Ok(d) => v.car.fit(a, &d),
                Err(e) => return bad(format!("{e:#}")),
            }
            v.tyres[a] = name;
        }
        Ok(())
    })
}
fn axles(o: &Table) -> R<[Option<String>; 2]> {
    Ok([o.get("front")?, o.get("rear")?])
}
