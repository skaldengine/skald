//! Was von der Simulation nah ist. Danach richtet sich, wie fein ihre Texturen geladen werden: Häuser und Leute sind
//! keine Dinge der Welt, sonst sähe niemand nach ihnen.
use super::{
    Living,
    look::{Look, Paint},
};
use crate::world::World;
use glam::{Quat, Vec3};
use skald_sim::{
    table::{HEADING, X, Z},
    town::col::*,
};

/// Die nächste Kopie eines Modells
pub struct Sight<'a> {
    pub model: &'a str,
    pub pos: Vec3,
    pub rot: Quat,
    /// Was es statt seiner eigenen Materialien tragen kann
    pub paints: &'a [Paint],
}
#[derive(Default)]
pub struct Sights<'a> {
    pub things: Vec<Sight<'a>>,
    /// Materialien, die auf den Boden gemalt sind, und wie weit sie weg sind
    pub ground: Vec<(&'a str, f32)>,
}

impl World {
    /// `eyes`: alle Kameras
    pub fn sim_sights(&self, eyes: &[Vec3]) -> Sights<'_> {
        let mut out = Sights::default();
        if let Some(l) = &self.sim {
            l.sights(self, eyes, &mut out);
        }
        out
    }
}
impl Living {
    fn sights<'a>(&'a self, w: &World, eyes: &[Vec3], out: &mut Sights<'a>) {
        let tables = &self.sim.stage.tables;
        let off = |x: f32, z: f32| eyes.iter().map(|e| (e.x - x).powi(2) + (e.z - z).powi(2)).fold(f32::MAX, f32::min);
        let high = |x: f32, z: f32| Vec3::new(x, w.ground(x, z), z);
        for (k, look) in self.sim.kinds.iter().zip(&self.looks.kinds) {
            let t = &tables[k.table];
            let (x, z) = (t.f(X), t.f(Z));
            let near = t.each().map(|r| (off(x[r], z[r]), r)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let (Some(l), Some((_, r))) = (look, near) {
                poses(l, high(x[r], z[r]) + Vec3::Y * l.desc.height, out);
            }
        }
        for (model, pos, yaw) in self.plant.closest() {
            out.things.push(Sight { model, pos, rot: Quat::from_rotation_y(yaw.to_radians()), paints: &[] });
        }
        if self.sim.factory.is_some() {
            // Erz liegt überall, wo gebaut wird
            for e in eyes {
                let d = (e.y - w.ground(e.x, e.z)).max(1.0);
                out.ground.extend(self.paint.iter().flat_map(|p| &p.plan.looks).map(|m| (&m[..], d)));
            }
        }
        let Some(t) = &self.sim.town else { return };
        let h = &tables[HOUSES];
        let (x, z) = (h.f(X), h.f(Z));
        // Je Modell das nächste Haus
        let mut best: Vec<_> = t.list.works.iter().map(|k| vec![(f32::MAX, 0); k.desc.looks.len()]).collect();
        for r in h.each() {
            let all = &mut best[h.u(KIND)[r] as usize];
            if !all.is_empty() {
                let (k, d) = (h.u(LOOK)[r] as usize % all.len(), off(x[r], z[r]));
                if d < all[k].0 {
                    all[k] = (d, r);
                }
            }
        }
        let mut town = f32::MAX;
        for (k, all) in t.list.works.iter().zip(&best) {
            for (model, (d, r)) in k.desc.looks.iter().zip(all).filter(|m| m.1.0 < f32::MAX) {
                town = town.min(*d);
                let rot = Quat::from_rotation_y(h.f(HEADING)[*r].to_radians());
                out.things.push(Sight { model, pos: high(x[*r], z[*r]), rot, paints: &[] });
            }
        }
        if town == f32::MAX {
            return;
        }
        // Leute, Karren und Straßen sind überall zwischen den Häusern. Genauer nachzusehen lohnt nicht
        let away = (town.sqrt() - 40.0).max(0.0);
        for e in eyes {
            let p = high(e.x + away + 1.5, e.z);
            for l in self.looks.people.iter().chain(&self.looks.children).chain(&self.looks.cart) {
                poses(l, p, out);
            }
            let d = (e.y - w.ground(e.x, e.z)).max(1.0).hypot(away);
            let all = self.paint.iter().flat_map(|p| &p.plan.looks);
            out.ground.extend(all.map(|m| (&m[..], d)));
        }
    }
}
/// Alle Posen tragen dasselbe, eine von jeder Art genügt
fn poses<'a>(l: &'a Look, pos: Vec3, out: &mut Sights<'a>) {
    let first = [&l.model, &l.walk, &l.idle, &l.load].into_iter().filter_map(|v| v.first());
    out.things.extend(first.map(|m| Sight { model: m, pos, rot: Quat::IDENTITY, paints: &l.paints }));
}
