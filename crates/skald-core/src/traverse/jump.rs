//! Springen: Der Sprung sucht sich seinen Landeplatz und passt sein Tempo daran an, soweit ein Mensch das kann.
use super::ctx::{Ctx, Me, level};
use glam::Vec3;

pub const GRAVITY: f32 = 19.0;
/// Schneller springt niemand ab
const MOST: f32 = 7.6;

/// Sekunden, bis ein Sprung mit `up` m/s um `rise` Meter höher (oder tiefer) wieder ankommt
fn time(up: f32, rise: f32) -> Option<f32> {
    let d = up * up - 2.0 * GRAVITY * rise;
    (d >= 0.0).then(|| (up + d.sqrt()) / GRAVITY)
}

impl Ctx<'_> {
    /// Geschwindigkeit beim Absprung in Richtung `dir`. `stick`: wie weit er ausgelenkt ist
    pub fn jump(&self, me: &Me, dir: Vec3, stick: f32, up: f32) -> Vec3 {
        let s = self.s;
        let v = if stick > 0.2 { level(me.vel).dot(dir).max(2.6 * s * stick) } else { 0.0 };
        let free = dir * v + Vec3::Y * up;
        if v < 1.0 {
            return free;
        }
        let fast = (v * 1.3).max(4.4 * s).min(MOST * s);
        self.landing(me, dir, v * 0.62, fast, v, up).map_or(free, |v| dir * v + Vec3::Y * up)
    }
    /// Tempo, mit dem der Sprung hinter einer Lücke aufkommt oder an ihrem Rand hängen bleibt
    fn landing(&self, me: &Me, dir: Vec3, slow: f32, fast: f32, v: f32, up: f32) -> Option<f32> {
        let s = self.s;
        let ground = |d: f32| {
            let from = me.pos + dir * d + Vec3::Y * 1.0 * s;
            self.floor(from, 5.5 * s).filter(|g| g.1.y > 0.6).map(|g| g.0.y - me.pos.y)
        };
        let (mut gap, mut best): (bool, Option<(f32, f32)>) = (false, None);
        for k in 2..=44 {
            let d = k as f32 * 0.18 * s;
            let Some(y) = ground(d) else {
                gap = true;
                continue;
            };
            if y < -1.3 * s {
                gap = true;
                continue;
            }
            if !gap {
                continue;
            }
            // Einen halben Schritt hinter der Kante aufkommen
            let d = d + 0.32 * s;
            let need = time(up, y).map(|t| d / t);
            let hang = (y > -0.6 * s).then(|| time(up, y - 1.85 * s).map(|t| (d - 0.75 * s) / t)).flatten();
            for (need, extra) in [(need, 0.0), (hang, 3.0)] {
                if let Some(need) = need.filter(|n| (slow..=fast).contains(n)) {
                    let cost = (need - v).abs() + extra;
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, need));
                    }
                }
            }
            break;
        }
        best.map(|b| b.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traverse::probe::{boxes, with};
    #[test]
    fn jumps_land_behind_the_gap() {
        // Dach bis z = 8, Lücke von 3 m, nächstes Dach etwas höher
        let g = boxes("sprung", &[([0.0, -0.5, 9.5], [2.0, 2.5, 1.5]), ([0.0, -0.35, 2.0], [2.0, 2.65, 3.0])]);
        with(&g, |cx, me| {
            let mut me = me.clone();
            (me.pos, me.vel) = (Vec3::new(0.0, 2.0, 8.2), Vec3::NEG_Z * 5.0);
            let v = cx.jump(&me, Vec3::NEG_Z, 1.0, 6.2);
            let t = time(6.2, 0.3).unwrap();
            let z = me.pos.z + v.z * t;
            assert!((4.2..4.95).contains(&z), "lands at {z} with {v}");
        });
    }
}
