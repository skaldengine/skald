//! Schlaffe Figuren: aus dem Skelett werden Körper mit Gelenken, und ihre Lage wird wieder zur Haltung.
mod catch;
mod desc;
mod find;
mod plan;

pub use catch::{Brace, Tumble};
pub use desc::RagdollDesc;
pub use plan::{DollPlan, Form, Part, Socket};

use super::{
    animator::{Animator, Frame, Input},
    clip::{Clip, ClipSet},
    motion::Libs,
};
use glam::{Mat4, Quat, Vec3};
use std::sync::{Arc, OnceLock};

/// Eingebautes Aufstehen: vom Rücken und vom Bauch
pub fn get_up(back: bool) -> Arc<Clip> {
    const FILE: &str = include_str!("getup.toml");
    static SET: OnceLock<ClipSet> = OnceLock::new();
    let set = SET.get_or_init(|| ClipSet::parse(FILE, "getup.toml", &Libs::default()).expect("getup.toml"));
    set.0[if back { "back" } else { "front" }].clone()
}

impl Animator {
    /// Haltung für `moving` merken, wenn in diesem Bild keine Animation gerechnet wurde
    pub fn remember(&mut self) {
        self.past.clone_from(&self.global);
    }
    /// Geschwindigkeit und Drehung eines Knochens seit dem letzten Bild
    pub fn moving(&self, bone: usize, dt: f32) -> (Vec3, Vec3) {
        let (Some((q0, p0)), (q1, p1)) = (self.past.get(bone).copied(), self.global[bone]) else {
            return Default::default();
        };
        let v = (p1 - p0) / dt;
        // Nach einem Ortswechsel sagt der Unterschied nichts
        if v.length() > 40.0 {
            return Default::default();
        }
        let q = q1 * q0.inverse();
        (v, (if q.w < 0.0 { -q } else { q }).to_scaled_axis() / dt)
    }
    /// Haltung übernehmen, die nicht aus einer Animation kommt. `parts`: Knochen mit neuer Lage, Eltern zuerst.
    /// Alle anderen Knochen behalten ihre Lage zum Elternteil aus `base`. Danach fallen Stoff und Haut.
    pub fn wear(
        &mut self,
        parts: &[(usize, Quat, Vec3)],
        base: &[(Quat, Vec3)],
        i: &Input,
        dt: f32,
        ground: &dyn Fn(f32, f32) -> (f32, Vec3),
    ) {
        let rig = self.rig.clone();
        let hands = [0, 1].map(|k| (rig.arm[k].c, base[rig.arm[k].c]));
        let mut set = vec![None; rig.bind.len()];
        parts.iter().for_each(|(b, q, p)| set[*b] = Some((*q, *p)));
        for b in 0..rig.bind.len() {
            let above = usize::try_from(rig.parent[b]).ok();
            self.global[b] = set[b].unwrap_or_else(|| match above {
                Some(p) => {
                    let ((q0, p0), (q1, p1)) = (base[p], base[b]);
                    let (q, at) = self.global[p];
                    let back = q0.inverse();
                    ((q * back * q1).normalize(), at + q * (back * (p1 - p0)))
                }
                None => base[b],
            });
        }
        if rig.free.is_none() && rig.beast.is_none() {
            for (k, (b, (q0, p0))) in hands.into_iter().enumerate() {
                let (q, p) = self.global[b];
                let m = |q, p| Mat4::from_rotation_translation(q, p);
                self.weapon[k] = m(q, p) * m(q0, p0).inverse() * self.weapon[k];
            }
        }
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        let f = Frame { rig: &rig, i, dt, ground, probe: None, u: rig.unit() * i.scale, ry };
        self.cloth(&f);
        self.swing(&f);
        self.write_skin(i.scale);
    }
    /// Hüfte in der Haltung dieser Animation zur Zeit 0, in den Achsen der Figur, Meter bei Größe 1
    pub fn hips_at_start(&self, c: &Clip) -> Vec3 {
        let p = c.sample(0.0).0.hips * self.rig.unit();
        Vec3::new(p.x, 0.0, p.z)
    }
}
