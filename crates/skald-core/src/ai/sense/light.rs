//! Wie hell ist es an einem Ort? Lampen, Feuer, Sonne oder Mond und Himmel, jeweils nur, wenn sie ihn erreichen.
use super::sight::clear;
use crate::world::World;
use glam::Vec3;
use std::collections::{BTreeMap, HashMap};

/// Alles Licht der Szene, höchstens zehnmal in der Sekunde gesammelt
#[derive(Clone, Default)]
pub(super) struct Lamps {
    time: Option<f32>,
    /// Ort, Stärke, Reichweite, Richtung, Kosinus am Rand des Kegels
    list: Vec<(Vec3, f32, f32, Vec3, f32)>,
    /// Zuletzt gemessen: Zeit, Ort, Helligkeit
    known: BTreeMap<u32, (f32, Vec3, f32)>,
}
fn lum(c: [f32; 3]) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}
impl Lamps {
    /// 0 = stockdunkel, 1 = hell. `id`: für wen, damit nicht jeder Beobachter neu misst
    pub fn at(&mut self, w: &World, p: Vec3, id: Option<u32>) -> f32 {
        // Auch eine Szene ganz ohne Lampen wird nur zehnmal in der Sekunde durchsucht
        if !self.time.is_some_and(|t| (0.0..=0.1).contains(&(w.time - t))) {
            self.time = Some(w.time);
            let edge = |c: Option<[f32; 2]>| c.map_or(-1.0, |c| c[1].to_radians().cos());
            let lamps = w.lights(&HashMap::new()).0.into_iter();
            self.list = lamps.map(|l| (l.pos, lum(l.color.into()), l.range, l.dir, edge(l.cone))).collect();
            self.known.retain(|_, k| (0.0..5.0).contains(&(w.time - k.0)));
        }
        if let Some((t, at, l)) = id.and_then(|id| self.known.get(&id))
            && w.time - t < 0.12
            && at.distance(p) < 0.5
        {
            return *l;
        }
        let l = self.measure(w, p);
        if let Some(id) = id {
            self.known.insert(id, (w.time, p, l));
        }
        l
    }
    fn measure(&self, w: &World, p: Vec3) -> f32 {
        let env = &w.scene.env;
        let mut sum = 0.35 * env.sky * (lum(env.zenith) + lum(env.horizon));
        let part = w.scene.nav.as_ref().map_or(1.0, |n| n.sun);
        let sun = part * env.sun_strength * lum(env.sun_color);
        if sun > 1e-3 {
            let (a, h) = (env.sun_angle.to_radians(), env.sun_height.to_radians());
            let to = Vec3::new(a.cos() * h.cos(), h.sin(), a.sin() * h.cos());
            if to.y > 0.0 && w.phys.ray(p, to, 60.0, w.height.as_deref()).is_none() {
                sum += sun * 0.7;
            }
        }
        for (at, power, range, dir, cone) in &self.list {
            let d = at.distance(p);
            if d >= *range {
                continue;
            }
            let edge = (1.0 - (d / range).powi(4)).max(0.0).powi(2);
            let mut e = power * edge / (d * d).max(0.25);
            if *cone > -1.0 && (p - *at).normalize_or_zero().dot(*dir) < *cone {
                e *= 0.05;
            }
            // Nur was zählt, ist einen Strahl wert. Er endet kurz vor der Lampe, sie steckt oft in ihrem Gehäuse.
            if e * env.exposure > 0.01 && clear(w, p, *at + (p - *at).normalize_or_zero() * 0.35) {
                sum += e;
            }
        }
        1.0 - (-2.2 * sum * env.exposure).exp()
    }
}
