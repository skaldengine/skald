//! Was eine Oberfläche erlebt hat. Die Form kommt aus ihrer eigenen Regel, das hier legt sich danach über alle gleich:
//! Flecken in drei Größen (halber Meter, Handbreit, Korn), Schmutz in den Vertiefungen, Läufer, blanke Kanten. Es liest
//! die Höhe, deshalb passen Farbe, Rauheit und Relief zusammen. Alles kachelt.
use crate::{Look, Surface};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use skald_asset::make::{Tile, mix, st};

/// Wie viel wovon, je 0 bis 1
#[derive(Clone, Copy)]
pub struct Age {
    /// Unruhe in Farbe und Rauheit, auch an Neuem
    pub tone: f32,
    /// Schmutz in den Vertiefungen, wächst mit der Abnutzung wie alles Weitere
    pub dirt: f32,
    /// Läufer von oben nach unten
    pub runs: f32,
    /// Abgeriebene Kanten: heller und glatter
    pub rub: f32,
    /// Farbe von Schmutz und Läufern
    pub soil: Vec3,
}
const SOOT: Vec3 = Vec3::new(0.070, 0.062, 0.052);
const EARTH: Vec3 = Vec3::new(0.105, 0.080, 0.055);
impl Age {
    pub const WALL: Age = Age { tone: 0.6, dirt: 0.7, runs: 0.6, rub: 0.3, soil: SOOT };
    pub const ROOF: Age = Age { tone: 0.8, dirt: 0.8, runs: 0.5, rub: 0.2, soil: Vec3::new(0.060, 0.062, 0.042) };
    pub const FLOOR: Age = Age { tone: 0.5, dirt: 0.8, runs: 0.0, rub: 0.7, soil: EARTH };
    pub const GLOSS: Age = Age { tone: 0.3, dirt: 0.5, runs: 0.0, rub: 0.2, soil: SOOT };
    pub const WOOD: Age = Age { tone: 0.5, dirt: 0.5, runs: 0.0, rub: 0.5, soil: SOOT };
    pub const METAL: Age = Age { tone: 0.4, dirt: 0.5, runs: 0.0, rub: 0.5, soil: Vec3::new(0.050, 0.040, 0.030) };
    pub const CLOTH: Age = Age { tone: 0.35, dirt: 0.25, runs: 0.0, rub: 0.0, soil: EARTH };
    pub const GROUND: Age = Age { tone: 0.6, dirt: 0.0, runs: 0.0, rub: 0.0, soil: EARTH };
}

/// So stark wird Helligkeit ausgeglichen, die breiter ist als etwa ein Fünftel der Kachel. Ein einzelner dunkler Winkel
/// ist genau das, woran man die Wiederholung auf einer langen Wand erkennt
const EVEN: f32 = 0.6;

/// `salt`: Jedes Material bekommt eigene Flecken
pub(crate) fn live(mut s: Surface, l: &Look, a: &Age, salt: u32) -> Surface {
    let n = s.n;
    let t = Tile(l.seed.wrapping_mul(97).wrapping_add(salt % 9973));
    // Größen in Metern, auf einem kleinen Stück Stoff rücken sie zusammen
    let per = |m: f32| (s.size / m).round() as i32;
    let broad = per(0.7).max(2);
    let mid = per(0.09).max(broad * 4);
    let fine = per(0.008).max(mid * 4).min(n as i32 / 8).max(2);
    let streak = per(0.08).max(4);

    // Dieselben Grenzen wie beim Schreiben der Höhe: Ausreißer zählen nicht
    let h: Vec<f32> = s.px.iter().map(|p| p.h).collect();
    let mut order: Vec<f32> = h.iter().step_by(7).copied().collect();
    order.sort_by(f32::total_cmp);
    let (lo, hi) = (order[order.len() / 500], order[order.len() - 1 - order.len() / 500]);
    let span = (hi - lo).max(1e-6);
    let (near, wide) = (s.blur(&h, 10.0), s.blur(&h, 60.0));

    let bright: Vec<f32> = s.px.iter().map(|p| p.col.dot(Vec3::new(0.21, 0.72, 0.07)).max(0.0)).collect();
    let mean = bright.iter().sum::<f32>() / bright.len() as f32;
    let around = s.blur(&bright, 400.0);

    let wear = l.wear;
    s.px.par_iter_mut().enumerate().for_each(|(i, x)| {
        let p = Vec2::new((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) / n as f32;
        let (b, m) = (t.fbm(p, [broad; 2], 4, 0.55, 1), t.fbm(p, [mid; 2], 4, 0.6, 2));
        let (g, hue) = (t.fbm(p, [fine; 2], 3, 0.6, 3), t.fbm(p, [broad; 2], 3, 0.5, 4));
        // Wie tief die Stelle gegen ihre Nachbarn liegt, gemessen am ganzen Relief
        let deep = (near[i] + wide[i] - 2.0 * h[i]) / span;
        let (hollow, edge) = (st(0.05, 0.60, deep), st(0.05, 0.50, -deep));

        let even = ((mean + 0.01) / (around[i] + 0.01)).powf(EVEN).clamp(0.6, 1.6);
        let mut col = x.col * even * (1.0 + a.tone * (0.30 * b + 0.22 * m + 0.20 * g));
        col *= Vec3::new(1.0 + 0.10 * a.tone * hue, 1.0, 1.0 - 0.16 * a.tone * hue);
        let mut rough = x.rough + a.tone * (0.06 * b + 0.07 * m + 0.03 * g);

        // Gerieben wird, wo etwas vorsteht, und nie überall
        let rub = a.rub * wear * edge * st(-0.30, 0.30, m);
        col *= 1.0 + 0.30 * rub;
        rough -= 0.16 * rub;

        if a.runs > 0.0 {
            let run = a.runs * wear * st(0.05, 0.50, t.fbm(p, [streak, 2], 5, 0.6, 5) + 0.3 * b);
            col = mix(col, col * 0.50 + a.soil * 0.12, 0.8 * run);
            rough += (0.90 - rough) * 0.4 * run;
        }
        let dirt = a.dirt * (1.3 * wear).min(1.0) * st(0.20, 0.90, 0.10 + 0.70 * hollow + 0.50 * b + 0.35 * m);
        if dirt > 0.0 {
            col = mix(col, a.soil * (1.0 + 0.5 * g + 0.4 * m), 0.75 * dirt);
            rough += (0.93 - rough) * 0.8 * dirt;
            x.metal *= 1.0 - 0.8 * dirt;
            x.mask *= 1.0 - dirt;
            // Er füllt auf, was er bedeckt
            x.h += 0.35 * dirt * (near[i] - h[i]).max(0.0);
        }
        x.col = col.clamp(Vec3::ZERO, Vec3::ONE);
        x.rough = rough.clamp(0.03, 1.0);
    });
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::make::Texel;

    /// Eine Rille in heller Fläche
    fn groove() -> Surface {
        Surface::new(128, 1.0, 0.01, |p| {
            Texel::new(Vec3::splat(0.5), if (p.x - 0.5).abs() < 0.02 { 0.0 } else { 1.0 }, 0.3)
        })
    }
    #[test]
    fn dirt_goes_into_the_hollows() {
        let a = Age { tone: 0.0, ..Age::WALL };
        let s = live(groove(), &Look { wear: 1.0, ..Default::default() }, &a, 5);
        let at = |x: usize| (0..128).map(|y| s.px[y * 128 + x]).fold((0.0, 0.0), |o, t| (o.0 + t.col.y, o.1 + t.rough));
        let (deep, flat) = (at(64), at(20));
        assert!(deep.0 < flat.0 * 0.8 && deep.1 > flat.1 * 1.2, "{deep:?} {flat:?}");
    }
    #[test]
    fn new_things_stay_clean() {
        let a = Age { tone: 0.0, ..Age::WALL };
        let s = live(groove(), &Look { wear: 0.0, ..Default::default() }, &a, 5);
        assert!(s.px.iter().all(|t| (t.col.y - 0.5).abs() < 0.01 && t.h <= 1.0 && t.rough == 0.3));
    }
    /// Eine Hälfte dunkel, eine hell: Danach unterscheiden sie sich weniger
    #[test]
    fn broad_shades_are_evened_out() {
        let half =
            Surface::new(128, 1.0, 0.01, |p| Texel::new(Vec3::splat(if p.x < 0.5 { 0.2 } else { 0.4 }), 0.5, 0.5));
        let a = Age { tone: 0.0, ..Age::GROUND };
        let s = live(half, &Look::default(), &a, 5);
        assert!(s.px[96].col.y / s.px[32].col.y < 1.7, "{} {}", s.px[96].col.y, s.px[32].col.y);
    }
}
