//! Wo eine Straße über Wasser führt, liegt sie auf einer Brücke: Wer darauf geht, geht oben.
use super::soil;
use crate::world::World;
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use skald_render::Instance;
use skald_sim::{Land, Sim, desc::RoadDesc, roads::Curve};
use std::collections::HashMap;

/// So hoch wölbt sich eine Brücke über ihre Enden, je Meter Länge
const ARCH: f32 = 0.05;

#[derive(Default)]
pub(super) struct Bridges {
    version: u32,
    /// Höhe an jedem Punkt der Kurve, für Stücke mit Wasser darunter
    pub high: HashMap<u32, Vec<f32>>,
    /// Stücke der Brücken: Modell und Lage
    parts: Vec<(String, Mat4)>,
    /// Dieselben Stücke als Platten: Mitte der Fahrbahn, Drehung, halbe Breite und Länge
    plates: Vec<(Vec3, Quat, Vec2)>,
}
impl Bridges {
    /// Nach Änderungen an den Straßen neu messen
    pub fn fit(&mut self, s: &Sim, w: &World) {
        let Some(t) = &s.town else { return };
        if self.version == t.roads.version {
            return;
        }
        self.version = t.roads.version;
        let soil = soil(w);
        self.high.clear();
        self.parts.clear();
        self.plates.clear();
        for (i, g) in t.roads.live().filter(|g| t.roads.desc(g.0).bridge) {
            let ground = |p: &[f32; 2]| w.ground(p[0], p[1]);
            let wet = |p: &[f32; 2]| soil.water(p[0], p[1]).is_some_and(|y| y > ground(p));
            let pts = &g.curve.pts;
            let (Some(a), Some(b)) = (pts.iter().position(wet), pts.iter().rposition(wet)) else { continue };
            // Ein Stück davor und danach steht sie auf dem Ufer
            let (a, b) = (a.saturating_sub(2), (b + 2).min(pts.len() - 1));
            let (ya, yb, n) = (ground(&pts[a]), ground(&pts[b]), (b - a).max(1) as f32);
            let y = pts.iter().enumerate().map(|(k, p)| {
                if k < a || k > b {
                    return ground(p);
                }
                let t = (k - a) as f32 / n;
                ya + (yb - ya) * t + 4.0 * t * (1.0 - t) * n * g.curve.step * ARCH
            });
            self.high.insert(i, y.collect());
            self.lay(i, a as f32 * g.curve.step..b as f32 * g.curve.step, t.roads.desc(i), &g.curve);
        }
    }
    /// Fahrbahn und Pfeiler hinstellen
    fn lay(&mut self, seg: u32, over: std::ops::Range<f32>, d: &RoadDesc, c: &Curve) {
        if d.deck.is_empty() || d.piece <= 0.1 {
            return;
        }
        let n = ((over.end - over.start) / d.piece).ceil().max(1.0) as u32;
        let long = (over.end - over.start) / n as f32;
        let spot = |s: f32| {
            let p = c.at(s);
            Vec3::new(p.x, self.at(seg, s, c.step).unwrap_or(0.0), p.y)
        };
        let (mut new, mut plates) = (vec![], vec![]);
        for i in 0..n {
            let s = over.start + long * i as f32;
            let (a, b) = (spot(s), spot(s + long));
            let v = b - a;
            let q = Quat::from_euler(EulerRot::YXZ, (-v.x).atan2(-v.z), v.y.atan2(Vec2::new(v.x, v.z).length()), 0.0);
            // Ein wenig länger, damit in Kurven keine Fuge klafft
            let size = Vec3::new(1.0, 1.0, v.length() * 1.02 / d.piece);
            new.push((d.deck.clone(), Mat4::from_scale_rotation_translation(size, q, (a + b) * 0.5)));
            plates.push(((a + b) * 0.5, q, Vec2::new(d.width, v.length() * 1.02) * 0.5));
            if !d.pier.is_empty() && i > 0 && i % d.span.max(1) == 0 {
                let q = Quat::from_rotation_y((-v.x).atan2(-v.z));
                new.push((d.pier.clone(), Mat4::from_rotation_translation(q, a)));
            }
        }
        self.parts.extend(new);
        self.plates.extend(plates);
    }
    /// Quader so dick wie `thick`, Oberkante auf der Fahrbahn: Mitte, Drehung, halbe Kanten
    pub fn decks(&self, thick: f32) -> Vec<(Vec3, Quat, Vec3)> {
        let half = thick * 0.5;
        self.plates.iter().map(|(p, q, s)| (*p - *q * Vec3::Y * half, *q, Vec3::new(s.x, half, s.y))).collect()
    }
    pub fn draw(&self, mesh: &HashMap<String, u32>, out: &mut Vec<Instance>) {
        out.extend(self.parts.iter().filter_map(|(n, m)| Some(Instance::new(*mesh.get(n)?, *m))));
    }
    /// Höhe über dem Stück `seg` an der Stelle `s` in Metern
    pub fn at(&self, seg: u32, s: f32, step: f32) -> Option<f32> {
        let v = self.high.get(&seg)?;
        let q = (s / step).clamp(0.0, (v.len() - 1) as f32);
        let i = (q as usize).min(v.len().saturating_sub(2));
        Some(v[i] + (v[(i + 1).min(v.len() - 1)] - v[i]) * (q - i as f32))
    }
    /// Höhe für jemanden auf der Kante `edge` an diesem Ort
    pub fn under(&self, s: &Sim, edge: u32, p: Vec2) -> Option<f32> {
        if self.high.is_empty() || edge == 0 || edge == u32::MAX {
            return None;
        }
        let seg = (edge - 1) / 2;
        if !self.high.contains_key(&seg) {
            return None;
        }
        let c = &s.town.as_ref()?.roads.segs.get(seg as usize)?.curve;
        self.at(seg, c.nearest(p).0, c.step)
    }
}
