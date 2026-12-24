//! Etwas unter der Maus finden oder in einem Kasten auf dem Bildschirm.
use super::{Living, code};
use crate::world::World;
use glam::{Mat4, Vec2, Vec3};
use skald_sim::{
    table::{HEADING, X, Z},
    town::col::*,
};

impl Living {
    /// Alle, die man sieht: Kennung, Ort am Boden, Höhe
    fn seen(&self, w: &World, only: Option<usize>) -> Vec<(u64, Vec3, f32)> {
        let (s, mut out) = (&self.sim.stage, vec![]);
        for k in &self.sim.kinds {
            let t = &s.tables[k.table];
            if only.is_none_or(|o| o == k.table) && !k.desc.look.is_empty() {
                out.extend(
                    t.each().map(|r| (code(k.table, t.id(r)), high(w, t.f(X)[r], t.f(Z)[r]), k.desc.radius * 3.0)),
                );
            }
        }
        self.parts_seen(w, only, &mut out);
        let Some(town) = &self.sim.town else { return out };
        if only.is_none_or(|o| o == PEOPLE) {
            let p = &s.tables[PEOPLE];
            let on_way = p.each().filter(|r| p.u(EDGE)[*r] != 0);
            let at = |r: usize| {
                town.walker(s, r, self.sim.clock.part()).map(|a| (code(PEOPLE, p.id(r)), high(w, a.0.x, a.0.y), 1.7))
            };
            out.extend(on_way.filter_map(at));
        }
        if only.is_none_or(|o| o == CARTS) {
            let all = town.wagons(s, self.sim.clock.part()).into_iter();
            out.extend(all.map(|(r, p, _, _)| (code(CARTS, s.tables[CARTS].id(r as usize)), high(w, p.x, p.y), 1.6)));
        }
        out
    }
    /// Das Vorderste auf diesem Strahl. `only`: nur aus dieser Tabelle
    pub fn pick(&self, w: &World, from: Vec3, dir: Vec3, only: Option<usize>) -> Option<u64> {
        let dir = dir.normalize_or(-Vec3::Y);
        if let Some(id) = self.pick_part(w, from, dir, only) {
            return Some(id);
        }
        // Teile einer Fabrik sind damit schon gefragt
        if self.sim.factory.is_some() && only.is_some_and(|o| o <= skald_sim::factory::col::WAGONS) {
            return None;
        }
        let mut best: Option<(f32, u64)> = None;
        for (id, p, h) in self.seen(w, only) {
            // Aufrechte Kapsel, von weitem etwas größer, damit man sie trifft
            let mid = p + Vec3::Y * h * 0.5;
            let along = (mid - from).dot(dir);
            let off = (from + dir * along).distance(mid);
            if along > 0.0 && off < h * 0.5 + along * 0.008 && best.is_none_or(|b| along < b.0) {
                best = Some((along, id));
            }
        }
        if let Some(b) = best {
            return Some(b.1);
        }
        let t = self.sim.town.as_ref().filter(|_| only.is_none_or(|o| o == HOUSES))?;
        let h = &self.sim.stage.tables[HOUSES];
        for r in h.each() {
            let size = t.works(&self.sim.stage, r).size();
            let q = Mat4::from_rotation_y(-h.f(HEADING)[r].to_radians());
            let (o, d) = (q.transform_vector3(from - high(w, h.f(X)[r], h.f(Z)[r])), q.transform_vector3(dir));
            let high = size.max_element().max(5.0);
            let (lo, hi) = (Vec3::new(-size.x * 0.5, 0.0, -size.y * 0.5), Vec3::new(size.x * 0.5, high, size.y * 0.5));
            let (a, b) = ((lo - o) / d, (hi - o) / d);
            let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
            if near <= far && far > 0.0 && best.is_none_or(|b| near < b.0) {
                best = Some((near, code(HOUSES, h.id(r))));
            }
        }
        best.map(|b| b.1)
    }
    /// Alle in einem Kasten auf dem Bildschirm, in Einheiten von `ui`
    pub fn inside(&self, w: &World, a: Vec2, b: Vec2, only: Option<usize>) -> Vec<u64> {
        let (lo, hi) = (a.min(b), a.max(b));
        let c = w.cam;
        let look = c.view();
        let k = 540.0 / (w.desk.fov(c.fov).to_radians() * 0.5).tan();
        let hit = |p: Vec3| {
            let q = look.transform_point3(p);
            let v = Vec2::new(w.ui.width * 0.5 + q.x * k / -q.z, 540.0 - q.y * k / -q.z);
            q.z < -0.1 && v.cmpge(lo).all() && v.cmple(hi).all()
        };
        self.seen(w, only).into_iter().filter(|s| hit(s.1 + Vec3::Y * s.2 * 0.5)).map(|s| s.0).collect()
    }
}
fn high(w: &World, x: f32, z: f32) -> Vec3 {
    Vec3::new(x, w.ground(x, z), z)
}
