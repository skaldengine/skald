//! Schwere und gemusterte Stoffe, dazu altes Leder.
use crate::{
    Look,
    cloth::{bind, weave},
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Zeltplane: dicht gewebt, verblichen, mit Stockflecken und Knicken
pub fn canvas(l: &Look) -> Surface {
    let (t, tone) = (l.tile(171), l.tone(0.235, 0.215, 0.145));
    Surface::new(l.px, 0.40, 0.0011, |p| {
        let w = weave(t, p, 128, 1, 2);
        let slub = t.fbm(p, if w.warp { [70, 5] } else { [5, 70] }, 3, 0.6, 1);
        let (big, mid, fine) =
            (t.fbm(p, [3; 2], 5, 0.58, 2), t.fbm(p, [20; 2], 4, 0.6, 3), t.fbm(p, [170; 2], 2, 0.6, 4));
        let crease = st(0.72, 0.95, t.ridge(t.warp(p, 4, 0.06, 5), [2, 3], 3, 0.42, 6)) * l.wear;
        // Stockflecken: kleine dunkle Punkte in Schwärmen
        let (a, _, id) = t.cells(p, 58, 7);
        let mould = st(0.32 * id, 0.12 * id, a) * st(0.05, 0.40, big + 0.4 * mid) * l.wear;
        let faded = st(-0.2, 0.4, big - 0.2 * mid) * l.wear;
        let c = tone * (0.52 + 0.52 * w.h) * (0.92 + 0.14 * w.rnd + 0.20 * slub + 0.12 * mid + 0.10 * fine);
        let c = mix(c, c * V(1.35, 1.32, 1.28) + 0.02, 0.8 * faded.max(crease));
        let c = mix(c, V(0.055, 0.052, 0.040), 0.70 * mould);
        Texel::new(c, 0.62 * w.h + 0.16 * slub + 0.10 * big + 0.30 * crease + 0.03 * w.twist, 0.93)
    })
}
/// Cord: Rippen mit weichem Flor, auf den Graten blank gerieben
pub fn corduroy(l: &Look) -> Surface {
    let (t, tone) = (l.tile(172), l.tone(0.185, 0.095, 0.040));
    Surface::new(l.px, 0.24, 0.0024, |p| {
        let x = p.x * 48.0 + 0.10 * t.fbm(p, [10, 6], 3, 0.5, 1);
        let f = (x - x.floor() - 0.5) * 2.0;
        let rib = (1.0 - f.abs().powf(2.4)).max(0.0).sqrt();
        let own = skald_asset::make::rnd((x.floor() as i32).rem_euclid(48), 6, 41);
        let (tuft, lean) = (t.fbm(p, [150, 90], 3, 0.62, 2), t.fbm(p, [7, 4], 4, 0.58, 3));
        let (big, fluff) = (t.fbm(p, [3; 2], 5, 0.6, 4), t.fbm(p, [48, 24], 3, 0.6, 5));
        // In den Furchen liegt das Grundgewebe
        let thread = ((p.y * 160.0).fract() - 0.5).abs() * 2.0;
        let bald = st(0.05, 0.50, big + 0.35 * fluff) * st(0.55, 0.95, rib) * l.wear;
        let pile = tone * (0.30 + 0.80 * rib) * (0.93 + 0.14 * own + 0.34 * tuft + 0.30 * lean + 0.16 * fluff);
        let c = mix(tone * (0.16 + 0.10 * thread), pile, st(0.05, 0.40, rib));
        let c = mix(c, tone * V(1.55, 1.60, 1.70) * (0.8 + 0.3 * thread), 0.6 * bald);
        let h = rib * (0.80 - 0.18 * bald + 0.10 * lean) + 0.12 * tuft * rib + 0.05 * thread * (1.0 - rib);
        Texel::new(c.max(Vec3::ZERO), h, 0.94 - 0.12 * bald)
    })
}
/// Liegt die Stelle im Ornament? Spitzbogen im Netz, darin eine Blüte. Ein Feld ist halb so breit wie hoch
fn damask(p: Vec2) -> bool {
    let q = p * Vec2::new(2.0, 1.0);
    // Jedes zweite Feld ist um ein halbes verschoben
    let near = |o: Vec2| {
        let d = q - o - (q - o).round();
        (d.x.abs() + d.y.abs(), d)
    };
    let (a, b) = (near(Vec2::ZERO), near(Vec2::splat(0.5)));
    let d = if a.0 < b.0 { a.1 } else { b.1 };
    let (x, y) = (d.x.abs(), d.y);
    // Zwiebelbogen: Unten bauchig, oben spitz
    let bow = 0.5 - y.abs() - 0.055 * (y * TAU).sin() * (x * TAU * 2.0).cos();
    let frame = (x - bow).abs();
    let (r, w) = (Vec2::new(x, (y + 0.03) * 0.9).length(), x.atan2(-(y + 0.03)));
    let petal = 0.115 + 0.085 * (w * 5.0).cos() + 0.030 * (w * 13.0).cos();
    let heart = r < 0.040;
    let bloom = r < petal && r > 0.055;
    // Zwei Blätter am Stiel
    let leaf = Vec2::new(x - 0.085, y - 0.235);
    let leaf = (leaf.x * 0.75 + leaf.y * 0.66, leaf.y * 0.75 - leaf.x * 0.66);
    let leaves = (leaf.0 / 0.095).powi(2) + (leaf.1 / 0.030).powi(2) < 1.0;
    let stem = x < 0.008 && y > 0.10 && y < 0.36;
    let line = (0.018..0.034).contains(&frame) || frame < 0.006;
    heart || bloom || leaves || stem || line
}
/// Brokat: glänzendes Ornament auf mattem Grund, beides nur gewebt
pub fn brocade(l: &Look) -> Surface {
    let (t, tone) = (l.tile(173), l.tone(0.190, 0.020, 0.028));
    let n = 240;
    // Goldfaden, wenn nichts anderes bestellt ist, sonst ein hellerer Ton derselben Farbe
    let thread = if l.color.is_none() { V(0.60, 0.42, 0.16) } else { tone * 1.7 + 0.05 };
    Surface::new(l.px, 0.40, 0.0009, |p| {
        // Zwei Felder nebeneinander. Der Webstuhl hebt ganze Fäden, deshalb hat das Muster Stufen
        let motif = |x: i32, y: i32| damask(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * 2.0 / n as f32);
        let w = bind(t, p, n, |x, y| {
            let k = (x * 2 + y).rem_euclid(5);
            if motif(x, y) { k != 0 } else { k == 0 }
        });
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.6, 1), t.fbm(p, [26; 2], 4, 0.6, 2));
        let sheer = t.fbm(p, if w.warp { [190, 5] } else { [5, 190] }, 3, 0.6, 3);
        // Goldfäden brechen zuerst, darunter kommt die Seele aus Garn hervor
        let frayed = st(0.10, 0.45, big + 0.5 * mid + 0.3 * sheer) * l.wear;
        let yarn = if w.warp { mix(thread, tone * 1.5 + V(0.05, 0.04, 0.02), 0.7 * frayed) } else { tone };
        let c = yarn * (0.55 + 0.50 * w.h) * (0.93 + 0.12 * w.rnd + 0.22 * sheer + 0.12 * mid + 0.12 * big);
        let rough = if w.warp { 0.38 + 0.34 * frayed } else { 0.82 };
        Texel::new(c.max(Vec3::ZERO), if w.warp { 0.55 } else { 0.2 } + 0.4 * w.h + 0.10 * sheer, rough)
    })
}
/// Schottenkaro in Köper. `--color` färbt den Grund, die Streifen bleiben
pub fn tartan(l: &Look) -> Surface {
    let (t, tone) = (l.tile(174), l.tone(0.215, 0.022, 0.020));
    let n = 144;
    // Fadenfolge, zur Mitte gespiegelt: Kette und Schuss haben dieselbe
    let sett = |k: i32| match k.min(n - 1 - k) {
        0..=2 => V(0.42, 0.33, 0.055),
        3..=20 => tone,
        21..=24 => V(0.016, 0.018, 0.022),
        25..=36 => V(0.020, 0.062, 0.034),
        37..=38 => V(0.46, 0.45, 0.42),
        39..=50 => V(0.020, 0.062, 0.034),
        51..=58 => V(0.016, 0.030, 0.085),
        _ => tone,
    };
    Surface::new(l.px, 0.30, 0.0014, |p| {
        let w = weave(t, p, n, 2, 4);
        let (fuzz, slub) =
            (t.fbm(p, [170; 2], 3, 0.65, 1), t.fbm(p, if w.warp { [72, 5] } else { [5, 72] }, 3, 0.6, 2));
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.6, 3), t.fbm(p, [22; 2], 4, 0.6, 4));
        // Knötchen aus Wolle, wo gescheuert wird
        let (a, _, id) = t.cells(p, 40, 5);
        let pill = st(0.26, 0.08, a) * st(1.0 - 0.30 * l.wear, 1.02 - 0.30 * l.wear, id);
        let c = sett(w.k) * (0.50 + 0.54 * w.h) * (0.93 + 0.16 * w.rnd + 0.26 * slub + 0.10 * mid);
        let c = c * (1.0 + 0.10 * big) + V(0.014, 0.013, 0.012) * (0.5 + fuzz + 1.5 * pill);
        let faded = st(-0.1, 0.5, big) * l.wear;
        let c = mix(c, c * 0.8 + 0.035, 0.7 * faded);
        Texel::new(c.max(Vec3::ZERO), 0.70 * w.h + 0.18 * fuzz + 0.10 * slub + 0.4 * pill, 0.96)
    })
}
/// Altes Leder: rissig, in den Falten dunkel, auf den Kanten abgewetzt bis auf die helle Haut
pub fn leather_old(l: &Look) -> Surface {
    let (t, tone) = (l.tile(175), l.tone(0.125, 0.054, 0.026));
    Surface::new(l.px, 0.60, 0.0024, |p| {
        let q = t.warp(t.warp(p, 5, 0.030, 1), 26, 0.0060, 2);
        let ((a, b, id), (c, d, _)) = (t.cells(q, 60, 3), t.cells(q, 160, 4));
        let (big, mid, fine) =
            (t.fbm(p, [4; 2], 6, 0.6, 5), t.fbm(p, [22; 2], 4, 0.6, 6), t.fbm(p, [170; 2], 3, 0.6, 7));
        let (grain, small) = (st(0.0, 0.34, b - a), st(0.0, 0.40, d - c));
        // Falten laufen quer zum Zug und verzweigen sich, in ihnen reißt die Haut
        let fold = t.ridge(t.warp(p, 6, 0.05, 8), [3, 7], 4, 0.46, 9);
        let (soft, sharp) = (st(0.35, 0.95, fold), st(0.80, 0.97, fold));
        let (e, f, k) = t.cells(t.warp(q, 30, 0.004, 10), 34, 11);
        let dry = st(0.05, 0.50, big + 0.3 * mid + 0.35 * soft) * l.wear;
        let crack = st(0.10, 0.025, f - e) * dry;
        let rub = st(0.05, 0.45, big - 0.25 * mid + 0.15 * grain - 0.7 * soft + 0.3 * l.wear) * l.wear;
        let s =
            st(0.90, 0.985, t.ridge(Vec2::new(p.x + p.y, p.y), [4, 50], 2, 0.5, 12)) * st(0.1, 0.4, mid + big) * l.wear;
        let c = tone * (0.52 + 0.38 * grain + 0.14 * small) * (0.92 + 0.14 * id + 0.34 * big + 0.20 * mid);
        let c = mix(c, tone * V(2.5, 3.0, 3.4) * (0.9 + 0.3 * fine), (0.62 * rub + 0.45 * s).min(0.85));
        let c = c * (1.0 - 0.45 * soft * (0.4 + 0.6 * l.wear)) * (1.0 - 0.60 * crack);
        let flat = 1.0 - 0.6 * rub;
        let h = 0.50 + (0.24 * grain + 0.06 * small) * flat + 0.05 * (k - 0.5) * dry + 0.14 * big;
        let h = h - 0.30 * soft - 0.16 * sharp - 0.20 * crack - 0.05 * s;
        Texel::new(c, h, 0.44 - 0.10 * grain + 0.20 * rub + 0.16 * dry + 0.12 * soft)
    })
}
