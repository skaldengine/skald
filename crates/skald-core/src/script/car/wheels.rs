//! `car.wheels`: was jeder Reifen gerade trägt, rutscht und berührt.
use super::{
    super::{
        R,
        access::{V3, attempt},
        error::bad,
    },
    CarRef,
};
use mlua::{Lua, Table};

pub(super) fn wheels(lua: &Lua, t: &CarRef) -> R<Table> {
    let all = attempt(lua, |w| {
        let Some(g) = &w.garage else { return bad("the car no longer exists") };
        let Some(v) = g.cars.get(&t.0) else { return bad("the car no longer exists") };
        let name = |o: &skald_drive::car::WheelOut| o.touching.then(|| g.surfaces.name(o.surface).to_string());
        Ok([0, 1, 2, 3].map(|i| {
            let (o, s, a) = (v.car.out.wheels[i], v.car.s.wheels[i], v.make.desc.axle(i));
            let share = (s.travel + a.travel[1]) / (a.travel[0] + a.travel[1]).max(0.01);
            (o, s, share.clamp(0.0, 1.0), name(&o), v.car.wheel_pose(i, false).0)
        }))
    })?;
    let list = lua.create_table()?;
    for (o, s, travel, surface, pos) in all {
        let r = lua.create_table()?;
        let force = [
            ("load", o.load),
            ("slip", o.slip),
            ("slide", o.slide),
            ("angle", o.angle),
            ("wet", o.wet),
            ("float", o.float),
        ];
        let heat = [("heat", s.heat.core), ("skin", s.heat.skin), ("wear", s.heat.wear), ("flat", s.flat)];
        for (k, v) in force.into_iter().chain(heat).chain([("travel", travel), ("spin", s.spin), ("kick", o.kick)]) {
            r.set(k, v)?;
        }
        r.set("surface", surface)?;
        r.set("touching", o.touching)?;
        r.set("pos", V3(pos))?;
        list.push(r)?;
    }
    Ok(list)
}
