//! Ideallinie als Anzeige: ein Band auf der Straße vor dem eigenen Auto. Grün heißt Gas, gelb genau richtig, rot dort
//! schneller, als die Kurve es zulässt. Gerechnet wird sie nur für Autos, für die sie jemand eingeschaltet hat.
use super::{Vehicle, pace::Going};
use crate::{fx::lane, world::World};
use glam::Vec3;
use skald_drive::{smooth, track::Pace};
use skald_render::RibbonVert;
use std::sync::Arc;

/// So gut fährt, wer ihr folgt. Etwas Reserve, damit auch Menschen es schaffen
const LEVEL: f32 = 0.93;
/// So weit reicht sie: mindestens, höchstens, und Sekunden Fahrt, m
const REACH: (f32, f32, f32) = (70.0, 260.0, 3.6);
const HALF: f32 = 0.34;

#[derive(Clone)]
pub struct Guide {
    /// Nur dort zeigen, wo gebremst werden muss
    pub brakes: bool,
    /// Bild eines geteilten Bildschirms, in dem sie zu sehen ist
    pub pane: usize,
    pace: Arc<Pace>,
    basis: [f32; 4],
}
impl Guide {
    pub fn new(brakes: bool, pane: usize) -> Self {
        Self { brakes, pane, pace: Default::default(), basis: [f32::INFINITY; 4] }
    }
}
/// `much`: eigenes Tempo gegen das erlaubte
fn tone(much: f32) -> [f32; 3] {
    let (late, slow) = (smooth(0.98, 1.09, much), smooth(0.86, 0.98, much));
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    [mix(mix(0.05, 1.0, slow), 1.0, late), mix(mix(0.85, 0.75, slow), 0.06, late), mix(0.18, 0.03, slow)]
}
impl Vehicle {
    pub(super) fn tend_guide(&mut self, going: &Going) {
        let (Some(line), Some(g)) = (&self.line, &self.guide) else { return };
        let basis = going.basis(self, LEVEL);
        if !Going::stale(&basis, &g.basis) {
            return;
        }
        let pace = Arc::new(going.pace(self, line, &basis));
        if let Some(g) = &mut self.guide {
            (g.pace, g.basis) = (pace, basis);
        }
    }
    fn draw_guide(&self, g: &Guide, lift: f32, bright: f32, out: &mut Vec<RibbonVert>) {
        let (Some(l), Some(at)) = (&self.line, self.place) else { return };
        let (n, speed) = (l.p.len(), self.car.speed().max(0.0));
        if n < 3 || g.pace.v.len() != n {
            return;
        }
        let far = (speed * REACH.2).clamp(REACH.0, REACH.1);
        let start = self.make.desc.size[0] * 0.5 + 2.5;
        let from = at.s + start;
        let first = (from / l.step).ceil() as usize;
        let point = |k: usize| {
            let k = first + k;
            let i = if l.closed { k % n } else { k.min(n - 1) };
            let j = if l.closed { (i + 1) % n } else { (i + 1).min(n - 1) };
            let h = if j == i { i - 1 } else { i };
            let ahead = (l.p[j] - l.p[h]).normalize_or(Vec3::NEG_Z);
            let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X) - Vec3::Y * l.bank[i];
            let away = k as f32 * l.step - at.s;
            let much = speed / g.pace.v[i].max(1.0);
            // Vorn aus dem Nichts, hinten ins Nichts
            let mut a = smooth(start - 1.0, start + 5.0, away) * smooth(start + far, start + far * 0.6, away);
            if g.brakes {
                a *= smooth(0.93, 1.0, much);
            }
            let c = tone(much).map(|c| c * bright);
            (l.p[i] + Vec3::Y * lift, right * HALF, k as f32 * l.step, [c[0], c[1], c[2], a])
        };
        let count = (far / l.step) as usize;
        let count = if l.closed { count.min(n - 2) } else { count.min((n - 1).saturating_sub(first)) };
        let mut a = point(0);
        for k in 1..=count {
            let b = point(k);
            if a.3[3] + b.3[3] > 0.01 {
                lane(out, [a.0 - a.1, b.0 - b.1, b.0 + b.1, a.0 + a.1], [a.2, b.2], [a.3, b.3]);
            }
            a = b;
        }
    }
}
impl World {
    pub(crate) fn guide_lines(&self, out: &mut Vec<RibbonVert>) {
        let Some(g) = self.garage.as_ref().filter(|g| g.cars.values().any(|v| v.guide.is_some())) else { return };
        if g.plays() {
            return;
        }
        // Eine Straße, die sich selbst trägt, liegt genau. Der Boden eines Landes weicht ein wenig ab
        let lift = if g.own_road().is_some() { 0.04 } else { 0.12 };
        let bright = 0.75 / self.scene.env.exposure.max(0.05);
        for v in g.cars.values() {
            if let Some(o) = v.guide.as_ref().filter(|o| o.pane == self.panes.now) {
                v.draw_guide(o, lift, bright, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tone;

    #[test]
    fn green_to_drive_and_red_to_brake() {
        let (slow, right, fast) = (tone(0.6), tone(0.98), tone(1.2));
        assert!(slow[1] > slow[0] * 4.0 && right[0] > 0.9 && right[1] > 0.6 && fast[0] > 0.9 && fast[1] < 0.1);
    }
}
