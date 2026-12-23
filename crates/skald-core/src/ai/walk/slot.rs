//! Formation: Jeder hat einen Platz neben oder hinter dem Anführer. Gemessen wird entlang seiner Spur, so geht die
//! Kolonne um dieselben Ecken wie er und nicht durch die Wand.
use super::{Goal, Mover, Walk, flat};
use crate::world::World;
use glam::{Vec2, Vec3};
use std::collections::BTreeSet;

const GAP: f32 = 0.3;
const LONG: usize = 60;

impl Walk {
    /// Spuren aller Anführer weiterschreiben
    pub(super) fn follow_trails(&mut self, w: &World) {
        let lead = |m: &Mover| if let Goal::Slot(id, _) = m.order.goal { Some(id) } else { None };
        let all: BTreeSet<u32> = self.list.values().filter_map(lead).collect();
        self.trails.retain(|id, _| all.contains(id));
        for id in all {
            let Some(e) = w.get(id) else { continue };
            let t = self.trails.entry(id).or_insert_with(|| {
                let back = e.rot * Vec3::Z * GAP;
                (0..LONG / 4).rev().map(|k| e.pos + back * k as f32).collect()
            });
            let far = t.last().map_or(f32::MAX, |p| p.distance(e.pos));
            if far > 6.0 {
                t.clear();
            }
            if far > GAP {
                t.push(e.pos);
                let over = t.len().saturating_sub(LONG);
                t.drain(..over);
            }
        }
    }
    /// Platz im Raum: `off.x` nach rechts, `off.y` nach hinten
    pub(super) fn place(&self, w: &World, leader: u32, off: Vec2) -> Option<Vec3> {
        let e = w.get(leader)?;
        let ahead = e.rot * Vec3::NEG_Z;
        if off.y <= 0.0 {
            return Some(e.pos + ahead * -off.y + e.rot * Vec3::X * off.x);
        }
        let mut at = e.pos;
        let (mut left, mut dir) = (off.y, ahead);
        for p in self.trails.get(&leader).into_iter().flat_map(|t| t.iter().rev()) {
            let d = at.distance(*p);
            if d < 1e-3 {
                continue;
            }
            dir = (at - *p) / d;
            if d >= left {
                break;
            }
            (left, at) = (left - d, *p);
        }
        let right = Vec3::new(-dir.z, 0.0, dir.x).normalize_or_zero();
        Some(at - dir * left + right * off.x)
    }
    /// Wer seinem Platz hinterherhinkt, geht schneller, wer zu weit vorn ist, langsamer
    pub(super) fn haste(&self, m: &Mover, p: Vec3) -> f32 {
        let Goal::Slot(id, _) = m.order.goal else { return m.order.speed };
        // Nach Nummern sortiert, wie die Dinge der Welt
        let lead = self.figs.binary_search_by_key(&id, |f| f.id).map_or(0.0, |k| self.figs[k].vel.length());
        let gap = m.corners.iter().fold((0.0, p), |(d, q), c| (d + flat(c.at - q).length(), c.at)).0;
        // Kein `clamp`: Das befohlene Tempo darf unter 0,3 liegen
        (lead + (gap - m.order.near) * 1.1).max(0.3).min(m.order.speed.max(lead * 1.4))
    }
}
