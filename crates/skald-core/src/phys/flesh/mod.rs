//! Weiche Körper: Kissen, Reifen, Gallert, Blech mit Beulen. Sie bestehen aus kleinen Zellen, die sich verformen,
//! und stoßen, tragen und rollen wie alles andere.
#[cfg(test)]
mod tests;

use super::{End, Phys, Tag, g, layer::*, pose, v};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use rapier3d::{parry::transformation::VolumeMeshParameters, prelude::*};

/// Neuer weicher Körper
pub struct FleshDesc<'a> {
    pub id: u32,
    /// Oberfläche in der Welt
    pub points: &'a [Vec3],
    pub tris: &'a [[u32; 3]],
    /// Kantenlänge einer Zelle, m
    pub cell: f32,
    /// kg/m³
    pub density: f32,
    /// Festigkeit in Pa: 5e3 = Gallert, 2e4 = Kissen, 3e5 = Autoreifen
    pub firm: f32,
    /// Ab dieser Dehnung bleibt eine Beule, 0 = springt immer zurück
    pub dent: f32,
    pub damping: f32,
    pub friction: f32,
    pub kind: u16,
}
/// Festgemachtes Teilchen
#[derive(Clone, Copy, Debug)]
struct Stitch {
    dot: u32,
    to: End,
    /// Ort in den Achsen dessen, woran es hängt
    at: Vec3,
    group: u32,
    /// Zieht das andere Ende mit, statt ihm nur zu folgen
    both: bool,
}
#[derive(Clone)]
pub(super) struct Flesh {
    body: SoftBodyHandle,
    /// Zelle und Anteile jedes Punktes der Oberfläche
    seats: Vec<([u32; 4], [f32; 4])>,
    stitches: Vec<Stitch>,
    pub mass: f32,
}

/// Anteile eines Punktes an den vier Ecken einer Zelle, außerhalb wird einer negativ
fn share(p: Vec3, [a, b, c, d]: [Vec3; 4]) -> Option<[f32; 4]> {
    let m = glam::Mat3::from_cols(b - a, c - a, d - a);
    let w = (m.determinant().abs() > 1e-12).then(|| m.inverse() * (p - a))?;
    Some([1.0 - w.x - w.y - w.z, w.x, w.y, w.z])
}
fn inside(points: &[Vec3], tris: &[[u32; 3]]) -> f32 {
    let six = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|k| points[k as usize]);
        a.dot(b.cross(c))
    };
    tris.iter().map(six).sum::<f32>() / 6.0
}

impl Phys {
    pub fn add_flesh(&mut self, d: &FleshDesc) -> Result<()> {
        ensure!(d.points.len() > 3, "it has too few points");
        // Um einen Punkt in der Nähe gerechnet, weit weg vom Ursprung wäre der Rauminhalt ungenau
        let mid = d.points.iter().sum::<Vec3>() / d.points.len() as f32;
        let near: Vec<Vec3> = d.points.iter().map(|p| *p - mid).collect();
        let full = inside(&near, d.tris);
        let tris: Vec<[u32; 3]> = d.tris.iter().map(|t| if full < 0.0 { [t[0], t[2], t[1]] } else { *t }).collect();
        let skin: Vec<_> = near.iter().map(|p| v(*p)).collect();
        let fill = VolumeMeshParameters { cover_smoothing: 2, ..VolumeMeshParameters::new(d.cell) };
        let b = SoftBodyBuilder::volumetric_with(&skin, &tris, &fill)
            .context("the model encloses no space. A solid fabric needs a closed mesh")?;
        ensure!(b.cells.len() < 20_000, "it would have {} cells, raise 'spacing'", b.cells.len());
        let corners: Vec<[Vec3; 4]> = b.cells.iter().map(|c| c.map(|k| g(b.positions[k as usize]))).collect();
        let seat = |p: &Vec3| {
            let best = (0..corners.len())
                .filter_map(|k| share(*p, corners[k]).map(|w| (w.iter().copied().fold(f32::MAX, f32::min), k, w)))
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            best.map(|(_, k, w)| (b.cells[k], w))
        };
        let seats: Vec<_> = near.iter().map(seat).collect::<Option<_>>().context("its cells are flat")?;
        let mass = (full.abs() * d.density).max(0.05);
        let mut stuff = SoftBodyMaterial { young_modulus: d.firm, poisson_ratio: 0.35, ..Default::default() };
        stuff.elastic_damping_ratio = d.damping;
        stuff.deformation_damping = d.damping;
        (stuff.plastic_yield, stuff.plastic_creep, stuff.plastic_max) = (d.dent, 30.0, 0.6);
        let base = if mass >= HEFT { HEAVY } else { LIGHT };
        let surface = ColliderBuilder::ball(0.05)
            .density(0.0)
            .friction(d.friction)
            .user_data(Tag::new(d.id, 0, d.kind).pack())
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .collision_groups(group(base, Group::ALL));
        let b = b
            .skin(skin, tris)
            .skin_collision(true)
            .particle_radius(0.008)
            .translated(v(mid))
            .mass(mass)
            .cell_model(SoftBodyCellModel::Corotational)
            .material(stuff)
            .surface_collider(surface)
            .linear_damping(0.1)
            .user_data(d.id as u128);
        let body = self.w.insert_soft_body(b);
        self.flesh.insert(d.id, Flesh { body, seats, stitches: vec![], mass });
        self.others += 1;
        Ok(())
    }
    pub fn drop_flesh(&mut self, id: u32) {
        if let Some(f) = self.flesh.remove(&id) {
            self.w.remove_soft_body(f.body);
            self.others -= 1;
        }
    }
    /// Lage und Geschwindigkeit der Oberfläche. `None`: Er ruht, seit dem letzten Bild hat sich nichts geändert
    pub fn flesh_at(&self, id: u32) -> Option<(Vec<Vec3>, Vec<Vec3>)> {
        let f = self.flesh.get(&id)?;
        let b = self.w.soft_bodies.get(f.body).filter(|b| !b.is_sleeping())?;
        let of = |at: &dyn Fn(usize) -> Vec3| {
            let one = |(c, w): &([u32; 4], [f32; 4])| (0..4).map(|k| at(c[k] as usize) * w[k]).sum::<Vec3>();
            f.seats.iter().map(one).collect::<Vec<_>>()
        };
        Some((of(&|k| g(b.particle_position(k))), of(&|k| g(b.particle_velocity(k)))))
    }
    pub(super) fn flesh_mid(&self, id: u32) -> Option<Vec3> {
        self.w.soft_bodies.get(self.flesh.get(&id)?.body).map(|b| g(b.center_of_mass()))
    }
    /// Wie `motion`: mittlere Geschwindigkeit und Drehung, Masse, ob er ruht
    pub(super) fn flesh_motion(&self, id: u32) -> Option<(Vec3, Vec3, f32, bool)> {
        let f = self.flesh.get(&id)?;
        let b = self.w.soft_bodies.get(f.body)?;
        let mid = g(b.center_of_mass());
        let (mut vel, mut turn, mut all, mut inert) = (Vec3::ZERO, Vec3::ZERO, 0.0, 0.0);
        for p in b.particles() {
            let (r, w, m) = (g(p.position()) - mid, g(p.velocity()), p.mass());
            (vel, all) = (vel + w * m, all + m);
            (turn, inert) = (turn + r.cross(w) * m, inert + r.length_squared() * m * (2.0 / 3.0));
        }
        Some((vel / f32::max(all, 1e-6), turn / f32::max(inert, 1e-6), f.mass, b.is_sleeping()))
    }
    pub fn flesh_mass(&self, id: u32) -> Option<f32> {
        self.flesh.get(&id).map(|f| f.mass)
    }
    /// Punkte der Oberfläche festmachen. `at` ist die Lage dessen, woran sie hängen
    pub fn stitch_flesh(&mut self, id: u32, points: &[u32], to: End, at: (Vec3, Quat), group: u32) {
        let Some(f) = self.flesh.get_mut(&id) else { return };
        let Some(b) = self.w.soft_bodies.get_mut(f.body) else { return };
        // Lose Körper hängen daran wie an einem Gelenk, alles andere führt
        let loose = if to.bone.is_none() { self.bodies.get(&to.id) } else { None };
        let mut dots: Vec<u32> = points.iter().flat_map(|k| f.seats[*k as usize].0).collect();
        dots.sort();
        dots.dedup();
        for dot in dots {
            let p = g(b.particle_position(dot as usize));
            match loose {
                Some(h) => b.attach_particle(dot as usize, *h, &self.w.bodies),
                None => b.set_particle_pinned(dot as usize, true),
            }
            let at = at.1.inverse() * (p - at.0);
            f.stitches.push(Stitch { dot, to, at, group, both: loose.is_some() });
        }
    }
    /// Lösen, was `which` nennt. Gibt zurück, wie viele Teilchen jetzt frei sind
    pub fn unstitch_flesh(&mut self, id: u32, which: impl Fn(u32) -> bool) -> usize {
        let Some(f) = self.flesh.get_mut(&id) else { return 0 };
        let Some(b) = self.w.soft_bodies.get_mut(f.body) else { return 0 };
        let n = f.stitches.len();
        let (free, held): (Vec<Stitch>, _) = f.stitches.iter().partition(|s| which(s.group));
        f.stitches = held;
        for s in free {
            if s.both {
                b.detach_particle(s.dot as usize);
            } else if !f.stitches.iter().any(|o| o.dot == s.dot) {
                b.set_particle_pinned(s.dot as usize, false);
            }
        }
        b.wake_up();
        n - f.stitches.len()
    }
    /// Festgemachtes dorthin ziehen, wo sein Halt jetzt ist. `at` kennt Dinge und Knochen
    pub fn pull_flesh(&mut self, at: impl Fn(End) -> Option<(Vec3, Quat)>) {
        for f in self.flesh.values() {
            let Some(b) = self.w.soft_bodies.get_mut(f.body) else { continue };
            for s in f.stitches.iter().filter(|s| !s.both && s.to.id != 0) {
                let Some((o, q)) = at(s.to) else { continue };
                let p = v(o + q * s.at);
                // Wer stillsteht, soll einschlafen dürfen
                if (b.particle_position(s.dot as usize) - p).length_squared() > 1e-8 {
                    b.set_particle_kinematic_target(s.dot as usize, p);
                }
            }
        }
    }
    /// Jedes Teilchen um `dv` schneller machen, Druckwellen und Tritte
    pub fn shove_flesh(&mut self, id: u32, dv: impl Fn(Vec3) -> Vec3) {
        let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) else { return };
        for k in 0..b.num_particles() {
            let add = dv(g(b.particle_position(k)));
            if add != Vec3::ZERO && !b.particles()[k].is_pinned() {
                b.set_particle_velocity(k, b.particle_velocity(k) + v(add));
            }
        }
        b.wake_up();
    }
    /// Versetzen, ohne ihn zu verformen
    pub fn put_flesh(&mut self, id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) {
        let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) else { return };
        let m = pose(to.0, to.1) * pose(from.0, from.1).inverse();
        for k in 0..b.num_particles() {
            let p = m * b.particle_position(k);
            b.set_particle_position(k, p);
            b.set_particle_velocity(k, v(Vec3::ZERO));
        }
        b.wake_up();
    }
}
