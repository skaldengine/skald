//! Bewuchs weicht Straßen, Höfen und Häusern und kommt wieder, wenn sie verschwinden: Kopien in Feldern, feste Dinge aus
//! `[[scatter]]` und die Stämme einer Landschaft. Deren Bild macht der Renderer selbst frei, aus demselben Plan.
use super::Living;
use crate::world::World;
use glam::{Vec2, Vec3Swizzles};
use skald_render::{FIELD_BLOCK, Plan};
use std::sync::Arc;

pub(super) type Rect = (Vec2, Vec2);

fn meets(all: &[Rect], a: Vec2, b: Vec2) -> bool {
    all.iter().any(|r| b.cmpge(r.0).all() && a.cmple(r.1).all())
}
impl Living {
    /// Straßen, Höfe und Häuser, wie der Boden sie zeigt
    pub(crate) fn plan(&self) -> Option<&Plan> {
        self.paint.as_ref().map(|p| &p.plan)
    }
}
impl World {
    /// Darf hier etwas wachsen, das so weit um sich greift?
    pub(crate) fn may_grow(&self, p: Vec2, reach: f32) -> bool {
        self.sim.as_ref().and_then(|l| l.plan()).is_none_or(|t| t.free(p, reach))
    }
    /// `areas`: Hier ist der Boden neu gemalt. Was erst danach gewachsen ist, wird ganz durchgesehen
    pub(super) fn clear_plants(&mut self, l: &mut Living, areas: &[Rect]) {
        let Some(plan) = l.plan() else { return };
        let own = |w: &World| {
            let grown = w.grown.iter().filter(|g| g.1 > g.0).map(|g| 1 << 63 | g.0 as u64);
            w.fields.iter().map(|f| f.key).chain(grown).collect::<Vec<_>>()
        };
        let now = own(self);
        if l.cleared.0 && areas.is_empty() && now == l.cleared.1 {
            return;
        }
        let whole = [plan.area()];
        let what = |key: u64| if l.cleared.1.contains(&key) { areas } else { &whole[..] };
        let mut fields = std::mem::take(&mut self.fields);
        for f in &mut fields {
            let all = what(f.key);
            let reach: Vec<f32> = f.looks.models.iter().map(|m| self.reach_of(m)).collect();
            let mut new = vec![];
            for (k, b) in f.blocks.iter().enumerate() {
                let (c, r) = (Vec2::new(b[0], b[2]), Vec2::splat(b[3]));
                if !meets(all, c - r, c + r) {
                    continue;
                }
                for (i, s) in f.seeds.iter().enumerate().skip(k * FIELD_BLOCK).take(FIELD_BLOCK) {
                    let at = Vec2::new(s.pos[0], s.pos[2]);
                    let on = || plan.free(at, reach[s.kind as usize] * s.scale.abs());
                    if meets(all, at, at) && on() != (s.scale > 0.0) {
                        new.push((i as u32, s.scale <= 0.0));
                    }
                }
            }
            if !new.is_empty() {
                Arc::make_mut(f).show(&new);
            }
        }
        self.fields = fields;
        let mut turned = vec![];
        for (a, b, _) in &self.grown {
            let all = what(1 << 63 | *a as u64);
            let from = self.entities.partition_point(|e| e.id < *a);
            let to = self.entities.partition_point(|e| e.id < *b);
            for e in &self.entities[from..to] {
                let at = e.pos.xz();
                if meets(all, at, at) && plan.free(at, self.reach_of(&e.model) * e.scale.x) != e.visible {
                    turned.push((e.id, !e.visible));
                }
            }
        }
        for (id, on) in turned {
            if let Some(e) = self.get_mut(id) {
                e.visible = on;
            }
            if let Err(e) = self.collider(id, on) {
                log::debug!("a plant in the way of the town: {e:#}");
            }
        }
        // Beim ersten Mal kennt das Netz der Wege die Stadt schon
        self.clear_trunks(if l.cleared.0 { areas } else { &whole[..] }, l.cleared.0);
        l.cleared = (true, now);
    }
}
