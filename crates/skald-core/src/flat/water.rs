//! Wasser und Luft einer 2D-Szene: Wer eintaucht, schlägt Wellen, Loses schwimmt, und alles kommt ins Bild.
use super::{Plane, view::Easel};
use crate::world::{Event, FLAT, World};
use glam::Vec2;
use skald_render::{Brush, FlatView, PoolGpu, PoolView, WindGpu};
use skald_scene::flat2d::{AirDesc, BodyKind, Pool};

/// So stark bremst Wasser, Anteil je Sekunde bei ganz untergetauchtem Körper
const THICK: f32 = 2.6;

impl Plane {
    /// Becken an dieser Stelle und wie tief sie darin liegt
    pub fn pool_at(&self, p: Vec2) -> Option<(usize, f32)> {
        self.pools.iter().enumerate().map(|(i, w)| (i, w.depth(p))).find(|w| w.1 > 0.0)
    }
}
impl World {
    /// Vor den Körpern: Auftrieb, Strömung und Spritzer
    pub(super) fn step_pools(&mut self, p: &mut Plane, dt: f32) {
        if p.pools.is_empty() {
            return;
        }
        let g = p.desc.canvas.gravity;
        let mut k = 0;
        while let Some(i) = self.entities.next(k, FLAT) {
            k = i + 1;
            let e = &self.entities[i];
            let (Some((lo, hi)), Some(b)) = (e.box2(), &e.body2) else { continue };
            if !b.on || !matches!(b.desc.kind, BodyKind::Mover | BodyKind::Loose) {
                continue;
            }
            let (at, wide, high) = ((lo.x + hi.x) * 0.5, hi.x - lo.x, (hi.y - lo.y).max(0.01));
            let hit = p.pool_at(Vec2::new(at, lo.y));
            if hit.is_none() && b.wet == 0.0 {
                continue;
            }
            let e = &mut self.entities[i];
            let Some(b) = &mut e.body2 else { continue };
            let now = hit.map_or(0.0, |h| (h.1 / high).min(1.0));
            let was = std::mem::replace(&mut b.wet, now);
            let vel = b.mover.as_ref().map_or_else(|| p.space.vel(e.id), |m| m.vel);
            // Beim Auftauchen ist er schon aus dem Becken heraus, das Loch bleibt trotzdem
            let Some(i) = hit.map(|h| h.0).or_else(|| p.pools.iter().position(|w| was > 0.0 && w.top(at).is_some()))
            else {
                continue;
            };
            let pool = &mut p.pools[i];
            if (now > 0.0) != (was > 0.0) && vel.y.abs() > 0.8 {
                pool.splash(at, wide, vel.y * 0.45);
                let pos = Vec2::new(at, pool.desc.area[3]).extend(e.pos.z);
                let speed = vel.y.abs();
                self.events.push(if now > 0.0 {
                    Event::Splash { entity: e.id, pos, speed, size: wide * 0.5 }
                } else {
                    let name = pool.desc.name.clone();
                    Event::Note { kind: "surface", who: e.id, by: 0, pos, name, value: speed }
                });
            } else if now > 0.0 && now < 1.0 {
                // Waten: vorn ein Berg, hinten ein Tal
                let k = vel.x * dt * 2.2;
                pool.splash(at + wide * 0.5, wide * 0.5, k);
                pool.splash(at - wide * 0.5, wide * 0.5, -k);
            }
            if now > 0.0 && b.mover.is_none() {
                let slow = (THICK * now * dt).min(1.0);
                let lift = g * b.desc.gravity * b.desc.buoyancy * now * dt;
                let flow = Vec2::new(pool.desc.flow, 0.0);
                p.space.push(e.id, (flow - vel) * slow + Vec2::Y * lift, 0.0);
            }
        }
        p.pools.iter_mut().for_each(|w| w.step(dt));
    }
}
/// Wasser und Luft an ihren Platz zwischen den Bildern
pub(super) fn paint(e: &mut Easel) {
    let p = e.plane;
    for (i, w) in p.pools.iter().enumerate() {
        let Ok(l) = p.desc.layer(&w.desc.layer) else { continue };
        let (at, [a, b, c, d]) = (e.at[l], w.desc.area);
        let gone = a - at.x > e.half.x || at.x - c > e.half.x || b - at.y > e.half.y || at.y - d - 1.0 > e.half.y;
        if !gone && p.desc.layers[l].visible {
            e.cover(l, w.desc.order, Brush::Pool(i as u32));
        }
    }
    for (i, a) in p.desc.airs.iter().enumerate() {
        let Ok(l) = p.desc.layer(&a.layer) else { continue };
        if a.amount > 0.0 && p.desc.layers[l].visible {
            e.cover(l, a.order, Brush::Air(i as u32));
        }
    }
}
/// Beschreibung für die Karte. Unsichtbares ist dabei, damit die Nummern stimmen
pub(super) fn show(p: &Plane, at: &[Vec2], v: &mut FlatView) {
    v.pools = p.pools.iter().map(|w| pool(w, at[p.desc.layer(&w.desc.layer).unwrap_or(0)])).collect();
    v.airs = p.desc.airs.iter().map(|a| air(a, at[p.desc.layer(&a.layer).unwrap_or(0)])).collect();
}
fn pool(w: &Pool, at: Vec2) -> PoolView {
    let d = &w.desc;
    let gpu = PoolGpu {
        area: [d.area[0] - at.x, d.area[1] - at.y, d.area[2] - at.x, d.area[3] - at.y],
        color: d.color,
        clear: d.clear,
        deep: d.deep,
        waves: d.waves,
        foam: d.foam,
        reflect: d.reflect,
        heights: [0; 2],
        count: 0,
        behind: 0,
        glow: d.glow,
        flow: d.flow,
        at: at.into(),
    };
    PoolView { gpu, heights: w.heights.clone() }
}
fn air(a: &AirDesc, at: Vec2) -> WindGpu {
    WindGpu {
        color: a.color,
        amount: a.amount,
        at: at.into(),
        wind: a.wind,
        between: a.between.unwrap_or_default(),
        size: a.size,
        lit: a.lit,
        kind: a.kind as u32,
        sheets: a.sheets,
    }
}
