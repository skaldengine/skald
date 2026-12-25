//! Die Ketten eines Autos zum Ansehen: Laufrollen, die Räder an den Enden und jedes Glied. Ohne `[belts]` und ohne
//! Modelle dafür ist hier nichts.
use crate::world::World;
use anyhow::Result;
use glam::{Mat3, Quat, Vec2, Vec3};
use skald_drive::{Car, CarDesc, belt::Loop};

#[derive(Default, Clone, Debug)]
pub struct Belts {
    /// Links, dann rechts
    rollers: [Vec<u32>; 2],
    /// Vorn und hinten
    ends: [[u32; 2]; 2],
    links: [Vec<u32>; 2],
    /// Meter, die jede Kette schon gelaufen ist
    gone: [f32; 2],
    /// Drehwinkel der Räder an den Enden, Bogenmaß
    turned: [[f32; 2]; 2],
}
impl Belts {
    pub(super) fn new(d: &CarDesc, mut spawn: impl FnMut(&str) -> Result<u32>) -> Result<Self> {
        let Some(b) = &d.belts else { return Ok(Self::default()) };
        let mut out = Self::default();
        for side in 0..2 {
            for (list, model, n) in
                [(&mut out.rollers[side], &b.roller, b.rollers), (&mut out.links[side], &b.link, b.links)]
            {
                let n = if model.is_empty() { 0 } else { n };
                for _ in 0..n {
                    list.push(spawn(model)?);
                }
            }
            out.ends[side] = [spawn(&b.front.model)?, spawn(&b.rear.model)?];
        }
        Ok(out)
    }
    pub fn things(&self) -> impl Iterator<Item = u32> {
        let many = self.rollers.iter().chain(&self.links).flatten();
        many.chain(self.ends.iter().flatten()).copied()
    }
    pub(super) fn show(&mut self, w: &mut World, car: &Car, seen: bool, jumped: bool) {
        let Some(b) = &car.desc.belts else { return };
        let (pos, rot, dt) = (car.origin(), car.s.rot, w.dt);
        let reach = car.desc.wheelbase;
        for side in 0..2 {
            let (x, wheels) = (car.desc.front.track * (side as f32 - 0.5), &car.s.wheels);
            let (first, last) = (wheels[side], wheels[side + 2]);
            let radius = car.desc.front.radius;
            // Zwischen den beiden Hälften der Kette liegt der Boden auf einer Geraden
            let high = |z: f32| {
                let k = z / reach + 0.5;
                radius + first.travel + (last.travel - first.travel) * k
            };
            let out = if side == 0 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
            let put = |w: &mut World, thing: u32, at: Vec3, turn: Quat| {
                let (at, turn) = (pos + rot * at, rot * turn);
                if !jumped && w.stands(thing, at, turn, seen) {
                    return;
                }
                let Some(e) = w.get_mut(thing) else { return };
                (e.pos, e.rot, e.visible) = (at, turn, seen);
                if jumped {
                    e.prev = e.xform();
                }
            };
            let n = b.rollers.max(2) - 1;
            for (k, thing) in self.rollers[side].iter().enumerate() {
                let z = reach * (2.0 * k as f32 / n as f32 - 1.0);
                put(w, *thing, Vec3::new(x, high(z), z), Quat::from_rotation_x(-first.turn) * out);
            }
            let ran = first.spin * radius * dt;
            for ((thing, turn), e) in self.ends[side].iter().zip(&mut self.turned[side]).zip([&b.front, &b.rear]) {
                *turn = (*turn + ran / e.radius) % std::f32::consts::TAU;
                put(w, *thing, Vec3::new(x, e.at[1], e.at[0]), Quat::from_rotation_x(-*turn) * out);
            }
            if self.links[side].is_empty() {
                continue;
            }
            let round = |[z, y]: [f32; 2], r: f32| (Vec2::new(z, y), r);
            let l = Loop::around(&[
                round(b.front.at, b.front.radius),
                round([-reach, high(-reach)], radius),
                round([reach, high(reach)], radius),
                round(b.rear.at, b.rear.radius),
            ]);
            // Vorwärts bleibt sie unten liegen, während der Wagen darüberrollt: im Auto gesehen nach hinten
            let gone = &mut self.gone[side];
            *gone = (*gone + ran).rem_euclid(l.len.max(0.1));
            let pitch = l.len / self.links[side].len() as f32;
            for (k, thing) in self.links[side].iter().enumerate() {
                let (p, way) = l.at(*gone + pitch * k as f32);
                // Die Lauffläche zeigt aus der Schleife heraus, unten also nach unten
                let back = Vec3::new(0.0, way.y, way.x);
                let up = Vec3::new(0.0, way.x, -way.y);
                let turn = Quat::from_mat3(&Mat3::from_cols(up.cross(back), up, back));
                put(w, *thing, Vec3::new(x, p.y, p.x), turn);
            }
        }
    }
}
