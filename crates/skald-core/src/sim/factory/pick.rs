//! Teile unter der Maus. Tausende Quader zu prüfen, wäre zu viel: Der Strahl geht über das Raster und fragt nur, was
//! auf seinem Weg steht.
use super::*;
use glam::Vec2;
use skald_sim::table::{X, Z};

/// So weit reicht ein Klick, Meter
const REACH: f32 = 600.0;
/// Auch was flach ist, lässt sich treffen
const FLAT: f32 = 0.15;

impl Living {
    /// Das erste Teil auf diesem Strahl. Wagen stehen über ihren Schienen
    pub(in crate::sim) fn pick_part(&self, w: &World, from: Vec3, dir: Vec3, only: Option<usize>) -> Option<u64> {
        let f = self.sim.factory.as_ref()?;
        let s = &self.sim.stage;
        let tops: Vec<f32> = self.plant.parts.iter().map(|p| self.top(w, p)).collect();
        let most = tops.iter().fold(FLAT, |a, b| a.max(*b));
        let step = f.grid.g.cell * 0.3;
        let wagons = &s.tables[WAGONS];
        let wagons: Vec<(usize, Vec2, f32)> = wagons
            .each()
            .map(|r| (r, f.wagon(s, r, self.sim.clock.part()).0, tops[wagons.u(KIND)[r] as usize]))
            .collect();
        let mut way = 0.0;
        while way < REACH {
            let p = from + dir * way;
            let over = p.y - w.ground(p.x, p.z);
            if over < -1.0 {
                return None;
            }
            if over > most {
                // Näher als das kann noch nichts sein
                way += ((over - most) * 0.7).max(step);
                continue;
            }
            way += step;
            let at = Vec2::new(p.x, p.z);
            let hit = |k: &&(usize, Vec2, f32)| over < k.2 && k.1.distance(at) < f.grid.g.cell * 0.5;
            if let Some((r, ..)) = wagons.iter().find(hit).filter(|_| only.is_none_or(|o| o == WAGONS)) {
                return Some(code(WAGONS, s.tables[WAGONS].id(*r)));
            }
            if !f.grid.g.inside(at) {
                continue;
            }
            let there = f.grid.at(f.grid.g.at(at.x, at.y)).filter(|h| only.is_none_or(|o| o == h.0));
            if let Some((table, r)) = there.filter(|h| s.tables[h.0].is_live(h.1)) {
                let t = &s.tables[table];
                if over < tops[t.u(KIND)[r] as usize] {
                    return Some(code(table, t.id(r)));
                }
            }
        }
        None
    }
    fn top(&self, w: &World, p: &Looks) -> f32 {
        let all = p.iter().take(3).flatten().map(|m| w.top_of(&self.plant.models[*m as usize]));
        all.fold(FLAT, f32::max)
    }
    /// Für einen Rahmen auf dem Bildschirm: Maschinen, und alles andere nur, wenn danach gefragt wird
    pub(in crate::sim) fn parts_seen(&self, w: &World, only: Option<usize>, out: &mut Vec<(u64, Vec3, f32)>) {
        if self.sim.factory.is_none() {
            return;
        }
        for table in BELTS..=WAGONS {
            if only.map_or(table != MACHINES, |o| o != table) {
                continue;
            }
            let t = &self.sim.stage.tables[table];
            let high = |r: usize| Vec3::new(t.f(X)[r], w.ground(t.f(X)[r], t.f(Z)[r]), t.f(Z)[r]);
            out.extend(t.each().map(|r| (code(table, t.id(r)), high(r), 1.0)));
        }
    }
}
