//! Aus vielen Wegen die Kennzahlen des Raums: Nachhallzeit nach Eyring, Größe, Stärke des Halls, Offenheit.
use super::{
    AIR,
    trace::{Chain, FAR},
};
use crate::{audio::book::Surfaces, scene::SceneSound};
use glam::Vec3;
use serde::Serialize;
use std::f32::consts::PI;

/// Weiter weg zählt nichts mehr zum Raum des Hörers (m)
const HORIZON: f32 = 80.0;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Room {
    /// Nachhallzeit in Sekunden: tief, mittel, hoch
    pub decay: [f32; 3],
    /// Mittlerer Weg zwischen zwei Wänden (m)
    pub path: f32,
    /// Stärke des Halls gegenüber dem direkten Schall in 1 m Abstand
    pub level: f32,
    /// Woher er kommt, acht Ecken eines Würfels, im Mittel 1
    pub sides: [f32; 8],
    /// Anteil der Richtungen, in denen es ins Freie geht, ohne den Boden
    pub open: f32,
    /// Wo das Freie liegt, Länge 0 = rundherum gleich
    #[serde(skip)]
    pub out: Vec3,
    /// Halbmesser einer gleich großen Kugel
    pub size: f32,
}
impl Default for Room {
    fn default() -> Self {
        Self { decay: [0.3; 3], path: 10.0, level: 0.0, sides: [1.0; 8], open: 1.0, out: Vec3::ZERO, size: HORIZON }
    }
}
/// Ecken in der Reihenfolge des Mischers
pub fn corner(i: usize) -> Vec3 {
    let s = |b: usize| if i >> b & 1 == 0 { -1.0 } else { 1.0 };
    Vec3::new(s(0), s(1) * 0.7, s(2)).normalize()
}
pub(super) fn measure(all: &[Chain], ear: Vec3, s: &Surfaces, d: &SceneSound) -> Room {
    let mut lost = [0.0f32; 3];
    let (mut legs, mut way, mut cube, mut first) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut up, mut free, mut out) = (1e-3f32, 0.0f32, Vec3::ZERO);
    let mut sides = [1e-4f32; 8];
    let mut met = 0.0f32;
    for c in all {
        // Von weiter weg gemessen zählt weniger
        let near = 1.0 / (1.0 + (c.from.distance(ear) * 0.35).powi(2));
        let mut left = 1.0;
        for b in c.hits() {
            let a = s.get(b.surface as usize).absorb;
            for i in 0..3 {
                lost[i] += a[i] * left * near;
            }
            way += b.dist * left * near;
            legs += left * near;
            met += left * near;
            left *= 1.0 - a[1];
        }
        if c.open {
            // Ein offenes Fenster schluckt alles
            lost.iter_mut().for_each(|l| *l += left * near);
            legs += left * near;
        }
        let away = c.hits().first().is_none_or(|b| b.dist > HORIZON);
        let reach = c.hits().first().map_or(HORIZON, |b| b.dist.min(HORIZON));
        cube += reach.powi(3) * near;
        first += near;
        if c.dir.y > -0.15 {
            up += near;
            if away {
                free += near;
                out += c.dir * near;
            }
        }
        let e = c
            .hits()
            .first()
            .map_or(0.0, |b| (1.0 - b.dist / FAR).max(0.0) * (1.0 - s.get(b.surface as usize).absorb[1]));
        for (i, w) in sides.iter_mut().enumerate() {
            *w += corner(i).dot(c.dir).max(0.0).powi(3) * e * near;
        }
    }
    if first <= 0.0 || met <= 0.0 {
        return Room::default();
    }
    let path = (way / met).clamp(0.5, HORIZON);
    let alpha = lost.map(|l| (l / legs).clamp(0.01, 0.98));
    let decay = [0, 1, 2].map(|i| {
        let t = 0.04025 * path / (-(1.0 - alpha[i]).ln() + AIR[i] * path);
        t.clamp(0.08, 14.0)
    });
    let volume = 4.0 / 3.0 * PI * cube / first;
    // Schallschluckende Fläche, daraus die Energie im Raum (Kuttruff, Room Acoustics)
    let a = 4.0 * volume / path * alpha[1];
    let level = (16.0 * PI * (1.0 - alpha[1]) / a.max(0.5)).sqrt().min(1.6);
    let mean = sides.iter().sum::<f32>() / 8.0;
    Room {
        decay,
        path,
        level: level * d.reverb,
        sides: sides.map(|w| (w / mean).sqrt()),
        open: free / up,
        out: if free > 0.0 { out / free } else { Vec3::ZERO },
        size: (volume * 0.75 / PI).cbrt(),
    }
}
impl Room {
    pub(super) fn approach(&mut self, g: &Room, k: f32) {
        // Zeiten und Längen wandern im Verhältnis, sonst springt der Weg aus dem Kleinen ins Große
        let ratio = |a: &mut f32, b: f32| *a *= (b.max(1e-4) / a.max(1e-4)).powf(k);
        let line = |a: &mut f32, b: f32| *a += (b - *a) * k;
        (0..3).for_each(|i| ratio(&mut self.decay[i], g.decay[i]));
        ratio(&mut self.path, g.path);
        ratio(&mut self.size, g.size);
        ratio(&mut self.level, g.level);
        (0..8).for_each(|i| line(&mut self.sides[i], g.sides[i]));
        line(&mut self.open, g.open);
        self.out = self.out.lerp(g.out, k);
    }
}
