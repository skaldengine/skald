//! Einzelne Echos: Große Wände spiegeln den Schall. Der Weg über das Spiegelbild der Quelle sagt, wann er ankommt.
use super::{
    Acoustics,
    trace::{Chain, soil},
};
use crate::{audio::book::Surfaces, world::World};
use glam::Vec3;
use skald_sound::{
    RATE, SPEED,
    mixer::{ECHOES, Tap},
};

const MOST: usize = 12;

#[derive(Clone, Copy)]
struct Wall {
    point: Vec3,
    normal: Vec3,
    /// Wie viel Fläche sie zeigt, verblasst mit der Zeit
    weight: f32,
    /// Was sie zurückwirft: mittel, hoch
    back: [f32; 2],
}
#[derive(Default)]
pub(super) struct Walls(Vec<Wall>);

impl Walls {
    /// Den ersten Treffer eines Wegs einer Wand zuordnen
    pub fn learn(&mut self, c: &Chain, s: &Surfaces) {
        let Some(b) = c.hits().first().filter(|b| b.dist > 1.2) else { return };
        let a = s.get(b.surface as usize).absorb;
        let back = [(1.0 - a[1]).sqrt(), (1.0 - a[2]).sqrt()];
        let same = self
            .0
            .iter_mut()
            .find(|w| w.normal.dot(b.normal) > 0.88 && (b.pos - w.point).dot(w.normal).abs() < 0.4 + b.dist * 0.08);
        if let Some(w) = same {
            let k = 1.0 / (w.weight + 1.0);
            w.point += (b.pos - w.point) * k;
            w.normal = w.normal.lerp(b.normal, k).normalize_or(w.normal);
            (0..2).for_each(|i| w.back[i] += (back[i] - w.back[i]) * k);
            w.weight = (w.weight + 1.0).min(24.0);
            return;
        }
        let new = Wall { point: b.pos, normal: b.normal, weight: 1.0, back };
        if self.0.len() < MOST {
            self.0.push(new);
        } else if let Some(w) =
            self.0.iter_mut().min_by(|a, b| a.weight.total_cmp(&b.weight)).filter(|w| w.weight < 1.0)
        {
            *w = new;
        }
    }
    pub fn fade(&mut self, secs: f32) {
        self.0.iter_mut().for_each(|w| w.weight *= (-secs / 1.6).exp());
        self.0.retain(|w| w.weight > 0.12);
    }
}
fn mirror(p: Vec3, w: &Wall) -> Vec3 {
    p - w.normal * 2.0 * (p - w.point).dot(w.normal)
}
impl Acoustics {
    /// Echos einer Quelle. `loud`: Pegel in dieser Entfernung. Das Ergebnis steht in der Reihenfolge der Wichtigkeit.
    /// `by` wie bei `hear`
    pub fn echoes(&self, w: &World, by: Option<(usize, Vec3)>, src: Vec3, loud: &dyn Fn(f32) -> f32) -> [Tap; ECHOES] {
        let mut out = [Tap::default(); ECHOES];
        if self.desc.echo <= 0.0 {
            return out;
        }
        let place = self.near(by.map_or(0, |b| b.0));
        let ear = by.map_or(place.ear, |b| b.1);
        let h = soil(w, ear);
        let straight = ear.distance(src);
        let mut found: Vec<(f32, Tap)> = Vec::with_capacity(MOST * 2);
        let free = |a: Vec3, b: Vec3| {
            let d = b - a;
            Self::cast(w, h, a, d, d.length() - 0.05).is_none_or(|x| x.pos.distance(b) < 0.8)
        };
        // Ein Spiegelbild anpeilen: Steht dort wirklich eine Wand, zählt ihre wahre Stelle
        let aim = |from: Vec3, image: Vec3, wall: &Wall| {
            let d = image - from;
            let hit = Self::cast(w, h, from, d, d.length())?;
            let off = (hit.pos - wall.point).dot(wall.normal).abs();
            (off < 0.8 + hit.dist * 0.12).then_some(hit.pos + wall.normal * 0.05)
        };
        let mut keep = |way: f32, back: [f32; 2], to: Vec3| {
            let late = way - straight;
            if late > 1.0 && late < 420.0 {
                // Ein rauer Fels wirft nur einen Teil gerichtet zurück
                let gain = loud(way) * back[0] * 0.75 * self.desc.echo;
                let clear = (back[1] * (-way / 90.0).exp()).clamp(0.06, 1.0);
                let tap = Tap { delay: late / SPEED * RATE as f32, gain, clear, dir: (to - ear).normalize_or(Vec3::Y) };
                found.push((gain * (1.0 + late * 0.06), tap));
            }
        };
        for (i, a) in place.echo.0.iter().enumerate() {
            let side = |p: Vec3| (p - a.point).dot(a.normal) > 0.2;
            if !side(src) || !side(ear) {
                continue;
            }
            let image = mirror(src, a);
            if let Some(p) = aim(ear, image, a).filter(|p| free(*p, src)) {
                keep(ear.distance(p) + p.distance(src), a.back, p);
            }
            // Zwischen zwei Wänden geht es hin und her
            for (j, b) in place.echo.0.iter().enumerate() {
                if i == j || a.normal.dot(b.normal) > -0.6 || (image - b.point).dot(b.normal) <= 0.0 {
                    continue;
                }
                let second = mirror(image, b);
                let Some(p) = aim(ear, second, b) else { continue };
                if let Some(q) = aim(p, image, a).filter(|q| free(*q, src)) {
                    let back = [a.back[0] * b.back[0] * 0.75, a.back[1] * b.back[1]];
                    keep(ear.distance(p) + p.distance(q) + q.distance(src), back, p);
                }
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Fast gleichzeitig ist kein zweites Echo
        let mut n = 0;
        for (_, t) in found {
            if n < ECHOES && out[..n].iter().all(|o| (o.delay - t.delay).abs() > 90.0) {
                out[n] = t;
                n += 1;
            }
        }
        out
    }
    /// Wände, die dem ersten Spieler gerade Echos geben: Abstand und Richtung
    pub fn walls(&self) -> Vec<(f32, Vec3)> {
        self.here.echo.0.iter().map(|w| ((self.here.ear - w.point).dot(w.normal), -w.normal)).collect()
    }
}
