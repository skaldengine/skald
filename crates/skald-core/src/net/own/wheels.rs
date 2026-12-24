//! Ein Auto: sein Stand beim Server und wie es hier nach derselben Eingabe dastand. Alles, was sein nächster Schritt
//! braucht, passt in etwa 150 Bytes.
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use skald_drive::{
    Pedals, State,
    car::{Out, Wheel},
    tyre::Heat,
};
use skald_net::bits::{Bad, Got, Reader, Writer};

/// Schneller und weiter weg ist kein Auto
const WILD: [f32; 2] = [2e6, 2e3];
/// Ohne Begrenzer
const FREE: f32 = 1e4;

#[derive(Clone, Debug)]
pub struct Pin {
    s: State,
    held: bool,
    auto: bool,
    cap: f32,
    draft: f32,
    damage: f32,
}
fn some(w: &mut Writer, v: f32) {
    w.bit(v != 0.0);
    if v != 0.0 {
        w.rough(v);
    }
}
fn any(r: &mut Reader) -> Got<f32> {
    if r.bit()? { r.rough() } else { Ok(0.0) }
}
fn vec(r: &mut Reader) -> Got<Vec3> {
    Ok(Vec3::new(r.rough()?, r.rough()?, r.rough()?))
}
fn write_wheel(w: &mut Writer, a: &Wheel) {
    for v in [a.travel, a.rate, a.spin, a.bend.x, a.bend.y, a.steer, a.heat.wear] {
        some(w, v);
    }
    w.rough(a.heat.skin);
    w.rough(a.heat.core);
    some(w, 1.0 - a.abs);
    some(w, a.flat);
    some(w, a.leak);
}
fn read_wheel(r: &mut Reader) -> Got<Wheel> {
    let (travel, rate, spin) = (any(r)?, any(r)?, any(r)?);
    let bend = Vec2::new(any(r)?, any(r)?);
    let (steer, wear, skin, core) = (any(r)?, any(r)?, r.rough()?, r.rough()?);
    let (abs, flat, leak) = (1.0 - any(r)?, any(r)?, any(r)?);
    Ok(Wheel { travel, rate, spin, turn: 0.0, bend, heat: Heat { skin, core, wear }, abs, steer, flat, leak })
}
impl Pin {
    /// Nur wer je Eingabe fährt, lässt sich voraussehen
    pub fn of(w: &World, ent: u32) -> Option<Self> {
        let v = w.car(ent).filter(|v| v.ahead.is_some())?;
        let (s, cap) = (v.car.s.clone(), v.car.cap);
        Some(Self { s, held: v.held, auto: v.car.auto, cap, draft: v.draft, damage: v.damage })
    }
    pub fn write(&self, w: &mut Writer) {
        let s = &self.s;
        s.pos.as_vec3().to_array().iter().for_each(|v| w.float(*v));
        s.rot.to_array().iter().for_each(|v| w.rough(*v));
        s.vel.to_array().iter().chain(&s.spin.to_array()).for_each(|v| w.rough(*v));
        s.wheels.iter().for_each(|a| write_wheel(w, a));
        w.rough(s.engine);
        for v in [s.boost, s.shift, s.since, s.hold, s.push, s.steer, 1.0 - s.traction, s.air, s.fuel, s.lean] {
            some(w, v);
        }
        s.body.to_array().iter().for_each(|v| some(w, *v));
        w.signed(s.gear);
        w.signed(s.next);
        for b in [s.cut, s.down, self.held, self.auto, self.cap < FREE] {
            w.bit(b);
        }
        if self.cap < FREE {
            w.rough(self.cap);
        }
        some(w, self.draft);
        some(w, self.damage);
    }
    pub fn read(r: &mut Reader) -> Got<Self> {
        let pos = Vec3::new(r.float()?, r.float()?, r.float()?);
        let rot = Quat::from_xyzw(r.rough()?, r.rough()?, r.rough()?, r.rough()?);
        let (vel, spin) = (vec(r)?, vec(r)?);
        if pos.abs().max_element() > WILD[0] || vel.length() > WILD[1] || !(0.5..1.5).contains(&rot.length()) {
            return Err(Bad("a car"));
        }
        let wheels = [read_wheel(r)?, read_wheel(r)?, read_wheel(r)?, read_wheel(r)?];
        let engine = r.rough()?;
        let (boost, shift, since, hold, push) = (any(r)?, any(r)?, any(r)?, any(r)?, any(r)?);
        let (steer, traction, air, fuel, lean) = (any(r)?, 1.0 - any(r)?, any(r)?, any(r)?, any(r)?);
        let body = Vec3::new(any(r)?, any(r)?, any(r)?);
        let (gear, next) = (r.signed()?, r.signed()?);
        let (cut, down, held, auto, capped) = (r.bit()?, r.bit()?, r.bit()?, r.bit()?, r.bit()?);
        let cap = if capped { r.rough()? } else { f32::MAX };
        let s = State {
            pos: pos.as_dvec3(),
            rot: rot.normalize(),
            vel,
            spin,
            wheels,
            engine,
            boost,
            gear,
            next,
            shift,
            since,
            hold,
            push,
            steer,
            cut,
            traction,
            air,
            fuel,
            lean,
            down,
            body,
        };
        Ok(Self { s, held, auto, cap, draft: any(r)?, damage: any(r)? })
    }
}
/// Wie es nach einer Eingabe hier dastand
pub struct Then {
    s: State,
    pedals: Pedals,
    out: Out,
    grip: [f32; 4],
    held: bool,
}
impl Then {
    pub fn of(w: &World, ent: u32) -> Option<Self> {
        let v = w.car(ent)?;
        let c = &v.car;
        Some(Self { s: c.s.clone(), pedals: c.pedals, out: c.out.clone(), grip: c.grip, held: v.held })
    }
    pub fn off(&self, p: &Pin) -> f32 {
        self.s.pos.distance(p.s.pos) as f32
    }
    /// Hätte es der Server genauso gerechnet? Bis hierher sieht und fühlt niemand einen Unterschied
    pub fn agrees(&self, p: &Pin) -> bool {
        let (a, b) = (&self.s, &p.s);
        let wheels = a.wheels.iter().zip(&b.wheels);
        self.off(p) < 0.05
            && a.vel.distance(b.vel) < 0.3
            && a.rot.dot(b.rot).abs() > 0.99998
            && a.spin.distance(b.spin) < 0.1
            && (a.steer - b.steer).abs() < 0.03
            && (a.next, a.down, self.held) == (b.next, b.down, p.held)
            && (a.fuel - b.fuel).abs() < 0.2
            && wheels
                .into_iter()
                .all(|(a, b)| (a.heat.wear - b.heat.wear).abs() < 0.02 && (a.flat - b.flat).abs() < 0.05)
    }
}
/// Was nur der Server weiß und nichts am Weg der letzten Eingaben ändert
pub fn learn(w: &mut World, ent: u32, p: &Pin) {
    if let Some(v) = w.car_mut(ent) {
        (v.draft, v.damage) = (p.draft, p.damage);
        (v.car.cap, v.car.auto) = (p.cap, p.auto);
    }
}
/// Das Auto so hinstellen, wie der Server es hatte
pub fn put(w: &mut World, ent: u32, p: &Pin, then: Option<&Then>) {
    w.car_ahead(ent, true);
    let Some(v) = w.car_mut(ent) else { return };
    let top = v.make.desc.gearbox.gears.len() as i32;
    let turns = then.map_or(&v.car.s, |t| &t.s).wheels.map(|a| a.turn);
    v.car.s = p.s.clone();
    // Wie weit ein Rad sich gedreht hat, sieht nur, wer davor steht: Hier dreht es sich einfach weiter
    v.car.s.wheels.iter_mut().zip(turns).for_each(|(a, t)| a.turn = t);
    (v.car.s.gear, v.car.s.next) = (p.s.gear.clamp(-1, top), p.s.next.clamp(-1, top));
    v.held = p.held;
    if let Some(t) = then {
        (v.car.pedals, v.car.out, v.car.grip) = (t.pedals, t.out.clone(), t.grip);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use skald_drive::{Car, CarDesc};
    use std::sync::Arc;

    #[test]
    fn the_state_of_a_car_survives_the_line_and_stays_small() {
        let (d, t) = CarDesc::preset("gt").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::new(1234.5, 6.0, -78.25), Quat::from_rotation_y(1.0));
        c.s.vel = Vec3::new(31.0, -0.2, 44.0);
        c.s.spin = Vec3::new(0.0, 0.7, 0.01);
        c.s.wheels[2].spin = 160.0;
        c.s.wheels[1].bend = Vec2::new(0.01, -0.02);
        let p = Pin { s: c.s.clone(), held: false, auto: true, cap: f32::MAX, draft: 0.2, damage: 0.0 };
        let mut w = Writer::new();
        p.write(&mut w);
        let b = w.done();
        assert!(b.len() < 170, "{} bytes", b.len());
        let q = Pin::read(&mut Reader::new(&b)).unwrap();
        let then = Then { s: c.s.clone(), pedals: c.pedals, out: c.out.clone(), grip: c.grip, held: false };
        assert!(then.agrees(&q) && q.auto && q.cap == f32::MAX);
        assert!((q.s.wheels[2].spin - 160.0).abs() < 0.05 && then.off(&q) < 0.001);
        // Halb angekommen ist nichts
        assert!((0..b.len()).all(|n| Pin::read(&mut Reader::new(&b[..n])).is_err()));
    }
}
